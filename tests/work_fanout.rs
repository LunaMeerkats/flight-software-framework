//! Public-only ordinary-work output with fixed selected fan-out retry.
//!
//! The host retains one non-Copy record and two inbox acceptance flags.
//! Acceptance survives later inbox clearing; it does not prove processing.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationMessageContext, ApplicationState,
    ApplicationWorkContext, ConfigurationTable, DeliveryStatus, LifecycleError, LifecycleRegistry,
    Message, MessageCreateError, MessageDispatchError, MessageDispatchOutcome,
    MessagingApplication, MessagingRuntime, PublishToError, Runtime, RuntimeInboxConfig,
};

const RECORD_BYTES: usize = 9;

type MissionRuntime = MessagingRuntime<MissionApplication, (), RECORD_BYTES, ApplicationError, 1>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Producer,
    Subscriber,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Target {
    First,
    Second,
}

// Neither Copy nor Clone: the application-to-host handoff moves this value.
#[derive(Debug, Eq, PartialEq)]
struct Record {
    revision: u64,
    value: u8,
}

#[derive(Debug, Eq, PartialEq)]
enum ApplicationError {
    MissingConfiguration,
    InvalidConfiguration,
    OutputOccupied,
    ProducerDelivery,
    RecordLength(usize),
}

#[derive(Debug, Eq, PartialEq)]
enum TransferError {
    Message(MessageCreateError),
    Publication(PublishToError),
}

struct MissionApplication {
    role: Role,
    output: Cell<Option<Record>>,
    work_calls: usize,
    message_calls: usize,
}

#[derive(Debug, Eq, PartialEq)]
struct PendingFanout {
    record: Record,
    accepted: [bool; 2],
}

