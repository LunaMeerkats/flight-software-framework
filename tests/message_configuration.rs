//! Public-only command decisions using configuration active at dispatch.

use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::time::Duration;

use rust_flight_framework::{
    Application, ApplicationConfigurationView, ApplicationId, ApplicationMessageContext,
    ApplicationState, ApplicationWorkContext, ConfigurationError, ConfigurationTable,
    DeliveryStatus, EventEmitOutcome, EventQueue, EventSource, EventTimestamp, LifecycleError,
    LifecycleRegistry, ManualClock, Message, MessageCreateError, MessageDispatchError,
    MessageDispatchOutcome, MessagingApplication, MessagingRuntime, PublishError, Runtime,
    RuntimeConfigurationError, RuntimeInboxConfig,
};

const MAX_PAYLOAD_BYTES: usize = 11;
const MAX_OBSERVATIONS: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Topic {
    Command,
    Decision,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ValidationError {
    Length(usize),
    Version(u8),
    Percent(u8),
}

#[derive(Debug, Eq, PartialEq)]
struct OwnedFault {
    code: [u8; 2],
}

#[derive(Debug, Eq, PartialEq)]
enum MessageFailure {
    MissingConfiguration,
    InvalidConfiguration(ValidationError),
    MalformedInput,
    ObservationFull,
    Message(MessageCreateError),
    Publication(PublishError),
    Requested(OwnedFault),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ConfigurationStamp {
    revision: u64,
    length: usize,
    first: Option<u8>,
    second: Option<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Invocation {
    application_id: ApplicationId,
    configuration: Option<ConfigurationStamp>,
    topic: Topic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Decision {
    revision: u64,
    requested: u8,
    limit: u8,
    accepted: bool,
}

#[derive(Debug)]
struct CommandApplication {
    fault: Option<OwnedFault>,
    invocations: [Option<Invocation>; MAX_OBSERVATIONS],
    invocation_count: usize,
    decisions: [Option<Decision>; MAX_OBSERVATIONS],
    decision_count: usize,
    publication: [Option<DeliveryStatus>; 2],
    view_after_publication: Option<ConfigurationStamp>,
    work_configuration: Option<ConfigurationStamp>,
}

struct Mission<E = ValidationError, const MAX_CONFIGURATION_BYTES: usize = 2> {
    runtime:
        MessagingRuntime<CommandApplication, Topic, MAX_PAYLOAD_BYTES, E, MAX_CONFIGURATION_BYTES>,
    controller: ApplicationId,
    peer: ApplicationId,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid command-limit configuration: {self:?}")
    }
}

impl Error for ValidationError {}

impl fmt::Display for OwnedFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "owned command fault {:?}", self.code)
    }
}

impl Error for OwnedFault {}

impl fmt::Display for MessageFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "command callback failed: {self:?}")
    }
}

impl Error for MessageFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidConfiguration(error) => Some(error),
            Self::Message(error) => Some(error),
            Self::Publication(error) => Some(error),
            Self::Requested(error) => Some(error),
            Self::MissingConfiguration | Self::MalformedInput | Self::ObservationFull => None,
        }
    }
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
        self.work_configuration = context.configuration().map(configuration_stamp);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<Topic, MAX_PAYLOAD_BYTES> for CommandApplication {
    type MessageError = MessageFailure;

    fn handle_message(
        &mut self,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
        context: &mut ApplicationMessageContext<'_, Topic, MAX_PAYLOAD_BYTES>,
    ) -> Result<(), Self::MessageError> {
        let configuration = context.configuration();
        self.observe_invocation(context.application_id(), *message.topic(), configuration)?;
        if *message.topic() == Topic::Decision {
            return self.receive_decision(message.payload());
        }
        let [requested] = message.payload() else {
            return Err(MessageFailure::MalformedInput);
        };
        let configuration = configuration.ok_or(MessageFailure::MissingConfiguration)?;
        let limit =
            decode_limit(configuration.bytes()).map_err(MessageFailure::InvalidConfiguration)?;
        let decision = Decision {
            revision: configuration.revision(),
            requested: *requested,
            limit,
            accepted: *requested <= limit,
        };
        let reply = decision_message(decision).map_err(MessageFailure::Message)?;
        let report = context
            .publish(&reply)
            .map_err(MessageFailure::Publication)?;
        for (saved, outcome) in self.publication.iter_mut().zip(report.outcomes()) {
            *saved = Some(outcome.status());
        }
        // Keep the copied view across mutable publication, then borrow its
        // original bytes again. Publication does not replace configuration.
        self.view_after_publication = Some(configuration_stamp(configuration));
        if let Some(fault) = self.fault.take() {
            return Err(MessageFailure::Requested(fault));
        }
        Ok(())
    }
}

