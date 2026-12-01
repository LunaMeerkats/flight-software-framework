//! Owned application lifecycle, configuration, and work execution.
//!
//! This module adds synchronous start, caller-selected work, stop, and in-place
//! restart boundaries over the LC1 lifecycle vocabulary. Ordinary work receives
//! its runtime-local identity and one narrow immutable view of optional
//! runtime-owned configuration. This module deliberately omits automatic
//! dispatch, a general service context, factories, threads, executors, panic
//! containment, and recovery policy.
//! The messaging owner borrows the same view through the private callback path.

use std::convert::Infallible;
use std::error::Error;
use std::fmt;

use crate::configuration::{ConfigurationError, ConfigurationTable};
use crate::lifecycle::{
    ApplicationId, ApplicationState, LifecycleError, LifecycleOperation, next_state,
};

/// Immutable view of the active configuration for a host or callback.
///
/// The view exposes one table-local acceptance revision and only the used
/// bytes, without exposing the table's validator error type or inline bound.
/// Callers may copy either value; such copies are caller-owned and do
/// not change when the runtime later replaces or rolls back configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ApplicationConfigurationView<'a> {
    revision: u64,
    bytes: &'a [u8],
}

impl<'a> ApplicationConfigurationView<'a> {
    /// Returns the original acceptance revision of this snapshot.
    #[must_use]
    pub const fn revision(self) -> u64 {
        self.revision
    }

    /// Borrows the accepted bytes for the view's owner or callback lifetime.
    #[must_use]
    pub const fn bytes(self) -> &'a [u8] {
        self.bytes
    }

    fn from_table<E, const MAX_BYTES: usize>(table: &'a ConfigurationTable<E, MAX_BYTES>) -> Self {
        let snapshot = table.active();
        Self {
            revision: snapshot.revision(),
            bytes: snapshot.bytes(),
        }
    }
}

/// Framework access available during one ordinary application work callback.
///
/// The identity names the selected record in the runtime that invoked work and
/// remains unchanged across that record's in-place stop/restart cycle. It is
/// neither globally unique nor an authenticated identity.
///
/// Configuration is absent when the runtime was constructed with
/// [`Runtime::new`]. This context exposes no activation, rollback, lifecycle,
/// nested-work, clock, event, or messaging capability.
#[derive(Debug)]
pub struct ApplicationWorkContext<'a> {
    application_id: ApplicationId,
    configuration: Option<ApplicationConfigurationView<'a>>,
}

impl<'a> ApplicationWorkContext<'a> {
    /// Returns the invoking application's runtime-local identity.
    ///
    /// Scope the returned key to the runtime that issued it. Equal-position
    /// keys from separate runtimes can compare equal; the key provides no
    /// authentication or persistent mission identity.
    #[must_use]
    pub const fn application_id(&self) -> ApplicationId {
        self.application_id
    }

    /// Returns the active immutable configuration view, when one is owned.
    #[must_use]
    pub const fn configuration(&self) -> Option<ApplicationConfigurationView<'a>> {
        self.configuration
    }

    const fn new(
        application_id: ApplicationId,
        configuration: Option<ApplicationConfigurationView<'a>>,
    ) -> Self {
        Self {
            application_id,
            configuration,
        }
    }
}

/// The lifecycle and work behavior currently required by the owned runtime.
///
/// The runtime invokes these methods synchronously and starts no hidden work.
/// Only ordinary work receives its identity and a narrow configuration
/// context. Broader service and recovery behaviors remain deliberately absent.
pub trait Application {
    /// The concrete error returned by this application's start operation.
    type StartError: Error + 'static;

    /// Attempts to start the application.
    ///
    /// Panics and non-returning calls are outside this cooperative failure
    /// boundary.
    ///
    /// # Errors
    ///
    /// Returns an application-defined error when cooperative startup fails.
    /// The runtime retains that error in [`RuntimeStartError`] and moves the
    /// runtime record to terminal [`ApplicationState::Failed`].
    fn start(&mut self) -> Result<(), Self::StartError>;

    /// The concrete error returned by this application's work operation.
    type WorkError: Error + 'static;

    /// Attempts one caller-selected unit of application work.
    ///
    /// The runtime invokes this callback only while the application is
    /// [`ApplicationState::Running`]. Success retains that state. Panics and
    /// non-returning calls are outside this cooperative failure boundary.
    ///
    /// # Errors
    ///
    /// Returns an application-defined error when the cooperative work attempt
    /// fails. The runtime retains that error in [`RuntimeWorkError`] and moves
    /// the runtime record to terminal [`ApplicationState::Failed`].
    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError>;

