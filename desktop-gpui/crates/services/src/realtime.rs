//! The shared realtime state — what every transport keeps.
//!
//! All three transports (SSE, WebSocket, polling) deliver the same
//! envelope (`contracts::RealtimeEnvelope`) and share the same rules: a
//! **bounded** backoff, a **resume** from the last sequence the client
//! processed, and a **gap** the client resynchronizes rather than
//! silently tolerating.
//!
//! The transport-specific code is the socket; the rules live here, so the
//! three transports cannot drift apart.

use contracts::{GapAction, RealtimeEnvelope, ResumeCursor};

/// How the client reconnects after a failure.
///
/// The backoff is **bounded**: a server that is down must not make the
/// client hammer it, and a client that gives up must not stay down
/// forever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    /// The delay before the first retry.
    pub base_delay_ms: u64,
    /// The ceiling on the delay.
    pub max_delay_ms: u64,
    /// The delay before the given attempt.
    pub attempt: u32,
}

impl Default for Backoff {
    fn default() -> Self {
        Self {
            base_delay_ms: 500,
            max_delay_ms: 30_000,
            attempt: 0,
        }
    }
}

impl Backoff {
    /// The delay before the next attempt.
    ///
    /// The delay doubles with each attempt and stops at the ceiling.
    #[must_use]
    pub fn delay_ms(&self) -> u64 {
        let exponent = self.attempt.min(31);
        let delay = self
            .base_delay_ms
            .saturating_mul(2u64.saturating_pow(exponent));
        delay.min(self.max_delay_ms)
    }

    /// The backoff for the next attempt.
    #[must_use]
    pub fn next(&self) -> Self {
        Self {
            attempt: self.attempt.saturating_add(1),
            ..*self
        }
    }
}

/// The state a transport keeps across a reconnect.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransportState {
    /// The cursor the client resumes from.
    pub cursor: ResumeCursor,
    /// The backoff for the next attempt.
    pub backoff: Backoff,
}

impl TransportState {
    /// Whether the envelope continues the stream or opens a gap.
    ///
    /// A gap is not an error to retry silently: the client resynchronizes
    /// the affected resource, so the user never sees a list that looks
    /// live but is stale.
    #[must_use]
    pub fn gap_action(&self, envelope: &RealtimeEnvelope) -> GapAction {
        GapAction::between(self.cursor.last_seq, envelope.seq)
    }

    /// Record the envelope as processed.
    pub fn accept(&mut self, envelope: &RealtimeEnvelope) {
        self.cursor.last_seq = envelope.seq;
    }

    /// The cursor to send when reconnecting.
    #[must_use]
    pub fn resume_cursor(&self) -> ResumeCursor {
        self.cursor.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::{Backoff, TransportState};
    use contracts::{EventKind, GapAction, RealtimeEnvelope};

    #[test]
    fn the_backoff_doubles_and_stops_at_the_ceiling() {
        let mut backoff = Backoff::default();
        assert_eq!(backoff.delay_ms(), 500);
        backoff = backoff.next();
        assert_eq!(backoff.delay_ms(), 1_000);
        for _ in 0..40 {
            backoff = backoff.next();
        }
        assert_eq!(backoff.delay_ms(), 30_000);
    }

    #[test]
    fn a_continuous_stream_has_no_gap() {
        let mut state = TransportState::default();
        let envelope = RealtimeEnvelope::new(1, EventKind::Updated, "e-1");
        assert_eq!(state.gap_action(&envelope), GapAction::Continue);
        state.accept(&envelope);
        let next = RealtimeEnvelope::new(2, EventKind::Updated, "e-1");
        assert_eq!(state.gap_action(&next), GapAction::Continue);
    }

    #[test]
    fn a_skipped_sequence_opens_a_gap() {
        let mut state = TransportState::default();
        state.accept(&RealtimeEnvelope::new(1, EventKind::Updated, "e-1"));
        let skipped = RealtimeEnvelope::new(5, EventKind::Updated, "e-1");
        assert_eq!(state.gap_action(&skipped), GapAction::Resync);
    }

    #[test]
    fn the_cursor_is_what_the_client_resumes_from() {
        let mut state = TransportState::default();
        state.accept(&RealtimeEnvelope::new(9, EventKind::Updated, "e-1"));
        assert_eq!(state.resume_cursor().last_seq, 9);
    }
}