impl CommandApplication {
    fn new(fault: Option<OwnedFault>) -> Self {
        Self {
            fault,
            invocations: [None; MAX_OBSERVATIONS],
            invocation_count: 0,
            decisions: [None; MAX_OBSERVATIONS],
            decision_count: 0,
            publication: [None; 2],
            view_after_publication: None,
            work_configuration: None,
        }
    }

    fn observe_invocation(
        &mut self,
        application_id: ApplicationId,
        topic: Topic,
        configuration: Option<ApplicationConfigurationView<'_>>,
    ) -> Result<(), MessageFailure> {
        let slot = self
            .invocations
            .get_mut(self.invocation_count)
            .ok_or(MessageFailure::ObservationFull)?;
        *slot = Some(Invocation {
            application_id,
            configuration: configuration.map(configuration_stamp),
            topic,
        });
        self.invocation_count += 1;
        Ok(())
    }

    fn receive_decision(&mut self, bytes: &[u8]) -> Result<(), MessageFailure> {
        let [accepted, requested, limit, revision @ ..] = bytes else {
            return Err(MessageFailure::MalformedInput);
        };
        let revision: [u8; 8] = revision
            .try_into()
            .map_err(|_| MessageFailure::MalformedInput)?;
        if *accepted > 1 {
            return Err(MessageFailure::MalformedInput);
        }
        let slot = self
            .decisions
            .get_mut(self.decision_count)
            .ok_or(MessageFailure::ObservationFull)?;
        *slot = Some(Decision {
            revision: u64::from_be_bytes(revision),
            requested: *requested,
            limit: *limit,
            accepted: *accepted == 1,
        });
        self.decision_count += 1;
        Ok(())
    }
}

impl<E, const MAX_CONFIGURATION_BYTES: usize> Mission<E, MAX_CONFIGURATION_BYTES> {
    fn attach(
        mut runtime: Runtime<CommandApplication, E, MAX_CONFIGURATION_BYTES>,
        fault: Option<OwnedFault>,
    ) -> Self {
        let controller = runtime.register(CommandApplication::new(fault)).unwrap();
        let peer = runtime.register(CommandApplication::new(None)).unwrap();
        let inboxes = [
            RuntimeInboxConfig::new(3, &[Topic::Command, Topic::Decision]),
            RuntimeInboxConfig::new(1, &[Topic::Decision]),
        ];
        Self {
            runtime: MessagingRuntime::new(runtime, &inboxes).unwrap(),
            controller,
            peer,
        }
    }

    fn start(&mut self) {
        self.runtime.start(self.controller).unwrap();
        self.runtime.start(self.peer).unwrap();
    }

    fn queue_command(&mut self, requested: u8) {
        let message = Message::try_new(Topic::Command, &[requested]).unwrap();
        assert_eq!(
            self.runtime.publish_to(self.controller, &message),
            Ok(DeliveryStatus::Delivered)
        );
    }

    fn handle_and_observe(&mut self, requested: u8) -> Decision {
        self.queue_command(requested);
        assert_eq!(
            self.runtime.dispatch_one(self.controller),
            Ok(MessageDispatchOutcome::Dispatched)
        );
        self.runtime.dispatch_one(self.controller).unwrap();
        self.runtime.dispatch_one(self.peer).unwrap();
        let controller = self.runtime.application(self.controller).unwrap();
        let peer = self.runtime.application(self.peer).unwrap();
        let index = peer.decision_count - 1;
        assert_eq!(controller.decisions[index], peer.decisions[index]);
        peer.decisions[index].unwrap()
    }
}

fn configuration_stamp(view: ApplicationConfigurationView<'_>) -> ConfigurationStamp {
    ConfigurationStamp {
        revision: view.revision(),
        length: view.bytes().len(),
        first: view.bytes().first().copied(),
        second: view.bytes().get(1).copied(),
    }
}

fn decode_limit(bytes: &[u8]) -> Result<u8, ValidationError> {
    let [version, percent] = bytes else {
        return Err(ValidationError::Length(bytes.len()));
    };
    if *version != 1 {
        return Err(ValidationError::Version(*version));
    }
    if *percent > 100 {
        return Err(ValidationError::Percent(*percent));
    }
    Ok(*percent)
}

fn validate_limit(bytes: &[u8]) -> Result<(), ValidationError> {
    decode_limit(bytes).map(|_| ())
}

