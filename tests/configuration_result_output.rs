//! Public-only configuration activation with retained result presentation.
//!
//! The host owns one result, fixed line, accepted-byte cursor and writer.
//! Explicit later turns resume the suffix; acceptance does not prove delivery.

use std::cell::Cell;
use std::collections::VecDeque;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::io::{self, Cursor, Write};

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, ConfigurationError, ConfigurationTable, DeliveryStatus, Message,
    MessageDispatchOutcome, MessagingApplication, MessagingRuntime, Runtime,
    RuntimeConfigurationError, RuntimeInboxConfig,
};

const LINE_CAPACITY: usize = 192;
type MissionRuntime = MessagingRuntime<Node, (), 2, ValidationError, 1>;
type ResultLine = Cursor<[u8; LINE_CAPACITY]>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Controller,
    Peer,
}

// No Copy or Clone: requests and typed results move between their sole slots.
#[derive(Debug, Eq, PartialEq)]
struct Request {
    correlation: u8,
    candidate: [u8; 1],
}

#[derive(Debug, Eq, PartialEq)]
struct ActivationResult {
    correlation: u8,
    outcome: Result<u64, RuntimeConfigurationError<ValidationError>>,
}

#[derive(Debug, Eq, PartialEq)]
struct ValidationError {
    // Fixed owned context makes retained allocation identity observable.
    rejected: Box<[u8; 1]>,
}

#[derive(Debug, Eq, PartialEq)]
enum CallbackError {
    UnexpectedRole,
    InvalidFrame,
    RequestOccupied,
    MissingConfiguration,
}

