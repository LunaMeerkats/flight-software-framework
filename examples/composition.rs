//! Two independent application types composed through public framework APIs.
//!
//! A mission enum stores both concrete application types inline. The host
//! selects every callback and drains one bounded output slot outside callbacks.
//! Run with `--burst` to see the host choose one action at a time under load.
//! Use `--commands 9 42 7 100 53` to see intake pause until the relay has room.

#![forbid(unsafe_code)]

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, Write};

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, DeliveryStatus, Message, MessageCreateError, MessagingApplication,
    MessagingRuntime, PublishClassification, PublishError, PublishReport, Runtime,
    RuntimeInboxConfig,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Topic {
    Command,
    Output,
}

// These host observations describe callbacks rather than authoritative state.
// A returned callback failure does not call stop. Consult runtime.state for
// the authoritative application state.
#[derive(Default)]
struct ApplicationStatus {
    online: Cell<bool>,
    work_seen: Cell<bool>,
}

struct Relay<'a> {
    status: &'a ApplicationStatus,
}

struct Sink<'a> {
    status: &'a ApplicationStatus,
    output: &'a Cell<Option<u8>>,
}

enum MissionApplication<'a> {
    Relay(Relay<'a>),
    Sink(Sink<'a>),
}

type MissionRuntime<'a> = MessagingRuntime<MissionApplication<'a>, Topic, 1>;

#[derive(Debug, Eq, PartialEq)]
enum BurstTurn {
    Forwarded,
    Staged,
    DrainRequired,
    SinkUnavailable(ApplicationState),
    Idle,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputError {
    InvalidLength { length: usize },
    InvalidPercent { value: u8 },
}

#[derive(Debug, Eq, PartialEq)]
enum RelayError {
    Input(InputError),
    Message(MessageCreateError),
    Publish(PublishError),
    IncompleteDelivery(PublishReport),
}

#[derive(Debug, Eq, PartialEq)]
enum SinkError {
    Input(InputError),
    OutputFull { rejected: u8 },
}

#[derive(Debug, Eq, PartialEq)]
enum MissionError {
    Relay(RelayError),
    Sink(SinkError),
}

impl Application for Relay<'_> {
    type StartError = Infallible;
    type WorkError = Infallible;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        self.status.online.set(true);
        Ok(())
    }

    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.status.work_seen.set(true);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        self.status.online.set(false);
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        self.status.online.set(true);
        Ok(())
    }
}

impl MessagingApplication<Topic, 1> for Relay<'_> {
    type MessageError = RelayError;

    fn handle_message(
        &mut self,
        message: &Message<Topic, 1>,
        context: &mut ApplicationMessageContext<'_, Topic, 1>,
    ) -> Result<(), Self::MessageError> {
        let value = percent(message).map_err(RelayError::Input)?;
        let output = Message::try_new(Topic::Output, &[value]).map_err(RelayError::Message)?;
        let report = context.publish(&output).map_err(RelayError::Publish)?;
        if report.classification() != PublishClassification::Complete {
            return Err(RelayError::IncompleteDelivery(report));
        }
        Ok(())
    }
}

impl Application for Sink<'_> {
    type StartError = Infallible;
    type WorkError = Infallible;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        self.status.online.set(true);
        Ok(())
    }

    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.status.work_seen.set(true);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        self.status.online.set(false);
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        // The borrowed host slot and work observation survive restart.
        self.status.online.set(true);
        Ok(())
    }
}

impl MessagingApplication<Topic, 1> for Sink<'_> {
    type MessageError = SinkError;

    fn handle_message(
        &mut self,
        message: &Message<Topic, 1>,
        _context: &mut ApplicationMessageContext<'_, Topic, 1>,
    ) -> Result<(), Self::MessageError> {
        let value = percent(message).map_err(SinkError::Input)?;
        if self.output.get().is_some() {
            return Err(SinkError::OutputFull { rejected: value });
        }
        self.output.set(Some(value));
        Ok(())
    }
}

