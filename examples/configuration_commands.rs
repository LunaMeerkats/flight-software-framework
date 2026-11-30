//! Command requests staged for an explicit host configuration activation turn.
//!
//! One application request and one host result bound this serial policy.
//! Enqueue, callback success, activation and later observations stay separate.

#![forbid(unsafe_code)]

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::io::{self, Write};

use rust_flight_framework::{
    Application, ApplicationConfigurationView, ApplicationId, ApplicationMessageContext,
    ApplicationState, ApplicationWorkContext, ConfigurationTable, DeliveryStatus, Message,
    MessageDispatchOutcome, MessagingApplication, MessagingRuntime, Runtime,
    RuntimeConfigurationError, RuntimeInboxConfig,
};

const MAX_MESSAGE_BYTES: usize = 4;
const CONFIGURATION_BYTES: usize = 2;

type MissionRuntime = MessagingRuntime<
    MissionApplication,
    Topic,
    MAX_MESSAGE_BYTES,
    ValidationError,
    CONFIGURATION_BYTES,
>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Topic {
    Configure,
    Observe,
}

#[derive(Debug, Eq, PartialEq)]
enum ValidationError {
    Length(usize),
    Version(u8),
    Percent(u8),
}

#[derive(Debug, Eq, PartialEq)]
enum ObservationError {
    MissingConfiguration,
    InvalidConfiguration(ValidationError),
}

#[derive(Debug, Eq, PartialEq)]
enum MessageError {
    FrameLength { topic: Topic, actual: usize },
    RequestOccupied,
    UnexpectedTopic(Topic),
    Observation(ObservationError),
}

// Neither request nor result is Copy or Clone. Each take moves ownership.
#[derive(Debug, Eq, PartialEq)]
struct Request {
    correlation: u8,
    candidate: [u8; CONFIGURATION_BYTES],
}

#[derive(Debug, Eq, PartialEq)]
struct ActivationResult {
    correlation: u8,
    outcome: Result<u64, RuntimeConfigurationError<ValidationError>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Observation {
    revision: u64,
    percent: u8,
}

#[derive(Default)]
struct Observations {
    work: Option<Observation>,
    message: Option<Observation>,
}

#[derive(Default)]
struct Controller {
    request: Cell<Option<Request>>,
    observations: Observations,
}

enum MissionApplication {
    Controller(Controller),
    Peer(Observations),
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

struct Mission {
    runtime: MissionRuntime,
    controller: ApplicationId,
    peer: ApplicationId,
    result: Option<ActivationResult>,
}

impl Application for MissionApplication {
    type StartError = Infallible;
    type WorkError = ObservationError;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.observations_mut().work = Some(observe(context.configuration())?);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<Topic, MAX_MESSAGE_BYTES> for MissionApplication {
    type MessageError = MessageError;

    fn handle_message(
        &mut self,
        message: &Message<Topic, MAX_MESSAGE_BYTES>,
        context: &mut ApplicationMessageContext<'_, Topic, MAX_MESSAGE_BYTES>,
    ) -> Result<(), Self::MessageError> {
        let observation = observe(context.configuration()).map_err(MessageError::Observation)?;
        match (self, *message.topic()) {
            (Self::Controller(controller), Topic::Configure) => {
                controller.stage(message.payload())?;
                controller.observations.message = Some(observation);
            }
            (application, Topic::Observe) => {
                if !message.payload().is_empty() {
                    return Err(MessageError::FrameLength {
                        topic: Topic::Observe,
                        actual: message.payload().len(),
                    });
                }
                application.observations_mut().message = Some(observation);
            }
            (Self::Peer(_), topic) => return Err(MessageError::UnexpectedTopic(topic)),
        }
        Ok(())
    }
}

impl Controller {
    fn has_request(&self) -> bool {
        // Request is not Copy; inspect through an immediate take/restore.
        let request = self.request.take();
        let occupied = request.is_some();
        self.request.set(request);
        occupied
    }

