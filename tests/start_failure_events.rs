//! Public-only startup diagnostics and partial-start cleanup evidence.
//!
//! The fixed host retains one primary start error and two cleanup results.
//! Queue acceptance records an observation; it does not undo callback effects.

use std::cell::{Cell, RefCell};
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, Clock, DeliveryStatus, Event, EventEmitOutcome, EventQueue,
    EventSeverity, EventSource, EventTimestamp, FrameworkInstant, LifecycleError,
    LifecycleOperation, LifecycleRegistry, Message, MessageDispatchOutcome, MessagingApplication,
    MessagingRuntime, Runtime, RuntimeInboxConfig, RuntimeStartError, RuntimeStartEventError,
    RuntimeStopError, RuntimeStopEventError,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Diagnostic {
    Previous,
    Startup,
    Cleanup,
}

// These owned callback errors intentionally implement neither Copy nor Clone.
#[derive(Debug, Eq, PartialEq)]
struct StartFault {
    marker: [u8; 2],
}

#[derive(Debug, Eq, PartialEq)]
struct StopFault {
    code: u16,
}

#[derive(Default)]
struct StopTrace {
    roles: [Option<u8>; 3],
    used: usize,
}

struct Instrument {
    role: u8,
    start_fault: Option<StartFault>,
    stop_fault: Option<StopFault>,
    trace: Option<Rc<RefCell<StopTrace>>>,
    start_calls: usize,
    stop_calls: usize,
    work_calls: usize,
    started_effect: bool,
    received: [Option<u8>; 2],
    received_count: usize,
}

struct ObservedClock {
    reads: Cell<usize>,
    elapsed: Cell<Duration>,
}

type Direct = Runtime<Instrument>;
type Routed = MessagingRuntime<Instrument, u8, 1>;
type StartReport = RuntimeStartEventError<StartFault, Diagnostic>;
type StopReport = RuntimeStopEventError<StopFault, Diagnostic>;

struct CleanupAttempt {
    application_id: ApplicationId,
    result: Result<ApplicationState, StopReport>,
}

struct StartupReport {
    primary: Option<StartReport>,
    cleanup: [Option<CleanupAttempt>; 2],
}

impl Instrument {
    fn healthy(role: u8) -> Self {
        Self {
            role,
            start_fault: None,
            stop_fault: None,
            trace: None,
            start_calls: 0,
            stop_calls: 0,
            work_calls: 0,
            started_effect: false,
            received: [None; 2],
            received_count: 0,
        }
    }

    fn failing(role: u8) -> Self {
        Self {
            start_fault: Some(StartFault { marker: [role, 73] }),
            ..Self::healthy(role)
        }
    }
}

impl Application for Instrument {
    type StartError = StartFault;
    type WorkError = Infallible;
    type StopError = StopFault;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), StartFault> {
        self.start_calls += 1;
        self.started_effect = true;
        self.start_fault.take().map_or(Ok(()), Err)
    }

    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Infallible> {
        self.work_calls += 1;
        Ok(())
    }

    fn stop(&mut self) -> Result<(), StopFault> {
        self.stop_calls += 1;
        if let Some(trace) = &self.trace {
            let mut trace = trace.borrow_mut();
            let index = trace.used;
            let slot = trace.roles.get_mut(index).ok_or(StopFault { code: 999 })?;
            *slot = Some(self.role);
            trace.used += 1;
        }
        if let Some(fault) = self.stop_fault.take() {
            return Err(fault);
        }
        self.started_effect = false;
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Infallible> {
        self.started_effect = true;
        Ok(())
    }
}

impl MessagingApplication<u8, 1> for Instrument {
    type MessageError = Infallible;

    fn handle_message(
        &mut self,
        message: &Message<u8, 1>,
        _context: &mut ApplicationMessageContext<'_, u8, 1>,
    ) -> Result<(), Infallible> {
        // This host dispatches exactly its two accepted one-byte records.
        self.received[self.received_count] = Some(message.payload()[0]);
        self.received_count += 1;
        Ok(())
    }
}

impl Default for ObservedClock {
    fn default() -> Self {
        Self {
            reads: Cell::new(0),
            elapsed: Cell::new(Duration::from_secs(17)),
        }
    }
}

impl Clock for ObservedClock {
    fn now(&self) -> FrameworkInstant {
        self.reads.set(self.reads.get() + 1);
        FrameworkInstant::from_elapsed(self.elapsed.get())
    }
}

impl fmt::Display for StartFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "startup marker {:?}", self.marker)
    }
}

impl Error for StartFault {}