    /// The concrete error returned by this application's stop operation.
    type StopError: Error + 'static;

    /// Attempts to stop the application.
    ///
    /// Success records only that this cooperative callback returned
    /// successfully; the runtime does not independently prove cleanup of
    /// application-owned resources.
    ///
    /// # Errors
    ///
    /// Returns an application-defined error when the cooperative stop attempt
    /// fails. The runtime retains that error in [`RuntimeStopError`] and moves
    /// the runtime record to terminal [`ApplicationState::Failed`].
    fn stop(&mut self) -> Result<(), Self::StopError>;

    /// The concrete error returned by this application's restart operation.
    type RestartError: Error + 'static;

    /// Attempts to restart the stopped application in place.
    ///
    /// The callback receives the same application value retained across its
    /// successful start and stop. The runtime does not reconstruct or reset
    /// application-owned state.
    ///
    /// # Errors
    ///
    /// Returns an application-defined error when cooperative restart fails.
    /// The runtime retains that error in [`RuntimeRestartError`] and moves the
    /// runtime record to terminal [`ApplicationState::Failed`].
    fn restart(&mut self) -> Result<(), Self::RestartError>;
}

/// Failure to construct bounded owned runtime storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeCreateError {
    /// The configured capacity was zero.
    ZeroCapacity,
    /// Storage for the configured number of owned application records could not
    /// be reserved.
    CapacityAllocationFailed {
        /// Requested number of owned application records.
        requested: usize,
    },
}

impl fmt::Display for RuntimeCreateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("application capacity must be positive"),
            Self::CapacityAllocationFailed { requested } => write!(
                formatter,
                "could not reserve runtime storage for {requested} applications"
            ),
        }
    }
}

impl Error for RuntimeCreateError {}

/// Failed configured-runtime construction with the validated table preserved.
pub struct RuntimeConfigurationCreateError<E, const MAX_CONFIGURATION_BYTES: usize> {
    kind: RuntimeCreateError,
    configuration: ConfigurationTable<E, MAX_CONFIGURATION_BYTES>,
}

impl<E, const MAX_CONFIGURATION_BYTES: usize>
    RuntimeConfigurationCreateError<E, MAX_CONFIGURATION_BYTES>
{
    /// Returns the runtime storage failure without exposing table internals.
    #[must_use]
    pub const fn kind(&self) -> RuntimeCreateError {
        self.kind
    }

    /// Borrows the unchanged table that the runtime could not own.
    #[must_use]
    pub const fn configuration(&self) -> &ConfigurationTable<E, MAX_CONFIGURATION_BYTES> {
        &self.configuration
    }

    /// Returns ownership of the unchanged validated table.
    #[must_use]
    pub fn into_configuration(self) -> ConfigurationTable<E, MAX_CONFIGURATION_BYTES> {
        self.configuration
    }
}

impl<E, const MAX_CONFIGURATION_BYTES: usize> fmt::Debug
    for RuntimeConfigurationCreateError<E, MAX_CONFIGURATION_BYTES>
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeConfigurationCreateError")
            .field("kind", &self.kind)
            .field("configuration", &"<preserved>")
            .finish()
    }
}

impl<E, const MAX_CONFIGURATION_BYTES: usize> fmt::Display
    for RuntimeConfigurationCreateError<E, MAX_CONFIGURATION_BYTES>
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(formatter)
    }
}

impl<E, const MAX_CONFIGURATION_BYTES: usize> Error
    for RuntimeConfigurationCreateError<E, MAX_CONFIGURATION_BYTES>
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.kind)
    }
}

/// A runtime configuration operation rejected before changing retained state.
#[derive(Debug, Eq, PartialEq)]
pub enum RuntimeConfigurationError<E> {
    /// This runtime was constructed without a configuration table.
    NotConfigured,
    /// The owned table rejected replacement or rollback.
    Table(ConfigurationError<E>),
}

impl<E: fmt::Display> fmt::Display for RuntimeConfigurationError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => formatter.write_str("runtime has no configuration table"),
            Self::Table(error) => error.fmt(formatter),
        }
    }
}

impl<E: Error + 'static> Error for RuntimeConfigurationError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NotConfigured => None,
            Self::Table(error) => Some(error),
        }
    }
}

