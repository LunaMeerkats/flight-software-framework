//! Bounded in-process messages and serial fan-out.
//!
//! This module implements the first routing core from ADR-0004. It copies an
//! immutable mission topology, pre-reserves each inbox, and processes matching
//! destinations in application-registration order. Standalone [`MessageBus`]
//! publication models configured endpoints as available.
//! [`crate::MessagingRuntime`] owns a freshly configured bus and supplies
//! lifecycle-derived availability and clearing; application dispatch and
//! service contexts remain outside this module.

use std::collections::VecDeque;
use std::error::Error;
use std::fmt;

use crate::ApplicationId;

/// An in-process message with a compile-time maximum payload length.
///
/// The topic type is selected by the mission and is not a protocol or wire
/// identifier. Payload storage is inline, so every queued message consumes
/// space for `MAX_PAYLOAD_BYTES` even when its logical payload is shorter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Message<Topic, const MAX_PAYLOAD_BYTES: usize> {
    topic: Topic,
    payload_length: usize,
    payload: [u8; MAX_PAYLOAD_BYTES],
}

impl<Topic, const MAX_PAYLOAD_BYTES: usize> Message<Topic, MAX_PAYLOAD_BYTES> {
    /// Creates a message by copying a payload into fixed inline storage.
    ///
    /// Empty payloads are valid, including when `MAX_PAYLOAD_BYTES` is zero.
    ///
    /// # Errors
    ///
    /// Returns [`MessageCreateError::PayloadTooLong`] when `payload` exceeds
    /// the compile-time maximum. The topic and payload are otherwise retained
    /// exactly.
    pub fn try_new(topic: Topic, payload: &[u8]) -> Result<Self, MessageCreateError> {
        if payload.len() > MAX_PAYLOAD_BYTES {
            return Err(MessageCreateError::PayloadTooLong {
                length: payload.len(),
                maximum: MAX_PAYLOAD_BYTES,
            });
        }

        let mut stored_payload = [0; MAX_PAYLOAD_BYTES];
        stored_payload[..payload.len()].copy_from_slice(payload);
        Ok(Self {
            topic,
            payload_length: payload.len(),
            payload: stored_payload,
        })
    }

    /// Borrows the mission-defined topic value.
    #[must_use]
    pub const fn topic(&self) -> &Topic {
        &self.topic
    }

    /// Returns the logical payload without unused inline storage.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload[..self.payload_length]
    }

    /// Returns the compile-time payload limit in bytes.
    #[must_use]
    pub const fn payload_capacity(&self) -> usize {
        MAX_PAYLOAD_BYTES
    }
}

/// Failure to construct an inline message.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageCreateError {
    /// The supplied payload exceeded the message type's inline limit.
    PayloadTooLong {
        /// Supplied payload length in bytes.
        length: usize,
        /// Maximum payload length accepted by the message type.
        maximum: usize,
    },
}

impl fmt::Display for MessageCreateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLong { length, maximum } => write!(
                formatter,
                "payload length {length} exceeds the {maximum}-byte message limit"
            ),
        }
    }
}

impl Error for MessageCreateError {}

/// Immutable mission configuration for one application inbox.
///
/// Configurations passed to [`MessageBus::new`] must use identities from one
/// issuer in registration order. This slice cannot distinguish a same-slot
/// identity issued by a different registry or runtime.
#[derive(Clone, Copy, Debug)]
pub struct ApplicationInboxConfig<'a, Topic> {
    application_id: ApplicationId,
    capacity: usize,
    topics: &'a [Topic],
}

impl<'a, Topic> ApplicationInboxConfig<'a, Topic> {
    /// Describes one inbox and its complete immutable topic set.
    ///
    /// A zero-capacity inbox and repeated topic are rejected atomically when
    /// the configured bus topology is constructed. An empty topic set is valid.
    #[must_use]
    pub const fn new(application_id: ApplicationId, capacity: usize, topics: &'a [Topic]) -> Self {
        Self {
            application_id,
            capacity,
            topics,
        }
    }
}