impl Application for MissionApplication<'_> {
    type StartError = Infallible;
    type WorkError = Infallible;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        match self {
            Self::Relay(application) => application.start(),
            Self::Sink(application) => application.start(),
        }
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        match self {
            Self::Relay(application) => application.work(context),
            Self::Sink(application) => application.work(context),
        }
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        match self {
            Self::Relay(application) => application.stop(),
            Self::Sink(application) => application.stop(),
        }
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        match self {
            Self::Relay(application) => application.restart(),
            Self::Sink(application) => application.restart(),
        }
    }
}

impl MessagingApplication<Topic, 1> for MissionApplication<'_> {
    type MessageError = MissionError;

    fn handle_message(
        &mut self,
        message: &Message<Topic, 1>,
        context: &mut ApplicationMessageContext<'_, Topic, 1>,
    ) -> Result<(), Self::MessageError> {
        match self {
            Self::Relay(application) => application
                .handle_message(message, context)
                .map_err(MissionError::Relay),
            Self::Sink(application) => application
                .handle_message(message, context)
                .map_err(MissionError::Sink),
        }
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLength { length } => write!(formatter, "expected one byte, got {length}"),
            Self::InvalidPercent { value } => write!(formatter, "percentage {value} exceeds 100"),
        }
    }
}

impl Error for InputError {}

impl fmt::Display for RelayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(_) => formatter.write_str("relay rejected input"),
            Self::Message(_) => formatter.write_str("relay output construction failed"),
            Self::Publish(_) => formatter.write_str("relay publication failed"),
            Self::IncompleteDelivery(report) => {
                write!(formatter, "incomplete delivery: {report:?}")
            }
        }
    }
}

impl Error for RelayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Input(error) => Some(error),
            Self::Message(error) => Some(error),
            Self::Publish(error) => Some(error),
            Self::IncompleteDelivery(_) => None,
        }
    }
}

impl fmt::Display for SinkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(_) => formatter.write_str("sink rejected input"),
            Self::OutputFull { rejected } => write!(formatter, "full output rejected {rejected}"),
        }
    }
}

impl Error for SinkError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Input(error) => Some(error),
            Self::OutputFull { .. } => None,
        }
    }
}

impl fmt::Display for MissionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Relay(_) => formatter.write_str("relay callback failed"),
            Self::Sink(_) => formatter.write_str("sink callback failed"),
        }
    }
}

impl Error for MissionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Relay(error) => Some(error),
            Self::Sink(error) => Some(error),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    let mut output = io::stdout().lock();
    match arguments.next() {
        None => {
            let values = run()?;
            write_scope(&mut output)?;
            writeln!(output, "relay -> sink -> host output: {values:?}")?;
        }
        Some(flag) if flag == "--burst" && arguments.len() == 0 => {
            write_scope(&mut output)?;
            run_burst(&mut output)?;
        }
        Some(flag) if flag == "--commands" && arguments.len() > 0 => {
            let commands = arguments
                .enumerate()
                .map(|(index, argument)| parse_percentage(index + 1, &argument));
            write_scope(&mut output)?;
            run_commands(commands, &mut output)?;
        }
        _ => return Err("usage: composition [--burst | --commands PERCENT ...]".into()),
    }
    Ok(())
}

fn write_scope(output: &mut impl Write) -> io::Result<()> {
    writeln!(
        output,
        "Experimental host composition; not flight-qualified or safety-certified."
    )?;
    writeln!(
        output,
        "No NASA affiliation, demonstrated TRL, operational suitability, or compatibility."
    )
}

