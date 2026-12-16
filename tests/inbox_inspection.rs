//! Public-only host that gates one FIFO head on its own output channel.
//!
//! The recorder accepts samples from the host and a relay callback. Both
//! channels share a topic. Only the payload identifies the required slot.

use std::cell::Cell;
use std::convert::Infallible;
use std::error::Error;
use std::fmt;

use rust_flight_framework::{
    Application, ApplicationId, ApplicationInboxConfig, ApplicationMessageContext,
    ApplicationState, ApplicationWorkContext, DeliveryStatus, InboxAccessError, LifecycleError,
    LifecycleRegistry, Message, MessageBus, MessageDispatchError, MessageDispatchOutcome,
    MessagingApplication, MessagingOperationError, MessagingRuntime, PublishToError, Runtime,
    RuntimeInboxConfig,
};

type Frame = Message<(), 2>;
type Network = MessagingRuntime<Node, (), 2>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Channel {
    Temperature,
    Voltage,
}

#[derive(Debug, Default)]
struct Outputs {
    temperature: Cell<Option<u8>>,
    voltage: Cell<Option<u8>>,
}

#[derive(Debug)]
enum Node {
    Recorder(Outputs),
    Relay(ApplicationId),
}

#[derive(Debug, Eq, PartialEq)]
enum Fault {
    InvalidSample,
    Occupied(Channel),
    Route(PublishToError),
    Rejected(DeliveryStatus),
}

#[derive(Debug, Eq, PartialEq)]
enum Turn {
    Deferred(Channel),
    Attempted(MessageDispatchOutcome),
}

#[derive(Debug, Eq, PartialEq)]
enum TurnError {
    Inbox(InboxAccessError),
    Lookup(LifecycleError),
    Dispatch(MessagingOperationError<MessageDispatchError<Fault>>),
}

fn dispatch_if_ready(runtime: &mut Network, id: ApplicationId) -> Result<Turn, TurnError> {
    // A malformed head still goes through ordinary callback failure policy.
    if let Some(head) = runtime.inbox_front(id).map_err(TurnError::Inbox)?
        && let Node::Recorder(outputs) = runtime.application(id).map_err(TurnError::Lookup)?
        && let Ok((channel, _)) = decode(head)
        && outputs.slot(channel).get().is_some()
    {
        return Ok(Turn::Deferred(channel));
    }
    runtime
        .dispatch_one(id)
        .map(Turn::Attempted)
        .map_err(TurnError::Dispatch)
}

impl MessagingApplication<(), 2> for Node {
    type MessageError = Fault;

    fn handle_message(
        &mut self,
        message: &Frame,
        context: &mut ApplicationMessageContext<'_, (), 2>,
    ) -> Result<(), Fault> {
        match self {
            Self::Recorder(outputs) => {
                let (channel, value) = decode(message)?;
                let slot = outputs.slot(channel);
                if slot.get().is_some() {
                    return Err(Fault::Occupied(channel));
                }
                slot.set(Some(value));
                Ok(())
            }
            Self::Relay(recorder) => match context.publish_to(*recorder, message) {
                Ok(DeliveryStatus::Delivered) => Ok(()),
                Ok(status) => Err(Fault::Rejected(status)),
                Err(error) => Err(Fault::Route(error)),
            },
        }
    }
}

fn decode(message: &Frame) -> Result<(Channel, u8), Fault> {
    match message.payload() {
        [0, value] => Ok((Channel::Temperature, *value)),
        [1, value] => Ok((Channel::Voltage, *value)),
        _ => Err(Fault::InvalidSample),
    }
}

impl Outputs {
    fn slot(&self, channel: Channel) -> &Cell<Option<u8>> {
        match channel {
            Channel::Temperature => &self.temperature,
            Channel::Voltage => &self.voltage,
        }
    }
}

impl Application for Node {
    type StartError = Infallible;
    type WorkError = Infallible;
    type StopError = Infallible;
    type RestartError = Infallible;

    fn start(&mut self) -> Result<(), Infallible> {
        Ok(())
    }

