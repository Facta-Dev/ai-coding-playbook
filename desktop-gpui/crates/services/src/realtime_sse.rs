//! The Server-Sent Events transport.
//!
//! SSE is a plain HTTP response the client reads line by line. The
//! transport's own rules are the **frame parser** and the **heartbeat**:
//! a stream that stops sending heartbeats is a dead stream, and the client
//! must notice rather than wait forever.

use contracts::{EventKind, RealtimeEnvelope};

/// One frame of an SSE stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SseFrame {
    /// A `data:` frame carrying an envelope.
    Data(String),
    /// A comment frame — the usual keep-alive.
    Comment,
    /// A frame the client does not understand.
    Ignored,
}

impl SseFrame {
    /// Parse one line of an SSE stream.
    ///
    /// The parser is strict about the field name and lenient about the
    /// payload: the envelope's own parser decides whether the data is
    /// meaningful.
    #[must_use]
    pub fn parse(line: &str) -> Self {
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            return Self::Ignored;
        }
        if line.starts_with(':') {
            return Self::Comment;
        }
        if let Some(data) = line.strip_prefix("data:") {
            return Self::Data(data.trim_start().to_string());
        }
        Self::Ignored
    }
}

/// The keep-alive the client expects while the stream is idle.
///
/// A stream that sends nothing for longer than this is treated as dead:
/// the client reconnects rather than waiting on a socket that will never
/// speak again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heartbeat {
    /// The interval between heartbeats the server sends.
    pub interval_ms: u64,
    /// How long the client waits before it calls the stream dead.
    pub timeout_ms: u64,
}

impl Default for Heartbeat {
    fn default() -> Self {
        Self {
            interval_ms: 15_000,
            timeout_ms: 45_000,
        }
    }
}

impl Heartbeat {
    /// Whether the stream has been silent for too long.
    ///
    /// The timeout is a multiple of the interval, so one missed heartbeat
    /// is not a dead stream.
    #[must_use]
    pub fn is_stale(&self, last_seen_ms: i64, now_ms: i64) -> bool {
        let silence_ms = u64::try_from(now_ms.saturating_sub(last_seen_ms).max(0)).unwrap_or(0);
        silence_ms > self.timeout_ms
    }
}

/// Whether the envelope is worth handing to the view-model.
///
/// A heartbeat carries no data: it proves the connection is alive, and
/// forwarding it would make the view-model re-render for nothing.
#[must_use]
pub fn is_actionable(envelope: &RealtimeEnvelope) -> bool {
    envelope.kind != EventKind::Heartbeat
}

#[cfg(test)]
mod tests {
    use super::{Heartbeat, SseFrame, is_actionable};
    use contracts::{EventKind, RealtimeEnvelope};

    #[test]
    fn a_data_frame_carries_its_payload() {
        assert_eq!(
            SseFrame::parse("data: {\"seq\":1}"),
            SseFrame::Data("{\"seq\":1}".to_string())
        );
    }

    #[test]
    fn a_comment_is_the_keep_alive() {
        assert_eq!(SseFrame::parse(": keep-alive"), SseFrame::Comment);
    }

    #[test]
    fn an_unknown_field_is_ignored() {
        assert_eq!(SseFrame::parse("event: ping"), SseFrame::Ignored);
        assert_eq!(SseFrame::parse(""), SseFrame::Ignored);
    }

    #[test]
    fn a_stream_that_went_silent_is_stale() {
        let heartbeat = Heartbeat::default();
        assert!(!heartbeat.is_stale(0, 1_000));
        assert!(heartbeat.is_stale(0, 100_000));
    }

    #[test]
    fn a_heartbeat_is_not_actionable() {
        let heartbeat = RealtimeEnvelope::new(1, EventKind::Heartbeat, "e-1");
        assert!(!is_actionable(&heartbeat));
        let update = RealtimeEnvelope::new(1, EventKind::Updated, "e-1");
        assert!(is_actionable(&update));
    }
}
