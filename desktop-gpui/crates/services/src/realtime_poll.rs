//! The polling transport — the fallback when no socket is available.
//!
//! Polling is the transport of last resort: it is always available and
//! always the most expensive. Its rule is the **bounded interval**: the
//! client must not turn a failing backend into a busy loop, and it must
//! not give up either.

use contracts::{EventKind, GapAction, RealtimeEnvelope, ResumeCursor};

/// How long the client waits between polls.
///
/// The interval grows with the failures and stops at a ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PollInterval {
    /// The delay before the first poll.
    pub interval_ms: u64,
    /// The ceiling on the delay.
    pub max_interval_ms: u64,
}

impl Default for PollInterval {
    fn default() -> Self {
        Self {
            interval_ms: 5_000,
            max_interval_ms: 60_000,
        }
    }
}

impl PollInterval {
    /// The delay before the given poll, growing with the failures.
    #[must_use]
    pub fn delay_ms(&self, failures: u32) -> u64 {
        let exponent = failures.min(31);
        self.interval_ms
            .saturating_mul(2u64.saturating_pow(exponent))
            .min(self.max_interval_ms)
    }
}

/// The state the polling client keeps across polls.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PollState {
    /// The cursor the client resumes from.
    pub cursor: ResumeCursor,
    /// The failures so far, which drive the interval.
    pub failures: u32,
}

impl PollState {
    /// The delay before the next poll.
    #[must_use]
    pub fn next_delay_ms(&self, interval: &PollInterval) -> u64 {
        interval.delay_ms(self.failures)
    }

    /// Whether the polled envelope continues the stream or opens a gap.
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
        self.failures = 0;
    }

    /// Record a failed poll.
    pub fn record_failure(&mut self) {
        self.failures = self.failures.saturating_add(1);
    }

    /// The cursor to send with the next poll.
    #[must_use]
    pub fn resume_cursor(&self) -> ResumeCursor {
        self.cursor.clone()
    }
}

/// Whether the polled envelope is worth handing to the view-model.
///
/// A heartbeat carries no data: it proves the connection is alive, and
/// forwarding it would make the view-model re-render for nothing.
#[must_use]
pub fn is_actionable(envelope: &RealtimeEnvelope) -> bool {
    envelope.kind != EventKind::Heartbeat
}

#[cfg(test)]
mod tests {
    use super::{PollInterval, PollState, is_actionable};
    use contracts::{EventKind, GapAction, RealtimeEnvelope};

    #[test]
    fn the_interval_grows_and_stops_at_the_ceiling() {
        let interval = PollInterval::default();
        assert_eq!(interval.delay_ms(0), 5_000);
        assert_eq!(interval.delay_ms(1), 10_000);
        assert_eq!(interval.delay_ms(20), 60_000);
    }

    #[test]
    fn a_failure_defers_the_next_poll() {
        let interval = PollInterval::default();
        let mut state = PollState::default();
        assert_eq!(state.next_delay_ms(&interval), 5_000);
        state.record_failure();
        assert_eq!(state.next_delay_ms(&interval), 10_000);
    }

    #[test]
    fn a_successful_poll_resets_the_failures() {
        let interval = PollInterval::default();
        let mut state = PollState::default();
        state.record_failure();
        state.accept(&RealtimeEnvelope::new(1, EventKind::Updated, "e-1"));
        assert_eq!(state.next_delay_ms(&interval), 5_000);
    }

    #[test]
    fn a_skipped_sequence_opens_a_gap() {
        let mut state = PollState::default();
        state.accept(&RealtimeEnvelope::new(1, EventKind::Updated, "e-1"));
        let skipped = RealtimeEnvelope::new(5, EventKind::Updated, "e-1");
        assert_eq!(state.gap_action(&skipped), GapAction::Resync);
    }

    #[test]
    fn a_heartbeat_is_not_actionable() {
        let heartbeat = RealtimeEnvelope::new(1, EventKind::Heartbeat, "e-1");
        assert!(!is_actionable(&heartbeat));
    }
}
