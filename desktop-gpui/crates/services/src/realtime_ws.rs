//! The WebSocket transport.
//!
//! The socket carries the same envelope as SSE, and adds two rules of
//! its own: the **heartbeat** that proves the peer is alive, and the
//! **frame validation** that refuses a frame the client cannot parse.

use contracts::{EventKind, RealtimeEnvelope};

/// The keep-alive the client sends and expects on a WebSocket.
///
/// The ping/pong exchange is what tells the client the peer is still
/// there: a TCP connection can stay open long after the process behind
/// it died.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heartbeat {
    /// The interval between pings.
    pub interval_ms: u64,
    /// How long the client waits for the pong before it reconnects.
    pub timeout_ms: u64,
}

impl Default for Heartbeat {
    fn default() -> Self {
        Self {
            interval_ms: 30_000,
            timeout_ms: 90_000,
        }
    }
}

impl Heartbeat {
    /// Whether the peer has stopped answering.
    ///
    /// The timeout is a multiple of the interval, so one lost pong is not
    /// a dead peer.
    #[must_use]
    pub fn is_stale(&self, last_pong_ms: i64, now_ms: i64) -> bool {
        let silence_ms = u64::try_from(now_ms.saturating_sub(last_pong_ms).max(0)).unwrap_or(0);
        silence_ms > self.timeout_ms
    }
}

/// What the client does with a frame it received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameAction {
    /// The frame carried an envelope; hand it to the view-model.
    Deliver(RealtimeEnvelope),
    /// The frame was a ping or a pong; answer it and move on.
    KeepAlive,
    /// The frame was not a valid envelope; ignore it.
    Reject,
}

/// The rules a frame must satisfy to be delivered.
///
/// A frame that does not carry a parsable envelope is REJECTED, not
/// delivered as an error: one malformed frame must not tear down a stream
/// that is otherwise healthy.
#[must_use]
pub fn classify(frame: &str) -> FrameAction {
    let trimmed = frame.trim();
    if trimmed.is_empty() {
        return FrameAction::Reject;
    }
    match serde_json::from_str::<RealtimeEnvelope>(trimmed) {
        Ok(envelope) if envelope.kind == EventKind::Heartbeat => FrameAction::KeepAlive,
        Ok(envelope) => FrameAction::Deliver(envelope),
        Err(_) => FrameAction::Reject,
    }
}

#[cfg(test)]
mod tests {
    use super::{FrameAction, Heartbeat, classify};
    use contracts::{EventKind, RealtimeEnvelope};

    fn envelope(kind: EventKind) -> String {
        serde_json::to_string(&RealtimeEnvelope::new(1, kind, "e-1")).expect("serialize")
    }

    #[test]
    fn a_valid_frame_is_delivered() {
        let frame = envelope(EventKind::Updated);
        assert!(matches!(classify(&frame), FrameAction::Deliver(_)));
    }

    #[test]
    fn a_heartbeat_is_a_keep_alive_not_a_delivery() {
        let frame = envelope(EventKind::Heartbeat);
        assert_eq!(classify(&frame), FrameAction::KeepAlive);
    }

    #[test]
    fn a_malformed_frame_is_rejected() {
        assert_eq!(classify("not json"), FrameAction::Reject);
        assert_eq!(classify(""), FrameAction::Reject);
    }

    #[test]
    fn a_peer_that_stopped_answering_is_stale() {
        let heartbeat = Heartbeat::default();
        assert!(!heartbeat.is_stale(0, 1_000));
        assert!(heartbeat.is_stale(0, 100_000));
    }
}