struct Mission {
    runtime: MissionRuntime,
    producer: ApplicationId,
    targets: [ApplicationId; 2],
    pending: Option<PendingFanout>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ProductionTurn {
    ApplicationOccupied,
    HostOccupied,
    Worked,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HandoffTurn {
    Empty,
    HostOccupied,
    Taken,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TransferTurn {
    Empty,
    AlreadyAccepted,
    Attempted(DeliveryStatus),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DispatchTurn {
    OutputOccupied,
    Attempted(MessageDispatchOutcome),
}

impl Target {
    const fn index(self) -> usize {
        match self {
            Self::First => 0,
            Self::Second => 1,
        }
    }
}

impl Record {
    fn message(&self) -> Result<Message<(), RECORD_BYTES>, MessageCreateError> {
        let mut bytes = [0; RECORD_BYTES];
        bytes[..8].copy_from_slice(&self.revision.to_le_bytes());
        bytes[8] = self.value;
        Message::try_new((), &bytes)
    }

    fn decode(bytes: &[u8]) -> Result<Self, ApplicationError> {
        let [a, b, c, d, e, f, g, h, value] = bytes else {
            return Err(ApplicationError::RecordLength(bytes.len()));
        };
        Ok(Self {
            revision: u64::from_le_bytes([*a, *b, *c, *d, *e, *f, *g, *h]),
            value: *value,
        })
    }
}

impl MissionApplication {
    fn new(role: Role) -> Self {
        Self {
            role,
            output: Cell::new(None),
            work_calls: 0,
            message_calls: 0,
        }
    }

    fn has_output(&self) -> bool {
        let output = self.output.take();
        let occupied = output.is_some();
        self.output.set(output);
        occupied
    }

    fn take_output(&self) -> Option<Record> {
        self.output.take()
    }
}

impl Application for MissionApplication {
    type StartError = Infallible;
    type WorkError = ApplicationError;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Self::StartError> {
        Ok(())
    }

    fn work(&mut self, context: ApplicationWorkContext<'_>) -> Result<(), Self::WorkError> {
        self.work_calls += 1;
        if self.role == Role::Subscriber {
            return Ok(());
        }
        if self.output.get_mut().is_some() {
            return Err(ApplicationError::OutputOccupied);
        }
        let configuration = context
            .configuration()
            .ok_or(ApplicationError::MissingConfiguration)?;
        validate(configuration.bytes())?;
        *self.output.get_mut() = Some(Record {
            revision: configuration.revision(),
            value: configuration.bytes()[0],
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

impl MessagingApplication<(), RECORD_BYTES> for MissionApplication {
    type MessageError = ApplicationError;

    fn handle_message(
        &mut self,
        message: &Message<(), RECORD_BYTES>,
        _context: &mut ApplicationMessageContext<'_, (), RECORD_BYTES>,
    ) -> Result<(), Self::MessageError> {
        self.message_calls += 1;
        if self.role == Role::Producer {
            return Err(ApplicationError::ProducerDelivery);
        }
        if self.output.get_mut().is_some() {
            return Err(ApplicationError::OutputOccupied);
        }
        *self.output.get_mut() = Some(Record::decode(message.payload())?);
        Ok(())
    }
}

impl Mission {
    fn new() -> Result<Self, Box<dyn Error>> {
        let table = ConfigurationTable::new(&[10], validate)?;
        let mut runtime = Runtime::with_configuration(3, table)?;
        let producer = runtime.register(MissionApplication::new(Role::Producer))?;
        let first = runtime.register(MissionApplication::new(Role::Subscriber))?;
        let second = runtime.register(MissionApplication::new(Role::Subscriber))?;
        let inboxes = [
            RuntimeInboxConfig::new(1, &[]),
            RuntimeInboxConfig::new(1, &[()]),
            RuntimeInboxConfig::new(1, &[()]),
        ];
        let mut runtime = MessagingRuntime::new(runtime, &inboxes)?;
        for id in [producer, first, second] {
            runtime.start(id)?;
        }
        Ok(Self {
            runtime,
            producer,
            targets: [first, second],
            pending: None,
        })
    }

    fn produce_turn(&mut self) -> Result<ProductionTurn, Box<dyn Error>> {
        if self.pending.is_some() {
            return Ok(ProductionTurn::HostOccupied);
        }
        if self.runtime.application(self.producer)?.has_output() {
            return Ok(ProductionTurn::ApplicationOccupied);
        }
        self.runtime.work(self.producer)?;
        Ok(ProductionTurn::Worked)
    }

    fn handoff_turn(&mut self) -> Result<HandoffTurn, LifecycleError> {
        if self.pending.is_some() {
            return Ok(HandoffTurn::HostOccupied);
        }
        let Some(record) = self.runtime.application(self.producer)?.take_output() else {
            return Ok(HandoffTurn::Empty);
        };
        self.pending = Some(PendingFanout {
            record,
            accepted: [false; 2],
        });
        Ok(HandoffTurn::Taken)
    }

    fn transfer_turn(&mut self, target: Target) -> Result<TransferTurn, TransferError> {
        let Some(pending) = self.pending.as_mut() else {
            return Ok(TransferTurn::Empty);
        };
        let index = target.index();
        if pending.accepted[index] {
            return Ok(TransferTurn::AlreadyAccepted);
        }
        let message = pending.record.message().map_err(TransferError::Message)?;
        let status = self
            .runtime
            .publish_to(self.targets[index], &message)
            .map_err(TransferError::Publication)?;
        if status == DeliveryStatus::Delivered {
            pending.accepted[index] = true;
            if pending.accepted == [true; 2] {
                self.pending = None;
            }
        }
        Ok(TransferTurn::Attempted(status))
    }

    // Unavailable alone also covers stopped subscribers that can restart.
    // Return the original record and enqueue history for explicit handling.
    fn take_failed_fanout(&mut self) -> Result<Option<PendingFanout>, LifecycleError> {
        let Some(pending) = &self.pending else {
            return Ok(None);
        };
        for (index, id) in self.targets.iter().enumerate() {
            if pending.accepted[index] {
                continue;
            }
            if self.runtime.state(*id)? != ApplicationState::Failed {
                return Ok(None);
            }
        }
        Ok(self.pending.take())
    }

    fn dispatch_turn(&mut self, target: Target) -> Result<DispatchTurn, Box<dyn Error>> {
        let id = self.targets[target.index()];
        if self.runtime.application(id)?.has_output() {
            return Ok(DispatchTurn::OutputOccupied);
        }
        Ok(DispatchTurn::Attempted(self.runtime.dispatch_one(id)?))
    }

    fn take_output(&self, target: Target) -> Result<Option<Record>, LifecycleError> {
        Ok(self
            .runtime
            .application(self.targets[target.index()])?
            .take_output())
    }
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingConfiguration => formatter.write_str("configuration is absent"),
            Self::InvalidConfiguration => formatter.write_str("expected one percentage byte"),
            Self::OutputOccupied => formatter.write_str("application output is occupied"),
            Self::ProducerDelivery => formatter.write_str("producer received a message"),
            Self::RecordLength(length) => write!(formatter, "expected nine bytes, got {length}"),
        }
    }
}

impl Error for ApplicationError {}

impl fmt::Display for TransferError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Message(error) => error.fmt(formatter),
            Self::Publication(error) => error.fmt(formatter),
        }
    }
}

impl Error for TransferError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Message(error) => Some(error),
            Self::Publication(error) => Some(error),
        }
    }
}