struct Node {
    role: Role,
    request: Cell<Option<Request>>,
    observation: Option<(u64, u8)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ControllerTurn {
    RequestOccupied,
    ResultOccupied,
    Dispatched(MessageDispatchOutcome),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ActivationTurn {
    Idle,
    ResultOccupied,
    RequesterNotRunning(ApplicationState),
    Completed,
}

#[derive(Debug, Eq, PartialEq)]
enum OutputTurn {
    Idle,
    Pending { remaining: usize },
    Accepted(ActivationResult),
}

#[derive(Debug)]
enum OutputError {
    Render(io::Error),
    Write(io::Error),
}

struct ResultOutput<W> {
    writer: W,
    pending: Option<ActivationResult>,
    line: ResultLine,
    accepted: usize,
}

struct Mission<W> {
    runtime: MissionRuntime,
    controller: ApplicationId,
    peer: ApplicationId,
    output: ResultOutput<W>,
}

impl Node {
    fn new(role: Role) -> Self {
        Self {
            role,
            request: Cell::new(None),
            observation: None,
        }
    }

    fn has_request(&self) -> bool {
        let request = self.request.take();
        let occupied = request.is_some();
        self.request.set(request);
        occupied
    }
}

impl Application for Node {
    type StartError = Infallible;
    type WorkError = CallbackError;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        let view = context
            .configuration()
            .ok_or(CallbackError::MissingConfiguration)?;
        let [value] = view.bytes() else {
            return Err(CallbackError::InvalidFrame);
        };
        self.observation = Some((view.revision(), *value));
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<(), 2> for Node {
    type MessageError = CallbackError;

    fn handle_message(
        &mut self,
        message: &Message<(), 2>,
        _context: &mut ApplicationMessageContext<'_, (), 2>,
    ) -> Result<(), Self::MessageError> {
        if self.role != Role::Controller {
            return Err(CallbackError::UnexpectedRole);
        }
        let [correlation, value] = message.payload() else {
            return Err(CallbackError::InvalidFrame);
        };
        let pending = self.request.get_mut();
        if pending.is_some() {
            return Err(CallbackError::RequestOccupied);
        }
        *pending = Some(Request {
            correlation: *correlation,
            candidate: [*value],
        });
        Ok(())
    }
}

impl<W: Write> Mission<W> {
    fn new(writer: W) -> Result<Self, Box<dyn Error>> {
        let table = ConfigurationTable::new(&[40], validate)?;
        let mut runtime = Runtime::with_configuration(2, table)?;
        let controller = runtime.register(Node::new(Role::Controller))?;
        let peer = runtime.register(Node::new(Role::Peer))?;
        let inboxes = [
            RuntimeInboxConfig::new(2, &[()]),
            RuntimeInboxConfig::new(1, &[]),
        ];
        let mut runtime = MessagingRuntime::new(runtime, &inboxes)?;
        runtime.start(controller)?;
        runtime.start(peer)?;
        Ok(Self {
            runtime,
            controller,
            peer,
            output: ResultOutput::new(writer),
        })
    }

    fn enqueue(&mut self, correlation: u8, value: u8) -> Result<DeliveryStatus, Box<dyn Error>> {
        let message = Message::try_new((), &[correlation, value])?;
        Ok(self.runtime.publish_to(self.controller, &message)?)
    }

    fn controller_turn(&mut self) -> Result<ControllerTurn, Box<dyn Error>> {
        if self.output.pending.is_some() {
            return Ok(ControllerTurn::ResultOccupied);
        }
        if self.runtime.application(self.controller)?.has_request() {
            return Ok(ControllerTurn::RequestOccupied);
        }
        Ok(ControllerTurn::Dispatched(
            self.runtime.dispatch_one(self.controller)?,
        ))
    }

    fn activation_turn(&mut self) -> Result<ActivationTurn, Box<dyn Error>> {
        if self.output.pending.is_some() {
            return Ok(ActivationTurn::ResultOccupied);
        }
        let state = self.runtime.state(self.controller)?;
        if state != ApplicationState::Running {
            return Ok(ActivationTurn::RequesterNotRunning(state));
        }
        let Some(request) = self.runtime.application(self.controller)?.request.take() else {
            return Ok(ActivationTurn::Idle);
        };
        let outcome = self.runtime.replace_configuration(&request.candidate);
        self.output.pending = Some(ActivationResult {
            correlation: request.correlation,
            outcome,
        });
        Ok(ActivationTurn::Completed)
    }

    fn peer_turn(&mut self) -> Result<(u64, u8), Box<dyn Error>> {
        self.runtime.work(self.peer)?;
        self.runtime
            .application(self.peer)?
            .observation
            .ok_or_else(|| io::Error::other("peer left no configuration observation").into())
    }
}

impl<W: Write> ResultOutput<W> {
    fn new(writer: W) -> Self {
        Self {
            writer,
            pending: None,
            line: Cursor::new([0; LINE_CAPACITY]),
            accepted: 0,
        }
    }

    // A failed call cannot consume the result or advance the accepted prefix.
    fn turn(&mut self) -> Result<OutputTurn, OutputError> {
        let Some(result) = self.pending.as_ref() else {
            return Ok(OutputTurn::Idle);
        };
        if self.line.position() == 0 {
            self.line = render_result(result)?;
        }
        let length = self.line.position() as usize;
        let suffix = &self.line.get_ref()[self.accepted..length];
        let written = self.writer.write(suffix).map_err(OutputError::Write)?;
        if written == 0 {
            return Err(OutputError::Write(io::ErrorKind::WriteZero.into()));
        }
        if written > suffix.len() {
            return Err(OutputError::Write(io::ErrorKind::InvalidData.into()));
        }
        self.accepted += written;
        if self.accepted < length {
            return Ok(OutputTurn::Pending {
                remaining: length - self.accepted,
            });
        }
        // The pending result cannot disappear between the borrow and this take.
        let result = self
            .pending
            .take()
            .expect("the serial output turn owns its result");
        self.line.set_position(0);
        self.accepted = 0;
        Ok(OutputTurn::Accepted(result))
    }

    fn flush(&mut self) -> io::Result<()> {
        // Flush is independent: an error cannot restore an accepted result.
        self.writer.flush()
    }
}

fn render_result(result: &ActivationResult) -> Result<ResultLine, OutputError> {
    let mut line = Cursor::new([0; LINE_CAPACITY]);
    match &result.outcome {
        Ok(revision) => writeln!(line, "result {}: revision={revision}", result.correlation),
        Err(error) => writeln!(line, "result {}: {error}", result.correlation),
    }
    .map_err(OutputError::Render)?;
    Ok(line)
}

fn validate(bytes: &[u8]) -> Result<(), ValidationError> {
    // The one-byte table bound and fixed candidate shape precede validation.
    if matches!(bytes, [0..=100]) {
        return Ok(());
    }
    Err(ValidationError {
        rejected: Box::new([bytes.first().copied().unwrap_or(255)]),
    })
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "percent {} exceeds 100", self.rejected[0])
    }
}

impl Error for ValidationError {}

impl fmt::Display for CallbackError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "configuration consumer callback failed: {self:?}"
        )
    }
}

impl Error for CallbackError {}

impl fmt::Display for OutputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(error) => write!(formatter, "result rendering failed: {error}"),
            Self::Write(error) => write!(formatter, "result writing failed: {error}"),
        }
    }
}

