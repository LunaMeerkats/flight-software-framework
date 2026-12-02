//! Public-only serial requests guarded by the active acceptance revision.
//!
//! Restoring the expected snapshot permits activation after rollback.
//! Revision equality does not detect all changes or bind message enqueue.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, ConfigurationError, ConfigurationTable, DeliveryStatus, LifecycleError,
    Message, MessageDispatchError, MessageDispatchOutcome, MessagingApplication, MessagingRuntime,
    Runtime, RuntimeConfigurationError, RuntimeInboxConfig,
};

const CONFIGURATION_BYTES: usize = 2;
const MESSAGE_BYTES: usize = 4;

type MissionRuntime =
    MessagingRuntime<CommandApplication, (), MESSAGE_BYTES, ValidationError, CONFIGURATION_BYTES>;

thread_local! {
    // The validator must be a function pointer. Isolate its test-only call
    // count per test thread, resetting it before constructing each mission.
    static VALIDATIONS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Debug, Eq, PartialEq)]
enum ValidationError {
    Length(usize),
    Schema(u8),
    Percent { schema: u8, percent: u8 },
}

#[derive(Debug, Eq, PartialEq)]
enum CommandError {
    FrameLength(usize),
    MissingConfiguration,
    RequestOccupied,
}

// Each take moves one whole request or result; neither is Copy or Clone.
#[derive(Debug, Eq, PartialEq)]
struct Request {
    correlation: u8,
    expected_revision: u64,
    candidate: [u8; CONFIGURATION_BYTES],
}

#[derive(Debug, Eq, PartialEq)]
enum ActivationOutcome {
    Conflict { expected: u64, current: u64 },
    Replacement(Result<u64, RuntimeConfigurationError<ValidationError>>),
}

#[derive(Debug, Eq, PartialEq)]
struct ActivationResult {
    correlation: u8,
    outcome: ActivationOutcome,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Observation {
    revision: u64,
    percent: u8,
}

#[derive(Default)]
struct CommandApplication {
    pending: Cell<Option<Request>>,
    observation: Option<Observation>,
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

impl Application for CommandApplication {
    type StartError = Infallible;
    type WorkError = Infallible;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        // This mission's retained validator accepts exactly two bytes.
        self.observation = context.configuration().map(|view| Observation {
            revision: view.revision(),
            percent: view.bytes()[1],
        });
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<(), MESSAGE_BYTES> for CommandApplication {
    type MessageError = CommandError;

    fn handle_message(
        &mut self,
        message: &Message<(), MESSAGE_BYTES>,
        context: &mut ApplicationMessageContext<'_, (), MESSAGE_BYTES>,
    ) -> Result<(), Self::MessageError> {
        let [correlation, schema, percent] = message.payload() else {
            return Err(CommandError::FrameLength(message.payload().len()));
        };
        let view = context
            .configuration()
            .ok_or(CommandError::MissingConfiguration)?;
        let pending = self.pending.get_mut();
        if pending.is_some() {
            return Err(CommandError::RequestOccupied);
        }
        *pending = Some(Request {
            correlation: *correlation,
            expected_revision: view.revision(),
            candidate: [*schema, *percent],
        });
        Ok(())
    }
}

impl CommandApplication {
    fn pending_revision(&self) -> Option<u64> {
        let pending = self.pending.take();
        let revision = pending.as_ref().map(|request| request.expected_revision);
        self.pending.set(pending);
        revision
    }

    fn take_request(&self) -> Option<Request> {
        self.pending.take()
    }
}

impl Mission {
    fn new() -> Self {
        VALIDATIONS.set(0);
        let table = ConfigurationTable::new(&[1, 40], validate).unwrap();
        let mut runtime = Runtime::with_configuration(2, table).unwrap();
        let controller = runtime.register(CommandApplication::default()).unwrap();
        let peer = runtime.register(CommandApplication::default()).unwrap();
        let inboxes = [RuntimeInboxConfig::new(2, &[()]); 2];
        let mut runtime = MessagingRuntime::new(runtime, &inboxes).unwrap();
        runtime.start(controller).unwrap();
        runtime.start(peer).unwrap();
        Self {
            runtime,
            controller,
            peer,
            result: None,
        }
    }

    fn controller_turn(&mut self) -> Result<ControllerTurn, Box<dyn Error>> {
        if self.result.is_some() {
            return Ok(ControllerTurn::ResultOccupied);
        }
        if self
            .runtime
            .application(self.controller)?
            .pending_revision()
            .is_some()
        {
            return Ok(ControllerTurn::RequestOccupied);
        }
        Ok(ControllerTurn::Dispatched(
            self.runtime.dispatch_one(self.controller)?,
        ))
    }