fn decision_message(
    decision: Decision,
) -> Result<Message<Topic, MAX_PAYLOAD_BYTES>, MessageCreateError> {
    let mut bytes = [0; MAX_PAYLOAD_BYTES];
    bytes[..3].copy_from_slice(&[
        u8::from(decision.accepted),
        decision.requested,
        decision.limit,
    ]);
    bytes[3..].copy_from_slice(&decision.revision.to_be_bytes());
    Message::try_new(Topic::Decision, &bytes)
}

fn configured(fault: Option<OwnedFault>) -> Mission {
    let table = ConfigurationTable::new(&[1, 40], validate_limit).unwrap();
    let mut mission = Mission::attach(Runtime::with_configuration(2, table).unwrap(), fault);
    mission.start();
    mission
}

fn expected_decision(revision: u64, requested: u8, limit: u8) -> Decision {
    Decision {
        revision,
        requested,
        limit,
        accepted: requested <= limit,
    }
}

fn expected_stamp(revision: u64, limit: u8) -> ConfigurationStamp {
    ConfigurationStamp {
        revision,
        length: 2,
        first: Some(1),
        second: Some(limit),
    }
}

#[test]
fn queued_command_uses_dispatch_configuration_and_publishes_a_typed_decision() {
    let mut mission = configured(None);
    mission.queue_command(60);
    assert_eq!(mission.runtime.replace_configuration(&[1, 75]), Ok(2));
    assert_eq!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .invocation_count,
        0
    );
    mission.runtime.dispatch_one(mission.controller).unwrap();
    let controller = mission.runtime.application(mission.controller).unwrap();
    assert_eq!(
        controller.invocations[0],
        Some(Invocation {
            application_id: mission.controller,
            configuration: Some(expected_stamp(2, 75)),
            topic: Topic::Command,
        })
    );
    assert_eq!(
        controller.view_after_publication,
        Some(expected_stamp(2, 75))
    );
    assert_eq!(controller.publication, [Some(DeliveryStatus::Delivered); 2]);
    assert_eq!(mission.runtime.pending(mission.controller), Ok(1));
    assert_eq!(mission.runtime.pending(mission.peer), Ok(1));
    assert_eq!(
        mission
            .runtime
            .application(mission.peer)
            .unwrap()
            .decision_count,
        0
    );
    // Enqueue and later processing are separate observations. Reconfiguration
    // does not rewrite the already accepted reply's original revision.
    assert_eq!(mission.runtime.replace_configuration(&[1, 30]), Ok(3));
    mission.runtime.dispatch_one(mission.controller).unwrap();
    mission.runtime.dispatch_one(mission.peer).unwrap();
    let peer = mission.runtime.application(mission.peer).unwrap();
    assert_eq!(peer.decisions[0], Some(expected_decision(2, 60, 75)));
    assert_eq!(
        peer.invocations[0].unwrap().configuration,
        Some(expected_stamp(3, 30))
    );
    assert_eq!(
        mission.runtime.state(mission.controller),
        Ok(ApplicationState::Running)
    );
}

#[test]
fn rejected_replacement_rollback_and_restart_preserve_configuration_lineage() {
    let mut mission = configured(None);
    assert_eq!(mission.handle_and_observe(60), expected_decision(1, 60, 40));
    assert_eq!(mission.runtime.replace_configuration(&[1, 75]), Ok(2));
    assert_eq!(
        mission.runtime.replace_configuration(&[1, 101]),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::Rejected(ValidationError::Percent(101),)
        ))
    );
    assert_eq!(mission.handle_and_observe(60), expected_decision(2, 60, 75));
    mission.runtime.stop(mission.controller).unwrap();
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    mission.runtime.restart(mission.controller).unwrap();
    assert_eq!(mission.handle_and_observe(60), expected_decision(1, 60, 40));
    assert_eq!(mission.runtime.replace_configuration(&[1, 100]), Ok(3));
    assert_eq!(
        mission.handle_and_observe(100),
        expected_decision(3, 100, 100)
    );
    mission.runtime.work(mission.peer).unwrap();
    assert_eq!(
        mission
            .runtime
            .application(mission.peer)
            .unwrap()
            .work_configuration,
        Some(expected_stamp(3, 100))
    );
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    assert_eq!(
        mission.runtime.rollback_configuration(),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::NoRollbackAvailable
        ))
    );
}