/// Immutable inbox configuration in application-registration order.
///
/// [`crate::MessagingRuntime`] assigns each entry to the application at the
/// same registration position. Callers therefore cannot pair its owned bus
/// with identities from another runtime or omit an inbox for a registered
/// application. Mission composition remains responsible for placing each
/// application's intended capacity and topics at the correct position.
#[derive(Clone, Copy, Debug)]
pub struct RuntimeInboxConfig<'a, Topic> {
    capacity: usize,
    topics: &'a [Topic],
}

impl<'a, Topic> RuntimeInboxConfig<'a, Topic> {
    /// Describes one runtime-owned inbox and its immutable topic set.
    ///
    /// A zero-capacity inbox and repeated topic are rejected atomically during
    /// [`crate::MessagingRuntime`] construction. An empty topic set is valid.
    #[must_use]
    pub const fn new(capacity: usize, topics: &'a [Topic]) -> Self {
        Self { capacity, topics }
    }
}

/// Failure to construct the configured bounded message topology.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MessageBusCreateError {
    /// No application inbox was configured.
    NoInboxes,
    /// An identity was not supplied at its registration-order position.
    ApplicationOutOfOrder {
        /// Identity found in the configuration.
        application_id: ApplicationId,
        /// Zero-based registration position required at this location.
        expected_index: usize,
    },
    /// An application inbox had no delivery slots.
    ZeroInboxCapacity {
        /// Identity whose configured capacity was zero.
        application_id: ApplicationId,
    },
    /// One application listed the same topic more than once.
    DuplicateTopic {
        /// Identity whose immutable topic set contained the duplicate.
        application_id: ApplicationId,
        /// Position of the first equal topic in the application's topic set.
        first_index: usize,
        /// Position of the repeated equal topic.
        duplicate_index: usize,
    },
    /// Storage for the configured endpoint table could not be reserved.
    EndpointStorageAllocationFailed {
        /// Requested number of application endpoints.
        requested: usize,
    },
    /// Storage for one immutable topic set could not be reserved.
    TopicStorageAllocationFailed {
        /// Identity whose topic storage could not be reserved.
        application_id: ApplicationId,
        /// Requested number of topics.
        requested: usize,
    },
    /// Storage for one bounded inbox could not be reserved.
    InboxStorageAllocationFailed {
        /// Identity whose inbox storage could not be reserved.
        application_id: ApplicationId,
        /// Requested number of delivery slots.
        requested: usize,
    },
}

impl fmt::Display for MessageBusCreateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInboxes => formatter.write_str("at least one application inbox is required"),
            Self::ApplicationOutOfOrder {
                application_id,
                expected_index,
            } => write!(
                formatter,
                "application {application_id:?} is not registration position {expected_index}"
            ),
            Self::ZeroInboxCapacity { application_id } => {
                write!(
                    formatter,
                    "application {application_id:?} has no inbox slots"
                )
            }
            Self::DuplicateTopic {
                application_id,
                first_index,
                duplicate_index,
            } => write!(
                formatter,
                "application {application_id:?} repeats topic {first_index} at {duplicate_index}"
            ),
            Self::EndpointStorageAllocationFailed { requested } => write!(
                formatter,
                "could not reserve messaging storage for {requested} applications"
            ),
            Self::TopicStorageAllocationFailed {
                application_id,
                requested,
            } => write!(
                formatter,
                "could not reserve {requested} topics for application {application_id:?}"
            ),
            Self::InboxStorageAllocationFailed {
                application_id,
                requested,
            } => write!(
                formatter,
                "could not reserve {requested} inbox slots for application {application_id:?}"
            ),
        }
    }
}

impl Error for MessageBusCreateError {}

/// A per-destination result from one serial publication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DestinationOutcome {
    application_id: ApplicationId,
    status: DeliveryStatus,
}

impl DestinationOutcome {
    /// Returns the destination processed at this stable route position.
    #[must_use]
    pub const fn application_id(&self) -> ApplicationId {
        self.application_id
    }

    /// Returns whether this destination accepted or rejected the delivery.
    #[must_use]
    pub const fn status(&self) -> DeliveryStatus {
        self.status
    }
}