    fn take_request(&self) -> Option<Request> {
        self.request.take()
    }

    fn stage(&mut self, bytes: &[u8]) -> Result<(), MessageError> {
        let request = decode_request(bytes)?;
        let pending = self.request.get_mut();
        if pending.is_some() {
            return Err(MessageError::RequestOccupied);
        }
        *pending = Some(request);
        Ok(())
    }
}

impl MissionApplication {
    fn observations(&self) -> &Observations {
        match self {
            Self::Controller(controller) => &controller.observations,
            Self::Peer(observations) => observations,
        }
    }

    fn observations_mut(&mut self) -> &mut Observations {
        match self {
            Self::Controller(controller) => &mut controller.observations,
            Self::Peer(observations) => observations,
        }
    }
}

impl Mission {
    fn new() -> Result<Self, Box<dyn Error>> {
        let table = ConfigurationTable::new(&[1, 40], validate)?;
        let mut runtime = Runtime::with_configuration(2, table)?;
        let controller = runtime.register(MissionApplication::Controller(Controller::default()))?;
        let peer = runtime.register(MissionApplication::Peer(Observations::default()))?;
        let inboxes = [
            RuntimeInboxConfig::new(2, &[Topic::Configure, Topic::Observe]),
            RuntimeInboxConfig::new(2, &[Topic::Observe]),
        ];
        let mut runtime = MessagingRuntime::new(runtime, &inboxes)?;
        runtime.start(controller)?;
        runtime.start(peer)?;
        Ok(Self {
            runtime,
            controller,
            peer,
            result: None,
        })
    }

    fn controller(&self) -> Result<&Controller, Box<dyn Error>> {
        match self.runtime.application(self.controller)? {
            MissionApplication::Controller(controller) => Ok(controller),
            MissionApplication::Peer(_) => Err(io::Error::other("controller role missing").into()),
        }
    }

    fn controller_turn(&mut self) -> Result<ControllerTurn, Box<dyn Error>> {
        if self.result.is_some() {
            return Ok(ControllerTurn::ResultOccupied);
        }
        if self.controller()?.has_request() {
            return Ok(ControllerTurn::RequestOccupied);
        }
        Ok(ControllerTurn::Dispatched(
            self.runtime.dispatch_one(self.controller)?,
        ))
    }

    fn activation_turn(&mut self) -> Result<ActivationTurn, Box<dyn Error>> {
        if self.result.is_some() {
            return Ok(ActivationTurn::ResultOccupied);
        }
        let state = self.runtime.state(self.controller)?;
        if state != ApplicationState::Running {
            return Ok(ActivationTurn::RequesterNotRunning(state));
        }
        // End the shared application borrow before exclusive replacement.
        let Some(request) = self.controller()?.take_request() else {
            return Ok(ActivationTurn::Idle);
        };
        let outcome = self.runtime.replace_configuration(&request.candidate);
        self.result = Some(ActivationResult {
            correlation: request.correlation,
            outcome,
        });
        Ok(ActivationTurn::Completed)
    }

    fn take_result(&mut self) -> Option<ActivationResult> {
        self.result.take()
    }

    fn enqueue(&mut self, correlation: u8, candidate: [u8; 2]) -> Result<(), Box<dyn Error>> {
        let message =
            Message::try_new(Topic::Configure, &[correlation, candidate[0], candidate[1]])?;
        require_delivery(self.runtime.publish_to(self.controller, &message)?)
    }