fn run() -> Result<[u8; 2], Box<dyn Error>> {
    let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
    let output = Cell::new(None);
    let (mut runtime, ids) = compose(&statuses, &output)?;
    for id in ids {
        runtime.start(id)?;
        runtime.work(id)?;
    }
    publish(&mut runtime, ids[0], Topic::Command, 42)?;
    runtime.dispatch_one(ids[0])?;
    runtime.dispatch_one(ids[1])?;
    let first = output
        .take()
        .ok_or_else(|| io::Error::other("missing first output"))?;
    for id in ids {
        runtime.stop(id)?;
        runtime.restart(id)?;
        runtime.work(id)?;
    }
    publish(&mut runtime, ids[0], Topic::Command, 7)?;
    runtime.dispatch_one(ids[0])?;
    runtime.dispatch_one(ids[1])?;
    let second = output
        .take()
        .ok_or_else(|| io::Error::other("missing restarted output"))?;
    for id in ids {
        runtime.stop(id)?;
    }
    Ok([first, second])
}

fn run_burst(log: &mut impl Write) -> Result<(), Box<dyn Error>> {
    run_commands([9, 42, 7, 100].into_iter().map(Ok), log)
}

fn parse_percentage(position: usize, argument: &OsStr) -> io::Result<u8> {
    argument
        .to_str()
        .filter(|text| (1..=3).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse::<u8>().ok())
        .filter(|&value| value <= 100)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("command {position} must be 0 to 100 in 1 to 3 ASCII digits"),
            )
        })
}

fn run_commands(
    mut commands: impl ExactSizeIterator<Item = io::Result<u8>>,
    log: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    // Each command needs a forward, a sink callback and a host drain.
    let count = commands.len();
    let turns = count.checked_mul(3).ok_or("command turn count overflow")?;
    let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
    let output = Cell::new(None);
    let (mut runtime, ids) = compose(&statuses, &output)?;
    let [relay_id, sink_id] = ids;
    let relay_capacity = runtime.inbox_capacity(relay_id)?;
    for id in ids {
        runtime.start(id)?;
    }

    let mut drained = 0;
    for turn in 1..=turns {
        // A drain frees the host slot. Only forwarding frees a relay slot.
        if commands.len() > 0 && runtime.pending(relay_id)? < relay_capacity {
            let command = commands.next().ok_or("missing command")?;
            publish(&mut runtime, relay_id, Topic::Command, command?)?;
        }
        let action = dispatch_ready(&mut runtime, ids)?;
        let relay = runtime.pending(relay_id)?;
        let sink = runtime.pending(sink_id)?;
        let status = format_args!("turn {turn:2}  relay={relay}  sink={sink}");
        match action {
            BurstTurn::Forwarded => writeln!(log, "{status}  forwarded")?,
            BurstTurn::Staged => writeln!(log, "{status}  staged")?,
            BurstTurn::DrainRequired => {
                let value = output.take().ok_or("missing staged output")?;
                drained += 1;
                writeln!(log, "{status}  drained {value}")?;
            }
            unexpected => return Err(format!("unexpected burst turn {unexpected:?}").into()),
        }
    }
    if drained != count {
        return Err("incomplete burst".into());
    }
    for id in ids {
        if runtime.stop(id)?.discarded_deliveries() != 0 {
            return Err("unexpected queued message at shutdown".into());
        }
    }
    log.flush()?;
    Ok(())
}

// Use the IDs from compose in registration order. Each turn observes the
// actual sink slot and selects at most one callback. The host drains it.
fn dispatch_ready(
    runtime: &mut MissionRuntime<'_>,
    [relay, sink]: [ApplicationId; 2],
) -> Result<BurstTurn, Box<dyn Error>> {
    let MissionApplication::Sink(application) = runtime.application(sink)? else {
        return Err("expected the composed sink".into());
    };
    let occupied = application.output.get().is_some();
    if runtime.pending(sink)? > 0 {
        if occupied {
            return Ok(BurstTurn::DrainRequired);
        }
        runtime.dispatch_one(sink)?;
        return Ok(BurstTurn::Staged);
    }

    // The only output subscriber now has space, even if its previous
    // output is still with the host. Its lifecycle may have changed.
    if runtime.pending(relay)? > 0 {
        let state = runtime.state(sink)?;
        if state != ApplicationState::Running {
            return Ok(BurstTurn::SinkUnavailable(state));
        }
        runtime.dispatch_one(relay)?;
        return Ok(BurstTurn::Forwarded);
    }
    if occupied {
        return Ok(BurstTurn::DrainRequired);
    }
    Ok(BurstTurn::Idle)
}

