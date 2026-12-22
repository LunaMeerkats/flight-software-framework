//! A finite serial command session composed only from public framework APIs.
//!
//! Host slots gate dispatch, and host code drains them explicitly. Command
//! results describe local effects. Reply output separately observes
//! subscribers.

#![forbid(unsafe_code)]

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::ffi::OsString;
use std::fmt;
use std::fs::File;
use std::io::{self, Cursor, Read, Write};
use std::num::NonZeroU8;
use std::time::Duration;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationWorkContext, Clock,
    DeliveryStatus, Event, EventEmitOutcome, EventQueue, EventQueueCreateError, EventSeverity,
    EventSource, EventTimestamp, ManualClock, Message, MessageCreateError, MessageDispatchError,
    MessageDispatchEventError, MessageDispatchOutcome, MessagingApplication,
    MessagingOperationError, MessagingRuntime, PublishToError, Runtime, RuntimeInboxConfig,
};

const OUTPUT_LINE_CAPACITY: usize = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct OperationId(NonZeroU8);

struct Issuer(Option<NonZeroU8>);

impl Issuer {
    fn new() -> Self {
        Self(NonZeroU8::new(1))
    }

    fn issue(&mut self) -> Result<OperationId, SessionError> {
        let next = self.0.ok_or(SessionError::IdsExhausted)?;
        self.0 = next.get().checked_add(1).and_then(NonZeroU8::new);
        Ok(OperationId(next))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Topic {
    Command,
    Reply,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SessionError {
    InvalidFrame,
    IdsExhausted,
    ResultOccupied,
    OutputOccupied,
    RegistrationFull {
        capacity: usize,
    },
    MissingSubscription {
        application_id: ApplicationId,
        topic: Topic,
    },
    Message(MessageCreateError),
    Routing(PublishToError),
}

impl fmt::Display for SessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFrame => formatter.write_str("invalid command or reply frame"),
            Self::IdsExhausted => formatter.write_str("session operation IDs exhausted"),
            Self::ResultOccupied => formatter.write_str("drain the command result before dispatch"),
            Self::OutputOccupied => {
                formatter.write_str("drain the subscriber output before dispatch")
            }
            Self::RegistrationFull { capacity } => {
                write!(formatter, "runtime capacity {capacity} full")
            }
            Self::MissingSubscription {
                application_id,
                topic,
            } => write!(
                formatter,
                "application {application_id:?} must subscribe to {topic:?}"
            ),
            Self::Message(error) => error.fmt(formatter),
            Self::Routing(error) => error.fmt(formatter),
        }
    }
}

impl Error for SessionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Message(error) => Some(error),
            Self::Routing(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Command {
    New { id: OperationId, value: u8 },
    Retry(OperationId),
    Cancel(OperationId),
}

impl Command {
    // This example grammar is local framing, not a transport protocol.
    fn parse(frame: &[u8]) -> Result<Self, SessionError> {
        let id = |raw| {
            NonZeroU8::new(raw)
                .map(OperationId)
                .ok_or(SessionError::InvalidFrame)
        };
        match frame {
            [1, raw, value] => Ok(Self::New {
                id: id(*raw)?,
                value: *value,
            }),
            [2, raw] => Ok(Self::Retry(id(*raw)?)),
            [3, raw] => Ok(Self::Cancel(id(*raw)?)),
            _ => Err(SessionError::InvalidFrame),
        }
    }

    fn message(self) -> Result<Message<Topic, 3>, MessageCreateError> {
        match self {
            Self::New { id, value } => Message::try_new(Topic::Command, &[1, id.0.get(), value]),
            Self::Retry(id) => Message::try_new(Topic::Command, &[2, id.0.get()]),
            Self::Cancel(id) => Message::try_new(Topic::Command, &[3, id.0.get()]),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
enum ReadTurn {
    SlotOccupied,
    Partial,
    Staged,
    Rejected(SessionError),
    End,
}

enum InputProgress {
    Reading(usize),
    End,
}

struct NewInput<R> {
    reader: R,
    frame: [u8; 2],
    progress: InputProgress,
    pending: Option<Command>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Reply {
    id: OperationId,
    value: u8,
}

impl Reply {
    fn parse(input: &Message<Topic, 3>) -> Result<Self, SessionError> {
        let (Topic::Reply, [raw, value]) = (input.topic(), input.payload()) else {
            return Err(SessionError::InvalidFrame);
        };
        let id = NonZeroU8::new(*raw)
            .map(OperationId)
            .ok_or(SessionError::InvalidFrame)?;
        Ok(Self { id, value: *value })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CommandEffect {
    ReplyAccepted([bool; 2]),
    Busy(OperationId),
    Cancelled,
    NoMatch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CommandResult {
    command: Command,
    effect: CommandEffect,
}

#[derive(Default)]
struct HostSlots {
    result: Cell<Option<CommandResult>>,
    outputs: [Cell<Option<Reply>>; 2],
    diagnostic: Cell<Option<DiagnosticLine>>,
}

#[derive(Debug, Eq, PartialEq)]
enum LineWrite {
    Pending,
    Accepted,
}

// Keep the selected slot occupied and the writer exclusive until completion.
struct SlotOutput<'a, T, W> {
    slot: &'a Cell<Option<T>>,
    writer: &'a mut W,
    line: Cursor<[u8; OUTPUT_LINE_CAPACITY]>,
    written: usize,
}

#[derive(Clone, Copy)]
struct Pending {
    reply: Reply,
    accepted: [bool; 2],
}

struct Producer<'a> {
    destinations: [ApplicationId; 2],
    pending: Option<Pending>,
    result: &'a Cell<Option<CommandResult>>,
}

enum Actor<'a> {
    Producer(Producer<'a>),
    Subscriber(&'a Cell<Option<Reply>>),
}

type Owner<'a> = MessagingRuntime<Actor<'a>, Topic, 3>;
type DispatchError = MessagingOperationError<MessageDispatchError<SessionError>>;
type DiagnosedDispatchError =
    MessagingOperationError<MessageDispatchEventError<SessionError, DiagnosticId>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DiagnosticId {
    BeforeFault,
    CommandFailed,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct DiagnosticLine {
    event: Event<DiagnosticId>,
    producer: ApplicationId,
}

#[derive(Debug, Eq, PartialEq)]
enum DiagnosticStage {
    SlotOccupied,
    Empty,
    Staged,
}

struct CommandDiagnostics {
    producer: ApplicationId,
    events: EventQueue<DiagnosticId>,
    rejected: Option<Event<DiagnosticId>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HostTurn {
    SlotOccupied,
    Dispatch(MessageDispatchOutcome),
}

#[derive(Clone, Copy)]
enum Subscriber {
    First,
    Second,
}

struct Session<'a> {
    owner: Owner<'a>,
    producer: ApplicationId,
    subscribers: [ApplicationId; 2],
    issuer: Issuer,
    slots: &'a HostSlots,
}

impl Producer<'_> {
    fn handle(
        &mut self,
        input: &Message<Topic, 3>,
        context: &mut ApplicationMessageContext<'_, Topic, 3>,
    ) -> Result<(), SessionError> {
        if self.result.get().is_some() {
            return Err(SessionError::ResultOccupied);
        }
        if input.topic() != &Topic::Command {
            return Err(SessionError::InvalidFrame);
        }
        let command = Command::parse(input.payload())?;
        let effect = match command {
            Command::New { id, value } => match self.pending {
                Some(pending) => CommandEffect::Busy(pending.reply.id),
                None => {
                    self.pending = Some(Pending {
                        reply: Reply { id, value },
                        accepted: [false; 2],
                    });
                    self.attempt(context)?
                }
            },
            Command::Retry(id) if self.matches(id) => self.attempt(context)?,
            Command::Cancel(id) if self.matches(id) => {
                self.pending = None;
                CommandEffect::Cancelled
            }
            _ => CommandEffect::NoMatch,
        };
        self.result.set(Some(CommandResult { command, effect }));
        Ok(())
    }

    fn matches(&self, id: OperationId) -> bool {
        self.pending.is_some_and(|pending| pending.reply.id == id)
    }

    fn attempt(
        &mut self,
        context: &mut ApplicationMessageContext<'_, Topic, 3>,
    ) -> Result<CommandEffect, SessionError> {
        let Some(pending) = &mut self.pending else {
            return Ok(CommandEffect::NoMatch);
        };
        let reply = Message::try_new(
            Topic::Reply,
            &[pending.reply.id.0.get(), pending.reply.value],
        )
        .map_err(SessionError::Message)?;
        for (index, destination) in self.destinations.iter().enumerate() {
            if !pending.accepted[index] {
                pending.accepted[index] = context
                    .publish_to(*destination, &reply)
                    .map_err(SessionError::Routing)?
                    == DeliveryStatus::Delivered;
            }
        }
        let accepted = pending.accepted;
        if accepted == [true; 2] {
            self.pending = None;
        }
        Ok(CommandEffect::ReplyAccepted(accepted))
    }
}

impl Application for Actor<'_> {
    type StartError = Infallible;
    type WorkError = Infallible;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }
    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        Ok(())
    }
    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }
    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<Topic, 3> for Actor<'_> {
    type MessageError = SessionError;

    fn handle_message(
        &mut self,
        input: &Message<Topic, 3>,
        context: &mut ApplicationMessageContext<'_, Topic, 3>,
    ) -> Result<(), Self::MessageError> {
        match self {
            Self::Producer(producer) => producer.handle(input, context),
            Self::Subscriber(output) => {
                let reply = Reply::parse(input)?;
                if output.get().is_some() {
                    return Err(SessionError::OutputOccupied);
                }
                output.set(Some(reply));
                Ok(())
            }
        }
    }
}

impl<'a> Session<'a> {
    fn new(slots: &'a HostSlots) -> Result<Self, Box<dyn Error>> {
        let mut runtime = Runtime::new(3)?;
        // This one-shot demo drops rejected setup ownership after retaining
        // its diagnostic. A recovering host can keep the original wrapper.
        let register = |runtime: &mut Runtime<Actor<'a>>, actor| {
            runtime
                .register(actor)
                .map_err(|error| SessionError::RegistrationFull {
                    capacity: error.capacity(),
                })
        };
        let subscribers = [
            register(&mut runtime, Actor::Subscriber(&slots.outputs[0]))?,
            register(&mut runtime, Actor::Subscriber(&slots.outputs[1]))?,
        ];
        let producer = register(
            &mut runtime,
            Actor::Producer(Producer {
                destinations: subscribers,
                pending: None,
                result: &slots.result,
            }),
        )?;
        let inboxes = [
            RuntimeInboxConfig::new(1, &[Topic::Reply]),
            RuntimeInboxConfig::new(1, &[Topic::Reply]),
            RuntimeInboxConfig::new(2, &[Topic::Command]),
        ];
        let mut owner = MessagingRuntime::new(runtime, &inboxes).map_err(|error| error.kind())?;
        start_session(&mut owner, producer, subscribers)?;
        Ok(Self {
            owner,
            producer,
            subscribers,
            issuer: Issuer::new(),
            slots,
        })
    }

    fn new_command(&mut self, value: u8) -> Result<Command, SessionError> {
        Ok(Command::New {
            id: self.issuer.issue()?,
            value,
        })
    }

    fn ingress(&mut self, frame: &[u8]) -> Result<DeliveryStatus, SessionError> {
        Command::parse(frame)?;
        let input = Message::try_new(Topic::Command, frame).map_err(SessionError::Message)?;
        self.owner
            .publish_to(self.producer, &input)
            .map_err(SessionError::Routing)
    }

    fn enqueue(&mut self, command: Command) -> Result<DeliveryStatus, SessionError> {
        self.ingress(command.message().map_err(SessionError::Message)?.payload())
    }

    fn admit_pending(
        &mut self,
        pending: &mut Option<Command>,
    ) -> Result<Option<DeliveryStatus>, SessionError> {
        let Some(command) = *pending else {
            return Ok(None);
        };
        let admission = self.enqueue(command)?;
        if admission == DeliveryStatus::Delivered {
            *pending = None;
        }
        Ok(Some(admission))
    }

    fn producer_turn(&mut self) -> Result<HostTurn, DispatchError> {
        if self.slots.result.get().is_some() {
            return Ok(HostTurn::SlotOccupied);
        }
        self.owner
            .dispatch_one(self.producer)
            .map(HostTurn::Dispatch)
    }

    fn producer_turn_with_diagnostics(
        &mut self,
        diagnostics: &mut CommandDiagnostics,
        clock: &(impl Clock + ?Sized),
    ) -> Result<HostTurn, DiagnosedDispatchError> {
        if self.slots.result.get().is_some() {
            return Ok(HostTurn::SlotOccupied);
        }
        let result = self.owner.dispatch_one_with_failure_event(
            self.producer,
            DiagnosticId::CommandFailed,
            clock,
            &mut diagnostics.events,
        );
        if let Err(error) = &result
            && let Some(attempt) = error.operation_error().failure_event_attempt()
            && matches!(attempt.outcome(), EventEmitOutcome::QueueFull { .. })
        {
            // This session has one producer, whose first callback error is
            // terminal. No later turn can create another failure attempt.
            diagnostics.rejected = Some(*attempt.event());
        }
        result.map(HostTurn::Dispatch)
    }

    fn subscriber_turn(&mut self, subscriber: Subscriber) -> Result<HostTurn, DispatchError> {
        let index = subscriber as usize;
        if self.slots.outputs[index].get().is_some() {
            return Ok(HostTurn::SlotOccupied);
        }
        self.owner
            .dispatch_one(self.subscribers[index])
            .map(HostTurn::Dispatch)
    }
}

impl fmt::Debug for DiagnosticLine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let elapsed = self.event.timestamp().elapsed();
        write!(
            formatter,
            "t={}.{:09} source=",
            elapsed.as_secs(),
            elapsed.subsec_nanos()
        )?;
        match self.event.source() {
            EventSource::Framework => formatter.write_str("framework")?,
            EventSource::Application(id) if id == self.producer => {
                formatter.write_str("producer")?;
            }
            EventSource::Application(id) => write!(formatter, "unknown({id:?})")?,
        }
        write!(
            formatter,
            " severity={:?} event={:?}",
            self.event.severity(),
            self.event.identifier(),
        )
    }
}