    fn peer_turn(&mut self) -> Result<Observation, Box<dyn Error>> {
        let message = Message::try_new(Topic::Observe, &[])?;
        require_delivery(self.runtime.publish_to(self.peer, &message)?)?;
        self.runtime.dispatch_one(self.peer)?;
        self.runtime.work(self.peer)?;
        self.runtime
            .application(self.peer)?
            .observations()
            .work
            .ok_or_else(|| io::Error::other("peer work left no observation").into())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    demonstration(&mut io::stdout().lock())
}

fn demonstration(writer: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let mut mission = Mission::new()?;
    writeln!(
        writer,
        "Experimental host configuration; local activation only."
    )?;
    write_peer(writer, "initial", &mut mission)?;
    mission.enqueue(7, [1, 75])?;
    writeln!(writer, "command: {:?}", mission.controller_turn()?)?;
    write_peer(writer, "staged", &mut mission)?;
    writeln!(
        writer,
        "dispatch while staged: {:?}",
        mission.controller_turn()?
    )?;
    writeln!(writer, "activate: {:?}", mission.activation_turn()?)?;
    write_peer(writer, "accepted", &mut mission)?;
    writeln!(
        writer,
        "dispatch before result take: {:?}",
        mission.controller_turn()?
    )?;
    write_result(writer, &mut mission)?;
    mission.enqueue(8, [1, 101])?;
    mission.controller_turn()?;
    mission.activation_turn()?;
    write_result(writer, &mut mission)?;
    writeln!(
        writer,
        "rollback: revision={}",
        mission.runtime.rollback_configuration()?
    )?;
    write_peer(writer, "rolled back", &mut mission)?;
    mission.enqueue(7, [1, 20])?;
    mission.controller_turn()?;
    mission.activation_turn()?;
    write_result(writer, &mut mission)?;
    write_peer(writer, "fresh", &mut mission)?;
    writeln!(writer, "idle activation: {:?}", mission.activation_turn()?)?;
    mission.runtime.stop(mission.controller)?;
    mission.runtime.stop(mission.peer)?;
    writeln!(writer, "shutdown: controller=Stopped peer=Stopped")?;
    Ok(())
}

fn write_peer(
    writer: &mut impl Write,
    label: &str,
    mission: &mut Mission,
) -> Result<(), Box<dyn Error>> {
    let observation = mission.peer_turn()?;
    writeln!(
        writer,
        "{label}: revision={} percent={}",
        observation.revision, observation.percent
    )?;
    Ok(())
}

fn write_result(writer: &mut impl Write, mission: &mut Mission) -> Result<(), Box<dyn Error>> {
    let result = mission
        .take_result()
        .ok_or_else(|| io::Error::other("activation left no result"))?;
    match result.outcome {
        Ok(revision) => writeln!(writer, "result {}: revision={revision}", result.correlation)?,
        Err(error) => writeln!(writer, "result {}: {error}", result.correlation)?,
    }
    Ok(())
}

fn require_delivery(status: DeliveryStatus) -> Result<(), Box<dyn Error>> {
    if status != DeliveryStatus::Delivered {
        return Err(io::Error::other(format!("request was not enqueued: {status:?}")).into());
    }
    Ok(())
}

fn decode_request(bytes: &[u8]) -> Result<Request, MessageError> {
    let [correlation, schema, percent] = bytes else {
        return Err(MessageError::FrameLength {
            topic: Topic::Configure,
            actual: bytes.len(),
        });
    };
    Ok(Request {
        correlation: *correlation,
        candidate: [*schema, *percent],
    })
}

fn decode_configuration(bytes: &[u8]) -> Result<u8, ValidationError> {
    let [schema, percent] = bytes else {
        return Err(ValidationError::Length(bytes.len()));
    };
    if *schema != 1 {
        return Err(ValidationError::Version(*schema));
    }
    if *percent > 100 {
        return Err(ValidationError::Percent(*percent));
    }
    Ok(*percent)
}

fn validate(bytes: &[u8]) -> Result<(), ValidationError> {
    decode_configuration(bytes).map(|_| ())
}

fn observe(
    view: Option<ApplicationConfigurationView<'_>>,
) -> Result<Observation, ObservationError> {
    let view = view.ok_or(ObservationError::MissingConfiguration)?;
    let percent =
        decode_configuration(view.bytes()).map_err(ObservationError::InvalidConfiguration)?;
    Ok(Observation {
        revision: view.revision(),
        percent,
    })
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length(actual) => {
                write!(formatter, "configuration length {actual}; expected two")
            }
            Self::Version(actual) => write!(formatter, "schema {actual}; expected 1"),
            Self::Percent(actual) => write!(formatter, "percent {actual} exceeds 100"),
        }
    }
}

impl Error for ValidationError {}

impl fmt::Display for ObservationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingConfiguration => formatter.write_str("configuration is absent"),
            Self::InvalidConfiguration(error) => error.fmt(formatter),
        }
    }
}

