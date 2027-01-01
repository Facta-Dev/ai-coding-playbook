//! The process/stdio adapter.
//!
//! This is the only layer that owns the process streams. The core never
//! sees a stream: it returns data and this adapter writes it. **stdout
//! carries data only; stderr carries diagnostics** (`PLAYBOOK_CLI_RUST.md`
//! section 4.1).
//!
//! The adapter never prompts when stdout is not a TTY: a pipe has no human
//! at the other end, and a prompt there is a hang.

use std::io::{IsTerminal, Write};

/// The IO surface the binary writes through.
pub trait Io {
    /// Write data to stdout.
    fn write_stdout(&mut self, text: &str);

    /// Write a diagnostic to stderr.
    fn write_stderr(&mut self, text: &str);

    /// Whether stdout is a terminal.
    fn stdout_is_tty(&self) -> bool;

    /// Whether stdin is a terminal.
    fn stdin_is_tty(&self) -> bool;
}

/// The real process streams.
#[derive(Debug, Default)]
pub struct StdioIo;

impl Io for StdioIo {
    fn write_stdout(&mut self, text: &str) {
        let mut out = std::io::stdout().lock();
        // A closed pipe (e.g. `cli | head`) is not an error worth failing on.
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }

    fn write_stderr(&mut self, text: &str) {
        let mut err = std::io::stderr().lock();
        let _ = err.write_all(text.as_bytes());
        let _ = err.flush();
    }

    fn stdout_is_tty(&self) -> bool {
        std::io::stdout().is_terminal()
    }

    fn stdin_is_tty(&self) -> bool {
        std::io::stdin().is_terminal()
    }
}

/// An in-memory IO, so no test ever touches the real terminal.
#[derive(Debug, Default)]
pub struct MemoryIo {
    /// Everything written to stdout.
    pub stdout: String,
    /// Everything written to stderr.
    pub stderr: String,
    /// What `stdout_is_tty` reports.
    pub is_tty: bool,
}

impl Io for MemoryIo {
    fn write_stdout(&mut self, text: &str) {
        self.stdout.push_str(text);
    }

    fn write_stderr(&mut self, text: &str) {
        self.stderr.push_str(text);
    }

    fn stdout_is_tty(&self) -> bool {
        self.is_tty
    }

    fn stdin_is_tty(&self) -> bool {
        self.is_tty
    }
}
