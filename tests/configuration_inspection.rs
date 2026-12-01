//! Public-only host observations of the active runtime configuration.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;

use rust_flight_framework::{
    Application, ApplicationConfigurationView, ApplicationId, ApplicationMessageContext,
    ApplicationState, ApplicationWorkContext, ConfigurationError, ConfigurationTable,
    DeliveryStatus, Message, MessageDispatchOutcome, MessagingApplication, MessagingRuntime,
    Runtime, RuntimeConfigurationError, RuntimeInboxConfig, RuntimeWorkError,
};

const CONFIGURATION_BYTES: usize = 4;

type DirectRuntime = Runtime<ObservedApplication, ValidationError, CONFIGURATION_BYTES>;
type MessageRuntime =
    MessagingRuntime<ObservedApplication, (), 1, ValidationError, CONFIGURATION_BYTES>;

thread_local! {
    // The retained validator is a function pointer. Keep its test observations
    // isolated to the calling test thread and reset them before each fixture.
    static VALIDATIONS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Debug, Eq, PartialEq)]
struct ValidationError;

#[derive(Debug, Eq, PartialEq)]
struct WorkFailure {
    code: [u8; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stamp {
    revision: u64,
    bytes: [u8; CONFIGURATION_BYTES],
    length: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct CallbackCounts {
    starts: usize,
    works: usize,
    stops: usize,
    restarts: usize,
    messages: usize,
}

#[derive(Debug, Default)]
struct ObservedApplication {
    counts: CallbackCounts,
    fail_on_work: Option<usize>,
    work_configuration: Option<Stamp>,
    message_configuration: Option<Stamp>,
    last_message: Option<u8>,
}

impl fmt::Display for WorkFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "observed work fault {:?}", self.code)
    }
}

impl Error for WorkFailure {}

impl Application for ObservedApplication {
    type StartError = Infallible;
    type WorkError = WorkFailure;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        self.counts.starts += 1;
        Ok(())
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.counts.works += 1;
        self.work_configuration = context.configuration().map(stamp);
        if self.fail_on_work == Some(self.counts.works) {
            return Err(WorkFailure { code: [7, 9] });
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        self.counts.stops += 1;
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        self.counts.restarts += 1;
        Ok(())
    }
}

impl MessagingApplication<(), 1> for ObservedApplication {
    type MessageError = Infallible;

    fn handle_message(
        &mut self,
        message: &Message<(), 1>,
        context: &mut ApplicationMessageContext<'_, (), 1>,
    ) -> Result<(), Self::MessageError> {
        self.counts.messages += 1;
        self.message_configuration = context.configuration().map(stamp);
        self.last_message = message.payload().first().copied();
        Ok(())
    }
}

fn validate(bytes: &[u8]) -> Result<(), ValidationError> {
    VALIDATIONS.set(VALIDATIONS.get() + 1);
    if bytes.first() == Some(&0) {
        return Err(ValidationError);
    }
    Ok(())
}

fn configured(initial: &[u8]) -> DirectRuntime {
    VALIDATIONS.set(0);
    let table = ConfigurationTable::new(initial, validate).unwrap();
    Runtime::with_configuration(2, table).unwrap()
}

fn register_pair(runtime: &mut DirectRuntime, fail_on_work: Option<usize>) -> [ApplicationId; 2] {
    let selected = runtime
        .register(ObservedApplication {
            fail_on_work,
            ..ObservedApplication::default()
        })
        .unwrap();
    let peer = runtime.register(ObservedApplication::default()).unwrap();
    [selected, peer]
}

fn messaging(runtime: DirectRuntime) -> MessageRuntime {
    let inboxes = [RuntimeInboxConfig::new(2, &[()]); 2];
    MessagingRuntime::new(runtime, &inboxes).unwrap()
}

fn stamp(view: ApplicationConfigurationView<'_>) -> Stamp {
    let mut bytes = [0; CONFIGURATION_BYTES];
    bytes[..view.bytes().len()].copy_from_slice(view.bytes());
    Stamp {
        revision: view.revision(),
        bytes,
        length: view.bytes().len(),
    }
}

fn assert_view(view: Option<ApplicationConfigurationView<'_>>, revision: u64, bytes: &[u8]) {
    let view = view.unwrap();
    assert_eq!(view.revision(), revision);
    assert_eq!(view.bytes(), bytes);
}

fn publish_two(runtime: &mut MessageRuntime) {
    for value in [7, 8] {
        let message = Message::try_new((), &[value]).unwrap();
        let report = runtime.publish(&message).unwrap();
        assert_eq!(report.outcomes().len(), 2);
        assert!(
            report
                .outcomes()
                .iter()
                .all(|outcome| outcome.status() == DeliveryStatus::Delivered)
        );
    }
}

