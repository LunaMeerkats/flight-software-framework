//! Runtime ownership of lifecycle-aware message availability.
//!
//! This module couples one fresh bounded inbox to every application in a
//! fully composed [`Runtime`]. Only running applications accept deliveries.
//! Stop and returned callback errors clear the selected inbox before returning,
//! while successful stopped-to-running restart exposes the already-empty inbox.

use std::convert::Infallible;
use std::error::Error;
use std::fmt;

use crate::application_messaging::{
    ApplicationMessageContext, MessageDispatchError, MessageDispatchOutcome, MessagingApplication,
};
use crate::clock::Clock;
use crate::events::EventQueue;
use crate::lifecycle::{ApplicationId, ApplicationState, LifecycleError};
use crate::messaging::{
    DeliveryStatus, InboxAccessError, Message, MessageBus, MessageBusCreateError, PublishError,
    PublishReport, PublishToError, RuntimeInboxConfig,
};
use crate::runtime::{
    Application, ApplicationConfigurationView, RunningCallbackError, Runtime,
    RuntimeConfigurationError, RuntimeRestartError, RuntimeStartError, RuntimeStopError,
    RuntimeWorkError,
};
use crate::runtime_events::{
    MessageDispatchEventError, RuntimeStartEventError, RuntimeStopEventError, RuntimeWorkEventError,
};
use crate::scheduling::{ScheduledWorkError, ScheduledWorkOutcome, WorkSchedule};

/// The reason a runtime could not take ownership of a message topology.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessagingRuntimeCreateErrorKind {
    /// The topology did not provide exactly one inbox per application.
    InboxCountMismatch {
        /// Number of application records already owned by the runtime.
        applications: usize,
        /// Number of supplied runtime inbox configurations.
        inboxes: usize,
    },
    /// An application had already left its initial registered state.
    ApplicationNotRegistered {
        /// Runtime-local identity of the record that was not attachable.
        application_id: ApplicationId,
        /// State observed before any message topology was constructed.
        state: ApplicationState,
    },
    /// The fresh bounded message topology was invalid or could not be reserved.
    MessageBus(MessageBusCreateError),
    /// Storage for one lifecycle-state snapshot entry per application could not
    /// be reserved.
    DispatchStateStorageAllocationFailed {
        /// Requested number of application-state entries.
        requested: usize,
    },
}

impl fmt::Display for MessagingRuntimeCreateErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InboxCountMismatch {
                applications,
                inboxes,
            } => write!(
                formatter,
                "runtime owns {applications} applications but received {inboxes} inboxes"
            ),
            Self::ApplicationNotRegistered {
                application_id,
                state,
            } => write!(
                formatter,
                "application {application_id:?} is {state:?}, not Registered"
            ),
            Self::MessageBus(error) => error.fmt(formatter),
            Self::DispatchStateStorageAllocationFailed { requested } => write!(
                formatter,
                "could not reserve dispatch state storage for {requested} applications"
            ),
        }
    }
}

impl Error for MessagingRuntimeCreateErrorKind {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MessageBus(error) => Some(error),
            Self::InboxCountMismatch { .. }
            | Self::ApplicationNotRegistered { .. }
            | Self::DispatchStateStorageAllocationFailed { .. } => None,
        }
    }
}

/// Failed lifecycle-aware messaging construction with the runtime preserved.
pub struct MessagingRuntimeCreateError<A, E = Infallible, const MAX_CONFIGURATION_BYTES: usize = 0>
{
    kind: MessagingRuntimeCreateErrorKind,
    runtime: Runtime<A, E, MAX_CONFIGURATION_BYTES>,
}

impl<A, E, const MAX_CONFIGURATION_BYTES: usize>
    MessagingRuntimeCreateError<A, E, MAX_CONFIGURATION_BYTES>
{
    /// Returns the construction failure without exposing owned applications.
    #[must_use]
    pub const fn kind(&self) -> MessagingRuntimeCreateErrorKind {
        self.kind
    }

    /// Borrows the unchanged runtime that could not be attached.
    #[must_use]
    pub const fn runtime(&self) -> &Runtime<A, E, MAX_CONFIGURATION_BYTES> {
        &self.runtime
    }

    /// Returns ownership of the unchanged runtime.
    #[must_use]
    pub fn into_runtime(self) -> Runtime<A, E, MAX_CONFIGURATION_BYTES> {
        self.runtime
    }
}

impl<A, E, const MAX_CONFIGURATION_BYTES: usize> fmt::Debug
    for MessagingRuntimeCreateError<A, E, MAX_CONFIGURATION_BYTES>
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MessagingRuntimeCreateError")
            .field("kind", &self.kind)
            .field("runtime", &"<preserved>")
            .finish()
    }
}