impl fmt::Display for StopFault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "cleanup code {}", self.code)
    }
}

impl Error for StopFault {}

fn direct<const N: usize>(applications: [Instrument; N]) -> (Direct, [ApplicationId; N]) {
    let mut runtime = Runtime::new(N).unwrap();
    let ids = applications.map(|application| runtime.register(application).unwrap());
    (runtime, ids)
}

fn routed<const N: usize>(applications: [Instrument; N]) -> (Routed, [ApplicationId; N]) {
    let (runtime, ids) = direct(applications);
    let inboxes = [RuntimeInboxConfig::new(2, &[5]); N];
    (Routed::new(runtime, &inboxes).unwrap(), ids)
}

fn failure(application_id: ApplicationId, role: u8) -> RuntimeStartError<StartFault> {
    RuntimeStartError::Application {
        application_id,
        source: StartFault { marker: [role, 73] },
    }
}

fn diagnostic(application_id: ApplicationId, identifier: Diagnostic) -> Event<Diagnostic> {
    Event::new(
        EventSource::Application(application_id),
        EventSeverity::Error,
        identifier,
        EventTimestamp::from_elapsed(Duration::from_secs(17)),
    )
}

fn previous() -> Event<Diagnostic> {
    Event::new(
        EventSource::Framework,
        EventSeverity::Warning,
        Diagnostic::Previous,
        EventTimestamp::from_elapsed(Duration::from_secs(3)),
    )
}

fn nonregistered(application_id: ApplicationId, state: ApplicationState) -> LifecycleError {
    LifecycleError::InvalidTransition {
        application_id,
        state,
        operation: LifecycleOperation::Start,
    }
}

fn absent_id() -> ApplicationId {
    let mut registry = LifecycleRegistry::new(3).unwrap();
    registry.register().unwrap();
    registry.register().unwrap();
    registry.register().unwrap()
}

fn assert_start_source(error: &StartReport) {
    let start = Error::source(error)
        .unwrap()
        .downcast_ref::<RuntimeStartError<StartFault>>()
        .unwrap();
    assert_eq!(start, error.start_error());
    let cause = Error::source(start)
        .unwrap()
        .downcast_ref::<StartFault>()
        .unwrap();
    assert_eq!(cause.marker[1], 73);
    assert!(Error::source(cause).is_none());
}

fn fill_peer(runtime: &mut Routed, peer: ApplicationId) {
    for value in [31, 47] {
        let input = Message::try_new(5, &[value]).unwrap();
        let report = runtime.publish(&input).unwrap();
        let accepted = report
            .outcomes()
            .iter()
            .filter(|outcome| outcome.status() == DeliveryStatus::Delivered)
            .count();
        assert_eq!(accepted, 1);
    }
    assert_eq!(runtime.pending(peer), Ok(2));
}

fn finish_peer(runtime: &mut Routed, peer: ApplicationId) {
    assert_eq!(runtime.work(peer), Ok(ApplicationState::Running));
    for _ in 0..2 {
        assert_eq!(
            runtime.dispatch_one(peer),
            Ok(MessageDispatchOutcome::Dispatched)
        );
    }
    let peer = runtime.application(peer).unwrap();
    assert_eq!(peer.received, [Some(31), Some(47)]);
    assert_eq!(peer.received_count, 2);
    assert_eq!(peer.work_calls, 1);
}

fn start_three(
    runtime: &mut Direct,
    ids: [ApplicationId; 3],
    clock: &ObservedClock,
    events: &mut EventQueue<Diagnostic>,
) -> StartupReport {
    let mut report = StartupReport {
        primary: None,
        cleanup: std::array::from_fn(|_| None),
    };
    for (started, id) in ids.into_iter().enumerate() {
        if let Err(primary) =
            runtime.start_with_failure_event(id, Diagnostic::Startup, clock, events)
        {
            for (slot, prior) in ids[..started].iter().rev().enumerate() {
                report.cleanup[slot] = Some(CleanupAttempt {
                    application_id: *prior,
                    result: runtime.stop_with_failure_event(
                        *prior,
                        Diagnostic::Cleanup,
                        clock,
                        events,
                    ),
                });
            }
            report.primary = Some(primary);
            return report;
        }
    }
    report
}