fn drain_peer_and_observe_configuration(runtime: &mut MessageRuntime, peer: ApplicationId) {
    for value in [7, 8] {
        runtime.dispatch_one(peer).unwrap();
        assert_eq!(runtime.application(peer).unwrap().last_message, Some(value));
        assert_eq!(
            runtime.application(peer).unwrap().message_configuration,
            runtime.configuration().map(stamp)
        );
    }
    runtime.work(peer).unwrap();
    assert_eq!(
        runtime.application(peer).unwrap().work_configuration,
        runtime.configuration().map(stamp)
    );
    assert_eq!(
        runtime.application(peer).unwrap().counts,
        CallbackCounts {
            starts: 1,
            works: 1,
            stops: 0,
            restarts: 0,
            messages: 2
        }
    );
    assert_eq!(runtime.pending(peer), Ok(0));
    assert_eq!(runtime.state(peer), Ok(ApplicationState::Running));
}

#[test]
fn unconfigured_inspection_needs_no_callbacks_or_application_trait() {
    let mut runtime = Runtime::<()>::new(1).unwrap();
    assert!(runtime.is_empty());
    assert_eq!(runtime.configuration(), None);
    assert_eq!(runtime.configuration(), None);
    runtime.register(()).unwrap();
    let inboxes = [RuntimeInboxConfig::new(1, &[()])];
    let runtime = MessagingRuntime::<_, (), 1>::new(runtime, &inboxes).unwrap();
    assert_eq!(runtime.configuration(), None);
    assert_eq!(runtime.configuration(), None);
}

#[test]
fn configured_empty_inspection_needs_no_callbacks_or_application_trait() {
    VALIDATIONS.set(0);
    let table = ConfigurationTable::<_, CONFIGURATION_BYTES>::new(&[], validate).unwrap();
    let mut runtime = Runtime::<(), _, CONFIGURATION_BYTES>::with_configuration(1, table).unwrap();
    assert!(runtime.is_empty());
    for _ in 0..3 {
        assert_view(runtime.configuration(), 1, &[]);
    }
    assert_eq!(VALIDATIONS.get(), 1);
    runtime.register(()).unwrap();
    let inboxes = [RuntimeInboxConfig::new(1, &[()])];
    let runtime =
        MessagingRuntime::<_, (), 1, _, CONFIGURATION_BYTES>::new(runtime, &inboxes).unwrap();
    for _ in 0..3 {
        assert_view(runtime.configuration(), 1, &[]);
    }
    assert_eq!(VALIDATIONS.get(), 1);
}

#[test]
fn direct_inspection_preserves_rejection_rollback_and_acceptance_lineage() {
    let mut runtime = configured(&[1, 40]);
    let [selected, peer] = register_pair(&mut runtime, None);
    let copied = stamp(runtime.configuration().unwrap());
    assert_view(runtime.configuration(), 1, &[1, 40]);
    assert_eq!(runtime.replace_configuration(&[1, 60]), Ok(2));
    for _ in 0..3 {
        assert_view(runtime.configuration(), 2, &[1, 60]);
    }
    assert_eq!(VALIDATIONS.get(), 2);
    assert_eq!(
        runtime.replace_configuration(&[0]),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::Rejected(ValidationError)
        ))
    );
    assert_eq!(
        runtime.replace_configuration(&[1; CONFIGURATION_BYTES + 1]),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::TooLarge {
                length: 5,
                maximum: CONFIGURATION_BYTES,
            }
        ))
    );
    assert_view(runtime.configuration(), 2, &[1, 60]);
    assert_eq!(VALIDATIONS.get(), 3);
    assert_eq!(runtime.rollback_configuration(), Ok(1));
    assert_view(runtime.configuration(), 1, &[1, 40]);
    assert_eq!(
        runtime.rollback_configuration(),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::NoRollbackAvailable
        ))
    );
    assert_eq!(runtime.replace_configuration(&[1]), Ok(3));
    assert_view(runtime.configuration(), 3, &[1]);
    assert_eq!(VALIDATIONS.get(), 4);
    assert_eq!(copied.revision, 1);
    assert_eq!(&copied.bytes[..copied.length], &[1, 40]);
    for identity in [selected, peer] {
        assert_eq!(runtime.state(identity), Ok(ApplicationState::Registered));
        assert_eq!(
            runtime.application(identity).unwrap().counts,
            CallbackCounts::default()
        );
    }
}

