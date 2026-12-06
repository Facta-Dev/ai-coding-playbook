//! The outbox — the queue of changes the client made offline.
//!
//! A write that happens offline cannot be sent immediately, so it lands in
//! the outbox and goes out when the connection returns. The outbox is
//! where the **idempotency** and **conflict** rules live:
//!
//! - an entry carries an idempotency key, so a retry after an ambiguous
//!   failure does not create a second record;
//! - two entries that touch the same entity with conflicting content are
//!   a conflict, not a last-write-wins race.
//!
//! The outbox is data. The transport that flushes it lives in the
//! services layer.

use serde::{Deserialize, Serialize};

/// The kind of change an outbox entry carries.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    /// Create the entity.
    Create,
    /// Update the entity.
    Update,
    /// Delete the entity.
    Delete,
}

/// One queued change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxEntry {
    /// The idempotency key.
    ///
    /// The server deduplicates on it: the same key is the same change, so
    /// a retry is safe.
    pub idempotency_key: String,
    /// The kind of change.
    pub kind: ChangeKind,
    /// The entity the change targets.
    pub entity_id: String,
    /// The new content, as JSON.
    pub payload: serde_json::Value,
    /// The Unix timestamp the change was made at.
    pub created_at: i64,
}

impl OutboxEntry {
    /// An entry, if it satisfies the rules.
    ///
    /// The idempotency key must not be empty: an entry without one cannot
    /// be retried safely, and a retry that is not safe is a duplicate
    /// record.
    pub fn new(
        idempotency_key: impl Into<String>,
        kind: ChangeKind,
        entity_id: impl Into<String>,
        payload: serde_json::Value,
        created_at: i64,
    ) -> Result<Self, OutboxError> {
        let idempotency_key = idempotency_key.into();
        if idempotency_key.trim().is_empty() {
            return Err(OutboxError::MissingIdempotencyKey);
        }
        Ok(Self {
            idempotency_key,
            kind,
            entity_id: entity_id.into(),
            payload,
            created_at,
        })
    }
}

/// Why an outbox rule was broken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutboxError {
    /// The entry carried no idempotency key.
    #[error("an outbox entry must carry an idempotency key")]
    MissingIdempotencyKey,
    /// Two entries change the same entity with different content.
    #[error("conflicting changes for the same entity")]
    Conflict,
}

/// The queue of queued changes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outbox {
    /// The entries, oldest first.
    pub entries: Vec<OutboxEntry>,
}

impl Outbox {
    /// An empty outbox.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Queue a change.
    ///
    /// The same idempotency key twice is the same change: the second one
    /// is dropped, not queued twice. Two different keys that change the
    /// same entity with different content are a conflict.
    pub fn enqueue(&mut self, entry: OutboxEntry) -> Result<(), OutboxError> {
        if let Some(existing) = self
            .entries
            .iter()
            .find(|queued| queued.idempotency_key == entry.idempotency_key)
        {
            // The same key is the same change: a retry, not a second
            // change.
            if existing == &entry {
                return Ok(());
            }
            return Err(OutboxError::Conflict);
        }

        if self.entries.iter().any(|queued| {
            queued.entity_id == entry.entity_id
                && queued.kind == entry.kind
                && queued.payload != entry.payload
        }) {
            return Err(OutboxError::Conflict);
        }

        self.entries.push(entry);
        Ok(())
    }

    /// The entries to send, oldest first.
    #[must_use]
    pub fn pending(&self) -> &[OutboxEntry] {
        &self.entries
    }

    /// How many changes are queued.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is queued.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Drop the entry with the idempotency key, after the server accepted
    /// it.
    ///
    /// Returns whether an entry was removed.
    pub fn complete(&mut self, idempotency_key: &str) -> bool {
        let before = self.entries.len();
        self.entries
            .retain(|entry| entry.idempotency_key != idempotency_key);
        self.entries.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::{ChangeKind, Outbox, OutboxEntry, OutboxError};

    fn entry(key: &str, entity: &str, payload: serde_json::Value) -> OutboxEntry {
        OutboxEntry::new(key, ChangeKind::Update, entity, payload, 100).expect("valid entry")
    }

    #[test]
    fn an_entry_needs_an_idempotency_key() {
        assert_eq!(
            OutboxEntry::new("", ChangeKind::Create, "p-1", serde_json::json!({}), 100),
            Err(OutboxError::MissingIdempotencyKey)
        );
    }

    #[test]
    fn a_change_is_queued() {
        let mut outbox = Outbox::new();
        outbox
            .enqueue(entry("k-1", "p-1", serde_json::json!({"name": "Atlas"})))
            .expect("the first change queues");
        assert_eq!(outbox.len(), 1);
        assert!(!outbox.is_empty());
    }

    #[test]
    fn the_same_idempotency_key_is_the_same_change() {
        let mut outbox = Outbox::new();
        let change = entry("k-1", "p-1", serde_json::json!({"name": "Atlas"}));
        outbox.enqueue(change.clone()).expect("queues");
        outbox.enqueue(change).expect("a retry is not a conflict");
        assert_eq!(outbox.len(), 1);
    }

    #[test]
    fn two_keys_that_change_the_same_entity_differently_conflict() {
        let mut outbox = Outbox::new();
        outbox
            .enqueue(entry("k-1", "p-1", serde_json::json!({"name": "Atlas"})))
            .expect("queues");
        assert_eq!(
            outbox.enqueue(entry("k-2", "p-1", serde_json::json!({"name": "Atlas 2"}))),
            Err(OutboxError::Conflict)
        );
    }

    #[test]
    fn completing_an_entry_removes_it() {
        let mut outbox = Outbox::new();
        outbox
            .enqueue(entry("k-1", "p-1", serde_json::json!({})))
            .expect("queues");
        assert!(outbox.complete("k-1"));
        assert!(outbox.is_empty());
        assert!(!outbox.complete("k-1"));
    }
}