impl CommandDiagnostics {
    fn new(producer: ApplicationId) -> Result<Self, EventQueueCreateError> {
        Ok(Self {
            producer,
            events: EventQueue::new(1)?,
            rejected: None,
        })
    }

    fn retry_turn(&mut self) -> Option<EventEmitOutcome> {
        let event = self.rejected?;
        let outcome = self.events.emit(&event);
        if outcome == EventEmitOutcome::Recorded {
            self.rejected = None;
        }
        Some(outcome)
    }

    fn stage_turn(&mut self, output: &Cell<Option<DiagnosticLine>>) -> DiagnosticStage {
        if output.get().is_some() {
            return DiagnosticStage::SlotOccupied;
        }
        let Some(event) = self.events.dequeue() else {
            return DiagnosticStage::Empty;
        };
        output.set(Some(DiagnosticLine {
            event,
            producer: self.producer,
        }));
        DiagnosticStage::Staged
    }
}

impl<R: Read> NewInput<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            frame: [0; 2],
            progress: InputProgress::Reading(0),
            pending: None,
        }
    }

    fn read_turn(&mut self, session: &mut Session<'_>) -> io::Result<ReadTurn> {
        if self.pending.is_some() {
            return Ok(ReadTurn::SlotOccupied);
        }
        let InputProgress::Reading(filled) = self.progress else {
            return Ok(ReadTurn::End);
        };
        let suffix = &mut self.frame[filled..];
        let count = self.reader.read(suffix)?;
        if count == 0 {
            self.progress = InputProgress::End;
            return if filled == 0 {
                Ok(ReadTurn::End)
            } else {
                Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "truncated New request",
                ))
            };
        }
        if count > suffix.len() {
            // The reader's position is unknown, so stop intake.
            self.progress = InputProgress::End;
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "reader overreported progress",
            ));
        }
        let filled = filled + count;
        if filled < self.frame.len() {
            self.progress = InputProgress::Reading(filled);
            return Ok(ReadTurn::Partial);
        }

        self.progress = InputProgress::Reading(0);
        let [1, value] = self.frame else {
            return Ok(ReadTurn::Rejected(SessionError::InvalidFrame));
        };
        match session.new_command(value) {
            Ok(command) => {
                self.pending = Some(command);
                Ok(ReadTurn::Staged)
            }
            Err(error) => Ok(ReadTurn::Rejected(error)),
        }
    }
}

impl<'a, T: Copy + fmt::Debug, W: Write> SlotOutput<'a, T, W> {
    fn new(
        slot: &'a Cell<Option<T>>,
        writer: &'a mut W,
        label: impl fmt::Display,
    ) -> io::Result<Self> {
        let record = slot
            .get()
            .ok_or_else(|| io::Error::other(format!("missing {label} output")))?;
        let mut line = Cursor::new([0; OUTPUT_LINE_CAPACITY]);
        writeln!(line, "{label}: {record:?}")?;
        Ok(Self {
            slot,
            writer,
            line,
            written: 0,
        })
    }

    fn write_turn(&mut self) -> io::Result<LineWrite> {
        let length = self.line.position() as usize;
        if self.written == length {
            return Ok(LineWrite::Accepted);
        }
        let remainder = &self.line.get_ref()[self.written..length];
        let accepted = self.writer.write(remainder)?;
        if accepted == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        if accepted > remainder.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.written += accepted;
        if self.written < length {
            return Ok(LineWrite::Pending);
        }

        self.slot.set(None);
        Ok(LineWrite::Accepted)
    }

    fn finish(mut self) -> io::Result<()> {
        // Each pending turn accepts at least one byte of the fixed-size line.
        while self.write_turn()? == LineWrite::Pending {}
        Ok(())
    }
}

fn start_session(
    owner: &mut Owner<'_>,
    producer: ApplicationId,
    [first, second]: [ApplicationId; 2],
) -> Result<(), Box<dyn Error>> {
    // A structurally valid positional topology can still bind the wrong role.
    for (application_id, topic) in [
        (producer, Topic::Command),
        (first, Topic::Reply),
        (second, Topic::Reply),
    ] {
        if !owner.subscribes_to(application_id, &topic)? {
            return Err(SessionError::MissingSubscription {
                application_id,
                topic,
            }
            .into());
        }
    }
    for application_id in [first, second, producer] {
        owner.start(application_id)?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = input_path(std::env::args_os().skip(1))?;
    let mut output = io::stdout().lock();
    match path {
        None => run_session(&mut output),
        Some(path) => run_input_session(File::open(path)?, &mut output).map(|_| ()),
    }
}

fn input_path(mut arguments: impl Iterator<Item = OsString>) -> io::Result<Option<OsString>> {
    let path = arguments.next();
    if arguments.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: command_session [new-request-file]",
        ));
    }
    Ok(path)
}

fn write_scope(output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "Experimental host session; not flight-qualified or safety-certified."
    )?;
    writeln!(
        output,
        "No NASA affiliation, demonstrated TRL, operational suitability or compatibility."
    )?;
    Ok(())
}

// This one-shot driver abandons its local session on error. Earlier callback
// effects and accepted output prefixes remain; it does not retry or undo them.
fn run_input_session(reader: impl Read, output: &mut impl Write) -> Result<usize, Box<dyn Error>> {
    let slots = HostSlots::default();
    let mut session = Session::new(&slots)?;
    let mut input = NewInput::new(reader);
    let mut completed = 0;
    write_scope(output)?;
    loop {
        match input.read_turn(&mut session)? {
            ReadTurn::Partial => {}
            ReadTurn::Staged => {
                run_input_command(&mut session, &mut input.pending, output)?;
                completed += 1;
            }
            ReadTurn::End => break,
            ReadTurn::Rejected(error) => return Err(error.into()),
            ReadTurn::SlotOccupied => {
                return Err(io::Error::other("input command still occupied before read").into());
            }
        }
    }
    for application in [
        session.producer,
        session.subscribers[1],
        session.subscribers[0],
    ] {
        if session.owner.stop(application)?.discarded_deliveries() != 0 {
            return Err(io::Error::other("unexpected queued delivery at input shutdown").into());
        }
    }
    writeln!(
        output,
        "input complete: {completed} commands; applications stopped"
    )?;
    output.flush()?;
    Ok(completed)
}

fn run_input_command(
    session: &mut Session<'_>,
    pending: &mut Option<Command>,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let Some(command @ Command::New { id, value }) = *pending else {
        return Err(io::Error::other("missing staged New command").into());
    };
    if session.admit_pending(pending)? != Some(DeliveryStatus::Delivered) {
        return Err(io::Error::other("input command was not admitted").into());
    }
    writeln!(output, "ingress {command:?}: Delivered")?;
    let dispatched = HostTurn::Dispatch(MessageDispatchOutcome::Dispatched);
    let turn = session.producer_turn()?;
    let expected = CommandResult {
        command,
        effect: CommandEffect::ReplyAccepted([true; 2]),
    };
    if turn != dispatched || session.slots.result.get() != Some(expected) {
        return Err(io::Error::other("unexpected input command result").into());
    }
    writeln!(output, "producer turn: {turn:?}")?;
    observe_result(session.slots, output)?;
    for subscriber in [Subscriber::First, Subscriber::Second] {
        let index = subscriber as usize;
        if session.subscriber_turn(subscriber)? != dispatched
            || session.slots.outputs[index].get() != Some(Reply { id, value })
        {
            return Err(io::Error::other("unexpected input subscriber reply").into());
        }
        SlotOutput::new(
            &session.slots.outputs[index],
            output,
            format_args!("subscriber {index}"),
        )?
        .finish()?;
    }
    Ok(())
}

