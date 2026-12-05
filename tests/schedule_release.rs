//! Public-only finite release composition with explicit work and diagnostics.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::time::Duration;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, Clock, Event, EventEmitOutcome, EventQueue, EventSeverity, EventSource,
    EventTimestamp, FrameworkInstant, LifecycleError, Message, MessageDispatchOutcome,
    MessagingApplication, MessagingRuntime, Runtime, RuntimeInboxConfig, RuntimeWorkError,
    ScheduledWork, ScheduledWorkOutcome, WorkSchedule, WorkSchedulePollOutcome,
};

#[derive(Debug, Eq, PartialEq)]
struct WorkFailure(Box<[u8; 2]>);

#[derive(Debug, Default)]
struct MissionApplication {
    failure: Option<WorkFailure>,
    work_calls: usize,
    received: [Option<u8>; 2],
    message_calls: usize,
}

struct CountingClock {
    current: Cell<FrameworkInstant>,
    reads: Cell<usize>,
}

type MessageRuntime = MessagingRuntime<MissionApplication, (), 1>;

impl fmt::Display for WorkFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "mission work failure {:?}", self.0)
    }
}

impl Error for WorkFailure {}

impl Application for MissionApplication {
    type StartError = Infallible;
    type WorkError = WorkFailure;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.work_calls += 1;
        self.failure.take().map_or(Ok(()), Err)
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<(), 1> for MissionApplication {
    type MessageError = Infallible;

    fn handle_message(
        &mut self,
        message: &Message<(), 1>,
        _context: &mut ApplicationMessageContext<'_, (), 1>,
    ) -> Result<(), Self::MessageError> {
        // This consumer admits exactly two messages to each application.
        self.received[self.message_calls] = message.payload().first().copied();
        self.message_calls += 1;
        Ok(())
    }
}

impl Clock for CountingClock {
    fn now(&self) -> FrameworkInstant {
        self.reads.set(self.reads.get() + 1);
        self.current.get()
    }
}

impl CountingClock {
    fn at(seconds: u64) -> Self {
        Self {
            current: Cell::new(instant(seconds)),
            reads: Cell::new(0),
        }
    }
}

fn direct(failure: Option<WorkFailure>) -> (Runtime<MissionApplication>, [ApplicationId; 2]) {
    let mut runtime = Runtime::new(2).unwrap();
    let selected = runtime
        .register(MissionApplication {
            failure,
            ..MissionApplication::default()
        })
        .unwrap();
    let peer = runtime.register(MissionApplication::default()).unwrap();
    (runtime, [selected, peer])
}

fn messaging(failure: Option<WorkFailure>) -> (MessageRuntime, [ApplicationId; 2]) {
    let (runtime, identities) = direct(failure);
    let inboxes = [RuntimeInboxConfig::new(2, &[()]); 2];
    (
        MessagingRuntime::new(runtime, &inboxes).unwrap(),
        identities,
    )
}

fn instant(seconds: u64) -> FrameworkInstant {
    FrameworkInstant::from_elapsed(Duration::from_secs(seconds))
}

fn scheduled(application_id: ApplicationId, seconds: u64) -> ScheduledWork {
    ScheduledWork::new(application_id, instant(seconds))
}

fn fill_inboxes(runtime: &mut MessageRuntime) {
    for value in [11, 22] {
        runtime
            .publish(&Message::try_new((), &[value]).unwrap())
            .unwrap();
    }
}

fn take_release(
    schedule: &mut WorkSchedule,
    clock: &CountingClock,
) -> (ScheduledWork, FrameworkInstant) {
    match schedule.poll(clock) {
        WorkSchedulePollOutcome::Released {
            scheduled_work,
            observed_at,
        } => (scheduled_work, observed_at),
        other => panic!("expected one due release, got {other:?}"),
    }
}

fn failure_payload(
    error: RuntimeWorkError<WorkFailure>,
    expected_application: ApplicationId,
) -> Box<[u8; 2]> {
    match error {
        RuntimeWorkError::Application {
            application_id,
            source,
        } => {
            assert_eq!(application_id, expected_application);
            source.0
        }
        other => panic!("expected owned application failure, got {other:?}"),
    }
}

fn failure_event(application_id: ApplicationId, seconds: u64) -> Event<u8> {
    Event::new(
        EventSource::Application(application_id),
        EventSeverity::Error,
        7,
        EventTimestamp::from_instant(instant(seconds)),
    )
}

#[test]
fn empty_and_exhausted_poll_skip_time_and_release_invokes_no_work() {
    let (runtime, [selected, _]) = direct(None);
    let clock = CountingClock::at(10);
    let mut empty = WorkSchedule::new(&[]).unwrap();
    let item = scheduled(selected, 4);
    let mut schedule = WorkSchedule::new(&[item]).unwrap();
    for _ in 0..3 {
        assert_eq!(empty.poll(&clock), WorkSchedulePollOutcome::Complete);
    }
    assert_eq!(clock.reads.get(), 0);
    assert_eq!(take_release(&mut schedule, &clock), (item, instant(10)));
    assert!(schedule.is_complete());
    assert_eq!(schedule.next_scheduled_work(), None);
    for _ in 0..3 {
        assert_eq!(schedule.poll(&clock), WorkSchedulePollOutcome::Complete);
    }
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Registered));
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
}