/// A full runtime rejected an application while preserving caller ownership.
pub struct RuntimeRegistrationError<A> {
    capacity: usize,
    application: A,
}

impl<A> RuntimeRegistrationError<A> {
    /// Returns the configured application limit that was already full.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    /// Borrows the application value that was not registered.
    #[must_use]
    pub const fn application(&self) -> &A {
        &self.application
    }

    /// Returns ownership of the application value that was not registered.
    #[must_use]
    pub fn into_application(self) -> A {
        self.application
    }
}

impl<A> fmt::Debug for RuntimeRegistrationError<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeRegistrationError")
            .field("capacity", &self.capacity)
            .field("application", &"<preserved>")
            .finish()
    }
}

impl<A> fmt::Display for RuntimeRegistrationError<A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "application runtime is full at capacity {}",
            self.capacity
        )
    }
}

impl<A> Error for RuntimeRegistrationError<A> {}

/// A runtime start request rejected by lifecycle or failed by the application.
#[derive(Debug, Eq, PartialEq)]
pub enum RuntimeStartError<E> {
    /// Lifecycle validation rejected the request before application code ran.
    Lifecycle(LifecycleError),
    /// Application start returned a cooperative failure.
    Application {
        /// Runtime-local identity of the application that returned the error.
        application_id: ApplicationId,
        /// The original concrete error returned by [`Application::start`].
        source: E,
    },
}

impl<E: fmt::Display> fmt::Display for RuntimeStartError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lifecycle(error) => error.fmt(formatter),
            Self::Application {
                application_id,
                source,
            } => write!(
                formatter,
                "application {application_id:?} returned a start error: {source}"
            ),
        }
    }
}

impl<E: Error + 'static> Error for RuntimeStartError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lifecycle(error) => Some(error),
            Self::Application { source, .. } => Some(source),
        }
    }
}

/// A runtime work request rejected by lifecycle or failed by the application.
#[derive(Debug, Eq, PartialEq)]
pub enum RuntimeWorkError<E> {
    /// Lifecycle validation rejected the request before application code ran.
    Lifecycle(LifecycleError),
    /// Application work returned a cooperative failure.
    Application {
        /// Runtime-local identity of the application that returned the error.
        application_id: ApplicationId,
        /// The original concrete error returned by [`Application::work`].
        source: E,
    },
}

impl<E: fmt::Display> fmt::Display for RuntimeWorkError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lifecycle(error) => error.fmt(formatter),
            Self::Application {
                application_id,
                source,
            } => write!(
                formatter,
                "application {application_id:?} returned a work error: {source}"
            ),
        }
    }
}

impl<E: Error + 'static> Error for RuntimeWorkError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lifecycle(error) => Some(error),
            Self::Application { source, .. } => Some(source),
        }
    }
}

/// A runtime stop request rejected by lifecycle or failed by the application.
#[derive(Debug, Eq, PartialEq)]
pub enum RuntimeStopError<E> {
    /// Lifecycle validation rejected the request before application code ran.
    Lifecycle(LifecycleError),
    /// Application stop returned a cooperative failure.
    Application {
        /// Runtime-local identity of the application that returned the error.
        application_id: ApplicationId,
        /// The original concrete error returned by [`Application::stop`].
        source: E,
    },
}

impl<E: fmt::Display> fmt::Display for RuntimeStopError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lifecycle(error) => error.fmt(formatter),
            Self::Application {
                application_id,
                source,
            } => write!(
                formatter,
                "application {application_id:?} returned a stop error: {source}"
            ),
        }
    }
}

impl<E: Error + 'static> Error for RuntimeStopError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lifecycle(error) => Some(error),
            Self::Application { source, .. } => Some(source),
        }
    }
}

/// A runtime restart request rejected by lifecycle or failed by the
/// application.
#[derive(Debug, Eq, PartialEq)]
pub enum RuntimeRestartError<E> {
    /// Lifecycle validation rejected the request before application code ran.
    Lifecycle(LifecycleError),
    /// Application restart returned a cooperative failure.
    Application {
        /// Runtime-local identity of the application that returned the error.
        application_id: ApplicationId,
        /// The original concrete error returned by [`Application::restart`].
        source: E,
    },
}

impl<E: fmt::Display> fmt::Display for RuntimeRestartError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lifecycle(error) => error.fmt(formatter),
            Self::Application {
                application_id,
                source,
            } => write!(
                formatter,
                "application {application_id:?} returned a restart error: {source}"
            ),
        }
    }
}