fn validate(bytes: &[u8]) -> Result<(), ApplicationError> {
    match bytes {
        [value] if *value <= 100 => Ok(()),
        _ => Err(ApplicationError::InvalidConfiguration),
    }
}

fn record(revision: u64, value: u8) -> Record {
    Record { revision, value }
}

fn enqueue(mission: &mut Mission, target: Target, revision: u64, value: u8) {
    let message = record(revision, value).message().unwrap();
    assert_eq!(
        mission
            .runtime
            .publish_to(mission.targets[target.index()], &message),
        Ok(DeliveryStatus::Delivered)
    );
}

fn assert_pending(mission: &Mission, expected: Record, accepted: [bool; 2]) {
    let pending = mission.pending.as_ref().unwrap();
    assert_eq!(pending.record, expected);
    assert_eq!(pending.accepted, accepted);
}

fn transfer(mission: &mut Mission, target: Target, status: DeliveryStatus) {
    assert_eq!(
        mission.transfer_turn(target),
        Ok(TransferTurn::Attempted(status))
    );
}

fn dispatch(mission: &mut Mission, target: Target) {
    assert_eq!(
        mission.dispatch_turn(target).unwrap(),
        DispatchTurn::Attempted(MessageDispatchOutcome::Dispatched)
    );
}

fn fail_subscriber(mission: &mut Mission, target: Target) {
    let id = mission.targets[target.index()];
    let malformed = Message::try_new((), &[7]).unwrap();
    assert_eq!(
        mission.runtime.publish_to(id, &malformed),
        Ok(DeliveryStatus::Delivered)
    );
    let failure = mission.runtime.dispatch_one(id).unwrap_err();
    assert_eq!(failure.discarded_deliveries(), 0);
    assert_eq!(
        failure.into_operation_error(),
        MessageDispatchError::Application {
            application_id: id,
            source: ApplicationError::RecordLength(1),
        }
    );
    assert_eq!(mission.runtime.state(id), Ok(ApplicationState::Failed));
    assert_eq!(mission.runtime.pending(id), Ok(0));
}

#[test]
fn partial_fanout_retries_only_the_full_target_and_freezes_work_configuration() {
    let mut mission = Mission::new().unwrap();
    let older_revision = 0x0807_0605_0403_0201;
    enqueue(&mut mission, Target::Second, older_revision, 5);
    assert_eq!(mission.produce_turn().unwrap(), ProductionTurn::Worked);
    assert_eq!(
        mission.produce_turn().unwrap(),
        ProductionTurn::ApplicationOccupied
    );
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::Taken));
    assert_eq!(
        mission.produce_turn().unwrap(),
        ProductionTurn::HostOccupied
    );
    assert_eq!(mission.runtime.replace_configuration(&[42]), Ok(2));

    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    transfer(&mut mission, Target::Second, DeliveryStatus::InboxFull);
    assert_pending(&mission, record(1, 10), [true, false]);
    assert_eq!(
        mission.transfer_turn(Target::First),
        Ok(TransferTurn::AlreadyAccepted)
    );
    assert_eq!(mission.runtime.pending(mission.targets[0]), Ok(1));
    assert_eq!(mission.runtime.pending(mission.targets[1]), Ok(1));
    assert_eq!(
        mission
            .runtime
            .application(mission.producer)
            .unwrap()
            .work_calls,
        1
    );
    dispatch(&mut mission, Target::Second);
    assert_eq!(
        mission.take_output(Target::Second),
        Ok(Some(record(older_revision, 5)))
    );

    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);
    assert!(mission.pending.is_none());
    for target in [Target::First, Target::Second] {
        dispatch(&mut mission, target);
        assert_eq!(mission.take_output(target), Ok(Some(record(1, 10))));
        assert_eq!(
            mission.runtime.pending(mission.targets[target.index()]),
            Ok(0)
        );
    }
    assert_eq!(mission.runtime.configuration().unwrap().revision(), 2);
    assert_eq!(mission.runtime.configuration().unwrap().bytes(), &[42]);
}

