//! Runtime integration for cooperative application failure events.
//!
//! This module composes synchronous start, work, stop and message errors with
//! the injected-clock and bounded-event boundaries. Reporting does not attach a
//! clock or event queue permanently to either runtime owner.

use std::error::Error;
use std::fmt;

use crate::application_messaging::MessageDispatchError;
use crate::clock::Clock;
use crate::events::{
    Event, EventEmitOutcome, EventQueue, EventSeverity, EventSource, EventTimestamp,
};
use crate::lifecycle::{ApplicationId, ApplicationState};
use crate::runtime::{Application, Runtime, RuntimeStartError, RuntimeStopError, RuntimeWorkError};

/// One runtime-generated failure event and its bounded queue outcome.
///
/// The event remains available after either outcome. When the queue was full,
/// a caller can therefore inspect or explicitly retry the exact event with its
/// original failure timestamp. Such a retry is never automatic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FailureEventAttempt<EventId: Copy> {
    event: Event<EventId>,
    outcome: EventEmitOutcome,
}

impl<EventId: Copy> FailureEventAttempt<EventId> {
    /// Borrows the exact event supplied to the bounded queue.
    #[must_use]
    pub const fn event(&self) -> &Event<EventId> {
        &self.event
    }

    /// Returns the bounded queue's result for the event attempt.
    pub const fn outcome(&self) -> EventEmitOutcome {
        self.outcome
    }

    /// Returns the event and queue outcome as caller-owned values.
    #[must_use = "the event and emission outcome may require explicit caller handling"]
    pub fn into_parts(self) -> (Event<EventId>, EventEmitOutcome) {
        (self.event, self.outcome)
    }
}

/// Start failure with an optional cooperative failure-event attempt.
///
/// Only [`RuntimeStartError::Application`] carries an attempt. Lifecycle
/// rejection reads no clock and has no attempt. When returned through a
/// [`crate::MessagingOperationError`], the enclosing wrapper retains the
/// selected inbox's exact discarded-delivery count.
#[derive(Debug, Eq, PartialEq)]
pub struct RuntimeStartEventError<E, EventId: Copy> {
    start_error: RuntimeStartError<E>,
    failure_event_attempt: Option<FailureEventAttempt<EventId>>,
}

/// Failure from work that also reports cooperative application errors as
/// events.
///
/// [`RuntimeWorkEventError::failure_event_attempt`] is `Some` exactly when
/// [`RuntimeWorkEventError::work_error`] is
/// [`RuntimeWorkError::Application`]. Lifecycle rejection occurs before
/// application code, reads no clock, and has no failure-event attempt.
#[derive(Debug, Eq, PartialEq)]
pub struct RuntimeWorkEventError<E, EventId: Copy> {
    work_error: RuntimeWorkError<E>,
    failure_event_attempt: Option<FailureEventAttempt<EventId>>,
}

/// Stop failure with an optional cooperative failure-event attempt.
///
/// Only [`RuntimeStopError::Application`] carries an attempt. Lifecycle
/// rejection reads no clock and has no attempt. When returned through a
/// [`crate::MessagingOperationError`], the enclosing wrapper retains the
/// selected inbox's exact discarded-delivery count.
#[derive(Debug, Eq, PartialEq)]
pub struct RuntimeStopEventError<E, EventId: Copy> {
    stop_error: RuntimeStopError<E>,
    failure_event_attempt: Option<FailureEventAttempt<EventId>>,
}

/// Message-dispatch failure with an optional cooperative failure-event attempt.
///
/// Only [`MessageDispatchError::Application`] carries an attempt. Lifecycle
/// rejection reads no clock and has no attempt. The enclosing
/// [`crate::MessagingOperationError`] retains the selected inbox's clear count.
#[derive(Debug, Eq, PartialEq)]
pub struct MessageDispatchEventError<E, EventId: Copy> {
    dispatch_error: MessageDispatchError<E>,
    failure_event_attempt: Option<FailureEventAttempt<EventId>>,
}

impl<E, EventId: Copy> RuntimeStartEventError<E, EventId> {
    /// Borrows the complete error returned by the ordinary runtime start path.
    #[must_use]
    pub const fn start_error(&self) -> &RuntimeStartError<E> {
        &self.start_error
    }