impl<A, E, const MAX_CONFIGURATION_BYTES: usize> fmt::Display
    for MessagingRuntimeCreateError<A, E, MAX_CONFIGURATION_BYTES>
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(formatter)
    }
}

impl<A, E, const MAX_CONFIGURATION_BYTES: usize> Error
    for MessagingRuntimeCreateError<A, E, MAX_CONFIGURATION_BYTES>
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.kind)
    }
}

/// A lifecycle or callback error plus deliveries cleared by that operation.
#[derive(Debug, Eq, PartialEq)]
pub struct MessagingOperationError<E> {
    operation_error: E,
    discarded_deliveries: usize,
}

impl<E> MessagingOperationError<E> {
    /// Borrows the original operation-specific runtime error.
    #[must_use]
    pub const fn operation_error(&self) -> &E {
        &self.operation_error
    }

    /// Returns the number of queued delivery records cleared by the operation.
    #[must_use]
    pub const fn discarded_deliveries(&self) -> usize {
        self.discarded_deliveries
    }

    /// Returns ownership of the original operation-specific runtime error.
    #[must_use]
    pub fn into_operation_error(self) -> E {
        self.operation_error
    }
}

impl<E: fmt::Display> fmt::Display for MessagingOperationError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.discarded_deliveries == 0 {
            return self.operation_error.fmt(formatter);
        }
        write!(
            formatter,
            "{}; discarded {} queued deliveries",
            self.operation_error, self.discarded_deliveries
        )
    }
}

impl<E: Error + 'static> Error for MessagingOperationError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.operation_error)
    }
}

/// Successful stop state and its exact queue-clearing result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MessagingStopOutcome {
    state: ApplicationState,
    discarded_deliveries: usize,
}

impl MessagingStopOutcome {
    /// Returns the stopped state committed before queue clearing.
    #[must_use]
    pub const fn state(&self) -> ApplicationState {
        self.state
    }

    /// Returns the number of queued delivery records cleared by this stop.
    #[must_use]
    pub const fn discarded_deliveries(&self) -> usize {
        self.discarded_deliveries
    }
}

/// A caller-driven runtime that owns a lifecycle-synchronized message bus.
///
/// Construction consumes a runtime whose complete application set is still
/// [`ApplicationState::Registered`] and creates one fresh empty inbox per
/// record. Registration is then frozen because neither inner component is
/// exposed mutably. Publication derives availability from runtime state:
/// only `Running` endpoints accept deliveries.
#[derive(Debug)]
pub struct MessagingRuntime<
    A,
    Topic,
    const MAX_PAYLOAD_BYTES: usize,
    E = Infallible,
    const MAX_CONFIGURATION_BYTES: usize = 0,
> {
    runtime: Runtime<A, E, MAX_CONFIGURATION_BYTES>,
    message_bus: MessageBus<Topic, MAX_PAYLOAD_BYTES>,
    dispatch_states: Vec<ApplicationState>,
}