    fn work(&mut self, _context: ApplicationWorkContext<'_>) -> Result<(), Infallible> {
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Infallible> {
        Ok(())
    }

    fn restart(&mut self) -> Result<(), Infallible> {
        Ok(())
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "sample handling failed: {self:?}")
    }
}

impl Error for Fault {}

#[derive(Clone, Copy)]
struct CountedTopic<'a>(&'a Cell<usize>);

impl PartialEq for CountedTopic<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.0.set(self.0.get() + 1);
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for CountedTopic<'_> {}

fn network() -> (Network, ApplicationId, ApplicationId) {
    let mut runtime = Runtime::new(2).unwrap();
    let recorder = runtime
        .register(Node::Recorder(Outputs::default()))
        .unwrap();
    let relay = runtime.register(Node::Relay(recorder)).unwrap();
    let inboxes = [
        RuntimeInboxConfig::new(2, &[()]),
        RuntimeInboxConfig::new(1, &[()]),
    ];
    let runtime = MessagingRuntime::new(runtime, &inboxes).unwrap();
    (runtime, recorder, relay)
}

fn outputs(runtime: &Network, id: ApplicationId) -> &Outputs {
    let Node::Recorder(outputs) = runtime.application(id).unwrap() else {
        panic!("expected the recorder fixture");
    };
    outputs
}

fn enqueue(runtime: &mut Network, id: ApplicationId, bytes: &[u8]) {
    let message = Frame::try_new((), bytes).unwrap();
    assert_eq!(
        runtime.publish_to(id, &message),
        Ok(DeliveryStatus::Delivered)
    );
}

fn dispatch(runtime: &mut Network, id: ApplicationId) {
    assert_eq!(
        dispatch_if_ready(runtime, id).unwrap(),
        Turn::Attempted(MessageDispatchOutcome::Dispatched)
    );
}

#[test]
fn standalone_front_preserves_full_fifo_across_dequeue_and_refill() {
    let mut ids = LifecycleRegistry::new(2).unwrap();
    let id = ids.register().unwrap();
    let unknown = ids.register().unwrap();
    let mut bus = MessageBus::<u8, 2>::new(&[ApplicationInboxConfig::new(id, 2, &[3, 4])]).unwrap();
    let first = Message::try_new(4, &[]).unwrap();
    let second = Message::try_new(3, &[11, 22]).unwrap();
    let third = Message::try_new(4, &[33]).unwrap();

    assert_eq!(bus.inbox_front(id), Ok(None));
    assert_eq!(bus.publish_to(id, &first), Ok(DeliveryStatus::Delivered));
    assert_eq!(bus.publish_to(id, &second), Ok(DeliveryStatus::Delivered));
    assert_eq!(
        bus.inbox_front(unknown),
        Err(InboxAccessError::UnknownApplication {
            application_id: unknown
        })
    );
    let head: &Message<u8, 2> = bus.inbox_front(id).unwrap().unwrap();
    assert_eq!(head, &first);
    assert_eq!(bus.inbox_front(id), Ok(Some(head)));
    assert_eq!(bus.pending(id), Ok(2));
    assert_eq!(bus.publish_to(id, &third), Ok(DeliveryStatus::InboxFull));
    assert_eq!(bus.dequeue(id), Ok(Some(first)));
    assert_eq!(bus.publish_to(id, &third), Ok(DeliveryStatus::Delivered));
    assert_eq!(bus.inbox_front(id), Ok(Some(&second)));
    assert_eq!(bus.dequeue(id), Ok(Some(second)));
    assert_eq!(bus.inbox_front(id), Ok(Some(&third)));
    assert_eq!(bus.dequeue(id), Ok(Some(third)));
    assert_eq!(bus.inbox_front(id), Ok(None));
}