impl Error for OutputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Render(error) | Self::Write(error) => Some(error),
        }
    }
}

// The scripted writer and its growable observations are test infrastructure.
enum WriteStep {
    Accept(usize),
    Reject(io::Error),
    InvalidCount,
}

struct ScriptedWriter {
    steps: VecDeque<WriteStep>,
    offers: Vec<Vec<u8>>,
    accepted: Vec<u8>,
    flush_error: Option<io::Error>,
    flushes: usize,
}

impl ScriptedWriter {
    fn new(steps: impl IntoIterator<Item = WriteStep>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            offers: Vec::new(),
            accepted: Vec::new(),
            flush_error: None,
            flushes: 0,
        }
    }
}

impl Write for ScriptedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.offers.push(bytes.to_vec());
        match self.steps.pop_front().expect("every write is scripted") {
            WriteStep::Accept(limit) => {
                let count = limit.min(bytes.len());
                self.accepted.extend_from_slice(&bytes[..count]);
                Ok(count)
            }
            WriteStep::Reject(error) => Err(error),
            WriteStep::InvalidCount => Ok(bytes.len() + 1),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        match self.flush_error.take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

#[derive(Debug)]
struct IoFault(Box<u8>);

impl fmt::Display for IoFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "owned I/O fault {}", self.0)
    }
}

impl Error for IoFault {}

fn owned_io_error(kind: io::ErrorKind) -> (io::Error, *const u8) {
    let fault = IoFault(Box::new(19));
    let identity = fault.0.as_ref() as *const u8;
    (io::Error::new(kind, fault), identity)
}

fn activate(mission: &mut Mission<ScriptedWriter>, correlation: u8, value: u8) {
    assert_eq!(
        mission.enqueue(correlation, value).unwrap(),
        DeliveryStatus::Delivered
    );
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::Dispatched(MessageDispatchOutcome::Dispatched)
    );
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::Completed
    );
}

fn accepted(output: &mut ResultOutput<ScriptedWriter>) -> ActivationResult {
    let OutputTurn::Accepted(result) = output.turn().unwrap() else {
        panic!("the scripted writer should accept the complete suffix");
    };
    result
}

fn rejection_identity(result: &ActivationResult) -> *const u8 {
    let Err(RuntimeConfigurationError::Table(ConfigurationError::Rejected(error))) =
        &result.outcome
    else {
        panic!("expected the owned semantic rejection");
    };
    error.rejected.as_ref().as_ptr()
}

#[test]
fn deferred_output_gates_requests_preserves_fifo_and_allows_peer_progress() {
    let writer = ScriptedWriter::new([
        WriteStep::Accept(5),
        WriteStep::Accept(usize::MAX),
        WriteStep::Accept(usize::MAX),
    ]);
    let mut mission = Mission::new(writer).unwrap();
    assert_eq!(mission.enqueue(7, 75).unwrap(), DeliveryStatus::Delivered);
    assert_eq!(mission.enqueue(8, 20).unwrap(), DeliveryStatus::Delivered);
    mission.controller_turn().unwrap();
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::RequestOccupied
    );
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::Completed
    );
    assert_eq!(
        mission.output.turn().unwrap(),
        OutputTurn::Pending { remaining: 16 }
    );
    for _ in 0..3 {
        assert_eq!(
            mission.controller_turn().unwrap(),
            ControllerTurn::ResultOccupied
        );
        assert_eq!(
            mission.activation_turn().unwrap(),
            ActivationTurn::ResultOccupied
        );
        assert_eq!(mission.peer_turn().unwrap(), (2, 75));
    }
    assert_eq!(mission.output.writer.offers.len(), 1);
    assert_eq!(
        accepted(&mut mission.output),
        ActivationResult {
            correlation: 7,
            outcome: Ok(2)
        }
    );
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::Dispatched(MessageDispatchOutcome::Dispatched)
    );
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::Completed
    );
    assert_eq!(
        accepted(&mut mission.output),
        ActivationResult {
            correlation: 8,
            outcome: Ok(3)
        }
    );
    assert_eq!(mission.peer_turn().unwrap(), (3, 20));
    assert_eq!(
        mission.output.writer.accepted,
        b"result 7: revision=2\nresult 8: revision=3\n"
    );
}