impl<E: Error + 'static> Error for RuntimeRestartError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Lifecycle(error) => Some(error),
            Self::Application { source, .. } => Some(source),
        }
    }
}

#[derive(Debug)]
struct RuntimeRecord<A> {
    state: ApplicationState,
    application: A,
}

pub(crate) enum RunningCallbackError<E> {
    Lifecycle(LifecycleError),
    Application(E),
}

/// A finite-capacity, caller-driven owner of application values.
///
/// This pre-v0.1 slice supports registration, state inspection, and synchronous
/// start, caller-selected work, stop, and in-place restart. The concrete
/// application representation is selected by the mission. Different
/// application types can be composed explicitly in an enum without requiring
/// trait-object allocation.
///
/// Construction reserves storage for the configured record count. That bounds
/// the number of runtime records, not memory allocated inside application or
/// error values.
#[derive(Debug)]
pub struct Runtime<A, E = Infallible, const MAX_CONFIGURATION_BYTES: usize = 0> {
    records: Vec<RuntimeRecord<A>>,
    max_applications: usize,
    configuration: Option<ConfigurationTable<E, MAX_CONFIGURATION_BYTES>>,
}

impl<A> Runtime<A> {
    /// Creates owned runtime storage with a positive fixed record capacity.
    ///
    /// # Errors
    ///
    /// Returns an error when capacity is zero or record storage cannot be
    /// reserved without panicking.
    pub fn new(max_applications: usize) -> Result<Self, RuntimeCreateError> {
        let records = create_record_storage(max_applications)?;
        Ok(Self {
            records,
            max_applications,
            configuration: None,
        })
    }
}

impl<A, E, const MAX_CONFIGURATION_BYTES: usize> Runtime<A, E, MAX_CONFIGURATION_BYTES> {
    /// Creates bounded runtime storage that owns an already validated table.
    ///
    /// The complete table lineage, including rollback history and revision
    /// high-water mark, is moved unchanged. Configuration can be supplied only
    /// at construction; this runtime exposes no later attachment or detachment.
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeConfigurationCreateError`] when application-record
    /// storage cannot be created. The error preserves ownership of the
    /// unchanged table for explicit caller recovery.
    pub fn with_configuration(
        max_applications: usize,
        configuration: ConfigurationTable<E, MAX_CONFIGURATION_BYTES>,
    ) -> Result<Self, RuntimeConfigurationCreateError<E, MAX_CONFIGURATION_BYTES>> {
        let records = match create_record_storage(max_applications) {
            Ok(records) => records,
            Err(kind) => {
                return Err(RuntimeConfigurationCreateError {
                    kind,
                    configuration,
                });
            }
        };
        Ok(Self {
            records,
            max_applications,
            configuration: Some(configuration),
        })
    }

    /// Returns the configured owned application limit.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.max_applications
    }

    /// Returns the number of applications owned by this runtime.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns whether this runtime owns no applications.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Transfers an application into the runtime in
    /// [`ApplicationState::Registered`].
    ///
    /// # Errors
    ///
    /// A full runtime returns the rejected value inside
    /// [`RuntimeRegistrationError`] without changing existing records.
    pub fn register(
        &mut self,
        application: A,
    ) -> Result<ApplicationId, RuntimeRegistrationError<A>> {
        if self.records.len() >= self.max_applications {
            return Err(RuntimeRegistrationError {
                capacity: self.max_applications,
                application,
            });
        }

        let application_id = ApplicationId::from_index(self.records.len());
        self.records.push(RuntimeRecord {
            state: ApplicationState::Registered,
            application,
        });
        Ok(application_id)
    }

    /// Returns the current state of an owned application.
    ///
    /// # Errors
    ///
    /// Returns [`LifecycleError::UnknownApplication`] when the identity does
    /// not name a record in this runtime.
    pub fn state(&self, application_id: ApplicationId) -> Result<ApplicationState, LifecycleError> {
        let record = self.record(application_id)?;
        Ok(record.state)
    }

    /// Borrows one owned application for shared inspection between callbacks.
    ///
    /// Every known record is accessible, including registered, stopped, and
    /// failed applications. Lookup invokes no callback and changes no lifecycle
    /// state. The borrow remains tied to this owner; no mutable application
    /// reference is exposed. Application-defined interior mutation and effects
    /// through shared-reference methods remain possible.
    ///
    /// Scope the key to its issuing runtime. Equal-position keys from separate
    /// runtimes can address the corresponding record; lookup does not detect
    /// that foreign origin or establish authentication or recovery.
    ///
    /// # Errors
    ///
    /// Returns [`LifecycleError::UnknownApplication`] when the key does not
    /// name a record in this runtime.
    ///
    /// # Examples
    ///
    /// Applications need no lifecycle trait merely to be registered or read:
    ///
    /// ```
    /// use rust_flight_framework::Runtime;
    ///
    /// let mut values = vec![1_u8];
    /// values.push(2);
    /// let mut runtime = Runtime::new(1).unwrap();
    /// let id = runtime.register(values).unwrap();
    /// assert_eq!(runtime.application(id).unwrap(), &[1, 2]);
    /// ```
    ///
    /// Ordinary mutable application methods cannot use the shared reference:
    ///
    /// ```compile_fail,E0596
    /// use rust_flight_framework::Runtime;
    ///
    /// let mut runtime = Runtime::new(1).unwrap();
    /// let id = runtime.register(Vec::<u8>::new()).unwrap();
    /// runtime.application(id).unwrap().push(1);
    /// ```
    pub fn application(&self, application_id: ApplicationId) -> Result<&A, LifecycleError> {
        Ok(&self.record(application_id)?.application)
    }