#[test]
fn messaging_inspection_preserves_rejection_rollback_and_acceptance_lineage() {
    let mut direct = configured(&[1, 40]);
    let identities = register_pair(&mut direct, None);
    let mut runtime = messaging(direct);
    let copied = stamp(runtime.configuration().unwrap());
    assert_view(runtime.configuration(), 1, &[1, 40]);
    assert_eq!(runtime.replace_configuration(&[1, 60]), Ok(2));
    for _ in 0..3 {
        assert_view(runtime.configuration(), 2, &[1, 60]);
    }
    assert_eq!(VALIDATIONS.get(), 2);
    assert_eq!(
        runtime.replace_configuration(&[0]),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::Rejected(ValidationError)
        ))
    );
    assert_eq!(
        runtime.replace_configuration(&[1; CONFIGURATION_BYTES + 1]),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::TooLarge {
                length: 5,
                maximum: CONFIGURATION_BYTES,
            }
        ))
    );
    assert_view(runtime.configuration(), 2, &[1, 60]);
    assert_eq!(VALIDATIONS.get(), 3);
    assert_eq!(runtime.rollback_configuration(), Ok(1));
    assert_view(runtime.configuration(), 1, &[1, 40]);
    assert_eq!(
        runtime.rollback_configuration(),
        Err(RuntimeConfigurationError::Table(
            ConfigurationError::NoRollbackAvailable
        ))
    );
    assert_eq!(runtime.replace_configuration(&[1]), Ok(3));
    assert_view(runtime.configuration(), 3, &[1]);
    assert_eq!(VALIDATIONS.get(), 4);
    assert_eq!(copied.revision, 1);
    assert_eq!(&copied.bytes[..copied.length], &[1, 40]);
    for identity in identities {
        assert_eq!(runtime.state(identity), Ok(ApplicationState::Registered));
        assert_eq!(runtime.pending(identity), Ok(0));
        assert_eq!(
            runtime.application(identity).unwrap().counts,
            CallbackCounts::default()
        );
    }
}

#[test]
fn direct_host_and_work_views_agree_across_stop_restart_and_returned_failure() {
    let mut runtime = configured(&[1, 40]);
    let [selected, peer] = register_pair(&mut runtime, Some(3));
    runtime.start(selected).unwrap();
    runtime.work(selected).unwrap();
    let first = runtime.application(selected).unwrap().work_configuration;
    assert_eq!(first, runtime.configuration().map(stamp));
    runtime.stop(selected).unwrap();
    assert_view(runtime.configuration(), 1, &[1, 40]);
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Stopped));
    assert_eq!(runtime.replace_configuration(&[1, 70]), Ok(2));
    assert_view(runtime.configuration(), 2, &[1, 70]);
    runtime.restart(selected).unwrap();
    runtime.work(selected).unwrap();
    assert_eq!(
        runtime.work(selected),
        Err(RuntimeWorkError::Application {
            application_id: selected,
            source: WorkFailure { code: [7, 9] },
        })
    );
    for _ in 0..3 {
        assert_view(runtime.configuration(), 2, &[1, 70]);
        assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    }
    let application = runtime.application(selected).unwrap();
    assert_eq!(
        application.work_configuration,
        runtime.configuration().map(stamp)
    );
    assert_ne!(application.work_configuration, first);
    assert_eq!(
        application.counts,
        CallbackCounts {
            starts: 1,
            works: 3,
            stops: 1,
            restarts: 1,
            messages: 0,
        }
    );
    runtime.start(peer).unwrap();
    runtime.work(peer).unwrap();
    assert_eq!(runtime.state(peer), Ok(ApplicationState::Running));
    assert_eq!(
        runtime.application(peer).unwrap().work_configuration,
        runtime.configuration().map(stamp)
    );
    assert_eq!(VALIDATIONS.get(), 2);
}

#[test]
fn messaging_host_inspection_preserves_fifo_and_peer_progress_after_failure() {
    let mut direct = configured(&[1, 40]);
    let [selected, peer] = register_pair(&mut direct, Some(2));
    let mut runtime = messaging(direct);
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    publish_two(&mut runtime);
    for identity in [selected, peer] {
        assert_view(runtime.configuration(), 1, &[1, 40]);
        assert_eq!(runtime.pending(identity), Ok(2));
        assert_eq!(runtime.application(identity).unwrap().counts.messages, 0);
    }
    assert_eq!(runtime.replace_configuration(&[1, 70]), Ok(2));
    assert_eq!(
        runtime.dispatch_one(selected),
        Ok(MessageDispatchOutcome::Dispatched)
    );
    runtime.work(selected).unwrap();
    assert_eq!(runtime.application(selected).unwrap().last_message, Some(7));
    assert_eq!(
        runtime.application(selected).unwrap().message_configuration,
        runtime.configuration().map(stamp)
    );
    assert_eq!(runtime.stop(selected).unwrap().discarded_deliveries(), 1);
    assert_view(runtime.configuration(), 2, &[1, 70]);
    runtime.restart(selected).unwrap();
    let message = Message::try_new((), &[9]).unwrap();
    runtime.publish_to(selected, &message).unwrap();
    let error = runtime.work(selected).unwrap_err();
    assert_eq!(error.discarded_deliveries(), 1);
    assert_eq!(
        error.operation_error(),
        &RuntimeWorkError::Application {
            application_id: selected,
            source: WorkFailure { code: [7, 9] },
        }
    );
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    for _ in 0..3 {
        assert_view(runtime.configuration(), 2, &[1, 70]);
        assert_eq!(runtime.pending(selected), Ok(0));
        assert_eq!(runtime.pending(peer), Ok(2));
    }
    drain_peer_and_observe_configuration(&mut runtime, peer);
    assert_eq!(
        runtime.application(selected).unwrap().counts,
        CallbackCounts {
            starts: 1,
            works: 2,
            stops: 1,
            restarts: 1,
            messages: 1
        }
    );
    assert_eq!(VALIDATIONS.get(), 2);
}