impl<A, Topic: Copy + Eq, const MAX_PAYLOAD_BYTES: usize, E, const MAX_CONFIGURATION_BYTES: usize>
    MessagingRuntime<A, Topic, MAX_PAYLOAD_BYTES, E, MAX_CONFIGURATION_BYTES>
{
    /// Couples a fully composed registered runtime to one fresh inbox per app.
    ///
    /// The supplied configurations are copied in application-registration
    /// order. The caller does not provide identities, so a foreign issuer or
    /// incomplete topology cannot be attached accidentally.
    ///
    /// # Errors
    ///
    /// Returns the owned runtime inside [`MessagingRuntimeCreateError`] when
    /// counts differ, any application is no longer `Registered`, or fresh bus
    /// or dispatch-state storage cannot be reserved. No partial integration is
    /// returned.
    pub fn new(
        runtime: Runtime<A, E, MAX_CONFIGURATION_BYTES>,
        configurations: &[RuntimeInboxConfig<'_, Topic>],
    ) -> Result<Self, MessagingRuntimeCreateError<A, E, MAX_CONFIGURATION_BYTES>> {
        let application_count = runtime.len();
        if application_count != configurations.len() {
            return Err(Self::creation_error(
                runtime,
                MessagingRuntimeCreateErrorKind::InboxCountMismatch {
                    applications: application_count,
                    inboxes: configurations.len(),
                },
            ));
        }
        if let Some((application_id, state)) = runtime.first_non_registered() {
            return Err(Self::creation_error(
                runtime,
                MessagingRuntimeCreateErrorKind::ApplicationNotRegistered {
                    application_id,
                    state,
                },
            ));
        }

        let message_bus = match MessageBus::from_runtime_configs(configurations) {
            Ok(message_bus) => message_bus,
            Err(error) => {
                return Err(Self::creation_error(
                    runtime,
                    MessagingRuntimeCreateErrorKind::MessageBus(error),
                ));
            }
        };
        let dispatch_states = match create_dispatch_state_storage(application_count) {
            Ok(dispatch_states) => dispatch_states,
            Err(kind) => return Err(Self::creation_error(runtime, kind)),
        };
        Ok(Self {
            runtime,
            message_bus,
            dispatch_states,
        })
    }

    /// Returns the configured application-record limit.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.runtime.capacity()
    }

    /// Returns the current state of one owned application.
    ///
    /// # Errors
    ///
    /// Returns [`LifecycleError::UnknownApplication`] when the identity does
    /// not name an application in this runtime.
    pub fn state(&self, application_id: ApplicationId) -> Result<ApplicationState, LifecycleError> {
        self.runtime.state(application_id)
    }

    /// Borrows one owned application without invoking a callback or touching
    /// any inbox or lifecycle state.
    ///
    /// Every known record is accessible, including registered, stopped, and
    /// failed applications. The shared borrow exposes neither a mutable
    /// application nor the inner runtime. Application-defined interior
    /// mutation and shared-reference effects remain possible; this is not a
    /// recovery or arbitrary-code containment boundary.
    ///
    /// Scope the key to its issuing runtime. Equal-position keys from separate
    /// runtimes can address the corresponding record, as with [`Self::state`].
    ///
    /// # Errors
    ///
    /// Returns [`LifecycleError::UnknownApplication`] when the key does not
    /// name a record in this runtime.
    ///
    /// # Examples
    ///
    /// End inspection before invoking a mutable owner operation:
    ///
    /// ```
    /// use rust_flight_framework::{
    ///     Application, ApplicationId, MessagingRuntime,
    /// };
    ///
    /// fn inspect_then_start<A: Application>(
    ///     runtime: &mut MessagingRuntime<A, u8, 1>,
    ///     id: ApplicationId,
    /// ) {
    ///     let application = runtime.application(id).unwrap();
    ///     std::hint::black_box(application);
    ///     let _ = runtime.start(id);
    /// }
    /// ```
    ///
    /// A still-live application borrow prevents mutable owner use:
    ///
    /// ```compile_fail,E0502
    /// use rust_flight_framework::{
    ///     Application, ApplicationId, MessagingRuntime,
    /// };
    ///
    /// fn overlapping_inspection<A: Application>(
    ///     runtime: &mut MessagingRuntime<A, u8, 1>,
    ///     id: ApplicationId,
    /// ) {
    ///     let application = runtime.application(id).unwrap();
    ///     let _ = runtime.start(id);
    ///     std::hint::black_box(application);
    /// }
    /// ```
    pub fn application(&self, application_id: ApplicationId) -> Result<&A, LifecycleError> {
        self.runtime.application(application_id)
    }

    /// Borrows the active configuration without callbacks or inbox changes.
    ///
    /// Delegates to [`Runtime::configuration`], including absent versus empty
    /// content, original acceptance revisions and lifecycle-independent access.
    /// A live view borrows this owner; copied observations do not refresh.
    ///
    /// End inspection before exclusive owner use:
    ///
    /// ```
    /// use std::convert::Infallible;
    /// use rust_flight_framework::{
    ///     ConfigurationTable, MessagingRuntime, Runtime, RuntimeInboxConfig,
    /// };
    /// let table =
    ///     ConfigurationTable::<Infallible, 2>::new(&[1], |_| Ok(())).unwrap();
    /// let mut runtime =
    ///     Runtime::<(), _, 2>::with_configuration(1, table).unwrap();
    /// runtime.register(()).unwrap();
    /// let inboxes = [RuntimeInboxConfig::new(1, &[0_u8])];
    /// let mut runtime =
    ///     MessagingRuntime::<_, u8, 1, _, 2>::new(runtime, &inboxes).unwrap();
    /// let revision = runtime.configuration().unwrap().revision();
    /// runtime.replace_configuration(&[2]).unwrap();
    /// assert_eq!(revision, 1);
    /// assert_eq!(runtime.configuration().unwrap().bytes(), &[2]);
    /// ```
    ///
    /// A still-live view prevents exclusive owner use:
    ///
    /// ```compile_fail,E0502
    /// use std::convert::Infallible;
    /// use rust_flight_framework::{
    ///     ConfigurationTable, MessagingRuntime, Runtime, RuntimeInboxConfig,
    /// };
    /// let table =
    ///     ConfigurationTable::<Infallible, 2>::new(&[1], |_| Ok(())).unwrap();
    /// let mut runtime =
    ///     Runtime::<(), _, 2>::with_configuration(1, table).unwrap();
    /// runtime.register(()).unwrap();
    /// let inboxes = [RuntimeInboxConfig::new(1, &[0_u8])];
    /// let mut runtime =
    ///     MessagingRuntime::<_, u8, 1, _, 2>::new(runtime, &inboxes).unwrap();
    /// let view = runtime.configuration().unwrap();
    /// runtime.rollback_configuration().unwrap();
    /// std::hint::black_box(view.bytes());
    /// ```
    #[must_use]
    pub fn configuration(&self) -> Option<ApplicationConfigurationView<'_>> {
        self.runtime.configuration()
    }

    /// Validates and activates runtime configuration between callbacks.
    ///
    /// # Errors
    ///
    /// Preserves the inner runtime's typed unconfigured or table rejection.
    pub fn replace_configuration(
        &mut self,
        candidate: &[u8],
    ) -> Result<u64, RuntimeConfigurationError<E>> {
        self.runtime.replace_configuration(candidate)
    }

    /// Restores and consumes the runtime's retained rollback snapshot.
    ///
    /// # Errors
    ///
    /// Preserves the inner runtime's typed unconfigured or no-history outcome.
    pub fn rollback_configuration(&mut self) -> Result<u64, RuntimeConfigurationError<E>> {
        self.runtime.rollback_configuration()
    }

    /// Publishes to matching endpoints using current runtime state.
    ///
    /// Matching `Registered`, `Stopped`, and `Failed` applications remain in
    /// the ordered report as [`crate::DeliveryStatus::Unavailable`]. Only
    /// `Running` endpoints may enqueue.
    ///
    /// # Errors
    ///
    /// Returns [`PublishError::ReportAllocationFailed`] before any inbox is
    /// modified when the complete ordered report cannot be reserved.
    pub fn publish(
        &mut self,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
    ) -> Result<PublishReport, PublishError> {
        let runtime = &self.runtime;
        self.message_bus
            .publish_with_availability(message, |application_id| {
                runtime.state(application_id) == Ok(ApplicationState::Running)
            })
    }

    /// Attempts publication to one subscribed endpoint using current state.
    ///
    /// Only a `Running` subscriber may enqueue. A `Registered`, `Stopped` or
    /// `Failed` subscriber returns [`DeliveryStatus::Unavailable`], before
    /// capacity inspection. A running full inbox returns
    /// [`DeliveryStatus::InboxFull`] and retains its older entries. No peer
    /// inbox changes, and no publication report or retry history is allocated.
    ///
    /// The borrowed message remains caller-owned. The caller owns retry policy;
    /// repeated accepted attempts can enqueue repeated copies. Acceptance does
    /// not establish processing, and later stop or failure may clear the copy.
    ///
    /// # Errors
    ///
    /// Returns [`PublishToError::UnknownApplication`] for an unknown endpoint,
    /// then [`PublishToError::NotSubscribed`] for a known endpoint without the
    /// topic, before reading lifecycle availability or inspecting capacity.
    /// Both errors leave all inboxes unchanged. IDs remain runtime-local and
    /// cannot detect a same-position identity from another issuer.
    pub fn publish_to(
        &mut self,
        application_id: ApplicationId,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
    ) -> Result<DeliveryStatus, PublishToError> {
        let runtime = &self.runtime;
        self.message_bus
            .publish_to_with_availability(application_id, message, |application_id| {
                runtime.state(application_id) == Ok(ApplicationState::Running)
            })
    }

    /// Checks whether one application inbox subscribes to the borrowed topic.
    ///
    /// Scans the copied topic list using topic equality. The runtime allocates
    /// no storage, changes no queue and invokes no application callback.
    /// Lifecycle state and inbox fullness do not affect membership.
    /// A known inbox without the topic returns `Ok(false)`.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name an integrated inbox. Use an identity from this runtime.
    /// Same-position foreign identities cannot be distinguished.
    pub fn subscribes_to(
        &self,
        application_id: ApplicationId,
        topic: &Topic,
    ) -> Result<bool, InboxAccessError> {
        self.message_bus.subscribes_to(application_id, topic)
    }

    /// Returns the number of queued deliveries for one application.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name an integrated inbox.
    pub fn pending(&self, application_id: ApplicationId) -> Result<usize, InboxAccessError> {
        self.message_bus.pending(application_id)
    }

    /// Borrows the oldest queued delivery, or returns `Ok(None)` if empty.
    ///
    /// This host query delegates to [`MessageBus::inbox_front`]. It allocates
    /// no storage, copies no message and invokes no callback. It leaves every
    /// inbox and lifecycle state unchanged. Registered, stopped and failed
    /// applications normally have empty inboxes. Check [`Self::state`] for
    /// lifecycle information.
    ///
    /// Finish using the reference before dispatch or other mutable access.
    /// Inspection reserves nothing. Recheck after intervening operations,
    /// since dispatch can consume a head and stop or failure can clear it.
    /// Any explicit copies remain with the caller.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] for an unconfigured
    /// position. Same-position keys from other runtimes cannot be detected.
    ///
    /// # Examples
    ///
    /// Defer the head while its output is busy. Otherwise keep the normal
    /// dispatch outcome, including empty inbox or lifecycle rejection.
    ///
    /// ```
    /// use std::error::Error;
    /// use rust_flight_framework::{
    ///     ApplicationId, MessageDispatchOutcome, MessagingApplication,
    ///     MessagingRuntime,
    /// };
    ///
    /// fn try_dispatch<A: MessagingApplication<u8, 1>>(
    ///     runtime: &mut MessagingRuntime<A, u8, 1>,
    ///     id: ApplicationId,
    ///     busy_topic: u8,
    /// ) -> Result<Option<MessageDispatchOutcome>, Box<dyn Error>> {
    ///     if let Some(head) = runtime.inbox_front(id)?
    ///         && *head.topic() == busy_topic
    ///     {
    ///         return Ok(None);
    ///     }
    ///     Ok(Some(runtime.dispatch_one(id)?))
    /// }
    /// ```
    ///
    /// A live observation prevents an intervening dispatch.
    ///
    /// ```compile_fail,E0502
    /// use rust_flight_framework::{
    ///     ApplicationId, MessagingApplication, MessagingRuntime,
    /// };
    ///
    /// fn overlap<A: MessagingApplication<u8, 1>>(
    ///     runtime: &mut MessagingRuntime<A, u8, 1>,
    ///     id: ApplicationId,
    /// ) -> Result<Option<u8>, Box<dyn std::error::Error>> {
    ///     let head = runtime.inbox_front(id)?;
    ///     runtime.dispatch_one(id)?;
    ///     Ok(head.map(|message| *message.topic()))
    /// }
    /// ```
    pub fn inbox_front(
        &self,
        application_id: ApplicationId,
    ) -> Result<Option<&Message<Topic, MAX_PAYLOAD_BYTES>>, InboxAccessError> {
        self.message_bus.inbox_front(application_id)
    }

    /// Returns the configured logical slot limit for one application inbox.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name an integrated inbox.
    pub fn inbox_capacity(&self, application_id: ApplicationId) -> Result<usize, InboxAccessError> {
        self.message_bus.inbox_capacity(application_id)
    }

    /// Returns whether every configured slot in this inbox is occupied.
    ///
    /// This host query delegates to [`MessageBus::is_inbox_full`] without
    /// invoking callbacks or changing lifecycle state. An empty inbox
    /// returns `Ok(false)` even when its application cannot receive messages.
    /// Check [`Self::state`] and [`Self::subscribes_to`] separately as needed.
    ///
    /// No slot is reserved. Recheck after intervening work and always
    /// handle the publication result. Dispatch removes a head before the
    /// callback runs, so even a full inbox can accept a self-publication.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] for an unconfigured
    /// position. Same-position keys from other runtimes cannot be detected.
    pub fn is_inbox_full(&self, application_id: ApplicationId) -> Result<bool, InboxAccessError> {
        self.message_bus.is_inbox_full(application_id)
    }
}