/// The result of attempting delivery to one matching endpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeliveryStatus {
    /// The message was appended to the destination inbox.
    Delivered,
    /// The logical inbox limit was already full; its older entries were kept.
    InboxFull,
    /// The application was known but its lifecycle state was not `Running`.
    Unavailable,
}

/// Publisher-visible summary derived from ordered destination outcomes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishClassification {
    /// The published topic had no configured destination.
    NoSubscribers,
    /// Every configured destination accepted the message.
    Complete,
    /// At least one destination accepted and at least one rejected the message.
    Partial,
    /// Configured destinations existed, but none accepted the message.
    WhollyUndelivered,
}

/// Ordered publisher-visible evidence for one serial publication.
///
/// The caller owns this report and may retain it independently of bounded
/// framework inbox storage.
#[derive(Debug, Eq, PartialEq)]
pub struct PublishReport {
    outcomes: Vec<DestinationOutcome>,
}

impl PublishReport {
    /// Classifies delivery from the ordered outcomes without cached state.
    #[must_use]
    pub fn classification(&self) -> PublishClassification {
        if self.outcomes.is_empty() {
            return PublishClassification::NoSubscribers;
        }

        let delivered = self
            .outcomes
            .iter()
            .filter(|outcome| outcome.status == DeliveryStatus::Delivered)
            .count();
        match delivered {
            0 => PublishClassification::WhollyUndelivered,
            count if count == self.outcomes.len() => PublishClassification::Complete,
            _ => PublishClassification::Partial,
        }
    }

    /// Returns destination results in application-registration order.
    #[must_use]
    pub fn outcomes(&self) -> &[DestinationOutcome] {
        &self.outcomes
    }
}

/// Failure before a publication modifies any inbox.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishError {
    /// The complete bounded result vector could not be reserved.
    ReportAllocationFailed {
        /// Number of matching destinations whose results required storage.
        destinations: usize,
    },
}

impl fmt::Display for PublishError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReportAllocationFailed { destinations } => write!(
                formatter,
                "could not reserve a publication report for {destinations} destinations"
            ),
        }
    }
}

impl Error for PublishError {}

/// Failure before a selected publication modifies any inbox.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishToError {
    /// The identity does not name a configured endpoint.
    UnknownApplication {
        /// Identity supplied by the caller.
        application_id: ApplicationId,
    },
    /// The known endpoint does not subscribe to the message topic.
    NotSubscribed {
        /// Identity whose immutable topic set rejected the selection.
        application_id: ApplicationId,
    },
}

impl fmt::Display for PublishToError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownApplication { application_id } => write!(
                formatter,
                "application {application_id:?} has no message inbox"
            ),
            Self::NotSubscribed { application_id } => write!(
                formatter,
                "application {application_id:?} does not subscribe to the message topic"
            ),
        }
    }
}

impl Error for PublishToError {}

/// Failure to inspect or consume an inbox outside the configured topology.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InboxAccessError {
    /// The identity does not name an inbox in this message bus.
    UnknownApplication {
        /// Identity supplied by the caller.
        application_id: ApplicationId,
    },
}

impl fmt::Display for InboxAccessError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownApplication { application_id } => {
                write!(
                    formatter,
                    "application {application_id:?} has no message inbox"
                )
            }
        }
    }
}

impl Error for InboxAccessError {}

/// A finite serial routing core with immutable subscriptions.
///
/// Each configuration position must match the same registration position in
/// one [`crate::Runtime`] or [`crate::LifecycleRegistry`]. The existing opaque
/// identity representation cannot detect a same-position key from another
/// issuer. Direct construction, [`MessageBus::publish`] and
/// [`MessageBus::publish_to`] treat all configured endpoints as available.
///
/// Construction also cannot prove that the identity issuer has no additional
/// application records. [`crate::MessagingRuntime`] instead constructs and owns
/// a fresh bus with exactly one inbox per registered application, and derives
/// availability from runtime lifecycle state.
///
/// Queue and topic storage are reserved during construction. Logical inbox
/// limits are enforced independently of allocator capacity. Messages and
/// matching destination results are processed in endpoint registration order.
#[derive(Debug)]
pub struct MessageBus<Topic, const MAX_PAYLOAD_BYTES: usize> {
    endpoints: Vec<ApplicationEndpoint<Topic, MAX_PAYLOAD_BYTES>>,
}

