//! Public-only finite-host planning without consuming scheduled work.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;
use std::time::Duration;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, Clock, FrameworkInstant, LifecycleError, Message,
    MessageDispatchOutcome, MessagingApplication, MessagingRuntime, Runtime, RuntimeInboxConfig,
    RuntimeWorkError, ScheduledWork, ScheduledWorkOutcome, WorkSchedule,
};

#[derive(Debug, Eq, PartialEq)]
struct WorkFailure(u8);

#[derive(Debug)]
struct SampleApplication {
    value: u8,
    failure: Option<WorkFailure>,
    work_calls: usize,
    output: Cell<Option<u8>>,
    received: [Option<u8>; 2],
    message_calls: usize,
}

struct CountingClock {
    current: Cell<FrameworkInstant>,
    reads: Cell<usize>,
}

type MessageRuntime = MessagingRuntime<SampleApplication, (), 1>;

impl fmt::Display for WorkFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "sample work failure {}", self.0)
    }
}

impl Error for WorkFailure {}

impl Application for SampleApplication {
    type StartError = Infallible;
    type WorkError = WorkFailure;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.work_calls += 1;
        if let Some(failure) = self.failure.take() {
            return Err(failure);
        }
        if self.output.get().is_some() {
            return Err(WorkFailure(99));
        }
        self.output.set(Some(self.value));
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Self::StopError> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Self::RestartError> {
        Ok(())
    }
}

impl MessagingApplication<(), 1> for SampleApplication {
    type MessageError = Infallible;

    fn handle_message(
        &mut self,
        message: &Message<(), 1>,
        _context: &mut ApplicationMessageContext<'_, (), 1>,
    ) -> Result<(), Self::MessageError> {
        // This fixed consumer dispatches exactly its two accepted messages.
        self.received[self.message_calls] = message.payload().first().copied();
        self.message_calls += 1;
        Ok(())
    }
}

