# 08 — Config & State

Where the CLI reads its settings from, and what it writes.

## The precedence chain

Strongest first:

```text
managed policy (OS-level; locks keys)   >
CLI flags                                >
environment                              >
project local  (.myapp/settings.local.json) >
project        (.myapp/settings.json)   >
user           (config dir)             >
defaults
```

The resolver is **pure**: `cli_core::config::ConfigResolver::resolve` takes
already-loaded layers and returns the effective settings. The layers are
passed weakest-first, so each one overwrites the previous — the last write
wins.

Every resolved setting carries its **provenance**:

```rust
pub struct EffectiveSetting {
    pub value: Value,
    pub source: LayerSource,   // Default | User | Project | ProjectLocal | Env | CliFlag | ManagedPolicy
    pub locked_by_policy: bool,
}
```

`cli config list` prints the value, the layer it came from, and whether
managed policy locks it.

## The sources

| Source | Where | Adapter |
| --- | --- | --- |
| user | `<config dir>/settings.json` | `adapters/config.rs` |
| project | `<project>/.<app>/settings.json` | `adapters/config.rs` |
| project local | `<project>/.<app>/settings.local.json` | `adapters/config.rs` |
| environment | `<APP>_<KEY>` → key `<key>` | `adapters/config.rs` |
| CLI flags | the parsed argv | `app/mod.rs` |

A missing file is an **empty layer, not an error**. A malformed file is
ignored by the reader and reported by `doctor`.

## The platform directories

`crates/cli/src/adapters/paths.rs` is the only OS-specific code in the
crate:

| | Linux | macOS | Windows |
| --- | --- | --- | --- |
| config | `$XDG_CONFIG_HOME` | `~/Library/Application Support` | `%APPDATA%` |
| data | `$XDG_DATA_HOME` | `~/Library/Application Support` | `%APPDATA%` |
| cache | `$XDG_CACHE_HOME` | `~/Library/Caches` | `%LOCALAPPDATA%` |
| state | `$XDG_STATE_HOME` | `~/Library/Logs` | `%LOCALAPPDATA%` |

## Secrets never live in a config file

A token belongs in the OS keystore (Secret Service / Keychain / Credential
Manager) or in the environment. A config file is a file on disk with the
permissions of whoever wrote it; it is not a secret store. `doctor` warns
when no keystore is available and the encrypted-file fallback is not opted
into.

## State

| Artifact | Location | Retention |
| --- | --- | --- |
| session transcripts | state dir (JSONL, append-only) | configurable, default ~30 days |
| diagnostic logs | state/log dir | size-rotated, secret-redacted |
| read cache | cache dir | TTL + LRU, safe to delete |
| lock & PID files | runtime dir | exclusive locks, stale-process cleanup |

`cli purge` and `cli project purge` clean local data safely.

**None of this ships in the first slice**: the state lifecycle needs the
sessions and the cache, and the sessions need the agentic slice. The table
is the contract the next slice implements.
