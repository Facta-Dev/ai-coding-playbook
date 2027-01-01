//! The realtime envelope — the one shape every transport carries.
//!
//! SSE, WebSocket and polling all deliver the same envelope. A transport
//! that invents its own shape is a transport the view-model has to learn
//! twice.
//!
//! The envelope carries a **cursor**: a monotonic sequence number the
//! client resumes from. A gap in the sequence is not an error to retry
//! silently — it is a signal to resynchronize.

use serde::{Deserialize, Serialize};

/// The current envelope version.
///
/// A version bump is a contract change: the producer and the consumer move
/// together or not at all.
pub const REALTIME_ENVELOPE_VERSION: u32 = 1;

/// The kind of a realtime event.
///
/// A free-form string on the wire, a closed set in the code: an unknown
/// kind is a version difference, not a crash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// An entity was created.
    Created,
    /// An entity changed.
    Updated,
    /// An entity was removed.
    Deleted,
    /// A domain event the server pushes (a stage change, a policy change).
    DomainEvent,
    /// A keep-alive frame with no payload.
    Heartbeat,
}

impl std::fmt::Display for EventKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl EventKind {
    /// The wire spelling of the kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Deleted => "deleted",
            Self::DomainEvent => "domain_event",
            Self::Heartbeat => "heartbeat",
        }
    }

    /// Parse a wire spelling back into the kind.
    ///
    /// An unknown spelling is an error: a newer producer may send a kind
    /// this build does not know, and that is a version difference, not a
    /// crash.
    #[must_use]
    pub fn parse(kind: &str) -> Option<Self> {
        match kind {
            "created" => Some(Self::Created),
            "updated" => Some(Self::Updated),
            "deleted" => Some(Self::Deleted),
            "domain_event" => Some(Self::DomainEvent),
            "heartbeat" => Some(Self::Heartbeat),
            _ => None,
        }
    }
}

/// The envelope every realtime transport carries.
///
/// The payload is a free-form JSON value, so the envelope is `PartialEq`
/// but not `Eq`: two payloads that differ only in float representation
/// are not distinguishable here, and the domain decides what that means.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealtimeEnvelope {
    /// The envelope version.
    pub v: u32,
    /// The monotonic sequence number. The client resumes from it.
    pub seq: u64,
    /// The event kind.
    pub kind: EventKind,
    /// The entity the event is about.
    pub entity: String,
    /// The event payload. Free-form: the view-model decodes it.
    #[serde(default)]
    pub data: serde_json::Value,
}

impl RealtimeEnvelope {
    /// An envelope at the current version.
    #[must_use]
    pub fn new(seq: u64, kind: EventKind, entity: impl Into<String>) -> Self {
        Self {
            v: REALTIME_ENVELOPE_VERSION,
            seq,
            kind,
            entity: entity.into(),
            data: serde_json::Value::Null,
        }
    }

    /// The envelope with a payload.
    #[must_use]
    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = data;
        self
    }
}

/// Where a client resumes a stream from.
///
/// The cursor is opaque to the client: it hands back what the server gave
/// it and the server decides what it means.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResumeCursor {
    /// The last sequence number the client processed.
    #[serde(default)]
    pub last_seq: u64,
}

/// What the client must do after a gap in the sequence.
///
/// A gap means the client missed events. Silently continuing would show
/// the user a stale list that looks live, so the client resynchronizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GapAction {
    /// The stream is continuous; keep going.
    Continue,
    /// Events were missed; refetch the affected resource.
    Resync,
}

impl GapAction {
    /// The action for the sequence the client has and the sequence it
    /// received.
    ///
    /// A sequence that moved forward by exactly one is continuous. A
    /// repeated sequence is a duplicate the client drops. Anything else is
    /// a gap.
    #[must_use]
    pub const fn between(last_seq: u64, next_seq: u64) -> Self {
        if next_seq == last_seq + 1 {
            Self::Continue
        } else if next_seq <= last_seq {
            // A duplicate or an out-of-order frame: the client already
            // has it.
            Self::Continue
        } else {
            Self::Resync
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EventKind, GapAction, REALTIME_ENVELOPE_VERSION, RealtimeEnvelope};

    #[test]
    fn the_envelope_carries_the_current_version() {
        let envelope = RealtimeEnvelope::new(7, EventKind::Updated, "project-1");
        assert_eq!(envelope.v, REALTIME_ENVELOPE_VERSION);
        assert_eq!(envelope.seq, 7);
        assert_eq!(envelope.entity, "project-1");
    }

    #[test]
    fn the_wire_spelling_round_trips_through_the_kind() {
        for kind in [
            EventKind::Created,
            EventKind::Updated,
            EventKind::Deleted,
            EventKind::DomainEvent,
            EventKind::Heartbeat,
        ] {
            assert_eq!(
                EventKind::parse(kind.as_str()),
                Some(kind),
                "{kind} must round-trip"
            );
        }
    }

    #[test]
    fn an_unknown_kind_is_a_version_difference_not_a_crash() {
        assert_eq!(EventKind::parse("quantum_flux"), None);
    }

    #[test]
    fn the_envelope_round_trips_through_json() {
        let envelope = RealtimeEnvelope::new(3, EventKind::Created, "lead-2")
            .with_data(serde_json::json!({"stage": "qualified"}));
        let text = serde_json::to_string(&envelope).expect("serialize");
        let back: RealtimeEnvelope = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, envelope);
    }

    #[test]
    fn a_continuous_sequence_continues_and_a_gap_resyncs() {
        assert_eq!(GapAction::between(4, 5), GapAction::Continue);
        assert_eq!(GapAction::between(4, 9), GapAction::Resync);
    }

    #[test]
    fn a_repeated_sequence_is_a_duplicate_not_a_gap() {
        assert_eq!(GapAction::between(4, 4), GapAction::Continue);
        assert_eq!(GapAction::between(4, 3), GapAction::Continue);
    }
}