    /// Borrows active configuration without invoking a callback or validator.
    ///
    /// Returns `None` only when no table is owned. A configured empty table
    /// returns `Some` with empty bytes. Inspection requires no application and
    /// changes no lifecycle, revision or rollback history. The view exposes
    /// only used bytes and the original table-local acceptance revision;
    /// rollback may restore an earlier revision. Copied observations do not
    /// refresh after later changes.
    ///
    /// End use of the borrowed view before any exclusive owner operation:
    ///
    /// ```
    /// use std::convert::Infallible;
    /// use rust_flight_framework::{ConfigurationTable, Runtime};
    /// let table =
    ///     ConfigurationTable::<Infallible, 2>::new(&[1], |_| Ok(())).unwrap();
    /// let mut runtime =
    ///     Runtime::<(), _, 2>::with_configuration(1, table).unwrap();
    /// let revision = runtime.configuration().unwrap().revision();
    /// runtime.replace_configuration(&[2]).unwrap();
    /// assert_eq!(revision, 1);
    /// assert_eq!(runtime.configuration().unwrap().bytes(), &[2]);
    /// ```
    ///
    /// A still-live view prevents replacement:
    ///
    /// ```compile_fail,E0502
    /// use std::convert::Infallible;
    /// use rust_flight_framework::{ConfigurationTable, Runtime};
    /// let table =
    ///     ConfigurationTable::<Infallible, 2>::new(&[1], |_| Ok(())).unwrap();
    /// let mut runtime =
    ///     Runtime::<(), _, 2>::with_configuration(1, table).unwrap();
    /// let view = runtime.configuration().unwrap();
    /// runtime.replace_configuration(&[2]).unwrap();
    /// std::hint::black_box(view.bytes());
    /// ```
    #[must_use]
    pub fn configuration(&self) -> Option<ApplicationConfigurationView<'_>> {
        self.configuration
            .as_ref()
            .map(ApplicationConfigurationView::from_table)
    }

    /// Validates and activates a replacement at a caller-selected safe point.
    ///
    /// The retained table applies its byte bound, validator, revision, and
    /// rollback rules before mutation. Subsequent work and message callbacks
    /// observe the accepted snapshot; queued messages do not bind a revision.
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeConfigurationError::NotConfigured`] when this runtime
    /// owns no table. Otherwise preserves the exact [`ConfigurationError`] and
    /// the table's rejection-without-mutation behavior.
    pub fn replace_configuration(
        &mut self,
        candidate: &[u8],
    ) -> Result<u64, RuntimeConfigurationError<E>> {
        self.configuration
            .as_mut()
            .ok_or(RuntimeConfigurationError::NotConfigured)?
            .replace(candidate)
            .map_err(RuntimeConfigurationError::Table)
    }

    /// Restores and consumes the retained rollback snapshot at a safe point.
    ///
    /// The restored snapshot keeps its original revision. Later replacement
    /// continues above the table's unchanged revision high-water mark.
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeConfigurationError::NotConfigured`] when this runtime
    /// owns no table, or the table's exact no-history error otherwise.
    pub fn rollback_configuration(&mut self) -> Result<u64, RuntimeConfigurationError<E>> {
        self.configuration
            .as_mut()
            .ok_or(RuntimeConfigurationError::NotConfigured)?
            .rollback()
            .map_err(RuntimeConfigurationError::Table)
    }
}