impl<Topic: Copy + Eq, const MAX_PAYLOAD_BYTES: usize> MessageBus<Topic, MAX_PAYLOAD_BYTES> {
    /// Copies and validates the caller-supplied immutable endpoint topology.
    ///
    /// # Errors
    ///
    /// Returns a typed configuration error without producing a partial bus for
    /// an empty topology, an out-of-order identity, a zero inbox capacity, a
    /// repeated topic, or a storage reservation failure.
    pub fn new(
        configurations: &[ApplicationInboxConfig<'_, Topic>],
    ) -> Result<Self, MessageBusCreateError> {
        validate_topology(configurations)?;

        let mut endpoints = Vec::new();
        endpoints
            .try_reserve_exact(configurations.len())
            .map_err(|_| MessageBusCreateError::EndpointStorageAllocationFailed {
                requested: configurations.len(),
            })?;
        for configuration in configurations {
            endpoints.push(create_endpoint(
                configuration.application_id,
                configuration.capacity,
                configuration.topics,
            )?);
        }

        Ok(Self { endpoints })
    }

    /// Publishes without waiting for inbox capacity or subscriber progress.
    ///
    /// Publication does not retry or spill. Matching endpoints are processed
    /// in application-registration order. A full inbox keeps its older entries
    /// and rejects this delivery while unaffected endpoints continue.
    ///
    /// # Errors
    ///
    /// Returns [`PublishError::ReportAllocationFailed`] before any inbox is
    /// modified when storage for all matching destination outcomes cannot be
    /// reserved.
    pub fn publish(
        &mut self,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
    ) -> Result<PublishReport, PublishError> {
        self.publish_with_availability(message, |_| true)
    }

    /// Attempts publication to one configured subscriber without waiting.
    ///
    /// Only the selected inbox may change. A full inbox retains its older
    /// entries and returns [`DeliveryStatus::InboxFull`]. The message remains
    /// caller-owned; a successful attempt copies it into the selected inbox.
    /// No publication report or retry history is allocated. Repeated calls can
    /// enqueue repeated copies; the caller owns any selective-retry ledger.
    /// Inbox acceptance does not establish processing or physical delivery.
    ///
    /// # Errors
    ///
    /// Returns [`PublishToError::UnknownApplication`] for an unknown endpoint,
    /// then [`PublishToError::NotSubscribed`] for a known endpoint without the
    /// topic. Both errors leave all inboxes unchanged. Application identities
    /// remain caller-scoped; same-position foreign issuers are not detected.
    pub fn publish_to(
        &mut self,
        application_id: ApplicationId,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
    ) -> Result<DeliveryStatus, PublishToError> {
        self.publish_to_with_availability(application_id, message, |_| true)
    }

    /// Checks whether one configured inbox subscribes to the borrowed topic.
    ///
    /// Scans that inbox's copied topic list using topic equality. The bus
    /// allocates no storage and changes no queue. A known inbox without the
    /// topic returns `Ok(false)`.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name a configured endpoint. Use an identity from the topology's
    /// issuer. Same-position foreign identities cannot be distinguished.
    pub fn subscribes_to(
        &self,
        application_id: ApplicationId,
        topic: &Topic,
    ) -> Result<bool, InboxAccessError> {
        Ok(self.endpoint(application_id)?.subscribes_to(topic))
    }

    /// Returns the configured logical slot limit for one inbox.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name a configured endpoint.
    pub fn inbox_capacity(&self, application_id: ApplicationId) -> Result<usize, InboxAccessError> {
        Ok(self.endpoint(application_id)?.capacity)
    }

    /// Returns the number of queued messages in one inbox.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name a configured endpoint.
    pub fn pending(&self, application_id: ApplicationId) -> Result<usize, InboxAccessError> {
        Ok(self.endpoint(application_id)?.messages.len())
    }

    /// Returns whether all configured delivery slots in one inbox are in use.
    ///
    /// This uses the same logical limit as enqueue, across all topics.
    /// Inspection allocates nothing, compares no topics and leaves every
    /// inbox unchanged. It reserves no slot. Check the publication result
    /// even after observing space.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] for an unconfigured
    /// position. Same-position keys from other issuers cannot be detected.
    ///
    /// # Examples
    ///
    /// ```
    /// use rust_flight_framework::{
    ///     ApplicationInboxConfig, DeliveryStatus, LifecycleRegistry,
    ///     Message, MessageBus,
    /// };
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let mut ids = LifecycleRegistry::new(1)?;
    /// let id = ids.register()?;
    /// let inbox = ApplicationInboxConfig::new(id, 1, &[3, 4]);
    /// let mut bus = MessageBus::<u8, 1>::new(&[inbox])?;
    /// let sample = Message::try_new(3, &[42])?;
    /// assert!(!bus.is_inbox_full(id)?);
    /// assert_eq!(bus.publish_to(id, &sample)?, DeliveryStatus::Delivered);
    /// assert!(bus.is_inbox_full(id)?);
    /// assert_eq!(bus.dequeue(id)?, Some(sample));
    /// assert!(!bus.is_inbox_full(id)?);
    /// # Ok(())
    /// # }
    /// ```
    pub fn is_inbox_full(&self, application_id: ApplicationId) -> Result<bool, InboxAccessError> {
        Ok(self.endpoint(application_id)?.is_full())
    }

    /// Borrows the oldest queued message, or returns `Ok(None)` if empty.
    ///
    /// Inspection leaves every inbox unchanged. It allocates no storage,
    /// copies no message and performs no topic comparison. Finish using the
    /// reference before mutating the bus. Copies kept by the caller reserve
    /// no queue position and can outlive the original message.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] for an unconfigured
    /// position. Same-position keys from other issuers cannot be detected.
    ///
    /// # Examples
    ///
    /// A live observation prevents an intervening dequeue.
    ///
    /// ```compile_fail,E0502
    /// use rust_flight_framework::{
    ///     ApplicationId, InboxAccessError, MessageBus,
    /// };
    ///
    /// fn overlap(
    ///     bus: &mut MessageBus<u8, 1>,
    ///     id: ApplicationId,
    /// ) -> Result<(), InboxAccessError> {
    ///     let head = bus.inbox_front(id)?;
    ///     let removed = bus.dequeue(id)?;
    ///     assert_eq!(head, removed.as_ref());
    ///     Ok(())
    /// }
    /// ```
    pub fn inbox_front(
        &self,
        application_id: ApplicationId,
    ) -> Result<Option<&Message<Topic, MAX_PAYLOAD_BYTES>>, InboxAccessError> {
        Ok(self.endpoint(application_id)?.messages.front())
    }

    /// Removes and returns the oldest queued message for one application.
    ///
    /// This provisional access proves FIFO behavior but does not yet represent
    /// runtime-owned application dispatch or its one in-flight delivery bound.
    ///
    /// # Errors
    ///
    /// Returns [`InboxAccessError::UnknownApplication`] when the identity does
    /// not name a configured endpoint.
    pub fn dequeue(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<Option<Message<Topic, MAX_PAYLOAD_BYTES>>, InboxAccessError> {
        Ok(self.endpoint_mut(application_id)?.messages.pop_front())
    }
}

impl<Topic: Copy + Eq, const MAX_PAYLOAD_BYTES: usize> MessageBus<Topic, MAX_PAYLOAD_BYTES> {
    pub(crate) fn from_runtime_configs(
        configurations: &[RuntimeInboxConfig<'_, Topic>],
    ) -> Result<Self, MessageBusCreateError> {
        validate_runtime_topology(configurations)?;

        let mut endpoints = Vec::new();
        endpoints
            .try_reserve_exact(configurations.len())
            .map_err(|_| MessageBusCreateError::EndpointStorageAllocationFailed {
                requested: configurations.len(),
            })?;
        for (index, configuration) in configurations.iter().enumerate() {
            endpoints.push(create_endpoint(
                ApplicationId::from_index(index),
                configuration.capacity,
                configuration.topics,
            )?);
        }

        Ok(Self { endpoints })
    }

    pub(crate) fn publish_with_availability(
        &mut self,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
        mut is_available: impl FnMut(ApplicationId) -> bool,
    ) -> Result<PublishReport, PublishError> {
        let destination_count = self
            .endpoints
            .iter()
            .filter(|endpoint| endpoint.subscribes_to(message.topic()))
            .count();
        let mut outcomes = Vec::new();
        outcomes.try_reserve_exact(destination_count).map_err(|_| {
            PublishError::ReportAllocationFailed {
                destinations: destination_count,
            }
        })?;

        for endpoint in &mut self.endpoints {
            if endpoint.subscribes_to(message.topic()) {
                outcomes.push(DestinationOutcome {
                    application_id: endpoint.application_id,
                    status: endpoint.enqueue(*message, is_available(endpoint.application_id)),
                });
            }
        }
        Ok(PublishReport { outcomes })
    }

    pub(crate) fn publish_to_with_availability(
        &mut self,
        application_id: ApplicationId,
        message: &Message<Topic, MAX_PAYLOAD_BYTES>,
        is_available: impl FnOnce(ApplicationId) -> bool,
    ) -> Result<DeliveryStatus, PublishToError> {
        let endpoint = self
            .endpoints
            .get_mut(application_id.index())
            .ok_or(PublishToError::UnknownApplication { application_id })?;
        if !endpoint.subscribes_to(message.topic()) {
            return Err(PublishToError::NotSubscribed { application_id });
        }

        Ok(endpoint.enqueue(*message, is_available(application_id)))
    }

    pub(crate) fn clear_runtime_inbox(&mut self, application_id: ApplicationId) -> usize {
        // MessagingRuntime construction fixes this vector to the runtime's
        // complete registration order, and runtime operations validate the ID.
        let endpoint = &mut self.endpoints[application_id.index()];
        debug_assert_eq!(endpoint.application_id, application_id);
        let discarded = endpoint.messages.len();
        endpoint.messages.clear();
        discarded
    }

    pub(crate) fn dequeue_runtime_inbox(
        &mut self,
        application_id: ApplicationId,
    ) -> Option<Message<Topic, MAX_PAYLOAD_BYTES>> {
        // MessagingRuntime fixes endpoint positions to runtime identities and
        // validates the selected identity before reaching this operation.
        let endpoint = &mut self.endpoints[application_id.index()];
        debug_assert_eq!(endpoint.application_id, application_id);
        endpoint.messages.pop_front()
    }

    fn endpoint(
        &self,
        application_id: ApplicationId,
    ) -> Result<&ApplicationEndpoint<Topic, MAX_PAYLOAD_BYTES>, InboxAccessError> {
        self.endpoints
            .get(application_id.index())
            .ok_or(InboxAccessError::UnknownApplication { application_id })
    }

    fn endpoint_mut(
        &mut self,
        application_id: ApplicationId,
    ) -> Result<&mut ApplicationEndpoint<Topic, MAX_PAYLOAD_BYTES>, InboxAccessError> {
        self.endpoints
            .get_mut(application_id.index())
            .ok_or(InboxAccessError::UnknownApplication { application_id })
    }
}

#[derive(Debug)]
struct ApplicationEndpoint<Topic, const MAX_PAYLOAD_BYTES: usize> {
    application_id: ApplicationId,
    capacity: usize,
    topics: Vec<Topic>,
    messages: VecDeque<Message<Topic, MAX_PAYLOAD_BYTES>>,
}

impl<Topic: Eq, const MAX_PAYLOAD_BYTES: usize> ApplicationEndpoint<Topic, MAX_PAYLOAD_BYTES> {
    fn subscribes_to(&self, topic: &Topic) -> bool {
        self.topics.contains(topic)
    }

    fn is_full(&self) -> bool {
        self.messages.len() >= self.capacity
    }

    fn enqueue(
        &mut self,
        message: Message<Topic, MAX_PAYLOAD_BYTES>,
        is_available: bool,
    ) -> DeliveryStatus {
        if !is_available {
            return DeliveryStatus::Unavailable;
        }
        if self.is_full() {
            return DeliveryStatus::InboxFull;
        }

        self.messages.push_back(message);
        DeliveryStatus::Delivered
    }
}

fn validate_topology<Topic: Eq>(
    configurations: &[ApplicationInboxConfig<'_, Topic>],
) -> Result<(), MessageBusCreateError> {
    if configurations.is_empty() {
        return Err(MessageBusCreateError::NoInboxes);
    }

    for (expected_index, configuration) in configurations.iter().enumerate() {
        if configuration.application_id.index() != expected_index {
            return Err(MessageBusCreateError::ApplicationOutOfOrder {
                application_id: configuration.application_id,
                expected_index,
            });
        }
        validate_endpoint(
            configuration.application_id,
            configuration.capacity,
            configuration.topics,
        )?;
    }
    Ok(())
}

fn validate_runtime_topology<Topic: Eq>(
    configurations: &[RuntimeInboxConfig<'_, Topic>],
) -> Result<(), MessageBusCreateError> {
    if configurations.is_empty() {
        return Err(MessageBusCreateError::NoInboxes);
    }

    for (index, configuration) in configurations.iter().enumerate() {
        validate_endpoint(
            ApplicationId::from_index(index),
            configuration.capacity,
            configuration.topics,
        )?;
    }
    Ok(())
}

fn validate_endpoint<Topic: Eq>(
    application_id: ApplicationId,
    capacity: usize,
    topics: &[Topic],
) -> Result<(), MessageBusCreateError> {
    if capacity == 0 {
        return Err(MessageBusCreateError::ZeroInboxCapacity { application_id });
    }
    validate_unique_topics(application_id, topics)
}

fn validate_unique_topics<Topic: Eq>(
    application_id: ApplicationId,
    topics: &[Topic],
) -> Result<(), MessageBusCreateError> {
    for duplicate_index in 1..topics.len() {
        if let Some(first_index) = topics[..duplicate_index]
            .iter()
            .position(|topic| topic == &topics[duplicate_index])
        {
            return Err(MessageBusCreateError::DuplicateTopic {
                application_id,
                first_index,
                duplicate_index,
            });
        }
    }
    Ok(())
}

fn create_endpoint<Topic: Copy, const MAX_PAYLOAD_BYTES: usize>(
    application_id: ApplicationId,
    capacity: usize,
    configured_topics: &[Topic],
) -> Result<ApplicationEndpoint<Topic, MAX_PAYLOAD_BYTES>, MessageBusCreateError> {
    let mut topics = Vec::new();
    topics
        .try_reserve_exact(configured_topics.len())
        .map_err(|_| MessageBusCreateError::TopicStorageAllocationFailed {
            application_id,
            requested: configured_topics.len(),
        })?;
    topics.extend_from_slice(configured_topics);

    let mut messages = VecDeque::new();
    messages.try_reserve_exact(capacity).map_err(|_| {
        MessageBusCreateError::InboxStorageAllocationFailed {
            application_id,
            requested: capacity,
        }
    })?;
    Ok(ApplicationEndpoint {
        application_id,
        capacity,
        topics,
        messages,
    })
}

#[cfg(test)]
mod tests {
    use super::{ApplicationId, ApplicationInboxConfig, DeliveryStatus, Message, MessageBus};

    #[test]
    fn spare_storage_does_not_raise_the_inbox_limit() {
        let id = ApplicationId::from_index(0);
        let inbox = ApplicationInboxConfig::new(id, 1, &[()]);
        let mut bus = MessageBus::<(), 1>::new(&[inbox]).unwrap();
        // Force spare storage independently of the allocator's rounding.
        bus.endpoints[0].messages.reserve_exact(2);
        let first = Message::try_new((), &[1]).unwrap();
        let second = Message::try_new((), &[2]).unwrap();

        assert_eq!(bus.publish_to(id, &first), Ok(DeliveryStatus::Delivered));
        assert_eq!(bus.is_inbox_full(id), Ok(true));
        assert_eq!(bus.publish_to(id, &second), Ok(DeliveryStatus::InboxFull));
        assert_eq!(bus.dequeue(id), Ok(Some(first)));
        assert_eq!(bus.is_inbox_full(id), Ok(false));
    }
}
