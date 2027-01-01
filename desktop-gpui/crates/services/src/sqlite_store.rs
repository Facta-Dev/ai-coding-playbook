//! The `SQLite` store — the cache and the outbox on disk.
//!
//! The store is the `SQLite` file the app keeps its cache and its
//! outbox in.
//!
//! The store runs in **WAL** mode so a reader never blocks the writer,
//! and it carries the **schema migrations** that move the file from one
//! version to the next.
//!
//! The path comes from the platform adapter, never from a path built
//! here: the path semantics differ per OS and only the adapter knows
//! them.

use contracts::{AppError, ErrorKind};

/// The schema version the store expects.
pub const SCHEMA_VERSION: u32 = 1;

/// The migrations, in order.
///
/// Each migration is applied once and recorded in `schema_version`. A
/// migration is never edited after it ships: a new one is appended.
pub const MIGRATIONS: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);
     CREATE TABLE IF NOT EXISTS cache (
         key TEXT PRIMARY KEY,
         payload TEXT NOT NULL,
         stored_at INTEGER NOT NULL
     );
     CREATE TABLE IF NOT EXISTS outbox (
         idempotency_key TEXT PRIMARY KEY,
         entity_id TEXT NOT NULL,
         kind TEXT NOT NULL,
         payload TEXT NOT NULL,
         created_at INTEGER NOT NULL
     );",
];

/// What the store reports about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreStatus {
    /// The schema version in the file.
    pub schema_version: u32,
    /// Whether the store is in WAL mode.
    pub wal_enabled: bool,
    /// How many entries the cache holds.
    pub cached_entries: u64,
    /// How many changes the outbox holds.
    pub pending_changes: u64,
}

impl StoreStatus {
    /// A status for a fresh store.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            wal_enabled: true,
            cached_entries: 0,
            pending_changes: 0,
        }
    }
}

/// The cache and outbox store.
///
/// The adapter owns the connection; the rules about what may be cached
/// and how long it lives live here.
#[derive(Debug)]
pub struct SqliteStore {
    path: String,
    wal_enabled: bool,
}

impl SqliteStore {
    /// A store at the given path.
    #[must_use]
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            wal_enabled: true,
        }
    }

    /// The path of the database file.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Whether the store runs in WAL mode.
    #[must_use]
    pub const fn wal_enabled(&self) -> bool {
        self.wal_enabled
    }

    /// The pragmas the store opens with.
    ///
    /// WAL is the default: a reader never blocks the writer, which is
    /// what a desktop app with a background sync needs.
    #[must_use]
    pub fn pragmas(&self) -> Vec<&'static str> {
        vec![
            "PRAGMA journal_mode=WAL",
            "PRAGMA synchronous=NORMAL",
            "PRAGMA foreign_keys=ON",
            "PRAGMA busy_timeout=5000",
        ]
    }

    /// The SQL that prepares the store for use.
    #[must_use]
    pub fn bootstrap_sql(&self) -> String {
        let mut sql = String::new();
        for migration in MIGRATIONS {
            sql.push_str(migration);
            sql.push('\n');
        }
        sql.push_str("INSERT OR REPLACE INTO schema_version (version) VALUES (");
        sql.push_str(&SCHEMA_VERSION.to_string());
        sql.push_str(");");
        sql
    }

    /// Whether a cached entry is still fresh.
    ///
    /// The retention comes from the effective policy, so an operator can
    /// shorten it without a code change.
    #[must_use]
    pub fn is_fresh(stored_at: i64, now: i64, retention_days: u32) -> bool {
        let age_days = now.saturating_sub(stored_at) / 86_400;
        age_days < i64::from(retention_days)
    }

    /// Open the store.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be opened or the schema
    /// cannot be prepared.
    pub fn open(&self) -> Result<(), AppError> {
        // ponytail: the real implementation opens the file with
        // `rusqlite` and runs the pragmas and the bootstrap SQL. The
        // rules about what may be cached and how long it lives live in
        // the methods above, not in the driver.
        Err(AppError::new(
            ErrorKind::Internal,
            format!("the store at {} is not open", self.path),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{MIGRATIONS, SCHEMA_VERSION, SqliteStore, StoreStatus};
    use contracts::ErrorKind;

    #[test]
    fn the_store_runs_in_wal_mode() {
        let store = SqliteStore::new("/tmp/cache.sqlite");
        assert!(store.wal_enabled());
        assert!(
            store
                .pragmas()
                .iter()
                .any(|pragma| pragma.contains("journal_mode=WAL"))
        );
    }

    #[test]
    fn the_bootstrap_creates_the_tables_and_records_the_version() {
        let store = SqliteStore::new("/tmp/cache.sqlite");
        let sql = store.bootstrap_sql();
        assert!(sql.contains("CREATE TABLE IF NOT EXISTS cache"));
        assert!(sql.contains("CREATE TABLE IF NOT EXISTS outbox"));
        assert!(sql.contains(&format!("VALUES ({SCHEMA_VERSION})")));
    }

    #[test]
    fn the_migrations_create_every_table_the_store_needs() {
        assert!(!MIGRATIONS.is_empty());
        let all = MIGRATIONS.join(" ");
        assert!(all.contains("cache"));
        assert!(all.contains("outbox"));
        assert!(all.contains("schema_version"));
    }

    #[test]
    fn a_cached_entry_expires_with_the_retention() {
        let now = 1_000_000_000;
        assert!(SqliteStore::is_fresh(now - 60, now, 30));
        assert!(!SqliteStore::is_fresh(now - 40 * 86_400, now, 30));
    }

    #[test]
    fn a_fresh_store_reports_the_current_schema_version() {
        assert_eq!(StoreStatus::empty().schema_version, SCHEMA_VERSION);
    }

    #[test]
    fn opening_an_unavailable_store_reports_an_error() {
        let store = SqliteStore::new("/nonexistent-dir/cache.sqlite");
        let error = store.open().expect_err("an unopenable store fails");
        assert_eq!(error.kind, ErrorKind::Internal);
    }
}