fn run_session(output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    write_scope(output)?;
    let slots = HostSlots::default();
    let mut session = Session::new(&slots)?;
    let older = session.new_command(3)?;
    send(&mut session, older, output)?;
    observe_reply(&mut session, Subscriber::First, output)?;
    let active = session.new_command(40)?;
    admit(&mut session, active, output)?;
    writeln!(output, "producer turn: {:?}", session.producer_turn()?)?;
    let busy = session.new_command(7)?;
    admit(&mut session, busy, output)?;
    writeln!(output, "producer gate: {:?}", session.producer_turn()?)?;
    observe_result(&slots, output)?;
    writeln!(output, "producer turn: {:?}", session.producer_turn()?)?;
    observe_result(&slots, output)?;
    observe_reply(&mut session, Subscriber::First, output)?;
    observe_reply(&mut session, Subscriber::Second, output)?;
    let Command::New { id, .. } = active else {
        return Err(SessionError::InvalidFrame.into());
    };
    send(&mut session, Command::Retry(id), output)?;
    observe_reply(&mut session, Subscriber::Second, output)?;
    // Busy did not allocate another ID; the host resubmits its saved request.
    send(&mut session, busy, output)?;
    observe_reply(&mut session, Subscriber::First, output)?;
    observe_reply(&mut session, Subscriber::Second, output)?;
    recover_ingress(&mut session, id, output)?;
    observe_stop_cleanup(&mut session, id, output)?;
    observe_message_failure(&mut session, output)
}

fn observe_message_failure(
    session: &mut Session<'_>,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let accepted = session.new_command(13)?;
    let Command::New { id, .. } = accepted else {
        return Err(SessionError::InvalidFrame.into());
    };
    send(session, accepted, output)?;
    let mut diagnostics = CommandDiagnostics::new(session.producer)?;
    let older = Event::new(
        EventSource::Framework,
        EventSeverity::Warning,
        DiagnosticId::BeforeFault,
        EventTimestamp::from_elapsed(Duration::ZERO),
    );
    if diagnostics.events.emit(&older) != EventEmitOutcome::Recorded {
        return Err(io::Error::other("expected room for the older diagnostic").into());
    }
    let malformed = Message::try_new(Topic::Command, &[2, 0])?;
    if session.owner.publish_to(session.producer, &malformed)? != DeliveryStatus::Delivered {
        return Err(io::Error::other("expected the malformed head to enter").into());
    }
    admit(session, Command::Retry(id), output)?;
    let clock = ManualClock::from_elapsed(Duration::from_secs(1));
    let error = match session.producer_turn_with_diagnostics(&mut diagnostics, &clock) {
        Err(error) => error,
        Ok(_) => return Err(io::Error::other("expected a returned command error").into()),
    };
    writeln!(output, "producer returned error: {error}")?;
    let attempt = error
        .operation_error()
        .failure_event_attempt()
        .ok_or_else(|| io::Error::other("expected a failure event attempt"))?;
    writeln!(output, "failure event: {:?}", attempt.outcome())?;
    writeln!(
        output,
        "diagnostic stage: {:?}",
        diagnostics.stage_turn(&session.slots.diagnostic)
    )?;
    writeln!(output, "diagnostic retry: {:?}", diagnostics.retry_turn())?;
    let line = SlotOutput::new(&session.slots.diagnostic, output, "diagnostic")?;
    session.subscriber_turn(Subscriber::First)?;
    line.finish()?;
    observe_reply(session, Subscriber::First, output)?;
    writeln!(
        output,
        "diagnostic stage: {:?}",
        diagnostics.stage_turn(&session.slots.diagnostic)
    )?;
    SlotOutput::new(&session.slots.diagnostic, output, "diagnostic")?.finish()?;
    observe_reply(session, Subscriber::Second, output)?;
    writeln!(
        output,
        "diagnostic retry after admission: {:?}",
        diagnostics.retry_turn()
    )?;
    Ok(())
}

fn recover_ingress(
    session: &mut Session<'_>,
    stale: OperationId,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    // Stale controls fill the FIFO without creating more subscriber replies.
    admit(session, Command::Retry(stale), output)?;
    writeln!(output, "producer turn: {:?}", session.producer_turn()?)?;
    admit(session, Command::Cancel(stale), output)?;
    admit(session, Command::Retry(stale), output)?;

    let mut input = NewInput::new(Cursor::new([1, 9]));
    let (ReadTurn::Staged, Some(command)) = (input.read_turn(session)?, input.pending) else {
        return Err(io::Error::other("expected one staged New request").into());
    };
    let Some(status @ DeliveryStatus::InboxFull) = session.admit_pending(&mut input.pending)?
    else {
        return Err(io::Error::other("expected full command inbox").into());
    };
    if input.read_turn(session)? != ReadTurn::SlotOccupied {
        return Err(io::Error::other("expected intake to wait for admission").into());
    }
    writeln!(output, "retained ingress {command:?}: {status:?}")?;
    writeln!(output, "producer gate: {:?}", session.producer_turn()?)?;
    observe_result(session.slots, output)?;
    writeln!(output, "producer turn: {:?}", session.producer_turn()?)?;

    let Some(status @ DeliveryStatus::Delivered) = session.admit_pending(&mut input.pending)?
    else {
        return Err(io::Error::other("expected room for the retained command").into());
    };
    writeln!(output, "retained ingress {command:?}: {status:?}")?;
    observe_result(session.slots, output)?;

    for _ in 0..2 {
        writeln!(output, "producer turn: {:?}", session.producer_turn()?)?;
        observe_result(session.slots, output)?;
    }
    observe_reply(session, Subscriber::First, output)?;
    observe_reply(session, Subscriber::Second, output)?;
    Ok(())
}

fn observe_stop_cleanup(
    session: &mut Session<'_>,
    stale: OperationId,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    if session.owner.pending(session.producer)? != 0 || session.slots.result.get().is_some() {
        return Err(
            io::Error::other("stop scenario requires an empty command inbox and result").into(),
        );
    }

    let handled = Command::Retry(stale);
    admit(session, handled, output)?;
    let turn = session.producer_turn()?;
    if turn != HostTurn::Dispatch(MessageDispatchOutcome::Dispatched) {
        return Err(io::Error::other("expected the first command to dispatch").into());
    }
    writeln!(output, "producer turn before stop: {turn:?}")?;

    // The host is the only source of commands for this inbox.
    let queued = [session.new_command(11)?, session.new_command(12)?];
    for command in queued {
        admit(session, command, output)?;
    }
    if session.producer_turn()? != HostTurn::SlotOccupied {
        return Err(io::Error::other("expected the older result to gate dispatch").into());
    }
    writeln!(output, "producer gate before stop: SlotOccupied")?;
    let stopped = session.owner.stop(session.producer)?;
    let discarded = stopped.discarded_deliveries();
    if discarded != queued.len() {
        return Err(io::Error::other("stop count does not match known admissions").into());
    }
    writeln!(
        output,
        "producer stop: {:?}, cleared {discarded} queued deliveries",
        stopped.state()
    )?;
    for command in queued {
        writeln!(output, "cleared before dispatch: {command:?}")?;
    }

    let state = session.owner.restart(session.producer)?;
    writeln!(output, "producer restart: {state:?}")?;
    if session.slots.result.get().map(|result| result.command) != Some(handled) {
        return Err(io::Error::other("expected the earlier result after restart").into());
    }
    observe_result(session.slots, output)?;
    let turn = session.producer_turn()?;
    if turn != HostTurn::Dispatch(MessageDispatchOutcome::InboxEmpty) {
        return Err(io::Error::other("expected an empty command inbox after restart").into());
    }
    writeln!(output, "producer turn after restart: {turn:?}")?;
    Ok(())
}

fn send(
    session: &mut Session<'_>,
    command: Command,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    admit(session, command, output)?;
    writeln!(output, "producer turn: {:?}", session.producer_turn()?)?;
    observe_result(session.slots, output)
}

fn admit(
    session: &mut Session<'_>,
    command: Command,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let admission = session.enqueue(command)?;
    writeln!(output, "ingress {command:?}: {admission:?}")?;
    if admission != DeliveryStatus::Delivered {
        return Err(io::Error::other("scenario must retain and resubmit rejected request").into());
    }
    Ok(())
}

fn observe_result(slots: &HostSlots, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    SlotOutput::new(&slots.result, output, "result")?.finish()?;
    Ok(())
}