#[test]
fn unavailable_target_waits_for_restart_while_accepted_peer_keeps_progressing() {
    let mut mission = Mission::new().unwrap();
    mission.runtime.stop(mission.targets[1]).unwrap();
    assert_eq!(mission.produce_turn().unwrap(), ProductionTurn::Worked);
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::Taken));
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    transfer(&mut mission, Target::Second, DeliveryStatus::Unavailable);
    assert_pending(&mission, record(1, 10), [true, false]);
    dispatch(&mut mission, Target::First);
    assert_eq!(mission.take_output(Target::First), Ok(Some(record(1, 10))));
    mission.runtime.work(mission.targets[0]).unwrap();
    assert_eq!(
        mission
            .runtime
            .application(mission.targets[0])
            .unwrap()
            .work_calls,
        1
    );

    mission.runtime.restart(mission.targets[1]).unwrap();
    assert_eq!(
        mission.transfer_turn(Target::First),
        Ok(TransferTurn::AlreadyAccepted)
    );
    assert_eq!(mission.runtime.pending(mission.targets[0]), Ok(0));
    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);
    assert!(mission.pending.is_none());
    dispatch(&mut mission, Target::Second);
    assert_eq!(mission.take_output(Target::Second), Ok(Some(record(1, 10))));
}

#[test]
fn stop_clears_an_accepted_copy_without_resetting_its_acceptance_flag() {
    let mut mission = Mission::new().unwrap();
    enqueue(&mut mission, Target::Second, 99, 5);
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    let stopped = mission.runtime.stop(mission.targets[0]).unwrap();
    assert_eq!(stopped.discarded_deliveries(), 1);
    assert_eq!(mission.runtime.pending(mission.targets[0]), Ok(0));
    assert_eq!(mission.runtime.pending(mission.targets[1]), Ok(1));
    assert_pending(&mission, record(1, 10), [true, false]);
    mission.runtime.restart(mission.targets[0]).unwrap();
    assert_eq!(
        mission.transfer_turn(Target::First),
        Ok(TransferTurn::AlreadyAccepted)
    );
    transfer(&mut mission, Target::Second, DeliveryStatus::InboxFull);
    dispatch(&mut mission, Target::Second);
    assert_eq!(mission.take_output(Target::Second), Ok(Some(record(99, 5))));
    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);
    assert!(mission.pending.is_none());
    assert_eq!(
        mission.dispatch_turn(Target::First).unwrap(),
        DispatchTurn::Attempted(MessageDispatchOutcome::InboxEmpty)
    );
    assert_eq!(mission.take_output(Target::First), Ok(None));
    assert_eq!(
        mission
            .runtime
            .application(mission.targets[0])
            .unwrap()
            .message_calls,
        0
    );
    dispatch(&mut mission, Target::Second);
    assert_eq!(mission.take_output(Target::Second), Ok(Some(record(1, 10))));
}