    /// Borrows the exact application failure-event attempt, when one occurred.
    #[must_use]
    pub const fn failure_event_attempt(&self) -> Option<&FailureEventAttempt<EventId>> {
        self.failure_event_attempt.as_ref()
    }

    /// Returns the complete start error without event-attempt context.
    #[must_use]
    pub fn into_start_error(self) -> RuntimeStartError<E> {
        self.start_error
    }

    /// Returns the complete start error and optional event attempt.
    #[must_use]
    pub fn into_parts(self) -> (RuntimeStartError<E>, Option<FailureEventAttempt<EventId>>) {
        (self.start_error, self.failure_event_attempt)
    }
}

impl<E: fmt::Display, EventId: Copy> fmt::Display for RuntimeStartEventError<E, EventId> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.start_error, formatter)?;
        if let Some(attempt) = self.failure_event_attempt
            && let EventEmitOutcome::QueueFull { capacity } = attempt.outcome()
        {
            write!(
                formatter,
                "; failure event was rejected at queue capacity {capacity}"
            )?;
        }
        Ok(())
    }
}

impl<E, EventId> Error for RuntimeStartEventError<E, EventId>
where
    E: Error + 'static,
    EventId: Copy + fmt::Debug,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.start_error)
    }
}

impl<E, EventId: Copy> MessageDispatchEventError<E, EventId> {
    /// Borrows the complete error from the ordinary message-dispatch path.
    #[must_use]
    pub const fn dispatch_error(&self) -> &MessageDispatchError<E> {
        &self.dispatch_error
    }

    /// Borrows the exact application failure-event attempt, when one occurred.
    #[must_use]
    pub const fn failure_event_attempt(&self) -> Option<&FailureEventAttempt<EventId>> {
        self.failure_event_attempt.as_ref()
    }

    /// Returns the complete dispatch error without event-attempt context.
    #[must_use]
    pub fn into_dispatch_error(self) -> MessageDispatchError<E> {
        self.dispatch_error
    }

    /// Returns the complete dispatch error and optional event attempt.
    #[must_use]
    pub fn into_parts(
        self,
    ) -> (
        MessageDispatchError<E>,
        Option<FailureEventAttempt<EventId>>,
    ) {
        (self.dispatch_error, self.failure_event_attempt)
    }
}

impl<E: fmt::Display, EventId: Copy> fmt::Display for MessageDispatchEventError<E, EventId> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.dispatch_error, formatter)?;
        if let Some(attempt) = self.failure_event_attempt
            && let EventEmitOutcome::QueueFull { capacity } = attempt.outcome()
        {
            write!(
                formatter,
                "; failure event was rejected at queue capacity {capacity}"
            )?;
        }
        Ok(())
    }
}

impl<E, EventId> Error for MessageDispatchEventError<E, EventId>
where
    E: Error + 'static,
    EventId: Copy + fmt::Debug,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.dispatch_error)
    }
}

impl<E, EventId: Copy> RuntimeWorkEventError<E, EventId> {
    /// Borrows the complete error returned by the ordinary runtime work path.
    #[must_use]
    pub const fn work_error(&self) -> &RuntimeWorkError<E> {
        &self.work_error
    }

    /// Borrows the application failure-event attempt, when one occurred.
    #[must_use]
    pub const fn failure_event_attempt(&self) -> Option<&FailureEventAttempt<EventId>> {
        self.failure_event_attempt.as_ref()
    }

    /// Returns the complete work error without retaining event-attempt context.
    #[must_use]
    pub fn into_work_error(self) -> RuntimeWorkError<E> {
        self.work_error
    }

    /// Returns the complete work error and optional event attempt.
    #[must_use]
    pub fn into_parts(self) -> (RuntimeWorkError<E>, Option<FailureEventAttempt<EventId>>) {
        (self.work_error, self.failure_event_attempt)
    }
}

impl<E: fmt::Display, EventId: Copy> fmt::Display for RuntimeWorkEventError<E, EventId> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.work_error, formatter)?;
        if let Some(attempt) = self.failure_event_attempt
            && let EventEmitOutcome::QueueFull { capacity } = attempt.outcome()
        {
            write!(
                formatter,
                "; failure event was rejected at queue capacity {capacity}"
            )?;
        }
        Ok(())
    }
}

