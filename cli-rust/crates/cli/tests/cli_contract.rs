//! Integration tests against the built binary.
//!
//! These run the real executable, so they cover the contract a script
//! consumes: the `--version` fast path, the `--help` text, the `greet`
//! output, the `--json` envelope shape and the exit codes 0 / 2 / 7.
//!
//! Hermetic: the binary is spawned with a controlled environment, no
//! network and no terminal.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The path of the primary binary.
///
/// `scripts/rename.sh` rewrites the `[[bin]] name` in `crates/cli/Cargo.toml`
/// to the product token, so the binary's name is not known at compile time
/// and `env!("CARGO_BIN_EXE_<name>")` cannot be used. The name is read from
/// the manifest instead — the `[[bin]]` block whose `path` is `src/main.rs`
/// is the primary binary; the one whose path is `src/bin/smoke.rs` is the CI
/// smoke binary — and the executable is located next to the test binary, in
/// the same target directory.
fn primary_binary() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let text = std::fs::read_to_string(&manifest).expect("read crates/cli/Cargo.toml");

    let mut name: Option<String> = None;
    let mut in_block = false;
    let mut block_name: Option<String> = None;
    let mut block_path: Option<String> = None;

    for line in text.lines() {
        let line = line.trim();
        if line == "[[bin]]" {
            if block_path.as_deref() == Some("src/main.rs") {
                name = block_name;
                break;
            }
            in_block = true;
            block_name = None;
            block_path = None;
            continue;
        }
        if in_block {
            if let Some(value) = line.strip_prefix("name = ") {
                block_name = Some(value.trim_matches('"').to_owned());
            } else if let Some(value) = line.strip_prefix("path = ") {
                block_path = Some(value.trim_matches('"').to_owned());
            } else if !line.is_empty() && !line.starts_with('#') {
                in_block = false;
            }
        }
    }

    let name = name.expect("a [[bin]] block with path = \"src/main.rs\"");
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name
    };

    // The test binary lives in <target>/debug/deps/, the binary in
    // <target>/debug/.
    let test_exe = std::env::current_exe().expect("the test executable path");
    let target_dir: &Path = test_exe
        .parent()
        .and_then(Path::parent)
        .expect("<target>/debug from the test executable path");
    target_dir.join(exe)
}

/// Run the built binary with `args`.
fn run(args: &[&str]) -> Output {
    Command::new(primary_binary())
        .args(args)
        // A clean, minimal environment: no <APP>_* leftovers, no colour.
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .output()
        .expect("run the cli binary")
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn version_fast_path_prints_the_version_and_exits_zero() {
    let output = run(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = stdout_of(&output);
    assert!(stdout.contains("0.1.0"), "{stdout}");
    assert!(stderr_of(&output).is_empty(), "{}", stderr_of(&output));
}

#[test]
fn help_prints_the_usage_and_exits_zero() {
    let output = run(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = stdout_of(&output);
    assert!(stdout.contains("Usage"), "{stdout}");
    assert!(stdout.contains("greet"), "{stdout}");
}

#[test]
fn greet_prints_the_greeting_on_stdout() {
    let output = run(&["greet", "--name", "Ada"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout_of(&output), "Hello, Ada!\n");
    assert!(stderr_of(&output).is_empty());
}

#[test]
fn greet_json_emits_the_versioned_envelope_on_stdout() {
    let output = run(&["greet", "--name", "Ada", "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = stdout_of(&output);
    let value: serde_json::Value =
        serde_json::from_str(&stdout).expect("stdout is one JSON object");
    assert_eq!(value["v"], 1);
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["greeting"], "Hello, Ada!");
    assert!(value["data"]["at"].is_number(), "{stdout}");
}

#[test]
fn greet_json_on_an_empty_name_emits_the_error_envelope_and_exits_7() {
    let output = run(&["greet", "--name", "   ", "--json"]);
    assert_eq!(output.status.code(), Some(7));
    let stdout = stdout_of(&output);
    let value: serde_json::Value =
        serde_json::from_str(&stdout).expect("stdout is one JSON object");
    assert_eq!(value["v"], 1);
    assert_eq!(value["ok"], false);
    assert_eq!(value["error"]["code"], "validation_failed");
    // The diagnostic goes to stderr; stdout stays machine-readable.
    assert!(stderr_of(&output).contains("name must not be empty"));
}

#[test]
fn an_unknown_flag_is_a_usage_error_and_exits_2() {
    let output = run(&["greet", "--bogus"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn an_unknown_command_is_a_usage_error_and_exits_2() {
    let output = run(&["frobnicate"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn stdout_carries_data_only_and_stderr_carries_diagnostics() {
    let output = run(&["greet", "--name", "   "]);
    assert_eq!(output.status.code(), Some(7));
    assert!(stdout_of(&output).is_empty(), "{}", stdout_of(&output));
    assert!(
        stderr_of(&output).contains("error:"),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn the_smoke_binary_starts_and_exits_zero() {
    let output = Command::new(env!("CARGO_BIN_EXE_smoke"))
        .output()
        .expect("run the smoke binary");
    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout_of(&output).contains("smoke"),
        "{}",
        stdout_of(&output)
    );
}