    fn activation_turn(&mut self) -> Result<ActivationTurn, LifecycleError> {
        if self.result.is_some() {
            return Ok(ActivationTurn::ResultOccupied);
        }
        let state = self.runtime.state(self.controller)?;
        if state != ApplicationState::Running {
            return Ok(ActivationTurn::RequesterNotRunning(state));
        }
        let Some(request) = self.runtime.application(self.controller)?.take_request() else {
            return Ok(ActivationTurn::Idle);
        };
        // Construction owns a validated table; no public operation removes it.
        // End the shared view before immediate exclusive replacement.
        let current = self.runtime.configuration().unwrap().revision();
        let outcome = if current == request.expected_revision {
            ActivationOutcome::Replacement(self.runtime.replace_configuration(&request.candidate))
        } else {
            ActivationOutcome::Conflict {
                expected: request.expected_revision,
                current,
            }
        };
        self.result = Some(ActivationResult {
            correlation: request.correlation,
            outcome,
        });
        Ok(ActivationTurn::Completed)
    }

    fn enqueue(&mut self, correlation: u8, candidate: [u8; 2]) -> DeliveryStatus {
        let message = Message::try_new((), &[correlation, candidate[0], candidate[1]]).unwrap();
        self.runtime.publish_to(self.controller, &message).unwrap()
    }

    fn stage(&mut self, correlation: u8, candidate: [u8; 2]) {
        assert_eq!(
            self.enqueue(correlation, candidate),
            DeliveryStatus::Delivered
        );
        assert_eq!(
            self.controller_turn().unwrap(),
            ControllerTurn::Dispatched(MessageDispatchOutcome::Dispatched)
        );
    }

    fn take_result(&mut self) -> ActivationResult {
        self.result.take().unwrap()
    }

    fn pending_revision(&self) -> Option<u64> {
        self.runtime
            .application(self.controller)
            .unwrap()
            .pending_revision()
    }

    fn assert_current(&self, revision: u64, percent: u8) {
        let view = self.runtime.configuration().unwrap();
        assert_eq!(view.revision(), revision);
        assert_eq!(view.bytes(), &[1, percent]);
    }

    fn assert_peer_progress(&mut self, revision: u64, percent: u8) {
        self.runtime.work(self.peer).unwrap();
        assert_eq!(
            self.runtime.application(self.peer).unwrap().observation,
            Some(Observation { revision, percent })
        );
        assert_eq!(self.runtime.state(self.peer), Ok(ApplicationState::Running));
    }
}

fn validate(bytes: &[u8]) -> Result<(), ValidationError> {
    VALIDATIONS.set(VALIDATIONS.get() + 1);
    let [schema, percent] = bytes else {
        return Err(ValidationError::Length(bytes.len()));
    };
    if *schema != 1 {
        return Err(ValidationError::Schema(*schema));
    }
    if *percent > 100 {
        return Err(ValidationError::Percent {
            schema: *schema,
            percent: *percent,
        });
    }
    Ok(())
}

fn accepted(correlation: u8, revision: u64) -> ActivationResult {
    ActivationResult {
        correlation,
        outcome: ActivationOutcome::Replacement(Ok(revision)),
    }
}

fn conflict(correlation: u8, expected: u64, current: u64) -> ActivationResult {
    ActivationResult {
        correlation,
        outcome: ActivationOutcome::Conflict { expected, current },
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "configuration rejected: {self:?}")
    }
}

impl Error for ValidationError {}

impl fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "configuration command failed: {self:?}")
    }
}

impl Error for CommandError {}

#[test]
fn expectation_is_captured_at_dispatch_and_activation_is_a_separate_turn() {
    let mut mission = Mission::new();
    assert_eq!(mission.enqueue(7, [1, 80]), DeliveryStatus::Delivered);
    assert_eq!(mission.pending_revision(), None);
    assert_eq!(mission.runtime.replace_configuration(&[1, 60]), Ok(2));
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::Dispatched(MessageDispatchOutcome::Dispatched)
    );
    assert_eq!(mission.pending_revision(), Some(2));
    mission.assert_current(2, 60);
    mission.assert_peer_progress(2, 60);
    assert_eq!(VALIDATIONS.get(), 2);

    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.pending_revision(), None);
    mission.assert_current(3, 80);
    assert_eq!(mission.take_result(), accepted(7, 3));
    mission.assert_peer_progress(3, 80);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Idle));
    assert_eq!(VALIDATIONS.get(), 3);
}