#[test]
fn typed_publication_errors_retain_the_record_and_existing_acceptance() {
    let mut mission = Mission::new().unwrap();
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    let second = mission.targets[1];
    // Deliberately corrupt only the test fixture's frozen routing selection.
    mission.targets[1] = mission.producer;
    assert_eq!(
        mission.transfer_turn(Target::Second),
        Err(TransferError::Publication(PublishToError::NotSubscribed {
            application_id: mission.producer,
        }))
    );
    assert_pending(&mission, record(1, 10), [true, false]);
    let mut foreign = LifecycleRegistry::new(4).unwrap();
    let unknown = std::array::from_fn::<_, 4, _>(|_| foreign.register().unwrap())[3];
    mission.targets[1] = unknown;
    assert_eq!(
        mission.transfer_turn(Target::Second),
        Err(TransferError::Publication(
            PublishToError::UnknownApplication {
                application_id: unknown,
            }
        ))
    );
    assert_eq!(
        mission.take_failed_fanout(),
        Err(LifecycleError::UnknownApplication {
            application_id: unknown,
        })
    );
    assert_pending(&mission, record(1, 10), [true, false]);
    assert_eq!(mission.runtime.pending(mission.producer), Ok(0));
    assert_eq!(mission.runtime.pending(mission.targets[0]), Ok(1));
    assert_eq!(mission.runtime.pending(second), Ok(0));

    mission.targets[1] = second;
    assert_eq!(
        mission.transfer_turn(Target::First),
        Ok(TransferTurn::AlreadyAccepted)
    );
    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);
    assert!(mission.pending.is_none());
    assert_eq!(mission.runtime.pending(mission.targets[0]), Ok(1));
    assert_eq!(mission.runtime.pending(second), Ok(1));
}

#[test]
fn occupied_subscriber_output_defers_dispatch_until_explicit_output_taking() {
    let mut mission = Mission::new().unwrap();
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);
    for target in [Target::First, Target::Second] {
        dispatch(&mut mission, target);
    }
    assert_eq!(mission.runtime.replace_configuration(&[42]), Ok(2));
    assert_eq!(mission.produce_turn().unwrap(), ProductionTurn::Worked);
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::Taken));
    assert_pending(&mission, record(2, 42), [false; 2]);

    for target in [Target::Second, Target::First] {
        transfer(&mut mission, target, DeliveryStatus::Delivered);
    }
    assert!(mission.pending.is_none());
    for target in [Target::First, Target::Second] {
        assert_eq!(
            mission.dispatch_turn(target).unwrap(),
            DispatchTurn::OutputOccupied
        );
        let id = mission.targets[target.index()];
        assert_eq!(mission.runtime.pending(id), Ok(1));
        assert_eq!(mission.runtime.application(id).unwrap().message_calls, 1);
        assert_eq!(mission.take_output(target), Ok(Some(record(1, 10))));
        dispatch(&mut mission, target);
        assert_eq!(mission.take_output(target), Ok(Some(record(2, 42))));
        assert_eq!(mission.runtime.application(id).unwrap().message_calls, 2);
        assert_eq!(mission.runtime.pending(id), Ok(0));
    }
    assert_eq!(
        mission
            .runtime
            .application(mission.producer)
            .unwrap()
            .work_calls,
        2
    );
}

#[test]
fn handoff_never_overwrites_an_occupied_host_record_and_later_production_resumes() {
    let mut mission = Mission::new().unwrap();
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::Empty));
    assert_eq!(
        mission.transfer_turn(Target::First),
        Ok(TransferTurn::Empty)
    );
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    assert_eq!(mission.runtime.replace_configuration(&[42]), Ok(2));
    // Bypass the host production gate to exercise handoff's defensive guard.
    mission.runtime.work(mission.producer).unwrap();
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::HostOccupied));
    assert_pending(&mission, record(1, 10), [false; 2]);
    assert!(
        mission
            .runtime
            .application(mission.producer)
            .unwrap()
            .has_output()
    );
    assert_eq!(
        mission.produce_turn().unwrap(),
        ProductionTurn::HostOccupied
    );
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);

    assert_eq!(
        mission.produce_turn().unwrap(),
        ProductionTurn::ApplicationOccupied
    );
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::Taken));
    assert_pending(&mission, record(2, 42), [false; 2]);
    assert!(
        !mission
            .runtime
            .application(mission.producer)
            .unwrap()
            .has_output()
    );
    for target in [Target::First, Target::Second] {
        dispatch(&mut mission, target);
        assert_eq!(mission.take_output(target), Ok(Some(record(1, 10))));
        transfer(&mut mission, target, DeliveryStatus::Delivered);
    }
    assert!(mission.pending.is_none());
    assert_eq!(mission.produce_turn().unwrap(), ProductionTurn::Worked);
    assert_eq!(
        mission
            .runtime
            .application(mission.producer)
            .unwrap()
            .work_calls,
        3
    );
}