#[test]
fn routing_compares_topics_but_inspection_borrows_without_comparison() {
    let comparisons = Cell::new(0);
    let topic = CountedTopic(&comparisons);
    let mut runtime = Runtime::new(1).unwrap();
    let id = runtime
        .register(Node::Recorder(Outputs::default()))
        .unwrap();
    let mut runtime =
        MessagingRuntime::<_, _, 0>::new(runtime, &[RuntimeInboxConfig::new(1, &[topic])]).unwrap();
    runtime.start(id).unwrap();
    let frame = Message::try_new(topic, &[]).unwrap();
    assert_eq!(
        runtime.publish_to(id, &frame),
        Ok(DeliveryStatus::Delivered)
    );
    assert!(comparisons.replace(0) > 0);
    let head = runtime.inbox_front(id).unwrap().unwrap();
    assert!(head.payload().is_empty());
    assert!(std::ptr::eq(head.topic().0, &comparisons));
    assert_eq!(comparisons.get(), 0);
}

#[test]
fn same_topic_channels_gate_only_the_current_output_and_preserve_fifo() {
    let (mut runtime, recorder, _) = network();
    runtime.start(recorder).unwrap();
    enqueue(&mut runtime, recorder, &[0, 20]);
    dispatch(&mut runtime, recorder);
    enqueue(&mut runtime, recorder, &[1, 12]);
    enqueue(&mut runtime, recorder, &[0, 21]);
    dispatch(&mut runtime, recorder);
    assert_eq!(outputs(&runtime, recorder).temperature.get(), Some(20));
    assert_eq!(outputs(&runtime, recorder).voltage.take(), Some(12));

    // Voltage is free again, but its queued sample is behind temperature.
    enqueue(&mut runtime, recorder, &[1, 13]);
    for _ in 0..2 {
        assert_eq!(
            dispatch_if_ready(&mut runtime, recorder).unwrap(),
            Turn::Deferred(Channel::Temperature)
        );
        let head = runtime.inbox_front(recorder).unwrap().unwrap();
        assert_eq!(head.payload(), &[0, 21]);
        assert_eq!(runtime.pending(recorder), Ok(2));
        assert_eq!(runtime.state(recorder), Ok(ApplicationState::Running));
        assert_eq!(outputs(&runtime, recorder).voltage.get(), None);
    }
    let extra = Frame::try_new((), &[0, 22]).unwrap();
    assert_eq!(
        runtime.publish_to(recorder, &extra),
        Ok(DeliveryStatus::InboxFull)
    );
    assert_eq!(outputs(&runtime, recorder).temperature.take(), Some(20));
    dispatch(&mut runtime, recorder);
    assert_eq!(outputs(&runtime, recorder).temperature.take(), Some(21));
    dispatch(&mut runtime, recorder);
    assert_eq!(outputs(&runtime, recorder).voltage.take(), Some(13));
    assert_eq!(runtime.inbox_front(recorder), Ok(None));
    assert_eq!(
        dispatch_if_ready(&mut runtime, recorder).unwrap(),
        Turn::Attempted(MessageDispatchOutcome::InboxEmpty)
    );
}

#[test]
fn relay_callback_can_append_behind_a_deferred_voltage_head() {
    let (mut runtime, recorder, relay) = network();
    runtime.start(recorder).unwrap();
    runtime.start(relay).unwrap();
    enqueue(&mut runtime, recorder, &[1, 10]);
    dispatch(&mut runtime, recorder);
    enqueue(&mut runtime, recorder, &[1, 11]);
    assert_eq!(
        dispatch_if_ready(&mut runtime, recorder).unwrap(),
        Turn::Deferred(Channel::Voltage)
    );

    enqueue(&mut runtime, relay, &[0, 24]);
    let observed = runtime.inbox_front(relay).unwrap().copied();
    assert_eq!(observed, Some(Frame::try_new((), &[0, 24]).unwrap()));
    assert_eq!(runtime.pending(recorder), Ok(1));
    dispatch(&mut runtime, relay);
    assert_eq!(runtime.inbox_front(relay), Ok(None));
    assert_eq!(runtime.pending(recorder), Ok(2));
    assert_eq!(
        runtime.inbox_front(recorder).unwrap().unwrap().payload(),
        &[1, 11]
    );
    assert_eq!(outputs(&runtime, recorder).voltage.take(), Some(10));
    dispatch(&mut runtime, recorder);
    assert_eq!(outputs(&runtime, recorder).voltage.take(), Some(11));
    assert_eq!(runtime.inbox_front(recorder), Ok(observed.as_ref()));
    dispatch(&mut runtime, recorder);
    assert_eq!(outputs(&runtime, recorder).temperature.take(), Some(24));
}