#[test]
fn absent_configuration_and_configured_empty_bytes_are_distinct() {
    let mut absent = Mission::attach(Runtime::new(2).unwrap(), None);
    absent.start();
    absent.queue_command(1);
    let error = absent.runtime.dispatch_one(absent.controller).unwrap_err();
    assert_eq!(error.discarded_deliveries(), 0);
    assert_eq!(
        error.into_operation_error(),
        MessageDispatchError::Application {
            application_id: absent.controller,
            source: MessageFailure::MissingConfiguration,
        }
    );
    let empty = ConfigurationTable::<Infallible, 0>::new(&[], |_| Ok(())).unwrap();
    let mut present = Mission::attach(Runtime::with_configuration(2, empty).unwrap(), None);
    present.start();
    present.queue_command(1);
    let error = present
        .runtime
        .dispatch_one(present.controller)
        .unwrap_err();
    assert_eq!(
        error.into_operation_error(),
        MessageDispatchError::Application {
            application_id: present.controller,
            source: MessageFailure::InvalidConfiguration(ValidationError::Length(0)),
        }
    );
    let absent_observation = absent
        .runtime
        .application(absent.controller)
        .unwrap()
        .invocations[0]
        .unwrap();
    let present_observation = present
        .runtime
        .application(present.controller)
        .unwrap()
        .invocations[0]
        .unwrap();
    assert_eq!(absent_observation.configuration, None);
    assert_eq!(
        present_observation.configuration,
        Some(ConfigurationStamp {
            revision: 1,
            length: 0,
            first: None,
            second: None,
        })
    );
    assert_eq!(absent.runtime.pending(absent.peer), Ok(0));
    assert_eq!(present.runtime.pending(present.peer), Ok(0));
}

#[test]
fn saturated_peer_preserves_older_reply_and_reports_only_enqueue_acceptance() {
    let mut mission = configured(None);
    let older = decision_message(expected_decision(91, 0, 0)).unwrap();
    assert_eq!(
        mission.runtime.publish_to(mission.peer, &older),
        Ok(DeliveryStatus::Delivered)
    );
    mission.queue_command(41);
    mission.runtime.dispatch_one(mission.controller).unwrap();
    let controller = mission.runtime.application(mission.controller).unwrap();
    assert_eq!(
        controller.publication,
        [
            Some(DeliveryStatus::Delivered),
            Some(DeliveryStatus::InboxFull)
        ]
    );
    assert_eq!(
        controller.view_after_publication,
        Some(expected_stamp(1, 40))
    );
    assert_eq!(mission.runtime.pending(mission.controller), Ok(1));
    assert_eq!(mission.runtime.pending(mission.peer), Ok(1));
    mission.runtime.dispatch_one(mission.controller).unwrap();
    mission.runtime.dispatch_one(mission.peer).unwrap();
    assert_eq!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .decisions[0],
        Some(expected_decision(1, 41, 40))
    );
    assert_eq!(
        mission.runtime.application(mission.peer).unwrap().decisions[0],
        Some(expected_decision(91, 0, 0))
    );
    assert_eq!(
        mission.runtime.state(mission.controller),
        Ok(ApplicationState::Running)
    );
}

fn queued_failure() -> Mission {
    let mut mission = configured(Some(OwnedFault { code: [7, 19] }));
    assert_eq!(mission.runtime.replace_configuration(&[1, 75]), Ok(2));
    mission.queue_command(60);
    mission.queue_command(20);
    mission
}

fn inspect_failure_effects(mission: &mut Mission) {
    assert_eq!(
        mission.runtime.state(mission.controller),
        Ok(ApplicationState::Failed)
    );
    assert_eq!(
        mission.runtime.state(mission.peer),
        Ok(ApplicationState::Running)
    );
    assert_eq!(mission.runtime.pending(mission.controller), Ok(0));
    assert_eq!(mission.runtime.pending(mission.peer), Ok(1));
    assert_eq!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .view_after_publication,
        Some(expected_stamp(2, 75))
    );
    mission.runtime.dispatch_one(mission.peer).unwrap();
    assert_eq!(
        mission.runtime.application(mission.peer).unwrap().decisions[0],
        Some(expected_decision(2, 60, 75))
    );
    mission.runtime.work(mission.peer).unwrap();
    assert_eq!(
        mission
            .runtime
            .application(mission.peer)
            .unwrap()
            .work_configuration,
        Some(expected_stamp(2, 75))
    );
    assert_eq!(mission.runtime.rollback_configuration(), Ok(1));
    mission.runtime.work(mission.peer).unwrap();
    assert_eq!(
        mission
            .runtime
            .application(mission.peer)
            .unwrap()
            .work_configuration,
        Some(expected_stamp(1, 40))
    );
    assert_eq!(mission.runtime.replace_configuration(&[1, 50]), Ok(3));
    mission.runtime.work(mission.peer).unwrap();
    assert_eq!(
        mission
            .runtime
            .application(mission.peer)
            .unwrap()
            .work_configuration,
        Some(expected_stamp(3, 50))
    );
}