#[test]
fn failed_target_returns_the_frozen_record_once_without_replaying_the_peer() {
    let mut mission = Mission::new().unwrap();
    assert_eq!(mission.take_failed_fanout(), Ok(None));
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    fail_subscriber(&mut mission, Target::Second);
    transfer(&mut mission, Target::Second, DeliveryStatus::Unavailable);
    assert_pending(&mission, record(1, 10), [true, false]);
    assert_eq!(
        mission.produce_turn().unwrap(),
        ProductionTurn::HostOccupied
    );
    assert_eq!(mission.runtime.replace_configuration(&[42]), Ok(2));

    dispatch(&mut mission, Target::First);
    assert_eq!(mission.take_output(Target::First), Ok(Some(record(1, 10))));
    assert_eq!(
        mission.take_failed_fanout(),
        Ok(Some(PendingFanout {
            record: record(1, 10),
            accepted: [true, false],
        }))
    );
    assert_eq!(mission.take_failed_fanout(), Ok(None));
    assert_eq!(mission.runtime.pending(mission.targets[0]), Ok(0));
    assert_eq!(mission.produce_turn().unwrap(), ProductionTurn::Worked);
    assert_eq!(mission.handoff_turn(), Ok(HandoffTurn::Taken));
    assert_pending(&mission, record(2, 42), [false; 2]);
    transfer(&mut mission, Target::First, DeliveryStatus::Delivered);
    dispatch(&mut mission, Target::First);
    assert_eq!(mission.take_output(Target::First), Ok(Some(record(2, 42))));
    assert_eq!(
        mission.take_failed_fanout(),
        Ok(Some(PendingFanout {
            record: record(2, 42),
            accepted: [true, false],
        }))
    );
}

#[test]
fn failed_first_target_cannot_skip_a_full_or_stopped_peer() {
    let mut mission = Mission::new().unwrap();
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    fail_subscriber(&mut mission, Target::First);
    let peer = mission.targets[1];
    enqueue(&mut mission, Target::Second, 99, 5);
    transfer(&mut mission, Target::Second, DeliveryStatus::InboxFull);
    assert_eq!(mission.take_failed_fanout(), Ok(None));
    assert_pending(&mission, record(1, 10), [false; 2]);
    assert_eq!(
        mission.runtime.stop(peer).unwrap().discarded_deliveries(),
        1
    );
    transfer(&mut mission, Target::Second, DeliveryStatus::Unavailable);
    assert_eq!(mission.take_failed_fanout(), Ok(None));
    assert_pending(&mission, record(1, 10), [false; 2]);

    mission.runtime.restart(peer).unwrap();
    assert_eq!(mission.take_failed_fanout(), Ok(None));
    transfer(&mut mission, Target::Second, DeliveryStatus::Delivered);
    assert_eq!(
        mission.runtime.stop(peer).unwrap().discarded_deliveries(),
        1
    );
    assert_eq!(
        mission.take_failed_fanout(),
        Ok(Some(PendingFanout {
            record: record(1, 10),
            accepted: [false, true],
        }))
    );
    assert_eq!(mission.runtime.pending(peer), Ok(0));
    assert_eq!(mission.runtime.application(peer).unwrap().message_calls, 0);
}

#[test]
fn both_subscribers_can_fail_before_either_accepts() {
    let mut mission = Mission::new().unwrap();
    mission.produce_turn().unwrap();
    mission.handoff_turn().unwrap();
    fail_subscriber(&mut mission, Target::First);
    fail_subscriber(&mut mission, Target::Second);
    assert_eq!(
        mission.take_failed_fanout(),
        Ok(Some(PendingFanout {
            record: record(1, 10),
            accepted: [false; 2],
        }))
    );
    assert_eq!(
        mission.transfer_turn(Target::First),
        Ok(TransferTurn::Empty)
    );
}