#[test]
fn successful_start_preserves_both_owner_results_without_reading_time() {
    let clock = ObservedClock::default();
    let mut events = EventQueue::new(1).unwrap();
    assert_eq!(events.emit(&previous()), EventEmitOutcome::Recorded);
    let (mut direct, [direct_id]) = direct([Instrument::healthy(0)]);
    assert_eq!(
        direct.start_with_failure_event(direct_id, Diagnostic::Startup, &clock, &mut events),
        Ok(ApplicationState::Running)
    );
    let (mut routed, [routed_id]) = routed([Instrument::healthy(1)]);
    assert_eq!(
        routed.start_with_failure_event(routed_id, Diagnostic::Startup, &clock, &mut events),
        Ok(ApplicationState::Running)
    );
    assert_eq!(direct.application(direct_id).unwrap().start_calls, 1);
    assert_eq!(routed.application(routed_id).unwrap().start_calls, 1);
    assert_eq!(routed.pending(routed_id), Ok(0));
    assert_eq!(clock.reads.get(), 0);
    assert_eq!(events.dequeue(), Some(previous()));
    assert!(events.is_empty());
}

#[test]
fn direct_start_rejects_every_nonregistered_state_without_reporting() {
    for state in [
        ApplicationState::Running,
        ApplicationState::Stopped,
        ApplicationState::Failed,
    ] {
        let app = match state {
            ApplicationState::Failed => Instrument::failing(0),
            _ => Instrument::healthy(0),
        };
        let (mut runtime, [id]) = direct([app]);
        let _ = runtime.start(id);
        if state == ApplicationState::Stopped {
            runtime.stop(id).unwrap();
        }
        let clock = ObservedClock::default();
        let mut events = EventQueue::new(1).unwrap();
        assert_eq!(events.emit(&previous()), EventEmitOutcome::Recorded);
        let error = runtime
            .start_with_failure_event(id, Diagnostic::Startup, &clock, &mut events)
            .unwrap_err();
        assert_eq!(error.failure_event_attempt(), None);
        assert_eq!(
            error.into_start_error(),
            RuntimeStartError::Lifecycle(nonregistered(id, state))
        );
        assert_eq!(runtime.application(id).unwrap().start_calls, 1);
        assert_eq!(runtime.state(id), Ok(state));
        assert_eq!(clock.reads.get(), 0);
        assert_eq!(events.dequeue(), Some(previous()));
        assert!(events.is_empty());
    }
}

#[test]
fn messaging_start_rejection_preserves_selected_and_peer_queues() {
    for state in [
        ApplicationState::Running,
        ApplicationState::Stopped,
        ApplicationState::Failed,
    ] {
        let app = match state {
            ApplicationState::Failed => Instrument::failing(0),
            _ => Instrument::healthy(0),
        };
        let (mut runtime, [id, peer]) = routed([app, Instrument::healthy(1)]);
        let _ = runtime.start(id);
        if state == ApplicationState::Stopped {
            runtime.stop(id).unwrap();
        }
        runtime.start(peer).unwrap();
        let input = Message::try_new(5, &[31]).unwrap();
        runtime.publish(&input).unwrap();
        let pending = runtime.pending(id).unwrap();
        let clock = ObservedClock::default();
        let mut events = EventQueue::new(1).unwrap();
        assert_eq!(events.emit(&previous()), EventEmitOutcome::Recorded);
        let error = runtime
            .start_with_failure_event(id, Diagnostic::Startup, &clock, &mut events)
            .unwrap_err();
        assert_eq!(error.discarded_deliveries(), 0);
        let (start, attempt) = error.into_operation_error().into_parts();
        assert_eq!(
            start,
            RuntimeStartError::Lifecycle(nonregistered(id, state))
        );
        assert_eq!(attempt, None);
        assert_eq!(runtime.pending(id), Ok(pending));
        assert_eq!(runtime.pending(peer), Ok(1));
        assert_eq!(runtime.application(id).unwrap().start_calls, 1);
        assert_eq!(runtime.state(id), Ok(state));
        assert_eq!(clock.reads.get(), 0);
        assert_eq!(events.dequeue(), Some(previous()));
        assert!(events.is_empty());
    }
}

#[test]
fn unknown_start_identity_preserves_both_owners_without_reporting() {
    let unknown = absent_id();
    let clock = ObservedClock::default();
    let mut events = EventQueue::new(1).unwrap();
    let expected = RuntimeStartError::Lifecycle(LifecycleError::UnknownApplication {
        application_id: unknown,
    });
    let (mut direct, [id]) = direct([Instrument::failing(0)]);
    let error = direct
        .start_with_failure_event(unknown, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.failure_event_attempt(), None);
    assert_eq!(error.into_start_error(), expected);
    assert_eq!(direct.state(id), Ok(ApplicationState::Registered));
    assert_eq!(direct.application(id).unwrap().start_calls, 0);
    let (mut routed, [selected, peer]) = routed([Instrument::failing(0), Instrument::healthy(1)]);
    routed.start(peer).unwrap();
    fill_peer(&mut routed, peer);
    let error = routed
        .start_with_failure_event(unknown, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 0);
    assert_eq!(error.operation_error().failure_event_attempt(), None);
    assert_eq!(error.into_operation_error().into_start_error(), expected);
    assert_eq!(routed.state(selected), Ok(ApplicationState::Registered));
    assert_eq!(routed.application(selected).unwrap().start_calls, 0);
    assert_eq!(routed.pending(peer), Ok(2));
    assert_eq!(clock.reads.get(), 0);
    assert!(events.is_empty());
}