fn observe_reply(
    session: &mut Session<'_>,
    subscriber: Subscriber,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    session.subscriber_turn(subscriber)?;
    let index = subscriber as usize;
    SlotOutput::new(
        &session.slots.outputs[index],
        output,
        format_args!("subscriber {index}"),
    )?
    .finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use rust_flight_framework::{ApplicationState, FrameworkInstant};

    use super::*;

    const FIRST_RESULT_LINE: &str = concat!(
        "result: CommandResult { command: New { id: OperationId(1), value: 3 }, ",
        "effect: ReplyAccepted([true, true]) }"
    );

    const DIAGNOSTIC_FIFO_OUTPUT: &str = concat!(
        "diagnostic: t=0.000000000 source=framework severity=Warning event=BeforeFault\n",
        "diagnostic: t=0.000000000 source=producer severity=Error event=CommandFailed\n",
    );

    #[derive(Default)]
    struct CountingClock {
        elapsed: Cell<Duration>,
        reads: Cell<usize>,
    }

    impl Clock for CountingClock {
        fn now(&self) -> FrameworkInstant {
            self.reads.set(self.reads.get() + 1);
            FrameworkInstant::from_elapsed(self.elapsed.get())
        }
    }

    #[derive(Default)]
    struct ShortReader {
        calls: usize,
    }

    impl Read for ShortReader {
        fn read(&mut self, suffix: &mut [u8]) -> io::Result<usize> {
            self.calls += 1;
            match self.calls {
                1 => {
                    assert_eq!(suffix.len(), 2);
                    suffix[0] = 1;
                }
                2 => return Err(io::ErrorKind::Interrupted.into()),
                3 => return Err(io::ErrorKind::WouldBlock.into()),
                4 => {
                    assert_eq!(suffix.len(), 1);
                    suffix[0] = 9;
                }
                _ => panic!("unexpected read"),
            }
            Ok(1)
        }
    }

    struct OverreportingReader;

    impl Read for OverreportingReader {
        fn read(&mut self, suffix: &mut [u8]) -> io::Result<usize> {
            Ok(suffix.len() + 1)
        }
    }

    struct ByteInput<'a> {
        remaining: &'a [u8],
        reads: usize,
    }

    impl Read for ByteInput<'_> {
        fn read(&mut self, suffix: &mut [u8]) -> io::Result<usize> {
            self.reads += 1;
            let Some((&byte, rest)) = self.remaining.split_first() else {
                return Ok(0);
            };
            suffix[0] = byte;
            self.remaining = rest;
            Ok(1)
        }
    }

    struct ObservedInput<'a> {
        bytes: Cursor<&'a [u8]>,
        output_lines: &'a Cell<usize>,
    }

    impl Read for ObservedInput<'_> {
        fn read(&mut self, suffix: &mut [u8]) -> io::Result<usize> {
            let finished = self.bytes.position() as usize / 2;
            assert_eq!(self.output_lines.get(), 2 + finished * 5);
            self.bytes.read(suffix)
        }
    }

    struct ShortOutput<'a> {
        accepted: Vec<u8>,
        lines: &'a Cell<usize>,
        flushes: usize,
    }

    impl Write for ShortOutput<'_> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let count = bytes.len().min(3);
            self.accepted.extend_from_slice(&bytes[..count]);
            let lines = bytes[..count].iter().filter(|&&byte| byte == b'\n').count();
            self.lines.set(self.lines.get() + lines);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    #[derive(Debug)]
    struct InputFailure(u8);

    impl fmt::Display for InputFailure {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(formatter, "original file I/O failure {}", self.0)
        }
    }

    impl Error for InputFailure {}

    struct FailedInput {
        error: Option<io::Error>,
        reads: usize,
    }

    impl Read for FailedInput {
        fn read(&mut self, suffix: &mut [u8]) -> io::Result<usize> {
            self.reads += 1;
            if self.reads == 1 {
                suffix[0] = 1;
                return Ok(1);
            }
            Err(self.error.take().expect("driver must stop after error"))
        }
    }

    struct FailedOutput {
        accepted: Vec<u8>,
        remaining: usize,
        error: Option<io::Error>,
    }

    impl Write for FailedOutput {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.remaining == 0 {
                return Err(self.error.take().expect("driver must stop after error"));
            }
            let count = bytes.len().min(self.remaining);
            self.remaining -= count;
            self.accepted.extend_from_slice(&bytes[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            panic!("driver must not flush after a write error")
        }
    }

    struct FailedFlush {
        accepted: Vec<u8>,
        error: Option<io::Error>,
        flushes: usize,
    }

    impl Write for FailedFlush {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.accepted.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Err(self.error.take().expect("driver must not retry flush"))
        }
    }

    #[derive(Default)]
    struct ScriptedWriter {
        calls: usize,
        accepted: Vec<u8>,
    }

    impl Write for ScriptedWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.calls += 1;
            let count = match self.calls {
                1 => 7,
                2 => return Err(io::ErrorKind::WouldBlock.into()),
                3 => return Ok(0),
                4 => return Ok(bytes.len() + 1),
                _ => bytes.len(),
            };
            self.accepted.extend_from_slice(&bytes[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn id(command: Command) -> OperationId {
        let Command::New { id, .. } = command else {
            panic!("expected a new operation")
        };
        id
    }

    fn invoke(session: &mut Session<'_>, command: Command) -> CommandEffect {
        assert_eq!(session.enqueue(command), Ok(DeliveryStatus::Delivered));
        assert_eq!(
            session.producer_turn(),
            Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched))
        );
        let result = session.slots.result.take().unwrap();
        assert_eq!(result.command, command);
        result.effect
    }

    fn drain(session: &mut Session<'_>, subscriber: Subscriber) -> Reply {
        assert_eq!(
            session.subscriber_turn(subscriber),
            Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched))
        );
        session.slots.outputs[subscriber as usize].take().unwrap()
    }

    fn original_io_error(kind: io::ErrorKind) -> (io::Error, *const InputFailure) {
        let cause = Box::new(InputFailure(7));
        let identity = &*cause as *const InputFailure;
        let cause: Box<dyn Error + Send + Sync> = cause;
        (io::Error::new(kind, cause), identity)
    }

    fn assert_original_io_error(
        error: Box<dyn Error>,
        kind: io::ErrorKind,
        identity: *const InputFailure,
    ) {
        let error = error.downcast::<io::Error>().unwrap();
        assert_eq!(error.kind(), kind);
        let cause = error
            .get_ref()
            .unwrap()
            .downcast_ref::<InputFailure>()
            .unwrap();
        assert_eq!(cause as *const InputFailure, identity);
        assert_eq!(cause.0, 7);
    }

    fn input_banner() -> String {
        expected_transcript()[..2].join("\n") + "\n"
    }

    fn expected_input_lines() -> [&'static str; 13] {
        [
            "Experimental host session; not flight-qualified or safety-certified.",
            "No NASA affiliation, demonstrated TRL, operational suitability or compatibility.",
            "ingress New { id: OperationId(1), value: 3 }: Delivered",
            "producer turn: Dispatch(Dispatched)",
            FIRST_RESULT_LINE,
            "subscriber 0: Reply { id: OperationId(1), value: 3 }",
            "subscriber 1: Reply { id: OperationId(1), value: 3 }",
            "ingress New { id: OperationId(2), value: 40 }: Delivered",
            "producer turn: Dispatch(Dispatched)",
            concat!(
                "result: CommandResult { command: New { id: OperationId(2), value: 40 }, ",
                "effect: ReplyAccepted([true, true]) }"
            ),
            "subscriber 0: Reply { id: OperationId(2), value: 40 }",
            "subscriber 1: Reply { id: OperationId(2), value: 40 }",
            "input complete: 2 commands; applications stopped",
        ]
    }

    #[test]
    fn file_arguments_accept_one_os_path_and_reject_extras() {
        assert_eq!(input_path(std::iter::empty()).unwrap(), None);
        let path = OsString::from("requests with spaces.bin");
        assert_eq!(input_path([path.clone()].into_iter()).unwrap(), Some(path));
        let error = input_path(["missing.bin".into(), "extra".into()].into_iter()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn empty_file_finishes_without_a_command() {
        let mut output = Vec::new();
        assert_eq!(run_input_session(io::empty(), &mut output).unwrap(), 0);
        let expected = input_banner() + "input complete: 0 commands; applications stopped\n";
        assert_eq!(output, expected.as_bytes());
    }

    #[test]
    fn file_records_finish_short_output_before_reading_the_next_record() {
        let lines = Cell::new(0);
        let mut input = ObservedInput {
            bytes: Cursor::new([1, 3, 1, 40].as_slice()),
            output_lines: &lines,
        };
        let mut output = ShortOutput {
            accepted: Vec::new(),
            lines: &lines,
            flushes: 0,
        };
        assert_eq!(run_input_session(&mut input, &mut output).unwrap(), 2);
        assert_eq!(input.bytes.position(), 4);
        assert_eq!(output.flushes, 1);
        assert_eq!(lines.get(), 13);
        let expected = expected_input_lines().join("\n") + "\n";
        assert_eq!(output.accepted, expected.as_bytes());
    }

    #[test]
    fn file_records_preserve_short_read_prefixes() {
        let mut input = ByteInput {
            remaining: &[1, 3, 1, 40],
            reads: 0,
        };
        let mut output = Vec::new();
        assert_eq!(run_input_session(&mut input, &mut output).unwrap(), 2);
        assert_eq!(input.reads, 5);
        assert_eq!(input.remaining, &[]);
        assert_eq!(
            output,
            (expected_input_lines().join("\n") + "\n").as_bytes()
        );
    }

    #[test]
    fn file_rejects_bad_or_truncated_tails_after_retaining_earlier_observations() {
        let mut malformed = Cursor::new([1, 3, 9, 4, 1, 40]);
        let mut output = Vec::new();
        let error = run_input_session(&mut malformed, &mut output).unwrap_err();
        assert_eq!(
            *error.downcast::<SessionError>().unwrap(),
            SessionError::InvalidFrame
        );
        assert_eq!(malformed.position(), 4);
        let earlier = expected_input_lines()[..7].join("\n") + "\n";
        assert_eq!(output, earlier.as_bytes());

        let mut truncated = Cursor::new([1, 3, 1]);
        output.clear();
        let error = run_input_session(&mut truncated, &mut output).unwrap_err();
        assert_eq!(
            error.downcast::<io::Error>().unwrap().kind(),
            io::ErrorKind::UnexpectedEof
        );
        assert_eq!(truncated.position(), 3);
        assert_eq!(output, earlier.as_bytes());
    }

    #[test]
    fn file_returns_original_read_errors_without_retrying_or_issuing_a_command() {
        for kind in [
            io::ErrorKind::Interrupted,
            io::ErrorKind::WouldBlock,
            io::ErrorKind::Other,
        ] {
            let (error, identity) = original_io_error(kind);
            let mut input = FailedInput {
                error: Some(error),
                reads: 0,
            };
            let mut output = Vec::new();
            let error = run_input_session(&mut input, &mut output).unwrap_err();
            assert_original_io_error(error, kind, identity);
            assert_eq!(input.reads, 2);
            assert_eq!(output, input_banner().as_bytes());
        }
    }

    #[test]
    fn file_rejects_overreported_input_before_any_command_effect() {
        let mut output = Vec::new();
        let error = run_input_session(OverreportingReader, &mut output).unwrap_err();
        assert_eq!(
            error.downcast::<io::Error>().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(output, input_banner().as_bytes());
    }

    #[test]
    fn file_exhaustion_stops_at_the_256th_record_without_reading_another() {
        let bytes = [1, 9].repeat(257);
        let mut input = ByteInput {
            remaining: &bytes,
            reads: 0,
        };
        let mut output = Vec::new();
        let error = run_input_session(&mut input, &mut output).unwrap_err();
        assert_eq!(
            *error.downcast::<SessionError>().unwrap(),
            SessionError::IdsExhausted
        );
        assert_eq!(input.reads, 512);
        assert_eq!(input.remaining, &[1, 9]);
        let output = String::from_utf8(output).unwrap();
        assert_eq!(output.matches("ingress New").count(), 255);
        assert!(output.ends_with("subscriber 1: Reply { id: OperationId(255), value: 9 }\n"));
        assert!(!output.contains("input complete:"));
    }

    #[test]
    fn file_presenter_error_preserves_original_cause_and_leaves_later_input_unread() {
        let before_result = expected_input_lines()[..4].join("\n") + "\n";
        for kind in [
            io::ErrorKind::Interrupted,
            io::ErrorKind::WouldBlock,
            io::ErrorKind::Other,
        ] {
            let (error, identity) = original_io_error(kind);
            let mut output = FailedOutput {
                accepted: Vec::new(),
                remaining: before_result.len() + 7,
                error: Some(error),
            };
            let mut input = Cursor::new([1, 3, 1, 40]);
            let error = run_input_session(&mut input, &mut output).unwrap_err();
            assert_original_io_error(error, kind, identity);
            assert_eq!(input.position(), 2);
            assert_eq!(
                output.accepted,
                (before_result.clone() + "result:").as_bytes()
            );
        }
    }

    #[test]
    fn file_flush_error_returns_original_cause_after_complete_output() {
        let (error, identity) = original_io_error(io::ErrorKind::Other);
        let mut output = FailedFlush {
            accepted: Vec::new(),
            error: Some(error),
            flushes: 0,
        };
        let error = run_input_session(Cursor::new([1, 3, 1, 40]), &mut output).unwrap_err();
        assert_original_io_error(error, io::ErrorKind::Other, identity);
        assert_eq!(output.flushes, 1);
        assert_eq!(
            output.accepted,
            (expected_input_lines().join("\n") + "\n").as_bytes()
        );
    }

    #[test]
    fn file_command_retains_rejected_admission_and_detects_an_occupied_result() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let command = session.new_command(3).unwrap();
        let mut pending = Some(command);
        session.owner.stop(session.producer).unwrap();
        let mut output = Vec::new();
        assert!(run_input_command(&mut session, &mut pending, &mut output).is_err());
        assert_eq!(pending, Some(command));
        assert!(output.is_empty());
        session.owner.restart(session.producer).unwrap();
        let earlier = CommandResult {
            command,
            effect: CommandEffect::NoMatch,
        };
        slots.result.set(Some(earlier));
        assert!(run_input_command(&mut session, &mut pending, &mut output).is_err());
        assert_eq!(pending, None);
        assert_eq!(slots.result.get(), Some(earlier));
        assert_eq!(session.owner.pending(session.producer), Ok(1));
        assert_eq!(String::from_utf8(output).unwrap().lines().count(), 1);
    }

    #[test]
    fn finite_session_prints_exact_results_and_separate_subscriber_observations() {
        let mut output = Vec::new();
        run_session(&mut output).unwrap();
        let actual = String::from_utf8(output).unwrap();
        let expected: Vec<_> = expected_transcript()
            .into_iter()
            .chain(expected_ingress_recovery())
            .chain(expected_stop_cleanup())
            .chain(expected_message_failure())
            .collect();
        assert_eq!(actual.lines().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn result_write_retry_preserves_the_slot_and_resumes_at_the_accepted_prefix() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let first = session.new_command(3).unwrap();
        let queued = Command::Retry(id(first));
        assert_eq!(session.enqueue(first), Ok(DeliveryStatus::Delivered));
        let dispatched = HostTurn::Dispatch(MessageDispatchOutcome::Dispatched);
        assert_eq!(session.producer_turn(), Ok(dispatched));
        let first_result = CommandResult {
            command: first,
            effect: CommandEffect::ReplyAccepted([true, true]),
        };
        assert_eq!(slots.result.get(), Some(first_result));
        assert_eq!(session.enqueue(queued), Ok(DeliveryStatus::Delivered));

        let mut writer = ScriptedWriter::default();
        let mut output = SlotOutput::new(&slots.result, &mut writer, "result").unwrap();
        assert_eq!(output.write_turn().unwrap(), LineWrite::Pending);
        assert_eq!(session.producer_turn(), Ok(HostTurn::SlotOccupied));
        for kind in [
            io::ErrorKind::WouldBlock,
            io::ErrorKind::WriteZero,
            io::ErrorKind::InvalidData,
        ] {
            assert_eq!(output.write_turn().unwrap_err().kind(), kind);
            assert_eq!(output.writer.accepted, b"result:");
            assert_eq!(slots.result.get(), Some(first_result));
            assert_eq!(session.producer_turn(), Ok(HostTurn::SlotOccupied));
            assert_eq!(session.owner.pending(session.producer), Ok(1));
        }

        assert_eq!(output.write_turn().unwrap(), LineWrite::Accepted);
        assert_eq!(
            output.writer.accepted,
            format!("{FIRST_RESULT_LINE}\n").as_bytes()
        );
        assert_eq!(slots.result.get(), None);
        assert_eq!(session.producer_turn(), Ok(dispatched));
        assert_eq!(session.owner.pending(session.producer), Ok(0));
        let queued_result = CommandResult {
            command: queued,
            effect: CommandEffect::NoMatch,
        };
        assert_eq!(output.write_turn().unwrap(), LineWrite::Accepted);
        assert_eq!(output.writer.calls, 5);
        assert_eq!(slots.result.get(), Some(queued_result));
    }

    #[test]
    fn subscriber_write_retry_preserves_independent_gates_and_line_order() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let [first, second] = [Subscriber::First, Subscriber::Second];
        let dispatched = HostTurn::Dispatch(MessageDispatchOutcome::Dispatched);
        let older = session.new_command(3).unwrap();
        let newer = session.new_command(4).unwrap();
        let older_reply = Reply {
            id: id(older),
            value: 3,
        };
        let accepted = CommandEffect::ReplyAccepted([true, true]);
        assert_eq!(invoke(&mut session, older), accepted);
        assert_eq!(session.subscriber_turn(first), Ok(dispatched));

        let mut writer = ScriptedWriter::default();
        let mut output = SlotOutput::new(&slots.outputs[0], &mut writer, "subscriber 0").unwrap();
        assert_eq!(output.write_turn().unwrap(), LineWrite::Pending);
        assert_eq!(
            output.write_turn().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(session.subscriber_turn(second), Ok(dispatched));
        assert_eq!(invoke(&mut session, newer), accepted);
        assert_eq!(session.subscriber_turn(first), Ok(HostTurn::SlotOccupied));
        assert_eq!(session.owner.pending(session.subscribers[0]), Ok(1));
        assert_eq!(
            slots.outputs.each_ref().map(Cell::get),
            [Some(older_reply); 2]
        );
        assert_eq!(output.writer.accepted, b"subscri");
        for kind in [io::ErrorKind::WriteZero, io::ErrorKind::InvalidData] {
            assert_eq!(output.write_turn().unwrap_err().kind(), kind);
        }
        assert_eq!(output.write_turn().unwrap(), LineWrite::Accepted);
        assert_eq!(
            slots.outputs.each_ref().map(Cell::get),
            [None, Some(older_reply)]
        );
        assert_eq!(session.subscriber_turn(first), Ok(dispatched));
        assert_eq!(session.subscriber_turn(second), Ok(HostTurn::SlotOccupied));

        observe_reply(&mut session, second, &mut writer).unwrap();
        assert_eq!(
            writer.accepted,
            b"subscriber 0: Reply { id: OperationId(1), value: 3 }\n\
              subscriber 1: Reply { id: OperationId(1), value: 3 }\n"
        );
        assert_eq!(writer.calls, 6);
        assert_eq!(
            slots.outputs[0].get(),
            Some(Reply {
                id: id(newer),
                value: 4
            })
        );
        assert_eq!(slots.outputs[1].get(), None);
        assert_eq!(session.owner.pending(session.subscribers[1]), Ok(1));
    }

    #[test]
    fn misbound_inboxes_are_reported_before_any_application_starts() {
        let command = RuntimeInboxConfig::new(2, &[Topic::Command]);
        let reply = RuntimeInboxConfig::new(1, &[Topic::Reply]);
        assert_setup_rejects_inboxes([command, reply, reply], Topic::Command);
        assert_setup_rejects_inboxes([reply, command, command], Topic::Reply);
    }

    fn assert_setup_rejects_inboxes(inboxes: [RuntimeInboxConfig<'_, Topic>; 3], missing: Topic) {
        let slots = HostSlots::default();
        let mut runtime = Runtime::new(3).unwrap();
        let subscribers = [
            runtime
                .register(Actor::Subscriber(&slots.outputs[0]))
                .unwrap(),
            runtime
                .register(Actor::Subscriber(&slots.outputs[1]))
                .unwrap(),
        ];
        let producer = runtime
            .register(Actor::Producer(Producer {
                destinations: subscribers,
                pending: None,
                result: &slots.result,
            }))
            .unwrap();
        let mut owner = Owner::new(runtime, &inboxes).unwrap();
        let error = start_session(&mut owner, producer, subscribers).unwrap_err();
        let application_id = match missing {
            Topic::Command => producer,
            Topic::Reply => subscribers[1],
        };
        assert_eq!(
            error.downcast_ref::<SessionError>(),
            Some(&SessionError::MissingSubscription {
                application_id,
                topic: missing,
            })
        );
        for application_id in [subscribers[0], subscribers[1], producer] {
            assert_eq!(
                owner.state(application_id),
                Ok(ApplicationState::Registered)
            );
            assert_eq!(owner.pending(application_id), Ok(0));
        }
    }

    fn expected_transcript() -> [&'static str; 24] {
        [
            "Experimental host session; not flight-qualified or safety-certified.",
            "No NASA affiliation, demonstrated TRL, operational suitability or compatibility.",
            "ingress New { id: OperationId(1), value: 3 }: Delivered",
            "producer turn: Dispatch(Dispatched)",
            FIRST_RESULT_LINE,
            "subscriber 0: Reply { id: OperationId(1), value: 3 }",
            "ingress New { id: OperationId(2), value: 40 }: Delivered",
            "producer turn: Dispatch(Dispatched)",
            "ingress New { id: OperationId(3), value: 7 }: Delivered",
            "producer gate: SlotOccupied",
            concat!(
                "result: CommandResult { command: New { id: OperationId(2), value: 40 }, ",
                "effect: ReplyAccepted([true, false]) }"
            ),
            "producer turn: Dispatch(Dispatched)",
            concat!(
                "result: CommandResult { command: New { id: OperationId(3), value: 7 }, ",
                "effect: Busy(OperationId(2)) }"
            ),
            "subscriber 0: Reply { id: OperationId(2), value: 40 }",
            "subscriber 1: Reply { id: OperationId(1), value: 3 }",
            "ingress Retry(OperationId(2)): Delivered",
            "producer turn: Dispatch(Dispatched)",
            concat!(
                "result: CommandResult { command: Retry(OperationId(2)), ",
                "effect: ReplyAccepted([true, true]) }"
            ),
            "subscriber 1: Reply { id: OperationId(2), value: 40 }",
            "ingress New { id: OperationId(3), value: 7 }: Delivered",
            "producer turn: Dispatch(Dispatched)",
            concat!(
                "result: CommandResult { command: New { id: OperationId(3), value: 7 }, ",
                "effect: ReplyAccepted([true, true]) }"
            ),
            "subscriber 0: Reply { id: OperationId(3), value: 7 }",
            "subscriber 1: Reply { id: OperationId(3), value: 7 }",
        ]
    }

    fn expected_ingress_recovery() -> [&'static str; 16] {
        [
            "ingress Retry(OperationId(2)): Delivered",
            "producer turn: Dispatch(Dispatched)",
            "ingress Cancel(OperationId(2)): Delivered",
            "ingress Retry(OperationId(2)): Delivered",
            "retained ingress New { id: OperationId(4), value: 9 }: InboxFull",
            "producer gate: SlotOccupied",
            "result: CommandResult { command: Retry(OperationId(2)), effect: NoMatch }",
            "producer turn: Dispatch(Dispatched)",
            "retained ingress New { id: OperationId(4), value: 9 }: Delivered",
            "result: CommandResult { command: Cancel(OperationId(2)), effect: NoMatch }",
            "producer turn: Dispatch(Dispatched)",
            "result: CommandResult { command: Retry(OperationId(2)), effect: NoMatch }",
            "producer turn: Dispatch(Dispatched)",
            concat!(
                "result: CommandResult { command: New { id: OperationId(4), value: 9 }, ",
                "effect: ReplyAccepted([true, true]) }"
            ),
            "subscriber 0: Reply { id: OperationId(4), value: 9 }",
            "subscriber 1: Reply { id: OperationId(4), value: 9 }",
        ]
    }

    fn expected_stop_cleanup() -> [&'static str; 11] {
        [
            "ingress Retry(OperationId(2)): Delivered",
            "producer turn before stop: Dispatch(Dispatched)",
            "ingress New { id: OperationId(5), value: 11 }: Delivered",
            "ingress New { id: OperationId(6), value: 12 }: Delivered",
            "producer gate before stop: SlotOccupied",
            "producer stop: Stopped, cleared 2 queued deliveries",
            "cleared before dispatch: New { id: OperationId(5), value: 11 }",
            "cleared before dispatch: New { id: OperationId(6), value: 12 }",
            "producer restart: Running",
            "result: CommandResult { command: Retry(OperationId(2)), effect: NoMatch }",
            "producer turn after restart: Dispatch(InboxEmpty)",
        ]
    }

    fn expected_message_failure() -> [&'static str; 14] {
        [
            "ingress New { id: OperationId(7), value: 13 }: Delivered",
            "producer turn: Dispatch(Dispatched)",
            concat!(
                "result: CommandResult { command: New { id: OperationId(7), value: 13 }, ",
                "effect: ReplyAccepted([true, true]) }"
            ),
            "ingress Retry(OperationId(7)): Delivered",
            concat!(
                "producer returned error: application ApplicationId(2) returned a message error: ",
                "invalid command or reply frame; failure event was rejected at queue capacity 1; ",
                "discarded 1 queued deliveries"
            ),
            "failure event: QueueFull { capacity: 1 }",
            "diagnostic stage: Staged",
            "diagnostic retry: Some(Recorded)",
            "diagnostic: t=0.000000000 source=framework severity=Warning event=BeforeFault",
            "subscriber 0: Reply { id: OperationId(7), value: 13 }",
            "diagnostic stage: Staged",
            "diagnostic: t=1.000000000 source=producer severity=Error event=CommandFailed",
            "subscriber 1: Reply { id: OperationId(7), value: 13 }",
            "diagnostic retry after admission: None",
        ]
    }

    fn queue_malformed_head_and_tail(session: &mut Session<'_>) -> Command {
        let accepted = session.new_command(5).unwrap();
        assert_eq!(
            invoke(session, accepted),
            CommandEffect::ReplyAccepted([true; 2])
        );
        let malformed = Message::try_new(Topic::Command, &[2, 0]).unwrap();
        assert_eq!(
            session.owner.publish_to(session.producer, &malformed),
            Ok(DeliveryStatus::Delivered)
        );
        assert_eq!(
            session.enqueue(Command::Retry(id(accepted))),
            Ok(DeliveryStatus::Delivered)
        );
        accepted
    }

    fn before_fault_event() -> Event<DiagnosticId> {
        Event::new(
            EventSource::Framework,
            EventSeverity::Warning,
            DiagnosticId::BeforeFault,
            EventTimestamp::from_elapsed(Duration::ZERO),
        )
    }

    fn diagnose_behind_older_event(
        session: &mut Session<'_>,
        clock: &impl Clock,
    ) -> (CommandDiagnostics, DiagnosedDispatchError) {
        let mut diagnostics = CommandDiagnostics::new(session.producer).unwrap();
        assert_eq!(
            diagnostics.events.emit(&before_fault_event()),
            EventEmitOutcome::Recorded
        );
        let error = session
            .producer_turn_with_diagnostics(&mut diagnostics, clock)
            .unwrap_err();
        (diagnostics, error)
    }

    #[test]
    fn diagnosed_failure_preserves_error_cleanup_and_accepted_peer_replies() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let accepted = queue_malformed_head_and_tail(&mut session);
        let clock = CountingClock::default();
        clock.elapsed.set(Duration::from_millis(750));
        let mut diagnostics = CommandDiagnostics::new(session.producer).unwrap();
        let error = session
            .producer_turn_with_diagnostics(&mut diagnostics, &clock)
            .unwrap_err();
        assert_eq!(error.discarded_deliveries(), 1);
        assert_eq!(
            error.operation_error().dispatch_error(),
            &MessageDispatchError::Application {
                application_id: session.producer,
                source: SessionError::InvalidFrame,
            }
        );
        let attempt = error.operation_error().failure_event_attempt().unwrap();
        let expected = Event::new(
            EventSource::Application(session.producer),
            EventSeverity::Error,
            DiagnosticId::CommandFailed,
            EventTimestamp::from_elapsed(Duration::from_millis(750)),
        );
        assert_eq!(attempt.outcome(), EventEmitOutcome::Recorded);
        assert_eq!(attempt.event(), &expected);
        assert_eq!(clock.reads.get(), 1);
        assert_eq!(diagnostics.rejected, None);
        assert_eq!(
            session.owner.state(session.producer),
            Ok(ApplicationState::Failed)
        );
        assert_eq!(session.owner.pending(session.producer), Ok(0));
        assert_eq!(slots.result.get(), None);
        for subscriber in [Subscriber::First, Subscriber::Second] {
            assert_eq!(
                drain(&mut session, subscriber),
                Reply {
                    id: id(accepted),
                    value: 5
                }
            );
        }
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Staged
        );
        assert_eq!(slots.diagnostic.take().unwrap().event, expected);
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Empty
        );
    }

    #[test]
    fn rejected_diagnostic_retries_original_timestamp_once_after_space_opens() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        queue_malformed_head_and_tail(&mut session);
        let clock = CountingClock::default();
        clock.elapsed.set(Duration::from_secs(1));
        let older = before_fault_event();
        let (mut diagnostics, error) = diagnose_behind_older_event(&mut session, &clock);
        let attempt = error.operation_error().failure_event_attempt().unwrap();
        let original = *attempt.event();
        assert_eq!(
            attempt.outcome(),
            EventEmitOutcome::QueueFull { capacity: 1 }
        );
        assert_eq!(diagnostics.rejected, Some(original));
        clock.elapsed.set(Duration::from_secs(99));
        for _ in 0..2 {
            assert_eq!(
                diagnostics.retry_turn(),
                Some(EventEmitOutcome::QueueFull { capacity: 1 })
            );
            assert_eq!(diagnostics.rejected, Some(original));
            let error = session
                .producer_turn_with_diagnostics(&mut diagnostics, &clock)
                .unwrap_err();
            assert_eq!(error.discarded_deliveries(), 0);
            assert_eq!(error.operation_error().failure_event_attempt(), None);
        }
        assert_eq!(clock.reads.get(), 1);
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Staged
        );
        assert_eq!(slots.diagnostic.get().unwrap().event, older);
        assert_eq!(diagnostics.retry_turn(), Some(EventEmitOutcome::Recorded));
        assert_eq!(diagnostics.rejected, None);
        assert_eq!(diagnostics.retry_turn(), None);
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::SlotOccupied
        );
        assert_eq!(diagnostics.events.pending(), 1);
        slots.diagnostic.set(None);
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Staged
        );
        assert_eq!(slots.diagnostic.take().unwrap().event, original);
        assert_eq!(original.timestamp().elapsed(), Duration::from_secs(1));
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Empty
        );
    }

    #[test]
    fn occupied_result_suppresses_diagnosed_dispatch_clock_and_event() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let command = session.new_command(5).unwrap();
        session.enqueue(command).unwrap();
        session.producer_turn().unwrap();
        let result = slots.result.get();
        let malformed = Message::try_new(Topic::Command, &[2, 0]).unwrap();
        session
            .owner
            .publish_to(session.producer, &malformed)
            .unwrap();
        let clock = CountingClock::default();
        let mut diagnostics = CommandDiagnostics::new(session.producer).unwrap();
        for _ in 0..2 {
            assert_eq!(
                session.producer_turn_with_diagnostics(&mut diagnostics, &clock),
                Ok(HostTurn::SlotOccupied)
            );
            assert_eq!(slots.result.get(), result);
            assert_eq!(session.owner.pending(session.producer), Ok(1));
            assert_eq!(
                session.owner.state(session.producer),
                Ok(ApplicationState::Running)
            );
            assert_eq!(clock.reads.get(), 0);
            assert!(diagnostics.events.is_empty());
            assert_eq!(diagnostics.rejected, None);
        }
        slots.result.set(None);
        assert!(
            session
                .producer_turn_with_diagnostics(&mut diagnostics, &clock)
                .is_err()
        );
        assert_eq!(clock.reads.get(), 1);
        assert_eq!(diagnostics.events.pending(), 1);
    }

    #[test]
    fn diagnostic_write_retry_preserves_fifo_suffix_and_peer_progress() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let accepted = queue_malformed_head_and_tail(&mut session);
        let older = before_fault_event();
        let (mut diagnostics, _) = diagnose_behind_older_event(&mut session, &ManualClock::new());
        let failure = diagnostics.rejected.unwrap();
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Staged
        );
        assert_eq!(diagnostics.retry_turn(), Some(EventEmitOutcome::Recorded));
        let mut writer = ScriptedWriter::default();
        let mut output = SlotOutput::new(&slots.diagnostic, &mut writer, "diagnostic").unwrap();
        assert_eq!(output.write_turn().unwrap(), LineWrite::Pending);
        for kind in [
            io::ErrorKind::WouldBlock,
            io::ErrorKind::WriteZero,
            io::ErrorKind::InvalidData,
        ] {
            assert_eq!(output.write_turn().unwrap_err().kind(), kind);
            assert_eq!(output.writer.accepted, b"diagnos");
            assert_eq!(slots.diagnostic.get().unwrap().event, older);
            assert_eq!(
                diagnostics.stage_turn(&slots.diagnostic),
                DiagnosticStage::SlotOccupied
            );
            assert_eq!(diagnostics.events.pending(), 1);
        }
        let peer = drain(&mut session, Subscriber::Second);
        assert_eq!(
            peer,
            Reply {
                id: id(accepted),
                value: 5
            }
        );
        assert_eq!(output.write_turn().unwrap(), LineWrite::Accepted);
        assert_eq!(slots.diagnostic.get(), None);
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Staged
        );
        assert_eq!(slots.diagnostic.get().unwrap().event, failure);
        assert_eq!(output.write_turn().unwrap(), LineWrite::Accepted);
        assert_eq!(slots.diagnostic.get().unwrap().event, failure);
        assert_eq!(output.writer.calls, 5);
        output.finish().unwrap();
        SlotOutput::new(&slots.diagnostic, &mut writer, "diagnostic")
            .unwrap()
            .finish()
            .unwrap();
        assert_eq!(writer.accepted, DIAGNOSTIC_FIFO_OUTPUT.as_bytes());
        assert_eq!(
            diagnostics.stage_turn(&slots.diagnostic),
            DiagnosticStage::Empty
        );
    }

    #[test]
    fn compact_diagnostic_rendering_fits_supported_field_bounds() {
        let slots = HostSlots::default();
        let session = Session::new(&slots).unwrap();
        for source in [
            EventSource::Framework,
            EventSource::Application(session.producer),
        ] {
            for severity in [
                EventSeverity::Informational,
                EventSeverity::Warning,
                EventSeverity::Error,
            ] {
                for identifier in [DiagnosticId::BeforeFault, DiagnosticId::CommandFailed] {
                    let event = Event::new(
                        source,
                        severity,
                        identifier,
                        EventTimestamp::from_elapsed(Duration::MAX),
                    );
                    slots.diagnostic.set(Some(DiagnosticLine {
                        event,
                        producer: session.producer,
                    }));
                    let mut writer = Vec::new();
                    let output =
                        SlotOutput::new(&slots.diagnostic, &mut writer, "diagnostic").unwrap();
                    assert!(output.line.position() as usize <= OUTPUT_LINE_CAPACITY);
                    assert_eq!(slots.diagnostic.get().unwrap().event, event);
                    output.finish().unwrap();
                    assert_eq!(slots.diagnostic.get(), None);
                    assert!(
                        String::from_utf8(writer)
                            .unwrap()
                            .contains("18446744073709551615.999999999")
                    );
                }
            }
        }
    }

    #[test]
    fn stop_scenario_rejects_unexpected_backlog_before_clearing() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let command = session.new_command(9).unwrap();
        assert_eq!(session.enqueue(command), Ok(DeliveryStatus::Delivered));

        let mut output = Vec::new();
        assert!(observe_stop_cleanup(&mut session, id(command), &mut output).is_err());
        assert!(output.is_empty());
        assert_eq!(slots.result.get(), None);
        assert_eq!(session.owner.pending(session.producer), Ok(1));
        assert_eq!(
            session.producer_turn(),
            Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched))
        );
        assert_eq!(slots.result.take().unwrap().command, command);
    }

    #[test]
    fn pending_ingress_survives_stop_and_clears_only_after_admission() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let command = session.new_command(9).unwrap();
        let mut pending = Some(command);

        session.owner.stop(session.producer).unwrap();
        assert_eq!(
            session.admit_pending(&mut pending),
            Ok(Some(DeliveryStatus::Unavailable))
        );
        assert_eq!(pending, Some(command));
        assert_eq!(session.owner.pending(session.producer), Ok(0));

        session.owner.restart(session.producer).unwrap();
        assert_eq!(
            session.admit_pending(&mut pending),
            Ok(Some(DeliveryStatus::Delivered))
        );
        assert_eq!(pending, None);
        assert_eq!(session.admit_pending(&mut pending), Ok(None));
        assert_eq!(session.owner.pending(session.producer), Ok(1));
        assert_eq!(slots.result.get(), None);
        assert_eq!(
            session.producer_turn(),
            Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched))
        );
        assert_eq!(slots.result.take().unwrap().command, command);
        assert_eq!(session.owner.pending(session.producer), Ok(0));
    }

    #[test]
    fn short_input_read_resumes_at_the_suffix_after_returned_errors() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let mut input = NewInput::new(ShortReader::default());

        assert_eq!(input.read_turn(&mut session).unwrap(), ReadTurn::Partial);
        assert_eq!(input.pending, None);
        for kind in [io::ErrorKind::Interrupted, io::ErrorKind::WouldBlock] {
            assert_eq!(input.read_turn(&mut session).unwrap_err().kind(), kind);
            assert_eq!(input.pending, None);
        }
        assert_eq!(input.read_turn(&mut session).unwrap(), ReadTurn::Staged);
        let command = input.pending.unwrap();
        assert_eq!(id(command).0.get(), 1);
        assert!(matches!(command, Command::New { value: 9, .. }));
        assert_eq!(session.owner.pending(session.producer), Ok(0));
        assert_eq!(slots.result.get(), None);
    }

    #[test]
    fn full_inbox_leaves_the_next_input_record_unread() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let stale = id(session.new_command(0).unwrap());
        for command in [Command::Retry(stale), Command::Cancel(stale)] {
            assert_eq!(session.enqueue(command), Ok(DeliveryStatus::Delivered));
        }
        let mut input = NewInput::new(Cursor::new([1, 9, 1, 10]));
        assert_eq!(input.read_turn(&mut session).unwrap(), ReadTurn::Staged);
        let saved = input.pending.unwrap();
        assert_eq!(id(saved).0.get(), 2);
        assert_eq!(
            session.admit_pending(&mut input.pending),
            Ok(Some(DeliveryStatus::InboxFull))
        );
        assert_eq!(
            input.read_turn(&mut session).unwrap(),
            ReadTurn::SlotOccupied
        );
        assert_eq!(input.reader.position(), 2);
        assert_eq!(input.pending, Some(saved));

        assert_eq!(
            session.producer_turn(),
            Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched))
        );
        assert_eq!(slots.result.get().unwrap().command, Command::Retry(stale));
        assert_eq!(
            session.admit_pending(&mut input.pending),
            Ok(Some(DeliveryStatus::Delivered))
        );
        assert_eq!(input.read_turn(&mut session).unwrap(), ReadTurn::Staged);
        assert_eq!(id(input.pending.unwrap()).0.get(), 3);
        assert!(matches!(
            input.pending,
            Some(Command::New { value: 10, .. })
        ));

        slots.result.take();
        for expected in [Command::Cancel(stale), saved] {
            assert_eq!(
                session.producer_turn(),
                Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched))
            );
            assert_eq!(slots.result.take().unwrap().command, expected);
        }
    }

    #[test]
    fn framed_input_rejects_bad_tags_and_reports_issuer_exhaustion() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        session.issuer = Issuer(NonZeroU8::new(u8::MAX));
        let mut input = NewInput::new(Cursor::new([9, 4, 1, 5, 1, 6]));
        assert_eq!(
            input.read_turn(&mut session).unwrap(),
            ReadTurn::Rejected(SessionError::InvalidFrame)
        );
        assert_eq!(input.pending, None);
        assert_eq!(input.read_turn(&mut session).unwrap(), ReadTurn::Staged);
        assert_eq!(id(input.pending.unwrap()).0.get(), u8::MAX);
        assert_eq!(
            session.admit_pending(&mut input.pending),
            Ok(Some(DeliveryStatus::Delivered))
        );
        assert_eq!(
            input.read_turn(&mut session).unwrap(),
            ReadTurn::Rejected(SessionError::IdsExhausted)
        );
        assert_eq!(input.pending, None);
        assert_eq!(session.owner.pending(session.producer), Ok(1));
        assert_eq!(input.read_turn(&mut session).unwrap(), ReadTurn::End);
    }

    #[test]
    fn truncated_and_overreported_reads_end_intake_without_issuing_an_id() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let mut truncated = NewInput::new(Cursor::new([1]));
        assert_eq!(
            truncated.read_turn(&mut session).unwrap(),
            ReadTurn::Partial
        );
        assert_eq!(
            truncated.read_turn(&mut session).unwrap_err().kind(),
            io::ErrorKind::UnexpectedEof
        );
        assert_eq!(truncated.read_turn(&mut session).unwrap(), ReadTurn::End);
        assert_eq!(truncated.pending, None);

        let mut overreported = NewInput::new(OverreportingReader);
        assert_eq!(
            overreported.read_turn(&mut session).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(overreported.read_turn(&mut session).unwrap(), ReadTurn::End);
        assert_eq!(overreported.pending, None);
        assert_eq!(id(session.new_command(0).unwrap()).0.get(), 1);
        assert_eq!(session.owner.pending(session.producer), Ok(0));
    }

    #[test]
    fn occupied_result_preserves_command_fifo_and_rejected_host_request() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let first = session.new_command(10).unwrap();
        let saved = session.new_command(20).unwrap();
        assert_eq!(session.enqueue(first), Ok(DeliveryStatus::Delivered));
        session.producer_turn().unwrap();
        let result = slots.result.get();
        let cancel = Command::Cancel(id(first));
        let retry = Command::Retry(id(first));
        assert_eq!(session.enqueue(cancel), Ok(DeliveryStatus::Delivered));
        assert_eq!(session.enqueue(retry), Ok(DeliveryStatus::Delivered));
        assert_eq!(session.enqueue(saved), Ok(DeliveryStatus::InboxFull));
        assert_eq!(session.producer_turn(), Ok(HostTurn::SlotOccupied));
        assert_eq!(slots.result.take(), result);
        assert_eq!(session.owner.pending(session.producer), Ok(2));
        for command in [cancel, retry] {
            session.producer_turn().unwrap();
            assert_eq!(
                slots.result.take(),
                Some(CommandResult {
                    command,
                    effect: CommandEffect::NoMatch
                })
            );
        }
        assert_eq!(session.enqueue(saved), Ok(DeliveryStatus::Delivered));
        session.producer_turn().unwrap();
        assert_eq!(
            slots.result.take(),
            Some(CommandResult {
                command: saved,
                effect: CommandEffect::ReplyAccepted([false; 2]),
            })
        );
        assert_eq!(
            session.owner.state(session.producer),
            Ok(ApplicationState::Running)
        );
    }

    #[test]
    fn occupied_output_preserves_older_reply_and_gates_next_subscriber_dispatch() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let first = session.new_command(10).unwrap();
        assert_eq!(
            invoke(&mut session, first),
            CommandEffect::ReplyAccepted([true; 2])
        );
        session.subscriber_turn(Subscriber::First).unwrap();
        let second = session.new_command(20).unwrap();
        assert_eq!(
            invoke(&mut session, second),
            CommandEffect::ReplyAccepted([true, false])
        );
        for _ in 0..2 {
            assert_eq!(
                session.subscriber_turn(Subscriber::First),
                Ok(HostTurn::SlotOccupied)
            );
            assert_eq!(session.owner.pending(session.subscribers[0]), Ok(1));
        }
        assert_eq!(
            slots.outputs[0].take(),
            Some(Reply {
                id: id(first),
                value: 10
            })
        );
        assert_eq!(
            drain(&mut session, Subscriber::First),
            Reply {
                id: id(second),
                value: 20
            }
        );
        assert_eq!(
            drain(&mut session, Subscriber::Second),
            Reply {
                id: id(first),
                value: 10
            }
        );
        assert_eq!(
            invoke(&mut session, Command::Retry(id(second))),
            CommandEffect::ReplyAccepted([true; 2])
        );
        assert_eq!(session.owner.pending(session.subscribers[0]), Ok(0));
        assert_eq!(
            drain(&mut session, Subscriber::Second),
            Reply {
                id: id(second),
                value: 20
            }
        );
    }

    #[test]
    fn malformed_ingress_is_rejected_before_queue_or_result_effects() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let valid = session.new_command(5).unwrap();
        session.enqueue(valid).unwrap();
        for frame in [
            &[][..],
            &[1, 0, 5],
            &[1, 1],
            &[2, 0],
            &[3, 1, 0],
            &[4, 1],
            &[1, 1, 2, 3],
        ] {
            assert_eq!(session.ingress(frame), Err(SessionError::InvalidFrame));
            assert_eq!(session.owner.pending(session.producer), Ok(1));
            assert_eq!(slots.result.get(), None);
            assert_eq!(
                session.owner.state(session.producer),
                Ok(ApplicationState::Running)
            );
        }
        session.producer_turn().unwrap();
        assert_eq!(slots.result.take().unwrap().command, valid);
    }

    #[test]
    fn malformed_callback_bypass_retains_peer_effect_and_reports_exact_cleanup() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let accepted = session.new_command(5).unwrap();
        invoke(&mut session, accepted);
        let malformed = Message::try_new(Topic::Command, &[2, 0]).unwrap();
        session
            .owner
            .publish_to(session.producer, &malformed)
            .unwrap();
        session.enqueue(Command::Cancel(id(accepted))).unwrap();
        let error = session.producer_turn().unwrap_err();
        assert_eq!(
            error.operation_error(),
            &MessageDispatchError::Application {
                application_id: session.producer,
                source: SessionError::InvalidFrame,
            }
        );
        assert_eq!(error.discarded_deliveries(), 1);
        assert_eq!(slots.result.get(), None);
        assert_eq!(session.owner.pending(session.producer), Ok(0));
        assert_eq!(
            session.owner.state(session.producer),
            Ok(ApplicationState::Failed)
        );
        assert_eq!(
            drain(&mut session, Subscriber::Second),
            Reply {
                id: id(accepted),
                value: 5
            }
        );
    }

    #[test]
    fn direct_producer_bypass_preserves_result_before_terminal_cleanup() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let first = session.new_command(5).unwrap();
        session.enqueue(first).unwrap();
        session.producer_turn().unwrap();
        let result = slots.result.get();
        let second = session.new_command(7).unwrap();
        session.enqueue(second).unwrap();
        session.enqueue(Command::Cancel(id(second))).unwrap();
        let error = session.owner.dispatch_one(session.producer).unwrap_err();
        assert_eq!(
            error.operation_error(),
            &MessageDispatchError::Application {
                application_id: session.producer,
                source: SessionError::ResultOccupied,
            }
        );
        assert_eq!(error.discarded_deliveries(), 1);
        assert_eq!(slots.result.get(), result);
        assert_eq!(
            session.owner.state(session.producer),
            Ok(ApplicationState::Failed)
        );
        for subscriber in [Subscriber::First, Subscriber::Second] {
            assert_eq!(
                drain(&mut session, subscriber),
                Reply {
                    id: id(first),
                    value: 5
                }
            );
        }
    }

    #[test]
    fn direct_subscriber_bypass_preserves_old_output_and_peer_reply() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let first = session.new_command(5).unwrap();
        invoke(&mut session, first);
        session.subscriber_turn(Subscriber::First).unwrap();
        let second = session.new_command(7).unwrap();
        invoke(&mut session, second);
        let error = session
            .owner
            .dispatch_one(session.subscribers[0])
            .unwrap_err();
        assert_eq!(
            error.operation_error(),
            &MessageDispatchError::Application {
                application_id: session.subscribers[0],
                source: SessionError::OutputOccupied,
            }
        );
        assert_eq!(error.discarded_deliveries(), 0);
        assert_eq!(
            session.owner.state(session.subscribers[0]),
            Ok(ApplicationState::Failed)
        );
        assert_eq!(
            slots.outputs[0].take(),
            Some(Reply {
                id: id(first),
                value: 5
            })
        );
        assert_eq!(
            drain(&mut session, Subscriber::Second),
            Reply {
                id: id(first),
                value: 5
            }
        );
    }

    #[test]
    fn matching_cancel_preserves_accepted_copy_and_stale_control_preserves_new_operation() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let older = session.new_command(3).unwrap();
        invoke(&mut session, older);
        drain(&mut session, Subscriber::First);
        let cancelled = session.new_command(40).unwrap();
        assert_eq!(
            invoke(&mut session, cancelled),
            CommandEffect::ReplyAccepted([true, false])
        );
        assert_eq!(
            invoke(&mut session, Command::Cancel(id(cancelled))),
            CommandEffect::Cancelled
        );
        let newer = session.new_command(7).unwrap();
        assert_eq!(
            invoke(&mut session, newer),
            CommandEffect::ReplyAccepted([false; 2])
        );
        for command in [
            Command::Cancel(id(cancelled)),
            Command::Retry(id(cancelled)),
        ] {
            assert_eq!(invoke(&mut session, command), CommandEffect::NoMatch);
        }
        assert_eq!(
            drain(&mut session, Subscriber::First),
            Reply {
                id: id(cancelled),
                value: 40
            }
        );
        assert_eq!(
            drain(&mut session, Subscriber::Second),
            Reply {
                id: id(older),
                value: 3
            }
        );
        assert_eq!(
            invoke(&mut session, Command::Retry(id(newer))),
            CommandEffect::ReplyAccepted([true; 2])
        );
        for subscriber in [Subscriber::First, Subscriber::Second] {
            assert_eq!(
                drain(&mut session, subscriber),
                Reply {
                    id: id(newer),
                    value: 7
                }
            );
        }
    }

    #[test]
    fn failed_subscriber_keeps_reply_pending_until_matching_cancel_dispatches() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let [peer, target] = session.subscribers;
        // Fill the target before New, then fail it with that malformed head.
        let malformed = Message::try_new(Topic::Reply, &[0, 5]).unwrap();
        assert_eq!(
            session.owner.publish_to(target, &malformed),
            Ok(DeliveryStatus::Delivered)
        );
        let pending = session.new_command(40).unwrap();
        let partial = CommandEffect::ReplyAccepted([true, false]);
        assert_eq!(invoke(&mut session, pending), partial);
        let error = session.subscriber_turn(Subscriber::Second).unwrap_err();
        assert_eq!(
            error.operation_error(),
            &MessageDispatchError::Application {
                application_id: target,
                source: SessionError::InvalidFrame,
            }
        );
        assert_eq!(error.discarded_deliveries(), 0);
        assert_eq!(session.owner.state(target), Ok(ApplicationState::Failed));
        assert_eq!(slots.outputs[1].get(), None);
        assert_eq!(
            drain(&mut session, Subscriber::First),
            Reply {
                id: id(pending),
                value: 40
            }
        );
        assert_eq!(invoke(&mut session, Command::Retry(id(pending))), partial);
        assert_eq!(session.owner.pending(peer), Ok(0));

        let next = session.new_command(7).unwrap();
        cancel_behind_busy_result(&mut session, id(pending), next);
        assert_eq!(invoke(&mut session, next), partial);
        assert_eq!(
            invoke(&mut session, Command::Cancel(id(pending))),
            CommandEffect::NoMatch
        );
        assert_eq!(
            drain(&mut session, Subscriber::First),
            Reply {
                id: id(next),
                value: 7
            }
        );
        assert_eq!(session.owner.pending(target), Ok(0));
    }

    fn cancel_behind_busy_result(session: &mut Session<'_>, pending: OperationId, next: Command) {
        assert_eq!(session.enqueue(next), Ok(DeliveryStatus::Delivered));
        let dispatched = Ok(HostTurn::Dispatch(MessageDispatchOutcome::Dispatched));
        assert_eq!(session.producer_turn(), dispatched);
        let cancel = Command::Cancel(pending);
        assert_eq!(session.enqueue(cancel), Ok(DeliveryStatus::Delivered));
        assert_eq!(session.producer_turn(), Ok(HostTurn::SlotOccupied));
        assert_eq!(session.owner.pending(session.producer), Ok(1));
        assert_eq!(
            session.slots.result.take(),
            Some(CommandResult {
                command: next,
                effect: CommandEffect::Busy(pending)
            })
        );
        assert_eq!(session.producer_turn(), dispatched);
        assert_eq!(
            session.slots.result.take(),
            Some(CommandResult {
                command: cancel,
                effect: CommandEffect::Cancelled
            })
        );
    }

    #[test]
    fn retry_after_subscriber_restart_skips_a_peer_copy_cleared_by_stop() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let [target, peer] = session.subscribers;
        assert_eq!(
            session.owner.stop(target).unwrap().discarded_deliveries(),
            0
        );
        let pending = session.new_command(40).unwrap();
        let partial = CommandEffect::ReplyAccepted([false, true]);
        assert_eq!(invoke(&mut session, pending), partial);
        assert_eq!(session.owner.stop(peer).unwrap().discarded_deliveries(), 1);
        session.owner.restart(peer).unwrap();
        let retry = Command::Retry(id(pending));
        assert_eq!(invoke(&mut session, retry), partial);
        assert_eq!(session.owner.pending(peer), Ok(0));
        session.owner.restart(target).unwrap();
        assert_eq!(
            invoke(&mut session, retry),
            CommandEffect::ReplyAccepted([true; 2])
        );
        assert_eq!(invoke(&mut session, retry), CommandEffect::NoMatch);
        assert_eq!(session.owner.pending(peer), Ok(0));
        assert_eq!(
            drain(&mut session, Subscriber::First),
            Reply {
                id: id(pending),
                value: 40
            }
        );
        assert_eq!(session.owner.pending(target), Ok(0));
    }

    #[test]
    fn restart_retains_result_operation_and_issuer_while_clearing_queued_command() {
        let slots = HostSlots::default();
        let mut session = Session::new(&slots).unwrap();
        let older = session.new_command(3).unwrap();
        invoke(&mut session, older);
        drain(&mut session, Subscriber::First);
        let pending = session.new_command(40).unwrap();
        session.enqueue(pending).unwrap();
        session.producer_turn().unwrap();
        session.enqueue(Command::Cancel(id(pending))).unwrap();
        let result = slots.result.get();
        assert_eq!(
            session
                .owner
                .stop(session.producer)
                .unwrap()
                .discarded_deliveries(),
            1
        );
        session.owner.restart(session.producer).unwrap();
        assert_eq!(session.producer_turn(), Ok(HostTurn::SlotOccupied));
        assert_eq!(slots.result.take(), result);
        assert_eq!(
            session.producer_turn(),
            Ok(HostTurn::Dispatch(MessageDispatchOutcome::InboxEmpty))
        );
        assert_eq!(slots.result.get(), None);
        assert_eq!(id(session.new_command(7).unwrap()).0.get(), 3);
        drain(&mut session, Subscriber::Second);
        assert_eq!(
            invoke(&mut session, Command::Retry(id(pending))),
            CommandEffect::ReplyAccepted([true; 2])
        );
        assert_eq!(
            drain(&mut session, Subscriber::Second),
            Reply {
                id: id(pending),
                value: 40
            }
        );
        assert_eq!(
            drain(&mut session, Subscriber::First),
            Reply {
                id: id(pending),
                value: 40
            }
        );
    }

    #[test]
    fn session_issuer_uses_all_nonzero_ids_and_rejects_repeated_exhaustion() {
        let mut issuer = Issuer::new();
        for expected in 1..=u8::MAX {
            assert_eq!(issuer.issue().unwrap().0.get(), expected);
        }
        for _ in 0..2 {
            assert_eq!(issuer.issue(), Err(SessionError::IdsExhausted));
        }
    }
}