impl<E, EventId> Error for RuntimeWorkEventError<E, EventId>
where
    E: Error + 'static,
    EventId: Copy + fmt::Debug,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.work_error)
    }
}

impl<E, EventId: Copy> RuntimeStopEventError<E, EventId> {
    /// Borrows the complete error returned by the ordinary runtime stop path.
    #[must_use]
    pub const fn stop_error(&self) -> &RuntimeStopError<E> {
        &self.stop_error
    }

    /// Borrows the application failure-event attempt, when one occurred.
    #[must_use]
    pub const fn failure_event_attempt(&self) -> Option<&FailureEventAttempt<EventId>> {
        self.failure_event_attempt.as_ref()
    }

    /// Returns the complete stop error without event-attempt context.
    #[must_use]
    pub fn into_stop_error(self) -> RuntimeStopError<E> {
        self.stop_error
    }

    /// Returns the complete stop error and optional event attempt.
    #[must_use]
    pub fn into_parts(self) -> (RuntimeStopError<E>, Option<FailureEventAttempt<EventId>>) {
        (self.stop_error, self.failure_event_attempt)
    }
}

impl<E: fmt::Display, EventId: Copy> fmt::Display for RuntimeStopEventError<E, EventId> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.stop_error, formatter)?;
        if let Some(attempt) = self.failure_event_attempt
            && let EventEmitOutcome::QueueFull { capacity } = attempt.outcome()
        {
            write!(
                formatter,
                "; failure event was rejected at queue capacity {capacity}"
            )?;
        }
        Ok(())
    }
}

impl<E, EventId> Error for RuntimeStopEventError<E, EventId>
where
    E: Error + 'static,
    EventId: Copy + fmt::Debug,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.stop_error)
    }
}