#[test]
fn direct_start_failure_retains_owned_error_source_and_callback_effects() {
    let (mut runtime, [selected, peer]) = direct([Instrument::failing(4), Instrument::healthy(9)]);
    runtime.start(peer).unwrap();
    let clock = ObservedClock::default();
    let mut events = EventQueue::new(1).unwrap();
    let error = runtime
        .start_with_failure_event(selected, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.start_error(), &failure(selected, 4));
    assert_start_source(&error);
    assert!(error.to_string().contains("startup marker [4, 73]"));
    let attempt = error.failure_event_attempt().unwrap();
    assert_eq!(attempt.event(), &diagnostic(selected, Diagnostic::Startup));
    assert_eq!(attempt.outcome(), EventEmitOutcome::Recorded);
    let (start, attempt) = error.into_parts();
    assert_eq!(start, failure(selected, 4));
    assert_eq!(
        attempt.unwrap().into_parts(),
        (
            diagnostic(selected, Diagnostic::Startup),
            EventEmitOutcome::Recorded
        )
    );
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    let failed = runtime.application(selected).unwrap();
    assert_eq!(failed.start_calls, 1);
    assert!(failed.started_effect);
    assert_eq!(failed.stop_calls, 0);
    assert_eq!(runtime.work(peer), Ok(ApplicationState::Running));
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(
        events.dequeue(),
        Some(diagnostic(selected, Diagnostic::Startup))
    );
    assert!(events.is_empty());
}

#[test]
fn messaging_start_failure_preserves_healthy_peer_fifo_and_exact_clear_count() {
    let (mut runtime, [selected, peer]) = routed([Instrument::failing(2), Instrument::healthy(8)]);
    runtime.start(peer).unwrap();
    fill_peer(&mut runtime, peer);
    assert_eq!(runtime.pending(selected), Ok(0));
    let clock = ObservedClock::default();
    let mut events = EventQueue::new(1).unwrap();
    let error = runtime
        .start_with_failure_event(selected, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 0);
    let reported = Error::source(&error)
        .unwrap()
        .downcast_ref::<StartReport>()
        .unwrap();
    assert_eq!(reported, error.operation_error());
    assert_start_source(reported);
    let report = error.into_operation_error();
    assert_eq!(report.start_error(), &failure(selected, 2));
    assert_eq!(
        report.failure_event_attempt().unwrap().outcome(),
        EventEmitOutcome::Recorded
    );
    assert_eq!(report.into_start_error(), failure(selected, 2));
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(runtime.application(selected).unwrap().start_calls, 1);
    assert!(runtime.application(selected).unwrap().started_effect);
    assert_eq!(runtime.pending(selected), Ok(0));
    assert_eq!(runtime.pending(peer), Ok(2));
    finish_peer(&mut runtime, peer);
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(
        events.dequeue(),
        Some(diagnostic(selected, Diagnostic::Startup))
    );
    assert!(events.is_empty());
}