impl SampleApplication {
    fn new(value: u8, failure: Option<WorkFailure>) -> Self {
        Self {
            value,
            failure,
            work_calls: 0,
            output: Cell::new(None),
            received: [None; 2],
            message_calls: 0,
        }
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

fn direct(failure: Option<WorkFailure>) -> (Runtime<SampleApplication>, [ApplicationId; 2]) {
    let mut runtime = Runtime::new(2).unwrap();
    let selected = runtime
        .register(SampleApplication::new(7, failure))
        .unwrap();
    let peer = runtime.register(SampleApplication::new(9, None)).unwrap();
    (runtime, [selected, peer])
}

fn messaging(failure: Option<WorkFailure>) -> (MessageRuntime, [ApplicationId; 2]) {
    let (runtime, ids) = direct(failure);
    let inboxes = [RuntimeInboxConfig::new(2, &[()]); 2];
    (MessagingRuntime::new(runtime, &inboxes).unwrap(), ids)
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

#[test]
fn empty_and_repeated_observations_do_not_read_time_or_invoke_work() {
    let (runtime, [selected, _]) = direct(None);
    let clock = CountingClock::at(10);
    let empty = WorkSchedule::new(&[]).unwrap();
    let item = scheduled(selected, 4);
    let schedule = WorkSchedule::new(&[item]).unwrap();

    for _ in 0..3 {
        assert_eq!(empty.next_scheduled_work(), None);
        assert_eq!(schedule.next_scheduled_work(), Some(item));
        assert_eq!(schedule.remaining(), 1);
        assert!(!schedule.is_complete());
    }
    assert!(empty.is_complete());
    assert_eq!(clock.reads.get(), 0);
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Registered));
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    assert_eq!(runtime.application(selected).unwrap().output.get(), None);
}

#[test]
fn waiting_and_equal_time_execution_preserve_order_and_copied_observations() {
    let (mut runtime, [selected, peer]) = direct(None);
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    let items = [scheduled(selected, 4), scheduled(peer, 4)];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let copied = schedule.next_scheduled_work().unwrap();
    let clock = CountingClock::at(3);
    assert_eq!(
        runtime.run_next_scheduled_work(&mut schedule, &clock),
        Ok(ScheduledWorkOutcome::Waiting {
            next: copied,
            observed_at: instant(3)
        })
    );
    assert_eq!(schedule.next_scheduled_work(), Some(items[0]));
    clock.current.set(instant(4));

    for (index, item) in items.into_iter().enumerate() {
        assert_eq!(schedule.next_scheduled_work(), Some(item));
        assert_eq!(
            runtime.run_next_scheduled_work(&mut schedule, &clock),
            Ok(ScheduledWorkOutcome::Completed {
                scheduled_work: item,
                observed_at: instant(4),
                state: ApplicationState::Running,
            })
        );
        assert_eq!(schedule.remaining(), 1 - index);
    }
    assert_eq!(schedule.next_scheduled_work(), None);
    assert_eq!(
        runtime.run_next_scheduled_work(&mut schedule, &clock),
        Ok(ScheduledWorkOutcome::Complete)
    );
    assert_eq!(clock.reads.get(), 3);
    drop(schedule);
    assert_eq!(copied, items[0]);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
}

#[test]
fn direct_rejection_and_returned_failure_advance_the_observed_head() {
    let (mut runtime, [selected, peer]) = direct(Some(WorkFailure(17)));
    runtime.start(peer).unwrap();
    let items = [
        scheduled(selected, 0),
        scheduled(selected, 1),
        scheduled(peer, 1),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    assert_eq!(schedule.next_scheduled_work(), Some(items[0]));
    let rejected = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(rejected.scheduled_work(), items[0]);
    assert_eq!(
        rejected.work_error(),
        &RuntimeWorkError::Lifecycle(LifecycleError::NotRunning {
            application_id: selected,
            state: ApplicationState::Registered,
        })
    );
    assert_eq!(schedule.next_scheduled_work(), Some(items[1]));
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    runtime.start(selected).unwrap();
    assert_eq!(schedule.next_scheduled_work(), Some(items[1]));
    clock.current.set(instant(1));
    let failed = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(failed.scheduled_work(), items[1]);
    assert_eq!(
        failed.into_work_error(),
        RuntimeWorkError::Application {
            application_id: selected,
            source: WorkFailure(17),
        }
    );
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(schedule.next_scheduled_work(), Some(items[2]));
    runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap();
    assert_eq!(schedule.next_scheduled_work(), None);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
    assert_eq!(clock.reads.get(), 3);
}

#[test]
fn messaging_rejection_consumes_only_its_item_and_keeps_peer_queues() {
    let (mut runtime, [selected, peer]) = messaging(None);
    runtime.start(peer).unwrap();
    fill_inboxes(&mut runtime);
    let items = [scheduled(selected, 0), scheduled(peer, 0)];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    for _ in 0..3 {
        assert_eq!(schedule.next_scheduled_work(), Some(items[0]));
        assert_eq!(runtime.pending(selected), Ok(0));
        assert_eq!(runtime.pending(peer), Ok(2));
    }
    assert_eq!(clock.reads.get(), 0);
    let rejected = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(rejected.discarded_deliveries(), 0);
    assert_eq!(rejected.operation_error().scheduled_work(), items[0]);
    assert_eq!(
        rejected.operation_error().work_error(),
        &RuntimeWorkError::Lifecycle(LifecycleError::NotRunning {
            application_id: selected,
            state: ApplicationState::Registered,
        })
    );
    assert_eq!(schedule.next_scheduled_work(), Some(items[1]));
    assert_eq!(runtime.application(selected).unwrap().work_calls, 0);
    runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap();
    assert_eq!(schedule.next_scheduled_work(), None);
    assert_eq!(runtime.pending(peer), Ok(2));
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
    assert_eq!(clock.reads.get(), 2);
}

#[test]
fn messaging_failure_advances_inspection_after_exact_selected_cleanup() {
    let (mut runtime, [selected, peer]) = messaging(Some(WorkFailure(17)));
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    fill_inboxes(&mut runtime);
    let items = [scheduled(selected, 0), scheduled(peer, 0)];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    let copied = schedule.next_scheduled_work().unwrap();
    assert_eq!(runtime.pending(selected), Ok(2));
    assert_eq!(runtime.pending(peer), Ok(2));
    assert_eq!(clock.reads.get(), 0);
    let failed = runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap_err();
    assert_eq!(failed.discarded_deliveries(), 2);
    assert_eq!(failed.operation_error().scheduled_work(), copied);
    assert_eq!(
        failed.into_operation_error().into_work_error(),
        RuntimeWorkError::Application {
            application_id: selected,
            source: WorkFailure(17)
        }
    );
    assert_eq!(runtime.state(selected), Ok(ApplicationState::Failed));
    assert_eq!(runtime.pending(selected), Ok(0));
    assert_eq!(runtime.pending(peer), Ok(2));
    assert_eq!(schedule.next_scheduled_work(), Some(items[1]));
    runtime
        .run_next_scheduled_work(&mut schedule, &clock)
        .unwrap();
    assert_eq!(schedule.next_scheduled_work(), None);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 1);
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
    assert_eq!(runtime.pending(peer), Ok(0));
    assert_eq!(clock.reads.get(), 2);
    assert_eq!(copied, items[0]);
}

#[test]
fn finite_output_gate_preserves_due_head_until_the_selected_slot_is_drained() {
    let (mut runtime, [selected, peer]) = direct(None);
    runtime.start(selected).unwrap();
    runtime.start(peer).unwrap();
    let items = [
        scheduled(selected, 0),
        scheduled(selected, 1),
        scheduled(peer, 1),
    ];
    let mut schedule = WorkSchedule::new(&items).unwrap();
    let clock = CountingClock::at(0);
    assert!(gated_turn(&mut runtime, &mut schedule, &clock));
    assert_eq!(runtime.application(selected).unwrap().output.get(), Some(7));
    clock.current.set(instant(10));
    for _ in 0..3 {
        assert!(!gated_turn(&mut runtime, &mut schedule, &clock));
        assert_eq!(schedule.next_scheduled_work(), Some(items[1]));
        assert_eq!(schedule.remaining(), 2);
    }
    assert_eq!(clock.reads.get(), 1);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 1);
    assert_eq!(runtime.application(peer).unwrap().work_calls, 0);
    assert_eq!(
        runtime.application(selected).unwrap().output.take(),
        Some(7)
    );
    assert!(gated_turn(&mut runtime, &mut schedule, &clock));
    assert_eq!(schedule.next_scheduled_work(), Some(items[2]));
    assert!(gated_turn(&mut runtime, &mut schedule, &clock));
    assert_eq!(schedule.next_scheduled_work(), None);
    assert!(!gated_turn(&mut runtime, &mut schedule, &clock));
    assert_eq!(clock.reads.get(), 3);
    assert_eq!(runtime.application(selected).unwrap().work_calls, 2);
    assert_eq!(
        runtime.application(selected).unwrap().output.take(),
        Some(7)
    );
    assert_eq!(runtime.application(peer).unwrap().output.take(), Some(9));
}

fn gated_turn(
    runtime: &mut Runtime<SampleApplication>,
    schedule: &mut WorkSchedule,
    clock: &impl Clock,
) -> bool {
    let Some(next) = schedule.next_scheduled_work() else {
        return false;
    };
    if runtime
        .application(next.application_id())
        .unwrap()
        .output
        .get()
        .is_some()
    {
        return false;
    }
    matches!(
        runtime.run_next_scheduled_work(schedule, clock).unwrap(),
        ScheduledWorkOutcome::Completed { .. }
    )
}