#[test]
fn runtime_inspection_distinguishes_unknown_from_empty_and_reserves_nothing() {
    let (mut runtime, recorder, relay) = network();
    let mut ids = LifecycleRegistry::new(3).unwrap();
    ids.register().unwrap();
    ids.register().unwrap();
    let unknown = ids.register().unwrap();
    assert_eq!(runtime.inbox_front(recorder), Ok(None));
    assert_eq!(runtime.state(recorder), Ok(ApplicationState::Registered));
    runtime.start(recorder).unwrap();
    runtime.start(relay).unwrap();
    enqueue(&mut runtime, recorder, &[0, 17]);
    enqueue(&mut runtime, recorder, &[1, 9]);
    enqueue(&mut runtime, relay, &[0, 18]);
    assert_eq!(
        runtime.inbox_front(unknown),
        Err(InboxAccessError::UnknownApplication {
            application_id: unknown
        })
    );
    let saved = runtime.inbox_front(recorder).unwrap().copied().unwrap();
    assert_eq!(runtime.stop(recorder).unwrap().discarded_deliveries(), 2);
    assert_eq!(saved.payload(), &[0, 17]);
    assert_eq!(runtime.inbox_front(recorder), Ok(None));
    assert_eq!(runtime.state(recorder), Ok(ApplicationState::Stopped));
    let Err(TurnError::Dispatch(error)) = dispatch_if_ready(&mut runtime, recorder) else {
        panic!("an empty stopped inbox must still reject dispatch");
    };
    assert!(matches!(
        error.operation_error(),
        MessageDispatchError::Lifecycle(_)
    ));
    assert_eq!(error.discarded_deliveries(), 0);
    assert_eq!(
        runtime.inbox_front(relay).unwrap().unwrap().payload(),
        &[0, 18]
    );
    runtime.restart(recorder).unwrap();
    assert_eq!(runtime.inbox_front(recorder), Ok(None));
    dispatch(&mut runtime, relay);
    dispatch(&mut runtime, recorder);
    assert_eq!(outputs(&runtime, recorder).temperature.take(), Some(18));
}

#[test]
fn malformed_head_still_fails_dispatch_and_discards_only_the_selected_tail() {
    let (mut runtime, recorder, relay) = network();
    runtime.start(recorder).unwrap();
    runtime.start(relay).unwrap();
    enqueue(&mut runtime, recorder, &[0, 19]);
    dispatch(&mut runtime, recorder);
    enqueue(&mut runtime, recorder, &[0]);
    enqueue(&mut runtime, recorder, &[1, 12]);
    enqueue(&mut runtime, relay, &[0, 20]);

    assert_eq!(
        runtime.inbox_front(recorder).unwrap().unwrap().payload(),
        &[0]
    );
    assert_eq!(runtime.state(recorder), Ok(ApplicationState::Running));
    let Err(TurnError::Dispatch(error)) = dispatch_if_ready(&mut runtime, recorder) else {
        panic!("expected the malformed sample to reach the callback");
    };
    assert_eq!(error.discarded_deliveries(), 1);
    assert_eq!(
        error.operation_error(),
        &MessageDispatchError::Application {
            application_id: recorder,
            source: Fault::InvalidSample,
        }
    );
    assert_eq!(runtime.inbox_front(recorder), Ok(None));
    assert_eq!(runtime.state(recorder), Ok(ApplicationState::Failed));
    assert_eq!(outputs(&runtime, recorder).temperature.take(), Some(19));
    assert_eq!(runtime.state(relay), Ok(ApplicationState::Running));
    assert_eq!(
        runtime.inbox_front(relay).unwrap().unwrap().payload(),
        &[0, 20]
    );
}