impl Error for ObservationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MissingConfiguration => None,
            Self::InvalidConfiguration(error) => Some(error),
        }
    }
}

impl fmt::Display for MessageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "configuration command callback failed: {self:?}")
    }
}

impl Error for MessageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Observation(error) => Some(error),
            Self::FrameLength { .. } | Self::RequestOccupied | Self::UnexpectedTopic(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_flight_framework::{
        ConfigurationError, MessageDispatchError, MessagingOperationError,
    };

    type DispatchError = MessagingOperationError<MessageDispatchError<MessageError>>;

    fn expected(revision: u64, percent: u8) -> Observation {
        Observation { revision, percent }
    }

    fn assert_peer(mission: &mut Mission, revision: u64, percent: u8) {
        assert_eq!(mission.peer_turn().unwrap(), expected(revision, percent));
        let observations = mission
            .runtime
            .application(mission.peer)
            .unwrap()
            .observations();
        assert_eq!(observations.message, Some(expected(revision, percent)));
        assert_eq!(observations.work, Some(expected(revision, percent)));
    }

    fn activate(mission: &mut Mission, correlation: u8, candidate: [u8; 2]) -> ActivationResult {
        mission.enqueue(correlation, candidate).unwrap();
        assert_eq!(
            mission.controller_turn().unwrap(),
            ControllerTurn::Dispatched(MessageDispatchOutcome::Dispatched)
        );
        assert_eq!(
            mission.activation_turn().unwrap(),
            ActivationTurn::Completed
        );
        mission.take_result().unwrap()
    }

    fn accepted(correlation: u8, revision: u64) -> ActivationResult {
        ActivationResult {
            correlation,
            outcome: Ok(revision),
        }
    }

    fn assert_failed_dispatch(
        error: &DispatchError,
        controller: ApplicationId,
        source: MessageError,
    ) {
        assert_eq!(error.discarded_deliveries(), 1);
        assert_eq!(
            error.operation_error(),
            &MessageDispatchError::Application {
                application_id: controller,
                source,
            }
        );
    }

    #[test]
    fn request_dispatch_and_activation_are_separate_from_current_observations() {
        let mut mission = Mission::new().unwrap();
        mission.runtime.work(mission.controller).unwrap();
        mission.enqueue(7, [1, 75]).unwrap();
        assert_peer(&mut mission, 1, 40);
        assert!(mission.controller().unwrap().observations.message.is_none());
        mission.controller_turn().unwrap();
        assert!(mission.controller().unwrap().has_request());
        assert!(mission.result.is_none());
        let observed = &mission.controller().unwrap().observations;
        assert_eq!(observed.message, Some(expected(1, 40)));
        assert_eq!(observed.work, Some(expected(1, 40)));
        assert_peer(&mut mission, 1, 40);
        assert_eq!(
            mission.activation_turn().unwrap(),
            ActivationTurn::Completed
        );
        assert_eq!(mission.result.as_ref(), Some(&accepted(7, 2)));
        assert!(!mission.controller().unwrap().has_request());
        let observed = &mission.controller().unwrap().observations;
        assert_eq!(observed.message, Some(expected(1, 40)));
        assert_eq!(observed.work, Some(expected(1, 40)));
        assert_peer(&mut mission, 2, 75);
        mission.runtime.work(mission.controller).unwrap();
        assert_eq!(
            mission.controller().unwrap().observations.work,
            Some(expected(2, 75))
        );
        assert_eq!(mission.take_result(), Some(accepted(7, 2)));
        mission.enqueue(8, [1, 20]).unwrap();
        mission.controller_turn().unwrap();
        assert_eq!(
            mission.controller().unwrap().observations.message,
            Some(expected(2, 75))
        );
        assert_peer(&mut mission, 2, 75);
    }

    #[test]
    fn request_and_result_gates_preserve_command_fifo_and_peer_progress() {
        let mut mission = Mission::new().unwrap();
        mission.enqueue(7, [1, 75]).unwrap();
        mission.enqueue(8, [1, 20]).unwrap();
        mission.controller_turn().unwrap();
        for _ in 0..2 {
            assert_eq!(
                mission.controller_turn().unwrap(),
                ControllerTurn::RequestOccupied
            );
            assert_eq!(mission.runtime.pending(mission.controller), Ok(1));
            assert_peer(&mut mission, 1, 40);
        }
        mission.activation_turn().unwrap();
        for _ in 0..2 {
            assert_eq!(
                mission.controller_turn().unwrap(),
                ControllerTurn::ResultOccupied
            );
            assert_eq!(
                mission.activation_turn().unwrap(),
                ActivationTurn::ResultOccupied
            );
            assert_eq!(mission.runtime.pending(mission.controller), Ok(1));
            assert_peer(&mut mission, 2, 75);
        }
        assert_eq!(mission.take_result(), Some(accepted(7, 2)));
        assert_eq!(mission.take_result(), None);
        mission.controller_turn().unwrap();
        assert_eq!(mission.runtime.pending(mission.controller), Ok(0));
        mission.activation_turn().unwrap();
        assert_eq!(mission.take_result(), Some(accepted(8, 3)));
        assert_peer(&mut mission, 3, 20);
    }

    #[test]
    fn full_result_slot_preserves_a_request_staged_by_direct_dispatch() {
        let mut mission = Mission::new().unwrap();
        mission.enqueue(7, [1, 75]).unwrap();
        mission.controller_turn().unwrap();
        mission.activation_turn().unwrap();
        mission.enqueue(8, [1, 25]).unwrap();
        mission.runtime.dispatch_one(mission.controller).unwrap();
        for _ in 0..2 {
            assert_eq!(
                mission.controller_turn().unwrap(),
                ControllerTurn::ResultOccupied
            );
            assert_eq!(
                mission.activation_turn().unwrap(),
                ActivationTurn::ResultOccupied
            );
            assert!(mission.controller().unwrap().has_request());
            assert_eq!(mission.result.as_ref(), Some(&accepted(7, 2)));
            assert_peer(&mut mission, 2, 75);
        }
        assert_eq!(mission.take_result(), Some(accepted(7, 2)));
        assert_eq!(
            mission.activation_turn().unwrap(),
            ActivationTurn::Completed
        );
        assert_eq!(mission.take_result(), Some(accepted(8, 3)));
        assert_peer(&mut mission, 3, 25);
    }

    #[test]
    fn semantic_rejections_preserve_running_rollback_and_revision_lineage() {
        let mut mission = Mission::new().unwrap();
        assert_eq!(activate(&mut mission, 7, [1, 75]), accepted(7, 2));
        for (correlation, candidate, error) in [
            (8, [2, 101], ValidationError::Version(2)),
            (9, [1, 101], ValidationError::Percent(101)),
        ] {
            assert_eq!(
                activate(&mut mission, correlation, candidate),
                ActivationResult {
                    correlation,
                    outcome: Err(RuntimeConfigurationError::Table(
                        ConfigurationError::Rejected(error)
                    )),
                }
            );
            assert_eq!(
                mission.runtime.state(mission.controller),
                Ok(ApplicationState::Running)
            );
            assert!(!mission.controller().unwrap().has_request());
            assert_peer(&mut mission, 2, 75);
        }
        assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
        assert_peer(&mut mission, 1, 40);
        assert_eq!(
            mission.runtime.rollback_configuration(),
            Err(RuntimeConfigurationError::Table(
                ConfigurationError::NoRollbackAvailable
            ))
        );
        assert_eq!(activate(&mut mission, 7, [1, 20]), accepted(7, 3));
        assert_peer(&mut mission, 3, 20);
    }

    #[test]
    fn idle_activation_and_repeated_ids_only_allocate_explicit_acceptances() {
        let mut mission = Mission::new().unwrap();
        for _ in 0..3 {
            assert_eq!(mission.activation_turn().unwrap(), ActivationTurn::Idle);
            assert_eq!(mission.take_result(), None);
        }
        assert_eq!(activate(&mut mission, 9, [1, 0]), accepted(9, 2));
        assert_peer(&mut mission, 2, 0);
        assert_eq!(activate(&mut mission, 9, [1, 100]), accepted(9, 3));
        assert_eq!(activate(&mut mission, 9, [1, 100]), accepted(9, 4));
        for _ in 0..3 {
            assert_eq!(mission.activation_turn().unwrap(), ActivationTurn::Idle);
        }
        assert_peer(&mut mission, 4, 100);
        assert_eq!(mission.runtime.rollback_configuration(), Ok(3));
        assert_eq!(activate(&mut mission, 9, [1, 0]), accepted(9, 5));
    }

    #[test]
    fn malformed_frames_fail_and_clear_only_the_selected_queued_tail() {
        for bytes in [&[][..], &[7][..], &[7, 1][..], &[7, 1, 2, 3][..]] {
            let mut mission = Mission::new().unwrap();
            let malformed = Message::try_new(Topic::Configure, bytes).unwrap();
            mission
                .runtime
                .publish_to(mission.controller, &malformed)
                .unwrap();
            mission.enqueue(9, [1, 75]).unwrap();
            let peer_message = Message::try_new(Topic::Observe, &[]).unwrap();
            mission
                .runtime
                .publish_to(mission.peer, &peer_message)
                .unwrap();
            let error = mission.controller_turn().unwrap_err();
            assert_failed_dispatch(
                error.downcast_ref::<DispatchError>().unwrap(),
                mission.controller,
                MessageError::FrameLength {
                    topic: Topic::Configure,
                    actual: bytes.len(),
                },
            );
            assert_eq!(
                mission.runtime.state(mission.controller),
                Ok(ApplicationState::Failed)
            );
            assert_eq!(mission.runtime.pending(mission.controller), Ok(0));
            assert_eq!(mission.runtime.pending(mission.peer), Ok(1));
            assert!(!mission.controller().unwrap().has_request());
            assert!(mission.take_result().is_none());
            assert_eq!(
                mission.activation_turn().unwrap(),
                ActivationTurn::RequesterNotRunning(ApplicationState::Failed)
            );
            mission.runtime.dispatch_one(mission.peer).unwrap();
            assert_peer(&mut mission, 1, 40);
        }
    }

    #[test]
    fn stop_retains_request_until_restart_and_explicit_host_activation() {
        let mut mission = Mission::new().unwrap();
        mission.enqueue(7, [1, 75]).unwrap();
        mission.controller_turn().unwrap();
        mission.enqueue(8, [1, 20]).unwrap();
        let stopped = mission.runtime.stop(mission.controller).unwrap();
        assert_eq!(stopped.discarded_deliveries(), 1);
        for _ in 0..2 {
            assert_eq!(
                mission.activation_turn().unwrap(),
                ActivationTurn::RequesterNotRunning(ApplicationState::Stopped)
            );
            assert!(mission.controller().unwrap().has_request());
            assert!(mission.result.is_none());
            assert_peer(&mut mission, 1, 40);
        }
        mission.runtime.restart(mission.controller).unwrap();
        assert_eq!(
            mission.activation_turn().unwrap(),
            ActivationTurn::Completed
        );
        assert_eq!(mission.take_result(), Some(accepted(7, 2)));
        assert_eq!(mission.runtime.pending(mission.controller), Ok(0));
        assert_peer(&mut mission, 2, 75);
    }

    #[test]
    fn occupied_callback_failure_retains_first_request_for_explicit_disposal() {
        let mut mission = Mission::new().unwrap();
        mission.enqueue(7, [1, 75]).unwrap();
        mission.controller_turn().unwrap();
        mission.enqueue(8, [1, 20]).unwrap();
        mission.enqueue(9, [1, 30]).unwrap();
        let error = mission
            .runtime
            .dispatch_one(mission.controller)
            .unwrap_err();
        assert_failed_dispatch(&error, mission.controller, MessageError::RequestOccupied);
        assert_eq!(
            mission.runtime.state(mission.controller),
            Ok(ApplicationState::Failed)
        );
        assert_eq!(mission.runtime.pending(mission.controller), Ok(0));
        for _ in 0..2 {
            assert_eq!(
                mission.activation_turn().unwrap(),
                ActivationTurn::RequesterNotRunning(ApplicationState::Failed)
            );
            assert!(mission.controller().unwrap().has_request());
            assert!(mission.result.is_none());
            assert_peer(&mut mission, 1, 40);
        }
        assert!(mission.runtime.restart(mission.controller).is_err());
        assert_eq!(
            mission.controller().unwrap().take_request(),
            Some(Request {
                correlation: 7,
                candidate: [1, 75]
            })
        );
        assert_eq!(mission.controller().unwrap().take_request(), None);
        assert_eq!(
            mission.activation_turn().unwrap(),
            ActivationTurn::RequesterNotRunning(ApplicationState::Failed)
        );
        assert_peer(&mut mission, 1, 40);
    }

    #[test]
    fn rejection_result_owns_the_exact_typed_source_after_mission_destruction() {
        let mut mission = Mission::new().unwrap();
        let result = activate(&mut mission, 255, [2, 255]);
        assert_eq!(result.correlation, 255);
        drop(mission);
        let error = result.outcome.unwrap_err();
        let RuntimeConfigurationError::Table(table_error) = &error else {
            panic!("expected original table rejection");
        };
        let source = error
            .source()
            .unwrap()
            .downcast_ref::<ConfigurationError<ValidationError>>();
        assert!(std::ptr::eq(source.unwrap(), table_error));
        let ConfigurationError::Rejected(validation) = table_error else {
            panic!("expected original validation error");
        };
        let source = table_error
            .source()
            .unwrap()
            .downcast_ref::<ValidationError>()
            .unwrap();
        assert!(std::ptr::eq(source, validation));
        assert_eq!(validation, &ValidationError::Version(2));
    }

    #[test]
    fn demonstration_reports_staging_activation_rejection_and_separate_observations() {
        let mut bytes = Vec::new();
        demonstration(&mut bytes).unwrap();
        assert_eq!(
            String::from_utf8(bytes).unwrap(),
            concat!(
                "Experimental host configuration; local activation only.\n",
                "initial: revision=1 percent=40\n",
                "command: Dispatched(Dispatched)\n",
                "staged: revision=1 percent=40\n",
                "dispatch while staged: RequestOccupied\n",
                "activate: Completed\n",
                "accepted: revision=2 percent=75\n",
                "dispatch before result take: ResultOccupied\n",
                "result 7: revision=2\n",
                "result 8: configuration validation rejected: percent 101 exceeds 100\n",
                "rollback: revision=1\n",
                "rolled back: revision=1 percent=40\n",
                "result 7: revision=3\n",
                "fresh: revision=3 percent=20\n",
                "idle activation: Idle\n",
                "shutdown: controller=Stopped peer=Stopped\n",
            )
        );
    }
}