impl<A: Application, E, const MAX_CONFIGURATION_BYTES: usize>
    Runtime<A, E, MAX_CONFIGURATION_BYTES>
{
    /// Invokes application start after validating `Registered -> Running`.
    ///
    /// Success commits [`ApplicationState::Running`]. A returned application
    /// error is preserved in [`RuntimeStartError::Application`] and commits
    /// terminal [`ApplicationState::Failed`].
    ///
    /// # Errors
    ///
    /// Invalid or unknown lifecycle requests return
    /// [`RuntimeStartError::Lifecycle`] before application code is invoked.
    /// Cooperative application failure returns
    /// [`RuntimeStartError::Application`].
    pub fn start(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, RuntimeStartError<A::StartError>> {
        let record = self
            .record_mut(application_id)
            .map_err(RuntimeStartError::Lifecycle)?;
        let current = record.state;

        if next_state(current, LifecycleOperation::Start) != Some(ApplicationState::Running) {
            return Err(RuntimeStartError::Lifecycle(
                LifecycleError::InvalidTransition {
                    application_id,
                    state: current,
                    operation: LifecycleOperation::Start,
                },
            ));
        }

        match record.application.start() {
            Ok(()) => {
                record.state = ApplicationState::Running;
                Ok(ApplicationState::Running)
            }
            Err(source) => {
                record.state = ApplicationState::Failed;
                Err(RuntimeStartError::Application {
                    application_id,
                    source,
                })
            }
        }
    }

    /// Invokes one unit of application work while the record is running.
    ///
    /// Success retains [`ApplicationState::Running`]. A returned application
    /// error is preserved in [`RuntimeWorkError::Application`] and commits
    /// terminal [`ApplicationState::Failed`].
    ///
    /// # Errors
    ///
    /// Unknown applications and applications that are not running return
    /// [`RuntimeWorkError::Lifecycle`] before application code is invoked.
    /// Cooperative application failure returns
    /// [`RuntimeWorkError::Application`].
    pub fn work(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, RuntimeWorkError<A::WorkError>> {
        match self.invoke_running(application_id, |application, configuration| {
            let context = ApplicationWorkContext::new(application_id, configuration);
            application.work(context)?;
            Ok(ApplicationState::Running)
        }) {
            Ok(state) => Ok(state),
            Err(RunningCallbackError::Lifecycle(error)) => Err(RuntimeWorkError::Lifecycle(error)),
            Err(RunningCallbackError::Application(source)) => Err(RuntimeWorkError::Application {
                application_id,
                source,
            }),
        }
    }

    /// Invokes application stop after validating `Running -> Stopped`.
    ///
    /// Success commits [`ApplicationState::Stopped`]. A returned application
    /// error is preserved in [`RuntimeStopError::Application`] and commits
    /// terminal [`ApplicationState::Failed`].
    ///
    /// # Errors
    ///
    /// Invalid or unknown lifecycle requests return
    /// [`RuntimeStopError::Lifecycle`] before application code is invoked.
    /// Cooperative application failure returns
    /// [`RuntimeStopError::Application`].
    pub fn stop(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, RuntimeStopError<A::StopError>> {
        let record = self
            .record_mut(application_id)
            .map_err(RuntimeStopError::Lifecycle)?;
        let current = record.state;

        if next_state(current, LifecycleOperation::Stop) != Some(ApplicationState::Stopped) {
            return Err(RuntimeStopError::Lifecycle(
                LifecycleError::InvalidTransition {
                    application_id,
                    state: current,
                    operation: LifecycleOperation::Stop,
                },
            ));
        }

        match record.application.stop() {
            Ok(()) => {
                record.state = ApplicationState::Stopped;
                Ok(ApplicationState::Stopped)
            }
            Err(source) => {
                record.state = ApplicationState::Failed;
                Err(RuntimeStopError::Application {
                    application_id,
                    source,
                })
            }
        }
    }

    /// Invokes application restart after validating `Stopped -> Running`.
    ///
    /// The callback mutably borrows the same application value retained across
    /// start and stop. Success commits [`ApplicationState::Running`]. A
    /// returned application error is preserved in
    /// [`RuntimeRestartError::Application`] and commits terminal
    /// [`ApplicationState::Failed`].
    ///
    /// # Errors
    ///
    /// Invalid or unknown lifecycle requests return
    /// [`RuntimeRestartError::Lifecycle`] before application code is invoked.
    /// Cooperative application failure returns
    /// [`RuntimeRestartError::Application`].
    pub fn restart(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<ApplicationState, RuntimeRestartError<A::RestartError>> {
        let record = self
            .record_mut(application_id)
            .map_err(RuntimeRestartError::Lifecycle)?;
        let current = record.state;

        if next_state(current, LifecycleOperation::Restart) != Some(ApplicationState::Running) {
            return Err(RuntimeRestartError::Lifecycle(
                LifecycleError::InvalidTransition {
                    application_id,
                    state: current,
                    operation: LifecycleOperation::Restart,
                },
            ));
        }

        match record.application.restart() {
            Ok(()) => {
                record.state = ApplicationState::Running;
                Ok(ApplicationState::Running)
            }
            Err(source) => {
                record.state = ApplicationState::Failed;
                Err(RuntimeRestartError::Application {
                    application_id,
                    source,
                })
            }
        }
    }
}

impl<A, E, const MAX_CONFIGURATION_BYTES: usize> Runtime<A, E, MAX_CONFIGURATION_BYTES> {
    pub(crate) fn copy_states_into(&self, destination: &mut [ApplicationState]) {
        assert_eq!(
            destination.len(),
            self.records.len(),
            "dispatch state storage must match the frozen runtime topology"
        );
        for (state, record) in destination.iter_mut().zip(&self.records) {
            *state = record.state;
        }
    }

    pub(crate) fn invoke_running<T, CallbackError>(
        &mut self,
        application_id: ApplicationId,
        callback: impl FnOnce(
            &mut A,
            Option<ApplicationConfigurationView<'_>>,
        ) -> Result<T, CallbackError>,
    ) -> Result<T, RunningCallbackError<CallbackError>> {
        let (records, configuration) = (&mut self.records, &self.configuration);
        let configuration = configuration
            .as_ref()
            .map(ApplicationConfigurationView::from_table);
        invoke_running_record(records, application_id, |application| {
            callback(application, configuration)
        })
    }

    pub(crate) fn first_non_registered(&self) -> Option<(ApplicationId, ApplicationState)> {
        self.records
            .iter()
            .enumerate()
            .find(|(_, record)| record.state != ApplicationState::Registered)
            .map(|(index, record)| (ApplicationId::from_index(index), record.state))
    }

    fn record(&self, application_id: ApplicationId) -> Result<&RuntimeRecord<A>, LifecycleError> {
        self.records
            .get(application_id.index())
            .ok_or(LifecycleError::UnknownApplication { application_id })
    }

    fn record_mut(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<&mut RuntimeRecord<A>, LifecycleError> {
        self.records
            .get_mut(application_id.index())
            .ok_or(LifecycleError::UnknownApplication { application_id })
    }
}

fn create_record_storage<A>(
    max_applications: usize,
) -> Result<Vec<RuntimeRecord<A>>, RuntimeCreateError> {
    if max_applications == 0 {
        return Err(RuntimeCreateError::ZeroCapacity);
    }

    let mut records = Vec::new();
    records.try_reserve_exact(max_applications).map_err(|_| {
        RuntimeCreateError::CapacityAllocationFailed {
            requested: max_applications,
        }
    })?;
    Ok(records)
}

fn invoke_running_record<A, T, E>(
    records: &mut [RuntimeRecord<A>],
    application_id: ApplicationId,
    callback: impl FnOnce(&mut A) -> Result<T, E>,
) -> Result<T, RunningCallbackError<E>> {
    let record = records
        .get_mut(application_id.index())
        .ok_or(LifecycleError::UnknownApplication { application_id })
        .map_err(RunningCallbackError::Lifecycle)?;
    let current = record.state;
    if current != ApplicationState::Running {
        return Err(RunningCallbackError::Lifecycle(
            LifecycleError::NotRunning {
                application_id,
                state: current,
            },
        ));
    }

    match callback(&mut record.application) {
        Ok(value) => {
            record.state = ApplicationState::Running;
            Ok(value)
        }
        Err(source) => {
            record.state = ApplicationState::Failed;
            Err(RunningCallbackError::Application(source))
        }
    }
}
