//! Public-only finite hosts explicitly dispose of one unneeded agenda head.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::time::Duration;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, Clock, Event, EventEmitOutcome, EventQueue, EventSeverity, EventSource,
    EventTimestamp, FrameworkInstant, Message, MessageDispatchOutcome, MessagingApplication,
    MessagingRuntime, Runtime, RuntimeInboxConfig, RuntimeWorkError, ScheduledWork,
    ScheduledWorkOutcome, WorkSchedule, WorkSchedulePollOutcome,
};

#[derive(Debug, Eq, PartialEq)]
struct WorkFailure(u8);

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
        write!(formatter, "mission work failure {}", self.0)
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
        // This finite consumer admits exactly two messages to each inbox.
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

fn messaging_with_queued_inputs(
    failure: Option<WorkFailure>,
) -> (MessageRuntime, [ApplicationId; 2]) {
    let (runtime, ids) = direct(failure);
    let inboxes = [RuntimeInboxConfig::new(2, &[()]); 2];
    let mut runtime = MessagingRuntime::new(runtime, &inboxes).unwrap();
    for id in ids {
        runtime.start(id).unwrap();
    }
    for value in [11, 22] {
        runtime
            .publish(&Message::try_new((), &[value]).unwrap())
            .unwrap();
    }
    (runtime, ids)
}

fn instant(seconds: u64) -> FrameworkInstant {
    FrameworkInstant::from_elapsed(Duration::from_secs(seconds))
}

fn scheduled(application_id: ApplicationId, seconds: u64) -> ScheduledWork {
    ScheduledWork::new(application_id, instant(seconds))
}

fn failure_agenda([selected, peer]: [ApplicationId; 2]) -> [ScheduledWork; 6] {
    [
        scheduled(selected, 0),
        scheduled(selected, 10),
        scheduled(peer, 10),
        scheduled(selected, 20),
        scheduled(peer, 20),
        scheduled(selected, 30),
    ]
}

// One host turn examines and disposes at most one disabled application's head.
// A healthy head remains in place, including when its release is in the future.
fn dispose_disabled_head(
    schedule: &mut WorkSchedule,
    disabled: ApplicationId,
) -> Option<ScheduledWork> {
    let next = schedule.next_scheduled_work()?;
    if next.application_id() != disabled {
        return None;
    }
    schedule.discard_next()
}

fn finish_with_future_disposal(
    schedule: &mut WorkSchedule,
    clock: &CountingClock,
    future: ScheduledWork,
) {
    let now = clock.current.get();
    let reads = clock.reads.get();
    assert!(now < future.scheduled_at());
    assert_eq!(schedule.next_scheduled_work(), Some(future));
    assert_eq!(
        dispose_disabled_head(schedule, future.application_id()),
        Some(future)
    );
    assert_eq!(schedule.remaining(), 0);
    assert!(schedule.is_complete());
    assert_eq!(schedule.next_scheduled_work(), None);
    assert_eq!(schedule.discard_next(), None);
    assert_eq!(clock.current.get(), now);
    assert_eq!(clock.reads.get(), reads);
}

fn assert_waiting(schedule: &mut WorkSchedule, clock: &CountingClock, next: ScheduledWork) {
    assert_eq!(
        schedule.poll(clock),
        WorkSchedulePollOutcome::Waiting {
            next,
            observed_at: clock.current.get(),
        }
    );
    assert_eq!(schedule.next_scheduled_work(), Some(next));
}

fn completed(item: ScheduledWork, seconds: u64) -> ScheduledWorkOutcome {
    ScheduledWorkOutcome::Completed {
        scheduled_work: item,
        observed_at: instant(seconds),
        state: ApplicationState::Running,
    }
}