#[test]
fn conflict_skips_validation_and_preserves_rollback_and_revision_allocation() {
    let mut mission = Mission::new();
    mission.stage(8, [1, 250]);
    assert_eq!(mission.runtime.replace_configuration(&[1, 70]), Ok(2));
    assert_eq!(VALIDATIONS.get(), 2);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), conflict(8, 1, 2));
    assert_eq!(VALIDATIONS.get(), 2);
    assert_eq!(mission.pending_revision(), None);
    mission.assert_current(2, 70);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Idle));
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    mission.assert_current(1, 40);
    assert_eq!(
        mission.runtime.rollback_configuration(),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::NoRollbackAvailable
        ))
    );
    mission.stage(8, [1, 85]);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), accepted(8, 3));
    assert_eq!(VALIDATIONS.get(), 3);
}

#[test]
fn equal_content_replacement_conflicts_but_rejected_replacement_does_not() {
    let mut mission = Mission::new();
    mission.stage(9, [1, 80]);
    assert_eq!(mission.runtime.replace_configuration(&[1, 40]), Ok(2));
    mission.assert_current(2, 40);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), conflict(9, 1, 2));
    assert_eq!(VALIDATIONS.get(), 2);

    mission.stage(10, [1, 90]);
    assert_eq!(
        mission.runtime.replace_configuration(&[2, 70]),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::Rejected(ValidationError::Schema(2))
        ))
    );
    assert_eq!(VALIDATIONS.get(), 3);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), accepted(10, 3));
    mission.assert_current(3, 90);
    assert_eq!(mission.runtime.rollback_configuration(), Ok(2));
    mission.assert_current(2, 40);
}

#[test]
fn rollback_to_expected_snapshot_allows_activation_above_retained_high_water() {
    let mut mission = Mission::new();
    mission.stage(11, [1, 85]);
    assert_eq!(mission.runtime.replace_configuration(&[1, 65]), Ok(2));
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    assert_eq!(mission.pending_revision(), Some(1));
    mission.assert_current(1, 40);
    assert_eq!(VALIDATIONS.get(), 2);

    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), accepted(11, 3));
    mission.assert_current(3, 85);
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    mission.assert_current(1, 40);
    assert_eq!(VALIDATIONS.get(), 3);
}

#[test]
fn request_and_result_gates_preserve_controller_fifo_and_peer_progress() {
    let mut mission = Mission::new();
    mission.stage(12, [1, 55]);
    assert_eq!(mission.enqueue(13, [1, 65]), DeliveryStatus::Delivered);
    assert_eq!(mission.enqueue(14, [1, 75]), DeliveryStatus::Delivered);
    assert_eq!(mission.enqueue(15, [1, 85]), DeliveryStatus::InboxFull);
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::RequestOccupied
    );
    mission.assert_peer_progress(1, 40);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::ResultOccupied
    );
    assert_eq!(
        mission.activation_turn(),
        Ok(ActivationTurn::ResultOccupied)
    );
    mission.assert_peer_progress(2, 55);
    assert_eq!(mission.take_result(), accepted(12, 2));

    for (correlation, revision, percent) in [(13, 3, 65), (14, 4, 75)] {
        assert_eq!(
            mission.controller_turn().unwrap(),
            ControllerTurn::Dispatched(MessageDispatchOutcome::Dispatched)
        );
        assert_eq!(mission.pending_revision(), Some(revision - 1));
        assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
        assert_eq!(mission.take_result(), accepted(correlation, revision));
        mission.assert_peer_progress(revision, percent);
    }
    assert_eq!(
        mission.controller_turn().unwrap(),
        ControllerTurn::Dispatched(MessageDispatchOutcome::InboxEmpty)
    );
    assert_eq!(VALIDATIONS.get(), 4);
}

#[test]
fn full_result_slot_retains_request_staged_by_direct_dispatch() {
    let mut mission = Mission::new();
    mission.stage(16, [1, 60]);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.enqueue(17, [1, 80]), DeliveryStatus::Delivered);
    assert_eq!(
        mission.runtime.dispatch_one(mission.controller).unwrap(),
        MessageDispatchOutcome::Dispatched
    );
    assert_eq!(mission.pending_revision(), Some(2));
    assert_eq!(mission.runtime.replace_configuration(&[1, 70]), Ok(3));
    assert_eq!(
        mission.activation_turn(),
        Ok(ActivationTurn::ResultOccupied)
    );
    assert_eq!(mission.pending_revision(), Some(2));
    mission.assert_current(3, 70);
    assert_eq!(mission.take_result(), accepted(16, 2));

    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), conflict(17, 2, 3));
    assert_eq!(mission.pending_revision(), None);
    assert_eq!(VALIDATIONS.get(), 3);
    assert_eq!(mission.runtime.rollback_configuration(), Ok(2));
    mission.assert_current(2, 60);
}