fn compose<'a>(
    statuses: &'a [ApplicationStatus; 2],
    output: &'a Cell<Option<u8>>,
) -> Result<(MissionRuntime<'a>, [ApplicationId; 2]), Box<dyn Error>> {
    let mut runtime = Runtime::new(2)?;
    let mut register = |application| {
        // Setup ends on error; drop the returned value rather than boxing a
        // wrapper containing an application that borrows caller-owned state.
        runtime
            .register(application)
            .map_err(|error| io::Error::other(format!("capacity {} full", error.capacity())))
    };
    let ids = [
        register(MissionApplication::Relay(Relay {
            status: &statuses[0],
        }))?,
        register(MissionApplication::Sink(Sink {
            status: &statuses[1],
            output,
        }))?,
    ];
    let inboxes = [
        RuntimeInboxConfig::new(2, &[Topic::Command]),
        RuntimeInboxConfig::new(1, &[Topic::Output]),
    ];
    let runtime = MessagingRuntime::new(runtime, &inboxes).map_err(|error| error.kind())?;
    Ok((runtime, ids))
}

fn publish(
    runtime: &mut MissionRuntime<'_>,
    destination: ApplicationId,
    topic: Topic,
    value: u8,
) -> Result<(), Box<dyn Error>> {
    let message = Message::try_new(topic, &[value])?;
    let report = runtime.publish(&message)?;
    let [outcome] = report.outcomes() else {
        return Err(io::Error::other("expected exactly one subscriber").into());
    };
    if report.classification() != PublishClassification::Complete
        || outcome.application_id() != destination
        || outcome.status() != DeliveryStatus::Delivered
    {
        return Err(io::Error::other(format!("unexpected publication: {report:?}")).into());
    }
    Ok(())
}

fn percent(message: &Message<Topic, 1>) -> Result<u8, InputError> {
    let [value] = message.payload() else {
        return Err(InputError::InvalidLength {
            length: message.payload().len(),
        });
    };
    if *value > 100 {
        return Err(InputError::InvalidPercent { value: *value });
    }
    Ok(*value)
}

#[cfg(test)]
mod tests {
    use rust_flight_framework::{MessageDispatchError, MessagingOperationError};

    use super::*;