#[test]
fn empty_future_and_final_disposal_leave_observations_and_owner_unchanged() {
    let (runtime, [selected, peer]) = direct(None);
    let clock = CountingClock::at(0);
    let mut events = EventQueue::new(1).unwrap();
    let older = Event::new(
        EventSource::Application(peer),
        EventSeverity::Informational,
        7_u8,
        EventTimestamp::from_instant(instant(0)),
    );
    assert_eq!(events.emit(&older), EventEmitOutcome::Recorded);
    let mut empty = WorkSchedule::new(&[]).unwrap();
    for _ in 0..3 {
        assert_eq!(empty.discard_next(), None);
        assert!(empty.is_complete());
        assert_eq!(empty.remaining(), 0);
    }
    let items = [
        scheduled(selected, 5),
        scheduled(peer, 5),
        scheduled(selected, 9),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let copied = schedule.next_scheduled_work();
    for (index, item) in items.into_iter().enumerate() {
        assert_eq!(schedule.next_scheduled_work(), Some(item));
        assert_eq!(schedule.discard_next(), Some(item));
        assert_eq!(schedule.remaining(), 2 - index);
        assert_eq!(schedule.is_complete(), index == 2);
    }
    for _ in 0..3 {
        assert_eq!(schedule.discard_next(), None);
        assert_eq!(schedule.poll(&clock), WorkSchedulePollOutcome::Complete);
    }
    drop(schedule);
    assert_eq!(copied, Some(items[0]));
    assert_eq!(clock.reads.get(), 0);
    for id in [selected, peer] {
        assert_eq!(runtime.state(id), Ok(ApplicationState::Registered));
        assert_eq!(runtime.application(id).unwrap().work_calls, 0);
    }
    assert_eq!(events.pending(), 1);
    assert_eq!(events.dequeue(), Some(older));
}

#[test]
fn disposal_polling_and_execution_share_one_cursor_without_retracting_a_release() {
    let (mut runtime, [selected, peer]) = direct(None);
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    let items = [
        scheduled(selected, 0),
        scheduled(peer, 0),
        scheduled(selected, 0),
        scheduled(peer, 5),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    let released = match schedule.poll(&clock) {
        WorkSchedulePollOutcome::Released { scheduled_work, .. } => scheduled_work,
        other => panic!("expected a release, got {other:?}"),
    };
    assert_eq!(released, items[0]);
    assert_eq!(schedule.discard_next(), Some(items[1]));
    assert_eq!(schedule.remaining(), 2);
    assert_eq!(
        runtime.run_next_scheduled_work(&mut schedule, &clock),
        Ok(completed(items[2], 0))
    );
    assert_waiting(&mut schedule, &clock, items[3]);
    clock.current.set(instant(5));
    assert_eq!(
        runtime.run_next_scheduled_work(&mut schedule, &clock),
        Ok(completed(items[3], 5))
    );
    assert_eq!(schedule.discard_next(), None);
    assert!(schedule.is_complete());
    assert_eq!(clock.reads.get(), 4);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);

    // Consuming later heads cannot revoke a value already released to the host.
    assert_eq!(released, items[0]);
    assert_eq!(
        runtime.work(released.application_id()),
        Ok(ApplicationState::Running)
    );
    assert_eq!(runtime.application(selected).unwrap().work_calls, 2);
    assert_eq!(clock.reads.get(), 4);
}

#[test]
fn direct_host_disposes_one_failed_head_per_turn_and_preserves_peer_release_times() {
    let (mut runtime, [selected, peer]) = direct(Some(WorkFailure(17)));
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    let items = failure_agenda([selected, peer]);
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    let failed = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(failed.scheduled_work(), items[0]);
    assert_eq!(
        failed.into_work_error(),
        RuntimeWorkError::Application {
            application_id: selected,
            source: WorkFailure(17),
        }
    );
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    for (discarded, healthy) in [(items[1], items[2]), (items[3], items[4])] {
        let reads_before_disposal = clock.reads.get();
        assert_eq!(
            dispose_disabled_head(&mut schedule, selected),
            Some(discarded)
        );
        assert_eq!(schedule.next_scheduled_work(), Some(healthy));
        assert_eq!(dispose_disabled_head(&mut schedule, selected), None);
        assert_eq!(clock.reads.get(), reads_before_disposal);
        assert_waiting(&mut schedule, &clock, healthy);
        clock.current.set(healthy.scheduled_at());
        assert_eq!(
            runtime.run_next_scheduled_work(&mut schedule, &clock),
            Ok(completed(
                healthy,
                healthy.scheduled_at().elapsed().as_secs()
            ))
        );
    }
    finish_with_future_disposal(&mut schedule, &clock, items[5]);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 2);
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(runtime.state(peer), Ok(ApplicationState::Running));
    assert_eq!(clock.reads.get(), 5);
}

#[test]
fn messaging_disposal_preserves_selected_cleanup_peer_fifo_and_healthy_work() {
    let (mut runtime, [selected, peer]) = messaging_with_queued_inputs(Some(WorkFailure(29)));
    let items = failure_agenda([selected, peer]);
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    let failed = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(failed.discarded_deliveries(), 2);
    assert_eq!(failed.operation_error().scheduled_work(), items[0]);
    assert_eq!(
        failed.into_operation_error().into_work_error(),
        RuntimeWorkError::Application {
            application_id: selected,
            source: WorkFailure(29),
        }
    );
    assert_eq!(runtime.pending(selected), Ok(0));
    assert_eq!(runtime.pending(peer), Ok(2));
    for (index, (discarded, healthy)) in [(items[1], items[2]), (items[3], items[4])]
        .into_iter()
        .enumerate()
    {
        let reads_before_disposal = clock.reads.get();
        assert_eq!(
            dispose_disabled_head(&mut schedule, selected),
            Some(discarded)
        );
        assert_eq!(dispose_disabled_head(&mut schedule, selected), None);
        assert_eq!(clock.reads.get(), reads_before_disposal);
        assert_eq!(runtime.pending(selected), Ok(0));
        assert_eq!(runtime.pending(peer), Ok(2 - index));
        assert_waiting(&mut schedule, &clock, healthy);
        clock.current.set(healthy.scheduled_at());
        assert_eq!(
            runtime.run_next_scheduled_work(&mut schedule, &clock),
            Ok(completed(
                healthy,
                healthy.scheduled_at().elapsed().as_secs()
            ))
        );
        assert_eq!(runtime.pending(peer), Ok(2 - index));
        assert_eq!(
            runtime.dispatch_one(peer),
            Ok(MessageDispatchOutcome::Dispatched)
        );
    }
    finish_with_future_disposal(&mut schedule, &clock, items[5]);
    assert_eq!(
        runtime.application(peer).unwrap().received,
        [Some(11), Some(22)]
    );
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 2);
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(runtime.state(peer), Ok(ApplicationState::Running));
    assert_eq!(runtime.pending(selected), Ok(0));
    assert_eq!(runtime.pending(peer), Ok(0));
    assert_eq!(clock.reads.get(), 5);
}