#[test]
fn polling_waits_then_releases_inclusive_and_overdue_items_in_equal_time_order() {
    let (runtime, [selected, peer]) = direct(None);
    let items = [
        scheduled(selected, 5),
        scheduled(peer, 5),
        scheduled(selected, 8),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(3);
    assert_eq!(
        schedule.poll(&clock),
        WorkSchedulePollOutcome::Waiting {
            next: items[0],
            observed_at: instant(3),
        }
    );
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(schedule.remaining(), 3);
    assert_eq!(schedule.next_scheduled_work(), Some(items[0]));
    clock.current.set(instant(5));
    assert_eq!(take_release(&mut schedule, &clock), (items[0], instant(5)));
    assert_eq!(clock.reads.get(), 2);
    assert_eq!(schedule.remaining(), 2);
    clock.current.set(instant(10));
    assert_eq!(take_release(&mut schedule, &clock), (items[1], instant(10)));
    assert_eq!(clock.reads.get(), 3);
    assert_eq!(schedule.remaining(), 1);
    assert_eq!(take_release(&mut schedule, &clock), (items[2], instant(10)));
    assert_eq!(schedule.remaining(), 0);
    assert_eq!(clock.reads.get(), 4);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 0);
}

#[test]
fn direct_poll_and_execution_share_one_cursor_after_success_and_rejection() {
    let (mut runtime, [selected, peer]) = direct(None);
    runtime.start(peer).unwrap();
    let items = [
        scheduled(selected, 0),
        scheduled(peer, 0),
        scheduled(selected, 0),
        scheduled(peer, 0),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(2);
    assert_eq!(take_release(&mut schedule, &clock).0, items[0]);
    assert_eq!(
        runtime.run_next_scheduled_work(&mut schedule, &clock),
        Ok(ScheduledWorkOutcome::Completed {
            scheduled_work: items[1],
            observed_at: instant(2),
            state: ApplicationState::Running,
        })
    );
    let error = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(error.scheduled_work(), items[2]);
    assert_eq!(error.observed_at(), instant(2));
    assert_eq!(
        error.into_work_error(),
        RuntimeWorkError::Lifecycle(LifecycleError::NotRunning {
            application_id: selected,
            state: ApplicationState::Registered,
        })
    );
    assert_eq!(take_release(&mut schedule, &clock).0, items[3]);
    assert_eq!(schedule.poll(&clock), WorkSchedulePollOutcome::Complete);
    assert_eq!(clock.reads.get(), 4);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
}

#[test]
fn messaging_poll_and_execution_share_cursor_and_preserve_selected_cleanup() {
    let (mut runtime, [selected, peer]) = messaging(Some(WorkFailure(Box::new([17, 29]))));
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    fill_inboxes(&mut runtime);
    let items = [
        scheduled(peer, 0),
        scheduled(selected, 0),
        scheduled(peer, 0),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(2);
    assert_eq!(take_release(&mut schedule, &clock).0, items[0]);
    assert_eq!(runtime.pending(peer), Ok(2));
    assert_eq!(runtime.application(peer).unwrap().work_calls, 0);
    let error = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 2);
    assert_eq!(error.operation_error().scheduled_work(), items[1]);
    assert_eq!(error.operation_error().observed_at(), instant(2));
    let payload = failure_payload(error.into_operation_error().into_work_error(), selected);
    assert_eq!(*payload, [17, 29]);
    assert_eq!(runtime.pending(selected), Ok(0));
    assert_eq!(runtime.pending(peer), Ok(2));
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(schedule.next_scheduled_work(), Some(items[2]));
    assert_eq!(
        runtime.run_next_scheduled_work(&mut schedule, &clock),
        Ok(ScheduledWorkOutcome::Completed {
            scheduled_work: items[2],
            observed_at: instant(2),
            state: ApplicationState::Running,
        })
    );
    assert_eq!(schedule.poll(&clock), WorkSchedulePollOutcome::Complete);
    assert_eq!(clock.reads.get(), 3);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
    assert_eq!(runtime.pending(peer), Ok(2));
}

#[test]
fn direct_release_does_not_reserve_lifecycle_or_restore_rejected_work() {
    let (mut runtime, [selected, peer]) = direct(None);
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    let items = [scheduled(selected, 0), scheduled(peer, 0)];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(2);
    let (released, observed_at) = take_release(&mut schedule, &clock);
    assert_eq!(released, items[0]);
    assert_eq!(observed_at, instant(2));
    runtime.stop(selected).unwrap();
    let mut events = EventQueue::<u8>::new(1).unwrap();
    let error = runtime
        .work_with_failure_event(released.application_id(), 7, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.failure_event_attempt(), None);
    assert_eq!(
        error.into_work_error(),
        RuntimeWorkError::Lifecycle(LifecycleError::NotRunning {
            application_id: selected,
            state: ApplicationState::Stopped,
        })
    );
    assert_eq!(schedule.next_scheduled_work(), Some(items[1]));
    assert_eq!(clock.reads.get(), 1);
    assert!(events.is_empty());
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap();
    assert!(schedule.is_complete());
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
}

#[test]
fn messaging_lifecycle_rejection_after_release_preserves_peer_and_emits_nothing() {
    let (mut runtime, [selected, peer]) = messaging(None);
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    fill_inboxes(&mut runtime);
    let mut schedule = WorkSchedule::new(&[scheduled(selected, 0)]).unwrap();
    let clock = CountingClock::at(2);
    let (released, _) = take_release(&mut schedule, &clock);
    assert_eq!(runtime.stop(selected).unwrap().discarded_deliveries(), 2);
    let mut events = EventQueue::<u8>::new(1).unwrap();
    let error = runtime
        .work_with_failure_event(released.application_id(), 7, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 0);
    assert_eq!(error.operation_error().failure_event_attempt(), None);
    assert_eq!(
        error.into_operation_error().into_work_error(),
        RuntimeWorkError::Lifecycle(LifecycleError::NotRunning {
            application_id: selected,
            state: ApplicationState::Stopped,
        })
    );
    assert!(schedule.is_complete());
    assert_eq!(schedule.poll(&clock), WorkSchedulePollOutcome::Complete);
    assert_eq!(clock.reads.get(), 1);
    assert!(events.is_empty());
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    assert_eq!(runtime.pending(peer), Ok(2));
    runtime.work(peer).unwrap();
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
}

#[test]
fn direct_released_work_retains_owned_failure_and_later_event_timestamp() {
    let payload = Box::new([17, 29]);
    let address = payload.as_ptr();
    let (mut runtime, [selected, peer]) = direct(Some(WorkFailure(payload)));
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    let items = [scheduled(selected, 1), scheduled(peer, 1)];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(3);
    let (released, observed_at) = take_release(&mut schedule, &clock);
    assert_eq!((released, observed_at), (items[0], instant(3)));
    clock.current.set(instant(8));
    let mut events = EventQueue::new(1).unwrap();
    let error = runtime
        .work_with_failure_event(released.application_id(), 7, &clock, &mut events)
        .unwrap_err();
    assert_eq!(
        Error::source(&error)
            .unwrap()
            .downcast_ref::<RuntimeWorkError<WorkFailure>>(),
        Some(error.work_error())
    );
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    let (work_error, attempt) = error.into_parts();
    let payload = failure_payload(work_error, selected);
    assert_eq!(payload.as_ptr(), address);
    assert_eq!(*payload, [17, 29]);
    let (event, outcome) = attempt.unwrap().into_parts();
    assert_eq!(event, failure_event(selected, 8));
    assert_eq!(outcome, EventEmitOutcome::Recorded);
    assert_eq!(events.dequeue(), Some(event));
    assert_eq!(clock.reads.get(), 2);
    let (released_peer, _) = take_release(&mut schedule, &clock);
    assert_eq!(released_peer, items[1]);
    assert_eq!(
        runtime.work_with_failure_event(released_peer.application_id(), 7, &clock, &mut events),
        Ok(ApplicationState::Running)
    );
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
    assert!(events.is_empty());
    assert_eq!(clock.reads.get(), 3);
    assert!(schedule.is_complete());
}

#[test]
fn messaging_released_failure_retains_saturated_event_for_explicit_original_retry() {
    let payload = Box::new([17, 29]);
    let address = payload.as_ptr();
    let (mut runtime, [selected, peer]) = messaging(Some(WorkFailure(payload)));
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    fill_inboxes(&mut runtime);
    let items = [scheduled(selected, 1), scheduled(peer, 1)];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(3);
    let (released, observed_at) = take_release(&mut schedule, &clock);
    assert_eq!((released, observed_at), (items[0], instant(3)));
    let mut events = EventQueue::new(1).unwrap();
    let older = failure_event(peer, 0);
    assert_eq!(events.emit(&older), EventEmitOutcome::Recorded);
    clock.current.set(instant(8));
    let error = runtime
        .work_with_failure_event(released.application_id(), 7, &clock, &mut events)
        .unwrap_err();
    assert_eq!(error.discarded_deliveries(), 2);
    assert_eq!(runtime.pending(selected), Ok(0));
    assert_eq!(runtime.pending(peer), Ok(2));
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    let (work_error, attempt) = error.into_operation_error().into_parts();
    let payload = failure_payload(work_error, selected);
    assert_eq!(payload.as_ptr(), address);
    assert_eq!(*payload, [17, 29]);
    let (retained, outcome) = attempt.unwrap().into_parts();
    assert_eq!(retained, failure_event(selected, 8));
    assert_eq!(outcome, EventEmitOutcome::QueueFull { capacity: 1 });
    let (released_peer, _) = take_release(&mut schedule, &clock);
    assert_eq!(released_peer, items[1]);
    runtime
        .work_with_failure_event(released_peer.application_id(), 7, &clock, &mut events)
        .unwrap();
    for _ in 0..2 {
        assert_eq!(
            runtime.dispatch_one(peer),
            Ok(MessageDispatchOutcome::Dispatched)
        );
    }
    assert_eq!(
        runtime.application(peer).unwrap().received,
        [Some(11), Some(22)]
    );
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
    assert_eq!(events.dequeue(), Some(older));
    clock.current.set(instant(20));
    assert_eq!(events.emit(&retained), EventEmitOutcome::Recorded);
    assert_eq!(events.dequeue(), Some(failure_event(selected, 8)));
    assert!(events.is_empty());
    assert_eq!(clock.reads.get(), 3);
    assert!(schedule.is_complete());
}