impl<A: Application, E, const MAX_CONFIGURATION_BYTES: usize>
    Runtime<A, E, MAX_CONFIGURATION_BYTES>
{
    /// Starts one application and reports a returned application error once.
    ///
    /// Delegates exactly once to [`Runtime::start`]. Success and lifecycle
    /// rejection read no clock and emit nothing. After a returned application
    /// error commits the selected record to [`ApplicationState::Failed`], this
    /// captures one clock reading and attempts one application-sourced
    /// [`EventSeverity::Error`] event with the caller's identifier.
    ///
    /// Queue saturation preserves older events and returns the rejected event
    /// with its original timestamp. Retry is explicit caller policy. The
    /// caller retains ownership of the clock and event queue. The callback and
    /// clock must return; reporting adds no compensation, recovery or rollback
    /// of application effects retained after a failed start.
    ///
    /// # Errors
    ///
    /// Preserves every [`RuntimeStartError`] inside [`RuntimeStartEventError`].
    /// Only a returned application error carries a [`FailureEventAttempt`].
    pub fn start_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<ApplicationState, RuntimeStartEventError<A::StartError, EventId>>
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.start(application_id).map_err(|start_error| {
            RuntimeStartEventError::from_start_error(
                start_error,
                failure_event_identifier,
                clock,
                event_queue,
            )
        })
    }

    /// Invokes one work callback and reports a returned application error once.
    ///
    /// This delegates lifecycle and callback behavior to [`Runtime::work`]. On
    /// success or lifecycle rejection, it neither reads `clock` nor attempts an
    /// event. After an application returns an error and the runtime commits the
    /// selected record to [`ApplicationState::Failed`], it captures one clock
    /// reading, constructs one application-sourced [`EventSeverity::Error`]
    /// event, and attempts to append it once to `event_queue`.
    ///
    /// The caller supplies the mission-defined event identifier and retains the
    /// complete work error plus the exact event attempt. Queue saturation never
    /// replaces the work error and never retries implicitly.
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeWorkEventError`] for the same lifecycle or application
    /// failures as [`Runtime::work`]. Only a returned application error carries
    /// a [`FailureEventAttempt`].
    pub fn work_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<ApplicationState, RuntimeWorkEventError<A::WorkError, EventId>>
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.work(application_id).map_err(|work_error| {
            RuntimeWorkEventError::from_work_error(
                work_error,
                failure_event_identifier,
                clock,
                event_queue,
            )
        })
    }

    /// Stops one application and reports a returned application error once.
    ///
    /// Delegates exactly once to [`Runtime::stop`]. Success and lifecycle
    /// rejection read no clock and emit nothing. After a returned application
    /// error commits the selected record to [`ApplicationState::Failed`], this
    /// captures one clock reading and attempts one application-sourced
    /// [`EventSeverity::Error`] event with the caller's identifier.
    ///
    /// Queue saturation preserves older events and returns the rejected event
    /// with its original timestamp. Retry is explicit caller policy. The
    /// caller retains ownership of the clock and event queue. The callback and
    /// clock must return; reporting adds no recovery or rollback.
    ///
    /// # Errors
    ///
    /// Preserves every [`RuntimeStopError`] inside [`RuntimeStopEventError`].
    /// Only a returned application error carries a [`FailureEventAttempt`].
    pub fn stop_with_failure_event<EventId, C>(
        &mut self,
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Result<ApplicationState, RuntimeStopEventError<A::StopError, EventId>>
    where
        EventId: Copy,
        C: Clock + ?Sized,
    {
        self.stop(application_id).map_err(|stop_error| {
            RuntimeStopEventError::from_stop_error(
                stop_error,
                failure_event_identifier,
                clock,
                event_queue,
            )
        })
    }
}

impl<E, EventId: Copy> RuntimeStartEventError<E, EventId> {
    // Each owner finishes lifecycle commitment and inbox cleanup first.
    pub(crate) fn from_start_error<C: Clock + ?Sized>(
        start_error: RuntimeStartError<E>,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Self {
        let failure_event_attempt = match &start_error {
            RuntimeStartError::Lifecycle(_) => None,
            RuntimeStartError::Application { application_id, .. } => {
                Some(FailureEventAttempt::record(
                    *application_id,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ))
            }
        };
        Self {
            start_error,
            failure_event_attempt,
        }
    }
}

impl<E, EventId: Copy> RuntimeWorkEventError<E, EventId> {
    // Owners finish their lifecycle and queue cleanup before reporting here.
    // Keeping construction shared prevents event semantics drifting by owner.
    pub(crate) fn from_work_error<C: Clock + ?Sized>(
        work_error: RuntimeWorkError<E>,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Self {
        let failure_event_attempt = match &work_error {
            RuntimeWorkError::Lifecycle(_) => None,
            RuntimeWorkError::Application { application_id, .. } => {
                Some(FailureEventAttempt::record(
                    *application_id,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ))
            }
        };

        Self {
            work_error,
            failure_event_attempt,
        }
    }
}

impl<E, EventId: Copy> RuntimeStopEventError<E, EventId> {
    // Each owner finishes lifecycle commitment and inbox cleanup first.
    pub(crate) fn from_stop_error<C: Clock + ?Sized>(
        stop_error: RuntimeStopError<E>,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Self {
        let failure_event_attempt = match &stop_error {
            RuntimeStopError::Lifecycle(_) => None,
            RuntimeStopError::Application { application_id, .. } => {
                Some(FailureEventAttempt::record(
                    *application_id,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ))
            }
        };
        Self {
            stop_error,
            failure_event_attempt,
        }
    }
}

impl<E, EventId: Copy> MessageDispatchEventError<E, EventId> {
    // The messaging owner completes dispatch and selected cleanup first.
    pub(crate) fn from_dispatch_error<C: Clock + ?Sized>(
        dispatch_error: MessageDispatchError<E>,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Self {
        let failure_event_attempt = match &dispatch_error {
            MessageDispatchError::Lifecycle(_) => None,
            MessageDispatchError::Application { application_id, .. } => {
                Some(FailureEventAttempt::record(
                    *application_id,
                    failure_event_identifier,
                    clock,
                    event_queue,
                ))
            }
        };
        Self {
            dispatch_error,
            failure_event_attempt,
        }
    }
}

impl<EventId: Copy> FailureEventAttempt<EventId> {
    fn record<C: Clock + ?Sized>(
        application_id: ApplicationId,
        failure_event_identifier: EventId,
        clock: &C,
        event_queue: &mut EventQueue<EventId>,
    ) -> Self {
        let event = Event::new(
            EventSource::Application(application_id),
            EventSeverity::Error,
            failure_event_identifier,
            EventTimestamp::from_clock(clock),
        );
        let outcome = event_queue.emit(&event);
        Self { event, outcome }
    }
}
