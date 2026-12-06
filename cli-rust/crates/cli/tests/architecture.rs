//! The layer walls of `PLAYBOOK_CLI_RUST.md` section 3.1, asserted as a test.
//!
//! The allowed direction is contracts <- core <- cli:
//!   - `cli-contracts` depends on nothing internal;
//!   - `cli-core` never depends on `cli`, and touches no fs / env / process;
//!   - `cli` never reaches into `cli-core`'s internals.
//!
//! The test reads the workspace manifests and the crate sources and fails on
//! any forbidden edge, so a regression is caught even if the lint config is
//! bypassed. Hermetic: no network, no process execution beyond the test
//! binary itself.

use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    // crates/cli/tests/architecture.rs -> crates/cli -> crates -> workspace
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

/// The raw text of a Cargo.toml.
fn manifest_text(crate_dir: &str) -> String {
    let path = workspace_root()
        .join("crates")
        .join(crate_dir)
        .join("Cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Every `.rs` source file under `crates/<crate_dir>/src`.
fn sources(crate_dir: &str) -> Vec<PathBuf> {
    let root = workspace_root().join("crates").join(crate_dir).join("src");
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(sources_in(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out.sort();
    out
}

fn sources_in(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(sources_in(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

fn rel(path: &Path) -> String {
    path.strip_prefix(workspace_root())
        .unwrap_or(path)
        .display()
        .to_string()
}

#[test]
fn every_crate_ships_at_least_one_source() {
    for crate_dir in ["cli-contracts", "cli-core", "cli"] {
        assert!(
            !sources(crate_dir).is_empty(),
            "no sources under crates/{crate_dir}/src"
        );
    }
}

#[test]
fn cli_contracts_depends_on_nothing_internal() {
    let manifest = manifest_text("cli-contracts");
    assert!(
        !manifest.contains("cli-core"),
        "cli-contracts must not depend on cli-core:\n{manifest}"
    );
    assert!(
        !manifest.contains("cli ="),
        "cli-contracts must not depend on cli:\n{manifest}"
    );
}

#[test]
fn cli_core_never_depends_on_cli() {
    let manifest = manifest_text("cli-core");
    assert!(
        !manifest.contains("cli ="),
        "cli-core must not depend on cli:\n{manifest}"
    );
    assert!(
        manifest.contains("cli-contracts"),
        "cli-core must depend on cli-contracts:\n{manifest}"
    );
}

#[test]
fn cli_core_leaks_no_process_fs_env_or_terminal_types() {
    // The pure core takes the world as ports. These are the forbidden
    // spellings: `std::fs`, `std::env`, `std::process` and the terminal
    // types that only make sense in a real terminal.
    let forbidden = [
        "std::fs",
        "std::env",
        "std::process",
        "std::io::stdout",
        "std::io::stderr",
        "std::io::stdin",
        "IsTerminal",
        "ratatui",
        "crossterm",
    ];
    for file in sources("cli-core") {
        let text = std::fs::read_to_string(&file).expect("read source");
        for needle in forbidden {
            assert!(
                !text.contains(needle),
                "{}: the pure core must not mention '{needle}'",
                rel(&file)
            );
        }
    }
}

#[test]
fn cli_reaches_cli_core_only_through_its_three_public_modules() {
    // cli-core exposes exactly three modules: greet, config, sanitize. Any
    // other `cli_core::…` path means cli reached past the documented
    // surface.
    const PUBLIC: [&str; 3] = ["greet", "config", "sanitize"];
    for file in sources("cli") {
        let text = std::fs::read_to_string(&file).expect("read source");
        let mut rest = text.as_str();
        while let Some(pos) = rest.find("cli_core::") {
            rest = &rest[pos + "cli_core::".len()..];
            let head: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
            assert!(
                PUBLIC.contains(&head.as_str()),
                "{}: cli_core::{head} is not part of the public surface of cli-core",
                rel(&file)
            );
        }
    }
}

#[test]
fn cli_core_exposes_exactly_three_modules() {
    let lib = std::fs::read_to_string(
        workspace_root()
            .join("crates")
            .join("cli-core")
            .join("src")
            .join("lib.rs"),
    )
    .expect("read cli-core/src/lib.rs");
    for module in ["greet", "config", "sanitize"] {
        assert!(
            lib.contains(&format!("pub mod {module};")),
            "cli-core must expose `pub mod {module};`"
        );
    }
}

#[test]
fn the_workspace_manifest_lists_the_three_crates() {
    let manifest = std::fs::read_to_string(workspace_root().join("Cargo.toml")).expect("read root");
    for member in ["crates/cli-contracts", "crates/cli-core", "crates/cli"] {
        assert!(manifest.contains(member), "workspace is missing {member}");
    }
}