#[test]
fn saturated_direct_start_event_keeps_original_record_for_explicit_retry() {
    let (mut runtime, [selected]) = direct([Instrument::failing(0)]);
    let clock = ObservedClock::default();
    let mut events = EventQueue::new(1).unwrap();
    assert_eq!(events.emit(&previous()), EventEmitOutcome::Recorded);
    let error = runtime
        .start_with_failure_event(selected, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert!(error.to_string().contains("queue capacity 1"));
    assert_start_source(&error);
    let (start, attempt) = error.into_parts();
    assert_eq!(start, failure(selected, 0));
    let (retained, outcome) = attempt.unwrap().into_parts();
    assert_eq!(outcome, EventEmitOutcome::QueueFull { capacity: 1 });
    assert_eq!(retained, diagnostic(selected, Diagnostic::Startup));
    assert_eq!(events.dequeue(), Some(previous()));
    clock.elapsed.set(Duration::from_secs(88));
    assert_eq!(events.emit(&retained), EventEmitOutcome::Recorded);
    let rejected = runtime
        .start_with_failure_event(selected, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(rejected.failure_event_attempt(), None);
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(runtime.application(selected).unwrap().start_calls, 1);
    assert_eq!(events.dequeue(), Some(retained));
    assert!(events.is_empty());
}

#[test]
fn saturated_messaging_start_event_keeps_error_and_never_restarts_failed_record() {
    let (mut runtime, [selected, peer]) = routed([Instrument::failing(0), Instrument::healthy(1)]);
    runtime.start(peer).unwrap();
    fill_peer(&mut runtime, peer);
    let clock = ObservedClock::default();
    let mut events = EventQueue::new(1).unwrap();
    assert_eq!(events.emit(&previous()), EventEmitOutcome::Recorded);
    let error = runtime
        .start_with_failure_event(selected, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 0);
    let (start, attempt) = error.into_operation_error().into_parts();
    assert_eq!(start, failure(selected, 0));
    let (retained, outcome) = attempt.unwrap().into_parts();
    assert_eq!(outcome, EventEmitOutcome::QueueFull { capacity: 1 });
    assert_eq!(retained, diagnostic(selected, Diagnostic::Startup));
    assert_eq!(events.dequeue(), Some(previous()));
    clock.elapsed.set(Duration::from_secs(88));
    assert_eq!(events.emit(&retained), EventEmitOutcome::Recorded);
    let rejected = runtime
        .start_with_failure_event(selected, Diagnostic::Startup, &clock, &mut events)
        .unwrap_err();
    assert_eq!(rejected.discarded_deliveries(), 0);
    assert_eq!(rejected.operation_error().failure_event_attempt(), None);
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(runtime.application(selected).unwrap().start_calls, 1);
    finish_peer(&mut runtime, peer);
    assert_eq!(events.dequeue(), Some(retained));
    assert!(events.is_empty());
}

#[test]
fn partial_start_retains_primary_diagnostic_and_every_reverse_cleanup_failure() {
    let trace = Rc::new(RefCell::new(StopTrace::default()));
    let mut apps = [
        Instrument::healthy(0),
        Instrument::healthy(1),
        Instrument::failing(2),
    ];
    for app in &mut apps {
        app.trace = Some(Rc::clone(&trace));
        app.stop_fault = Some(StopFault {
            code: u16::from(app.role) + 100,
        });
    }
    let (mut runtime, ids) = direct(apps);
    let clock = ObservedClock::default();
    // Exactly three reporting roles: primary start plus two prefix stops.
    let mut events = EventQueue::new(3).unwrap();
    let report = start_three(&mut runtime, ids, &clock, &mut events);
    let primary = report.primary.unwrap();
    assert_start_source(&primary);
    assert_eq!(primary.start_error(), &failure(ids[2], 2));
    assert_eq!(
        primary.failure_event_attempt().unwrap().outcome(),
        EventEmitOutcome::Recorded
    );
    assert_cleanup(&report.cleanup, ids);
    assert_eq!(trace.borrow().roles, [Some(1), Some(0), None]);
    assert_eq!(clock.reads.get(), 3);
    for id in ids {
        assert_eq!(runtime.state(id), Ok(ApplicationState::Failed));
        assert!(runtime.application(id).unwrap().started_effect);
    }
    assert_eq!(runtime.application(ids[2]).unwrap().stop_calls, 0);
    assert_eq!(
        events.dequeue(),
        Some(diagnostic(ids[2], Diagnostic::Startup))
    );
    assert_eq!(
        events.dequeue(),
        Some(diagnostic(ids[1], Diagnostic::Cleanup))
    );
    assert_eq!(
        events.dequeue(),
        Some(diagnostic(ids[0], Diagnostic::Cleanup))
    );
    assert!(events.is_empty());
    assert_eq!(primary.into_start_error(), failure(ids[2], 2));
}

fn assert_cleanup(cleanup: &[Option<CleanupAttempt>; 2], ids: [ApplicationId; 3]) {
    for (slot, role) in [1_u8, 0].into_iter().enumerate() {
        let attempt = cleanup[slot].as_ref().unwrap();
        assert_eq!(attempt.application_id, ids[usize::from(role)]);
        let stop = attempt.result.as_ref().unwrap_err();
        assert_eq!(
            stop.stop_error(),
            &RuntimeStopError::Application {
                application_id: ids[usize::from(role)],
                source: StopFault {
                    code: u16::from(role) + 100
                },
            }
        );
        assert_eq!(
            stop.failure_event_attempt().unwrap().outcome(),
            EventEmitOutcome::Recorded
        );
    }
}