impl<
    A: Application,
    Topic: Copy + Eq,
    const MAX_PAYLOAD_BYTES: usize,
    E,
    const MAX_CONFIGURATION_BYTES: usize,
> MessagingRuntime<A, Topic, MAX_PAYLOAD_BYTES, E, MAX_CONFIGURATION_BYTES>
{
    /// Starts a registered application and exposes its empty inbox on success.
    ///
    /// # Errors
    ///
    /// Preserves the operation-specific start error. A returned callback error
    /// commits terminal `Failed` and clears the selected inbox before return;
    /// the count is normally zero because registered endpoints are unavailable.
    pub fn start(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, MessagingOperationError<RuntimeStartError<A::StartError>>> {
        match self.runtime.start(application_id) {
            Ok(state) => Ok(state),
            Err(error @ RuntimeStartError::Application { .. }) => {
                Err(self.cleared_error(application_id, error))
            }
            Err(error @ RuntimeStartError::Lifecycle(_)) => {
                Err(MessagingOperationError::without_clearing(error))
            }
        }
    }

    /// Starts with selected inbox cleanup and opt-in failure reporting.
    ///
    /// Delegates exactly once to [`Self::start`]. A returned application error
    /// commits terminal [`ApplicationState::Failed`] and clears the selected
    /// inbox before reading `clock` once and attempting one bounded Error
    /// event. Event fields follow [`Runtime::start_with_failure_event`]. The
    /// clear count is normally zero because registered endpoints are empty
    /// and unavailable.
    ///
    /// Success retains the ordinary [`ApplicationState`], reads no clock and
    /// emits nothing. Lifecycle rejection preserves inboxes, reads no clock
    /// and emits nothing. Saturation preserves older events and returns the
    /// exact rejected event for explicit retry. No compensation, recovery or
    /// rollback is added; callbacks and clocks must return.
    ///
    /// # Errors
    ///
    /// Preserves the exact start error, discarded-delivery count and optional
    /// event attempt inside [`MessagingOperationError`]. Only a returned
    /// application error carries a [`crate::FailureEventAttempt`].
    pub fn start_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<
        ApplicationState,
        MessagingOperationError<RuntimeStartEventError<A::StartError, EventId>>,
    >
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.start(application_id)
            .map_err(|error| MessagingOperationError {
                operation_error: RuntimeStartEventError::from_start_error(
                    error.operation_error,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ),
                discarded_deliveries: error.discarded_deliveries,
            })
    }

    /// Runs one work callback while preserving lifecycle-derived availability.
    ///
    /// # Errors
    ///
    /// Preserves the operation-specific work error. A returned callback error
    /// commits terminal `Failed` and clears the selected inbox before return.
    /// Lifecycle rejection does not clear or otherwise mutate the inbox.
    pub fn work(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, MessagingOperationError<RuntimeWorkError<A::WorkError>>> {
        match self.runtime.work(application_id) {
            Ok(state) => Ok(state),
            Err(error @ RuntimeWorkError::Application { .. }) => {
                Err(self.cleared_error(application_id, error))
            }
            Err(error @ RuntimeWorkError::Lifecycle(_)) => {
                Err(MessagingOperationError::without_clearing(error))
            }
        }
    }

    /// Runs one work callback with inbox cleanup and opt-in failure reporting.
    ///
    /// Delegates first to [`Self::work`]. A returned application error commits
    /// terminal [`ApplicationState::Failed`] and clears only the selected
    /// inbox before reading `clock` once and attempting one bounded event.
    /// The event has the same source, severity, identifier, and timestamp
    /// semantics as [`Runtime::work_with_failure_event`].
    ///
    /// Success and lifecycle rejection read no clock and emit nothing. Queue
    /// saturation retains older events and returns the rejected event without
    /// retry. The caller retains ownership of the clock and event queue.
    ///
    /// # Errors
    ///
    /// Preserves the exact work error, discarded-delivery count, and optional
    /// failure-event attempt inside [`MessagingOperationError`]. Only a
    /// returned application error clears deliveries or attempts an event.
    pub fn work_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<
        ApplicationState,
        MessagingOperationError<RuntimeWorkEventError<A::WorkError, EventId>>,
    >
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.work(application_id)
            .map_err(|error| MessagingOperationError {
                operation_error: RuntimeWorkEventError::from_work_error(
                    error.operation_error,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ),
                discarded_deliveries: error.discarded_deliveries,
            })
    }

    /// Attempts at most one due work item through the messaging owner.
    ///
    /// A complete schedule reads no clock. Otherwise one reading decides
    /// whether to wait without mutation or consume the next due or overdue
    /// item before delegating to [`Self::work`]. Equal-time items retain their
    /// configured order. The caller retains the schedule and clock.
    ///
    /// Consumption is final on success, lifecycle rejection, or returned work
    /// error. Retry requires a separately configured item. Successful work
    /// leaves inboxes unchanged; an application error commits terminal
    /// [`ApplicationState::Failed`] and clears only the selected inbox. This
    /// operation performs ordinary work. It does not dispatch messages or emit
    /// events.
    ///
    /// # Errors
    ///
    /// Preserves the consumed item, observed instant, exact work error, and
    /// discarded-delivery count inside [`MessagingOperationError`]. Lifecycle
    /// rejection consumes its due item without invoking work or clearing any
    /// inbox. Subsequent calls can attempt later due peers.
    pub fn run_next_scheduled_work<C: Clock + ?Sized>(
        &mut self,
        schedule: &mut WorkSchedule,
        clock: &C,
    ) -> Result<ScheduledWorkOutcome, MessagingOperationError<ScheduledWorkError<A::WorkError>>>
    {
        schedule.run_next(clock, |scheduled_work, observed_at| {
            self.work(scheduled_work.application_id())
                .map_err(|error| MessagingOperationError {
                    operation_error: ScheduledWorkError::new(
                        scheduled_work,
                        observed_at,
                        error.operation_error,
                    ),
                    discarded_deliveries: error.discarded_deliveries,
                })
        })
    }

    /// Stops a running application and clears its inbox before returning.
    ///
    /// # Errors
    ///
    /// Preserves the operation-specific stop error. A returned callback error
    /// commits terminal `Failed` and clears the selected inbox. Lifecycle
    /// rejection does not clear or otherwise mutate the inbox.
    pub fn stop(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<MessagingStopOutcome, MessagingOperationError<RuntimeStopError<A::StopError>>> {
        match self.runtime.stop(application_id) {
            Ok(state) => Ok(MessagingStopOutcome {
                state,
                discarded_deliveries: self.message_bus.clear_runtime_inbox(application_id),
            }),
            Err(error @ RuntimeStopError::Application { .. }) => {
                Err(self.cleared_error(application_id, error))
            }
            Err(error @ RuntimeStopError::Lifecycle(_)) => {
                Err(MessagingOperationError::without_clearing(error))
            }
        }
    }

    /// Stops with selected inbox cleanup and opt-in failure reporting.
    ///
    /// Delegates exactly once to [`Self::stop`]. A returned application error
    /// commits terminal [`ApplicationState::Failed`] and clears the selected
    /// inbox before reading `clock` once and attempting one bounded Error
    /// event. Event fields follow [`Runtime::stop_with_failure_event`].
    ///
    /// Success retains the ordinary [`MessagingStopOutcome`], reads no clock
    /// and emits nothing. Lifecycle rejection also reads no clock and
    /// emits nothing. Saturation preserves older events and returns the exact
    /// rejected event for explicit retry. No recovery or rollback is added;
    /// the caller owns both services, and callbacks and clocks must return.
    ///
    /// # Errors
    ///
    /// Preserves the exact stop error, discarded-delivery count and optional
    /// event attempt inside [`MessagingOperationError`]. Only a returned
    /// application error carries a [`crate::FailureEventAttempt`].
    pub fn stop_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<
        MessagingStopOutcome,
        MessagingOperationError<RuntimeStopEventError<A::StopError, EventId>>,
    >
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.stop(application_id)
            .map_err(|error| MessagingOperationError {
                operation_error: RuntimeStopEventError::from_stop_error(
                    error.operation_error,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ),
                discarded_deliveries: error.discarded_deliveries,
            })
    }

    /// Restarts a stopped application and reconnects its already-empty inbox.
    ///
    /// Terminal `Failed` records cannot restart under LC1.
    ///
    /// # Errors
    ///
    /// Preserves the operation-specific restart error. A returned callback
    /// error commits terminal `Failed` and clears the selected inbox before
    /// return; the count is normally zero because stopped endpoints are empty.
    pub fn restart(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, MessagingOperationError<RuntimeRestartError<A::RestartError>>>
    {
        match self.runtime.restart(application_id) {
            Ok(state) => Ok(state),
            Err(error @ RuntimeRestartError::Application { .. }) => {
                Err(self.cleared_error(application_id, error))
            }
            Err(error @ RuntimeRestartError::Lifecycle(_)) => {
                Err(MessagingOperationError::without_clearing(error))
            }
        }
    }
}

impl<
    A: MessagingApplication<Topic, MAX_PAYLOAD_BYTES>,
    Topic: Copy + Eq,
    const MAX_PAYLOAD_BYTES: usize,
    E,
    const MAX_CONFIGURATION_BYTES: usize,
> MessagingRuntime<A, Topic, MAX_PAYLOAD_BYTES, E, MAX_CONFIGURATION_BYTES>
{
    /// Dispatches at most one oldest message to one running application.
    ///
    /// A running application with an empty inbox returns
    /// [`MessageDispatchOutcome::InboxEmpty`] without invoking application
    /// code. A dispatched message remains outside inbox capacity for the
    /// synchronous callback, whose context can publish through this same bus.
    /// The context borrows the current accepted configuration, when configured.
    /// Queued messages carry no implicit configuration revision.
    ///
    /// # Errors
    ///
    /// Identity or running-state rejection occurs before dequeue. A returned
    /// application error commits terminal `Failed`, drops the attempted
    /// in-flight message, and clears the selected application's remaining
    /// queued deliveries. The exact clear count excludes the in-flight item.
    /// Deliveries accepted by peers during the callback are not rolled back.
    pub fn dispatch_one(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<
        MessageDispatchOutcome,
        MessagingOperationError<MessageDispatchError<A::MessageError>>,
    > {
        self.validate_dispatch_state(application_id)?;
        self.runtime.copy_states_into(&mut self.dispatch_states);

        let result = self
            .runtime
            .invoke_running(application_id, |application, configuration| {
                let Some(message) = self.message_bus.dequeue_runtime_inbox(application_id) else {
                    return Ok(MessageDispatchOutcome::InboxEmpty);
                };
                let mut context = ApplicationMessageContext::new(
                    application_id,
                    &mut self.message_bus,
                    &self.dispatch_states,
                    configuration,
                );
                application.handle_message(&message, &mut context)?;
                Ok(MessageDispatchOutcome::Dispatched)
            });

        match result {
            Ok(outcome) => Ok(outcome),
            Err(RunningCallbackError::Lifecycle(error)) => Err(
                MessagingOperationError::without_clearing(MessageDispatchError::Lifecycle(error)),
            ),
            Err(RunningCallbackError::Application(source)) => Err(self.cleared_error(
                application_id,
                MessageDispatchError::Application {
                    application_id,
                    source,
                },
            )),
        }
    }

    /// Dispatches one message with opt-in returned-error event reporting.
    ///
    /// Delegates once to [`Self::dispatch_one`]. Only a returned application
    /// message error reads `clock` once and attempts one application-sourced
    /// [`crate::EventSeverity::Error`] event with the supplied identifier.
    /// Terminal Failed commitment and selected-inbox cleanup finish before
    /// reporting. The clear count excludes the attempted in-flight delivery
    /// and includes accepted self-publications still queued at failure;
    /// accepted peer publications remain intact.
    ///
    /// Empty, successful and lifecycle-rejected dispatches read no clock and
    /// emit nothing. Queue saturation preserves older events and retains the
    /// exact rejected event for explicit caller handling. No retry, rollback
    /// or recovery is automatic. The caller owns the clock and event queue.
    ///
    /// # Errors
    ///
    /// Preserves the complete dispatch error and discarded-delivery count in
    /// [`MessagingOperationError`]. Its [`MessageDispatchEventError`] carries
    /// a [`crate::FailureEventAttempt`] only for a returned application error.
    pub fn dispatch_one_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<
        MessageDispatchOutcome,
        MessagingOperationError<MessageDispatchEventError<A::MessageError, EventId>>,
    >
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.dispatch_one(application_id)
            .map_err(|error| MessagingOperationError {
                operation_error: MessageDispatchEventError::from_dispatch_error(
                    error.operation_error,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ),
                discarded_deliveries: error.discarded_deliveries,
            })
    }
}

impl<A, Topic: Copy + Eq, const MAX_PAYLOAD_BYTES: usize, E, const MAX_CONFIGURATION_BYTES: usize>
    MessagingRuntime<A, Topic, MAX_PAYLOAD_BYTES, E, MAX_CONFIGURATION_BYTES>
{
    fn creation_error(
        runtime: Runtime<A, E, MAX_CONFIGURATION_BYTES>,
        kind: MessagingRuntimeCreateErrorKind,
    ) -> MessagingRuntimeCreateError<A, E, MAX_CONFIGURATION_BYTES> {
        MessagingRuntimeCreateError { kind, runtime }
    }

    fn validate_dispatch_state<CallbackError>(
        &self,
        application_id: ApplicationId,
    ) -> Result<(), MessagingOperationError<MessageDispatchError<CallbackError>>> {
        match self.runtime.state(application_id) {
            Ok(ApplicationState::Running) => Ok(()),
            Ok(state) => Err(MessagingOperationError::without_clearing(
                MessageDispatchError::Lifecycle(LifecycleError::NotRunning {
                    application_id,
                    state,
                }),
            )),
            Err(error) => Err(MessagingOperationError::without_clearing(
                MessageDispatchError::Lifecycle(error),
            )),
        }
    }
}

impl<
    A: Application,
    Topic: Copy + Eq,
    const MAX_PAYLOAD_BYTES: usize,
    ConfigurationErrorType,
    const MAX_CONFIGURATION_BYTES: usize,
> MessagingRuntime<A, Topic, MAX_PAYLOAD_BYTES, ConfigurationErrorType, MAX_CONFIGURATION_BYTES>
{
    fn cleared_error<OperationError>(
        &mut self,
        application_id: ApplicationId,
        operation_error: OperationError,
    ) -> MessagingOperationError<OperationError> {
        MessagingOperationError {
            operation_error,
            discarded_deliveries: self.message_bus.clear_runtime_inbox(application_id),
        }
    }
}

impl<E> MessagingOperationError<E> {
    const fn without_clearing(operation_error: E) -> Self {
        Self {
            operation_error,
            discarded_deliveries: 0,
        }
    }
}

fn create_dispatch_state_storage(
    application_count: usize,
) -> Result<Vec<ApplicationState>, MessagingRuntimeCreateErrorKind> {
    let mut states = Vec::new();
    states.try_reserve_exact(application_count).map_err(|_| {
        MessagingRuntimeCreateErrorKind::DispatchStateStorageAllocationFailed {
            requested: application_count,
        }
    })?;
    states.resize(application_count, ApplicationState::Registered);
    Ok(states)
}