    struct IntakeTrace<'a> {
        pulled: &'a Cell<usize>,
        counts: Vec<usize>,
        flushes: usize,
    }

    impl Write for IntakeTrace<'_> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            // One completed row per turn, independent of write boundaries.
            for &byte in bytes {
                if byte == b'\n' {
                    self.counts.push(self.pulled.get());
                }
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    fn expect_turn(runtime: &mut MissionRuntime<'_>, ids: [ApplicationId; 2], expected: BurstTurn) {
        assert_eq!(dispatch_ready(runtime, ids).unwrap(), expected);
    }

    #[test]
    fn full_relay_pauses_the_iterator_until_after_forwarding() {
        let pulled = Cell::new(0);
        let commands = [9, 42, 7, 100, 53, 0].into_iter().map(|value| {
            pulled.set(pulled.get() + 1);
            Ok(value)
        });
        let mut trace = IntakeTrace {
            pulled: &pulled,
            counts: Vec::new(),
            flushes: 0,
        };
        run_commands(commands, &mut trace).unwrap();
        assert_eq!(
            trace.counts,
            [1, 2, 3, 4, 4, 4, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6]
        );
        assert_eq!(trace.flushes, 1);
    }

    #[test]
    fn finite_sequences_drain_in_order_across_repeated_pauses() {
        let values = [0, 100, 42, 42, 7, 1];
        for count in 1..=64 {
            let input: Vec<_> = values.into_iter().cycle().take(count).collect();
            let mut log = Vec::new();
            run_commands(input.iter().copied().map(Ok), &mut log).unwrap();
            let trace = std::str::from_utf8(&log).unwrap();
            let outputs: Vec<u8> = trace
                .lines()
                .filter_map(|row| row.split_once("drained "))
                .map(|(_, value)| value.parse().unwrap())
                .collect();
            assert_eq!(outputs, input);
            assert_eq!(trace.lines().count(), 3 * count);
        }
    }

    #[test]
    fn malformed_fifth_command_stops_before_the_next_argument() {
        let mut commands = ["9", "42", "7", "100", "101", "53"]
            .into_iter()
            .enumerate()
            .map(|(index, text)| parse_percentage(index + 1, OsStr::new(text)));
        let mut log = Vec::new();
        let error = run_commands(&mut commands, &mut log)
            .unwrap_err()
            .downcast::<io::Error>()
            .unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("command 5"));
        assert_eq!(commands.len(), 1);
        let trace = std::str::from_utf8(&log).unwrap();
        assert_eq!(trace.lines().count(), 6);
        assert!(trace.contains("drained 9\n"));
        assert!(trace.ends_with("turn  6  relay=1  sink=1  forwarded\n"));
    }

    #[test]
    fn percentage_arguments_accept_only_bounded_decimal_input() {
        for (text, expected) in [("0", 0), ("007", 7), ("42", 42), ("100", 100)] {
            assert_eq!(parse_percentage(1, OsStr::new(text)).unwrap(), expected);
        }
        for text in [
            "", "0000", "-1", "+1", " 1", "1 ", "１", "1.0", "101", "256",
        ] {
            let error = parse_percentage(1, OsStr::new(text)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        }
    }

    #[test]
    fn overflowing_turn_budget_never_pulls_a_command() {
        let mut commands = (0..usize::MAX).map(|_| Err(io::Error::other("unexpected input pull")));
        let mut log = Vec::new();
        let error = run_commands(&mut commands, &mut log).unwrap_err();
        assert_eq!(error.to_string(), "command turn count overflow");
        assert_eq!(commands.len(), usize::MAX);
        assert!(log.is_empty());
    }

    #[test]
    fn full_pipeline_waits_for_drain_then_resumes_in_order() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(Some(9));
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        let [relay, sink] = ids;
        for id in ids {
            runtime.start(id).unwrap();
        }
        publish(&mut runtime, relay, Topic::Command, 42).unwrap();
        expect_turn(&mut runtime, ids, BurstTurn::Forwarded);
        for command in [7, 100] {
            publish(&mut runtime, relay, Topic::Command, command).unwrap();
        }
        for _ in 0..2 {
            expect_turn(&mut runtime, ids, BurstTurn::DrainRequired);
            assert_eq!(runtime.pending(relay), Ok(2));
            assert_eq!(runtime.pending(sink), Ok(1));
            assert_eq!(output.get(), Some(9));
            for id in ids {
                assert_eq!(runtime.state(id), Ok(ApplicationState::Running));
            }
        }

        assert_eq!(output.take(), Some(9));
        expect_turn(&mut runtime, ids, BurstTurn::Staged);
        for value in [42, 7] {
            expect_turn(&mut runtime, ids, BurstTurn::Forwarded);
            expect_turn(&mut runtime, ids, BurstTurn::DrainRequired);
            assert_eq!(output.take(), Some(value));
            expect_turn(&mut runtime, ids, BurstTurn::Staged);
        }
        assert_eq!(runtime.pending(relay), Ok(0));
        assert_eq!(runtime.pending(sink), Ok(0));
        expect_turn(&mut runtime, ids, BurstTurn::DrainRequired);
        assert_eq!(output.take(), Some(100));
        expect_turn(&mut runtime, ids, BurstTurn::Idle);
    }

    #[test]
    fn burst_rechecks_the_sink_and_never_replays_stop_discarded_output() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(None);
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        let [relay, sink] = ids;
        runtime.start(relay).unwrap();
        for command in [42, 7] {
            publish(&mut runtime, relay, Topic::Command, command).unwrap();
        }
        expect_turn(
            &mut runtime,
            ids,
            BurstTurn::SinkUnavailable(ApplicationState::Registered),
        );
        assert_eq!(runtime.pending(relay), Ok(2));
        runtime.start(sink).unwrap();
        expect_turn(&mut runtime, ids, BurstTurn::Forwarded);
        assert_eq!(runtime.stop(sink).unwrap().discarded_deliveries(), 1);
        expect_turn(
            &mut runtime,
            ids,
            BurstTurn::SinkUnavailable(ApplicationState::Stopped),
        );
        assert_eq!(runtime.pending(relay), Ok(1));
        assert_eq!(output.get(), None);
        runtime.restart(sink).unwrap();
        expect_turn(&mut runtime, ids, BurstTurn::Forwarded);
        expect_turn(&mut runtime, ids, BurstTurn::Staged);
        assert_eq!(output.take(), Some(7));
        expect_turn(&mut runtime, ids, BurstTurn::Idle);
    }

    #[test]
    fn deferred_invalid_sink_input_still_fails_and_blocks_the_relay() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(Some(9));
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        let [relay, sink] = ids;
        for id in ids {
            runtime.start(id).unwrap();
        }
        publish(&mut runtime, sink, Topic::Output, 101).unwrap();
        publish(&mut runtime, relay, Topic::Command, 42).unwrap();
        expect_turn(&mut runtime, ids, BurstTurn::DrainRequired);
        assert_eq!(output.take(), Some(9));
        let failure = dispatch_ready(&mut runtime, ids)
            .unwrap_err()
            .downcast::<MessagingOperationError<MessageDispatchError<MissionError>>>()
            .unwrap();
        assert_eq!(
            failure.operation_error(),
            &MessageDispatchError::Application {
                application_id: sink,
                source: MissionError::Sink(SinkError::Input(InputError::InvalidPercent {
                    value: 101,
                })),
            }
        );
        assert_eq!(failure.discarded_deliveries(), 0);
        expect_turn(
            &mut runtime,
            ids,
            BurstTurn::SinkUnavailable(ApplicationState::Failed),
        );
        assert_eq!(runtime.pending(sink), Ok(0));
        assert_eq!(output.get(), None);
        assert_eq!(runtime.state(relay), Ok(ApplicationState::Running));
        assert_eq!(runtime.stop(relay).unwrap().discarded_deliveries(), 1);
    }

    #[test]
    fn invalid_burst_command_fails_only_the_relay_and_clears_its_tail() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(Some(9));
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        let [relay, sink] = ids;
        for id in ids {
            runtime.start(id).unwrap();
        }
        for command in [101, 7] {
            publish(&mut runtime, relay, Topic::Command, command).unwrap();
        }
        let failure = dispatch_ready(&mut runtime, ids)
            .unwrap_err()
            .downcast::<MessagingOperationError<MessageDispatchError<MissionError>>>()
            .unwrap();
        assert_eq!(
            failure.operation_error(),
            &MessageDispatchError::Application {
                application_id: relay,
                source: MissionError::Relay(RelayError::Input(InputError::InvalidPercent {
                    value: 101,
                })),
            }
        );
        assert_eq!(failure.discarded_deliveries(), 1);
        assert_eq!(runtime.state(relay), Ok(ApplicationState::Failed));
        assert_eq!(runtime.state(sink), Ok(ApplicationState::Running));
        assert_eq!(runtime.pending(relay), Ok(0));
        assert_eq!(runtime.pending(sink), Ok(0));
        expect_turn(&mut runtime, ids, BurstTurn::DrainRequired);
        assert_eq!(output.take(), Some(9));
    }

    #[test]
    fn four_commands_use_twelve_turns_and_drain_each_value_once() {
        let mut log = Vec::new();
        run_burst(&mut log).unwrap();
        let trace = std::str::from_utf8(&log).unwrap();
        assert_eq!(
            trace.lines().collect::<Vec<_>>(),
            [
                "turn  1  relay=0  sink=1  forwarded",
                "turn  2  relay=1  sink=0  staged",
                "turn  3  relay=1  sink=1  forwarded",
                "turn  4  relay=2  sink=1  drained 9",
                "turn  5  relay=2  sink=0  staged",
                "turn  6  relay=1  sink=1  forwarded",
                "turn  7  relay=1  sink=1  drained 42",
                "turn  8  relay=1  sink=0  staged",
                "turn  9  relay=0  sink=1  forwarded",
                "turn 10  relay=0  sink=1  drained 7",
                "turn 11  relay=0  sink=0  staged",
                "turn 12  relay=0  sink=0  drained 100",
            ]
        );
    }

    #[test]
    fn burst_returns_the_writer_error_after_a_partial_trace() {
        let mut bytes = [0; 7];
        let failure = run_burst(&mut bytes.as_mut_slice()).unwrap_err();
        let error = failure.downcast::<io::Error>().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
        assert_eq!(&bytes, b"turn  1");
    }

    #[test]
    fn distinct_applications_forward_lifecycle_work_and_messages() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(None);
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        for (id, status) in ids.into_iter().zip(&statuses) {
            runtime.start(id).unwrap();
            assert!(status.online.get());
            assert!(!status.work_seen.get());
            runtime.work(id).unwrap();
            assert!(status.work_seen.get());
        }
        publish(&mut runtime, ids[0], Topic::Command, 42).unwrap();
        runtime.dispatch_one(ids[0]).unwrap();
        runtime.dispatch_one(ids[1]).unwrap();
        for (id, status) in ids.into_iter().zip(&statuses) {
            runtime.stop(id).unwrap();
            assert!(!status.online.get());
            runtime.restart(id).unwrap();
            assert!(status.online.get());
            assert!(status.work_seen.get());
            assert_eq!(runtime.state(id), Ok(ApplicationState::Running));
        }
        assert_eq!(output.take(), Some(42));
        assert_eq!(run().unwrap(), [42, 7]);
    }

    #[test]
    fn relay_failure_preserves_typed_source_and_peer_delivery() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(None);
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        for id in ids {
            runtime.start(id).unwrap();
        }
        publish(&mut runtime, ids[1], Topic::Output, 9).unwrap();
        publish(&mut runtime, ids[0], Topic::Command, 42).unwrap();
        publish(&mut runtime, ids[0], Topic::Command, 7).unwrap();
        let failure = runtime.dispatch_one(ids[0]).unwrap_err();
        let operation = failure
            .source()
            .unwrap()
            .downcast_ref::<MessageDispatchError<MissionError>>()
            .unwrap();
        assert_eq!(operation, failure.operation_error());
        let MessageDispatchError::Application {
            application_id,
            source,
        } = operation
        else {
            panic!("expected relay callback failure");
        };
        assert_eq!(*application_id, ids[0]);
        let mission = operation
            .source()
            .unwrap()
            .downcast_ref::<MissionError>()
            .unwrap();
        assert_eq!(mission, source);
        let relay = mission
            .source()
            .unwrap()
            .downcast_ref::<RelayError>()
            .unwrap();
        let RelayError::IncompleteDelivery(report) = relay else {
            panic!("expected full peer");
        };
        assert_eq!(
            report.classification(),
            PublishClassification::WhollyUndelivered
        );
        assert_eq!(report.outcomes().len(), 1);
        assert_eq!(report.outcomes()[0].application_id(), ids[1]);
        assert_eq!(report.outcomes()[0].status(), DeliveryStatus::InboxFull);
        assert_eq!(failure.discarded_deliveries(), 1);
        assert_eq!(runtime.pending(ids[0]), Ok(0));
        assert_eq!(runtime.state(ids[0]), Ok(ApplicationState::Failed));
        assert_eq!(runtime.state(ids[1]), Ok(ApplicationState::Running));
        assert_eq!(runtime.pending(ids[1]), Ok(1));
        runtime.dispatch_one(ids[1]).unwrap();
        assert_eq!(output.take(), Some(9));
    }

    #[test]
    fn sink_failure_preserves_older_output_and_leaves_relay_operable() {
        let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
        let output = Cell::new(Some(9));
        let (mut runtime, ids) = compose(&statuses, &output).unwrap();
        for id in ids {
            runtime.start(id).unwrap();
        }
        publish(&mut runtime, ids[0], Topic::Command, 42).unwrap();
        runtime.dispatch_one(ids[0]).unwrap();
        let failure = runtime.dispatch_one(ids[1]).unwrap_err();
        let operation = failure
            .source()
            .unwrap()
            .downcast_ref::<MessageDispatchError<MissionError>>()
            .unwrap();
        assert_eq!(operation, failure.operation_error());
        let MessageDispatchError::Application {
            application_id,
            source,
        } = operation
        else {
            panic!("expected sink callback failure");
        };
        assert_eq!(*application_id, ids[1]);
        let mission = operation
            .source()
            .unwrap()
            .downcast_ref::<MissionError>()
            .unwrap();
        assert_eq!(mission, source);
        assert_eq!(
            mission.source().unwrap().downcast_ref::<SinkError>(),
            Some(&SinkError::OutputFull { rejected: 42 })
        );
        assert_eq!(failure.discarded_deliveries(), 0);
        assert_eq!(runtime.state(ids[1]), Ok(ApplicationState::Failed));
        assert_eq!(runtime.pending(ids[1]), Ok(0));
        assert_eq!(output.take(), Some(9));
        assert_eq!(runtime.state(ids[0]), Ok(ApplicationState::Running));
        assert_eq!(runtime.work(ids[0]), Ok(ApplicationState::Running));
        assert!(statuses[0].work_seen.get());
        runtime.stop(ids[0]).unwrap();
        runtime.restart(ids[0]).unwrap();
    }

    #[test]
    fn both_applications_reject_invalid_input_before_output() {
        let inputs: &[(&[u8], InputError)] = &[
            (&[], InputError::InvalidLength { length: 0 }),
            (&[101], InputError::InvalidPercent { value: 101 }),
        ];
        for (topic, selected, peer) in [(Topic::Command, 0, 1), (Topic::Output, 1, 0)] {
            for (payload, expected) in inputs {
                let statuses = [ApplicationStatus::default(), ApplicationStatus::default()];
                let output = Cell::new(None);
                let (mut runtime, ids) = compose(&statuses, &output).unwrap();
                for id in ids {
                    runtime.start(id).unwrap();
                }
                let message = Message::try_new(topic, payload).unwrap();
                let report = runtime.publish(&message).unwrap();
                assert_eq!(report.classification(), PublishClassification::Complete);
                assert_eq!(report.outcomes().len(), 1);
                assert_eq!(report.outcomes()[0].application_id(), ids[selected]);
                let failure = runtime.dispatch_one(ids[selected]).unwrap_err();
                let source = match topic {
                    Topic::Command => MissionError::Relay(RelayError::Input(*expected)),
                    Topic::Output => MissionError::Sink(SinkError::Input(*expected)),
                };
                assert_eq!(
                    failure.operation_error(),
                    &MessageDispatchError::Application {
                        application_id: ids[selected],
                        source,
                    }
                );
                assert_eq!(failure.discarded_deliveries(), 0);
                assert_eq!(runtime.pending(ids[selected]), Ok(0));
                assert_eq!(runtime.pending(ids[peer]), Ok(0));
                assert_eq!(runtime.state(ids[selected]), Ok(ApplicationState::Failed));
                assert_eq!(runtime.state(ids[peer]), Ok(ApplicationState::Running));
                assert_eq!(output.get(), None);
            }
        }
    }
}