#[test]
fn stop_restart_preserves_and_rechecks_the_original_expectation() {
    let mut mission = Mission::new();
    mission.stage(18, [1, 80]);
    assert_eq!(mission.enqueue(19, [1, 90]), DeliveryStatus::Delivered);
    assert_eq!(
        mission
            .runtime
            .stop(mission.controller)
            .unwrap()
            .discarded_deliveries(),
        1
    );
    assert_eq!(mission.pending_revision(), Some(1));
    assert_eq!(mission.runtime.replace_configuration(&[1, 60]), Ok(2));
    assert_eq!(
        mission.activation_turn(),
        Ok(ActivationTurn::RequesterNotRunning(
            ApplicationState::Stopped
        ))
    );
    mission.assert_peer_progress(2, 60);
    mission.runtime.restart(mission.controller).unwrap();
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.take_result(), conflict(18, 1, 2));
    assert_eq!(VALIDATIONS.get(), 2);
    mission.assert_current(2, 60);
}

#[test]
fn terminal_callback_failure_retains_request_and_clears_only_selected_tail() {
    let mut mission = Mission::new();
    assert_eq!(mission.runtime.replace_configuration(&[1, 60]), Ok(2));
    mission.stage(20, [1, 75]);
    assert_eq!(mission.enqueue(21, [1, 85]), DeliveryStatus::Delivered);
    assert_eq!(mission.enqueue(22, [1, 95]), DeliveryStatus::Delivered);
    let peer_message = Message::try_new((), &[31, 1, 99]).unwrap();
    assert_eq!(
        mission.runtime.publish_to(mission.peer, &peer_message),
        Ok(DeliveryStatus::Delivered)
    );
    let failure = mission
        .runtime
        .dispatch_one(mission.controller)
        .unwrap_err();
    assert_eq!(failure.discarded_deliveries(), 1);
    assert_eq!(
        failure.operation_error(),
        &MessageDispatchError::Application {
            application_id: mission.controller,
            source: CommandError::RequestOccupied,
        }
    );
    assert_eq!(
        mission.runtime.state(mission.controller),
        Ok(ApplicationState::Failed)
    );
    assert_eq!(mission.pending_revision(), Some(2));
    assert_eq!(
        mission.activation_turn(),
        Ok(ActivationTurn::RequesterNotRunning(
            ApplicationState::Failed
        ))
    );
    mission.assert_peer_progress(2, 60);
    assert_eq!(
        mission.runtime.dispatch_one(mission.peer).unwrap(),
        MessageDispatchOutcome::Dispatched
    );
    assert_eq!(VALIDATIONS.get(), 2);
    let retained = mission
        .runtime
        .application(mission.controller)
        .unwrap()
        .take_request();
    assert_eq!(
        retained,
        Some(Request {
            correlation: 20,
            expected_revision: 2,
            candidate: [1, 75]
        })
    );
}

#[test]
fn matching_semantic_rejection_retains_exact_owned_typed_error_and_source() {
    let mut mission = Mission::new();
    assert_eq!(mission.runtime.replace_configuration(&[1, 65]), Ok(2));
    mission.stage(23, [1, 201]);
    assert_eq!(mission.activation_turn(), Ok(ActivationTurn::Completed));
    assert_eq!(mission.pending_revision(), None);
    assert_eq!(
        mission.runtime.state(mission.controller),
        Ok(ApplicationState::Running)
    );
    mission.assert_current(2, 65);
    assert_eq!(VALIDATIONS.get(), 3);
    let result = mission.take_result();
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    assert_eq!(mission.runtime.replace_configuration(&[1, 75]), Ok(3));
    drop(mission);

    assert_eq!(result.correlation, 23);
    let ActivationOutcome::Replacement(Err(error)) = result.outcome else {
        panic!("expected the retained replacement rejection");
    };
    let table_error = error.source().unwrap();
    assert_eq!(
        table_error
            .source()
            .unwrap()
            .downcast_ref::<ValidationError>(),
        Some(&ValidationError::Percent {
            schema: 1,
            percent: 201
        })
    );
    assert_eq!(
        error,
        RuntimeConfigurationError::Table(ConfigurationError::Rejected(ValidationError::Percent {
            schema: 1,
            percent: 201
        }))
    );
}