#[test]
fn interrupted_and_would_block_return_original_errors_without_retry() {
    for kind in [io::ErrorKind::Interrupted, io::ErrorKind::WouldBlock] {
        let (error, identity) = owned_io_error(kind);
        let writer = ScriptedWriter::new([
            WriteStep::Accept(4),
            WriteStep::Reject(error),
            WriteStep::Accept(usize::MAX),
        ]);
        let mut mission = Mission::new(writer).unwrap();
        activate(&mut mission, 9, 60);
        assert!(matches!(
            mission.output.turn().unwrap(),
            OutputTurn::Pending { .. }
        ));
        let line = *mission.output.line.get_ref();
        let error = mission.output.turn().unwrap_err();
        let source = error.source().unwrap().downcast_ref::<io::Error>().unwrap();
        assert_eq!(source.kind(), kind);
        let fault = source.get_ref().unwrap().downcast_ref::<IoFault>().unwrap();
        assert_eq!(fault.0.as_ref() as *const u8, identity);
        assert_eq!(mission.output.writer.offers.len(), 2);
        assert_eq!(mission.output.accepted, 4);
        assert_eq!(*mission.output.line.get_ref(), line);
        assert_eq!(
            mission.output.pending.as_ref().unwrap(),
            &ActivationResult {
                correlation: 9,
                outcome: Ok(2)
            }
        );
        assert_eq!(
            accepted(&mut mission.output),
            ActivationResult {
                correlation: 9,
                outcome: Ok(2)
            }
        );
        assert_eq!(
            mission.output.writer.offers[1],
            mission.output.writer.offers[2]
        );
        assert_eq!(mission.output.writer.accepted, b"result 9: revision=2\n");
        assert_eq!(mission.output.turn().unwrap(), OutputTurn::Idle);
        assert_eq!(mission.output.writer.offers.len(), 3);
    }
}

#[test]
fn zero_and_invalid_counts_retain_the_prior_prefix_and_result() {
    let writer = ScriptedWriter::new([
        WriteStep::Accept(3),
        WriteStep::Accept(0),
        WriteStep::InvalidCount,
        WriteStep::Accept(usize::MAX),
    ]);
    let mut mission = Mission::new(writer).unwrap();
    activate(&mut mission, 10, 65);
    assert!(matches!(
        mission.output.turn().unwrap(),
        OutputTurn::Pending { .. }
    ));
    let line = *mission.output.line.get_ref();
    for (index, kind) in [io::ErrorKind::WriteZero, io::ErrorKind::InvalidData]
        .into_iter()
        .enumerate()
    {
        let OutputError::Write(error) = mission.output.turn().unwrap_err() else {
            panic!("expected a writer count error");
        };
        assert_eq!(error.kind(), kind);
        assert_eq!(mission.output.accepted, 3);
        assert_eq!(*mission.output.line.get_ref(), line);
        assert_eq!(mission.output.pending.as_ref().unwrap().correlation, 10);
        assert_eq!(mission.output.writer.offers.len(), index + 2);
    }
    assert_eq!(
        accepted(&mut mission.output),
        ActivationResult {
            correlation: 10,
            outcome: Ok(2)
        }
    );
    assert_eq!(mission.output.writer.accepted, b"result 10: revision=2\n");
    assert_eq!(
        mission.output.writer.offers[1],
        mission.output.writer.offers[2]
    );
    assert_eq!(
        mission.output.writer.offers[2],
        mission.output.writer.offers[3]
    );
    assert_eq!(mission.output.line.position(), 0);
    assert_eq!(mission.output.accepted, 0);
}

#[test]
fn semantic_rejection_keeps_exact_owned_context_and_configuration_lineage() {
    let (error, _) = owned_io_error(io::ErrorKind::BrokenPipe);
    let writer = ScriptedWriter::new([
        WriteStep::Accept(usize::MAX),
        WriteStep::Accept(8),
        WriteStep::Reject(error),
        WriteStep::Accept(usize::MAX),
        WriteStep::Accept(usize::MAX),
    ]);
    let mut mission = Mission::new(writer).unwrap();
    activate(&mut mission, 1, 70);
    assert_eq!(accepted(&mut mission.output).outcome, Ok(2));
    activate(&mut mission, 2, 101);
    let identity = rejection_identity(mission.output.pending.as_ref().unwrap());
    assert!(matches!(
        mission.output.turn().unwrap(),
        OutputTurn::Pending { .. }
    ));
    assert!(matches!(mission.output.turn(), Err(OutputError::Write(_))));
    assert_eq!(
        rejection_identity(mission.output.pending.as_ref().unwrap()),
        identity
    );
    assert_eq!(mission.peer_turn().unwrap(), (2, 70));
    assert_eq!(
        mission.runtime.state(mission.controller).unwrap(),
        ApplicationState::Running
    );
    let result = accepted(&mut mission.output);
    assert_eq!(result.correlation, 2);
    assert_eq!(rejection_identity(&result), identity);
    assert_eq!(
        result.outcome,
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::Rejected(ValidationError {
                rejected: Box::new([101])
            })
        ))
    );
    assert_eq!(mission.runtime.rollback_configuration().unwrap(), 1);
    assert_eq!(mission.peer_turn().unwrap(), (1, 40));
    activate(&mut mission, 3, 25);
    assert_eq!(accepted(&mut mission.output).outcome, Ok(3));
    assert_eq!(
        mission.output.writer.accepted,
        concat!(
            "result 1: revision=2\n",
            "result 2: configuration validation rejected: percent 101 exceeds 100\n",
            "result 3: revision=3\n"
        )
        .as_bytes()
    );
}