#[test]
fn returned_failure_preserves_owned_error_peer_reply_and_configuration_history() {
    let mut mission = queued_failure();
    let controller = mission.controller;
    let error = mission
        .runtime
        .dispatch_one(mission.controller)
        .unwrap_err();
    // The older command and accepted self-reply are cleared. The in-flight
    // attempted command is excluded, and its accepted peer reply remains.
    assert_eq!(error.discarded_deliveries(), 2);
    inspect_failure_effects(&mut mission);
    let error = error.into_operation_error();
    let source = Error::source(&error).unwrap();
    assert_eq!(
        source.downcast_ref::<MessageFailure>(),
        Some(&MessageFailure::Requested(OwnedFault { code: [7, 19] }))
    );
    assert_eq!(
        source.source().unwrap().downcast_ref::<OwnedFault>(),
        Some(&OwnedFault { code: [7, 19] })
    );
    drop(mission);
    assert_eq!(
        error,
        MessageDispatchError::Application {
            application_id: controller,
            source: MessageFailure::Requested(OwnedFault { code: [7, 19] }),
        }
    );
}

#[test]
fn event_reporting_uses_the_same_configured_failure_and_cleanup_path() {
    let mut mission = queued_failure();
    let clock = ManualClock::from_elapsed(Duration::from_secs(9));
    let mut events = EventQueue::new(1).unwrap();
    let error = mission
        .runtime
        .dispatch_one_with_failure_event(mission.controller, 17, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 2);
    let (dispatch_error, attempt) = error.into_operation_error().into_parts();
    assert_eq!(
        dispatch_error,
        MessageDispatchError::Application {
            application_id: mission.controller,
            source: MessageFailure::Requested(OwnedFault { code: [7, 19] }),
        }
    );
    let attempt = attempt.unwrap();
    assert_eq!(attempt.outcome(), EventEmitOutcome::Recorded);
    assert_eq!(
        attempt.event().source(),
        EventSource::Application(mission.controller)
    );
    assert_eq!(
        attempt.event().timestamp(),
        EventTimestamp::from_elapsed(Duration::from_secs(9))
    );
    assert_eq!(events.dequeue(), Some(*attempt.event()));
    inspect_failure_effects(&mut mission);
}

#[test]
fn empty_and_nonrunning_dispatches_do_not_invoke_configuration_consumers() {
    let table = ConfigurationTable::<_, 2>::new(&[1, 40], validate_limit).unwrap();
    let mut mission = Mission::attach(Runtime::with_configuration(2, table).unwrap(), None);
    let error = mission
        .runtime
        .dispatch_one(mission.controller)
        .unwrap_err();
    assert_eq!(
        error.into_operation_error(),
        MessageDispatchError::Lifecycle(LifecycleError::NotRunning {
            application_id: mission.controller,
            state: ApplicationState::Registered,
        })
    );
    mission.start();
    assert_eq!(
        mission.runtime.dispatch_one(mission.controller),
        Ok(MessageDispatchOutcome::InboxEmpty)
    );
    mission.queue_command(10);
    assert_eq!(
        mission
            .runtime
            .stop(mission.controller)
            .unwrap()
            .discarded_deliveries(),
        1
    );
    let before = mission
        .runtime
        .application(mission.controller)
        .unwrap()
        .invocations;
    assert!(mission.runtime.dispatch_one(mission.controller).is_err());
    assert_unknown_dispatch(&mut mission);
    assert_eq!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .invocations,
        before
    );
    assert_eq!(
        mission
            .runtime
            .application(mission.controller)
            .unwrap()
            .invocation_count,
        0
    );
    assert_eq!(mission.runtime.replace_configuration(&[1, 75]), Ok(2));
    mission.runtime.restart(mission.controller).unwrap();
    assert_eq!(mission.handle_and_observe(75), expected_decision(2, 75, 75));
}

fn assert_unknown_dispatch(mission: &mut Mission) {
    let mut other = LifecycleRegistry::new(3).unwrap();
    other.register().unwrap();
    other.register().unwrap();
    let unknown = other.register().unwrap();
    assert_eq!(
        mission
            .runtime
            .dispatch_one(unknown)
            .unwrap_err()
            .into_operation_error(),
        MessageDispatchError::Lifecycle(LifecycleError::UnknownApplication {
            application_id: unknown,
        })
    );
}