#[test]
fn occupied_result_gate_precedes_taking_a_staged_request() {
    let writer =
        ScriptedWriter::new([WriteStep::Accept(usize::MAX), WriteStep::Accept(usize::MAX)]);
    let mut mission = Mission::new(writer).unwrap();
    activate(&mut mission, 4, 55);
    // Exercise the defensive gate with both bounded slots occupied. Ordinary
    // Gated dispatch cannot create this pair; shared application effects can.
    mission
        .runtime
        .application(mission.controller)
        .unwrap()
        .request
        .set(Some(Request {
            correlation: 5,
            candidate: [90],
        }));
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::ResultOccupied
    );
    assert!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .has_request()
    );
    assert_eq!(mission.peer_turn().unwrap(), (2, 55));
    assert_eq!(accepted(&mut mission.output).correlation, 4);
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::Completed
    );
    assert_eq!(
        accepted(&mut mission.output),
        ActivationResult {
            correlation: 5,
            outcome: Ok(3)
        }
    );
    assert_eq!(mission.peer_turn().unwrap(), (3, 90));
}

#[test]
fn stopped_requester_retains_request_until_explicit_restart_and_activation() {
    let writer = ScriptedWriter::new([WriteStep::Accept(usize::MAX)]);
    let mut mission = Mission::new(writer).unwrap();
    assert_eq!(mission.enqueue(6, 80).unwrap(), DeliveryStatus::Delivered);
    mission.controller_turn().unwrap();
    mission.runtime.stop(mission.controller).unwrap();
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::RequesterNotRunning(ApplicationState::Stopped)
    );
    assert!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .has_request()
    );
    assert_eq!(mission.peer_turn().unwrap(), (1, 40));
    assert_eq!(mission.output.turn().unwrap(), OutputTurn::Idle);
    assert!(mission.output.writer.offers.is_empty());
    mission.runtime.restart(mission.controller).unwrap();
    assert_eq!(
        mission.activation_turn().unwrap(),
        ActivationTurn::Completed
    );
    assert_eq!(
        accepted(&mut mission.output),
        ActivationResult {
            correlation: 6,
            outcome: Ok(2)
        }
    );
    assert_eq!(mission.peer_turn().unwrap(), (2, 80));
}

#[test]
fn flush_failure_is_separate_and_does_not_restore_an_accepted_result() {
    let (error, identity) = owned_io_error(io::ErrorKind::BrokenPipe);
    let mut writer = ScriptedWriter::new([WriteStep::Accept(usize::MAX)]);
    writer.flush_error = Some(error);
    let mut mission = Mission::new(writer).unwrap();
    activate(&mut mission, 255, 100);
    assert_eq!(
        accepted(&mut mission.output),
        ActivationResult {
            correlation: 255,
            outcome: Ok(2)
        }
    );
    assert_eq!(mission.output.writer.flushes, 0);
    let error = mission.output.flush().unwrap_err();
    let fault = error.get_ref().unwrap().downcast_ref::<IoFault>().unwrap();
    assert_eq!(fault.0.as_ref() as *const u8, identity);
    assert!(mission.output.pending.is_none());
    assert_eq!(mission.output.turn().unwrap(), OutputTurn::Idle);
    assert_eq!(mission.output.writer.offers.len(), 1);
    assert_eq!(mission.output.writer.flushes, 1);
    assert_eq!(mission.peer_turn().unwrap(), (2, 100));
    assert_eq!(mission.activation_turn().unwrap(), ActivationTurn::Idle);
    mission.output.flush().unwrap();
    assert_eq!(mission.output.writer.flushes, 2);
}
