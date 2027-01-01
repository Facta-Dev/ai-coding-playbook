//! The clap parser and the mode router.
//!
//! `select_mode()` decides how the process runs:
//!
//! * [`ExecutionMode::Subcommand`] — a subcommand was named.
//! * [`ExecutionMode::PrintHeadless`] — `--print`, or stdout is not a TTY.
//! * [`ExecutionMode::ServeRpc`] — `--serve` was requested.
//! * [`ExecutionMode::InteractiveTui`] — the default on a TTY.
//!
//! ponytail: the TUI and the RPC server are **out of the first slice**. The
//! router still names them, so the boundary is explicit, and dispatch
//! reports them as not-wired rather than pretending they work.

pub mod container;

use clap::{Parser, Subcommand};

use crate::adapters::io::Io;

/// The parsed command line.
#[derive(Debug, Parser)]
#[command(
    name = "<app>",
    version,
    about = "<app> — cross-platform Rust CLI",
    long_about = None,
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Force headless print output, even on a TTY.
    #[arg(long, global = true)]
    pub print: bool,

    /// Emit the versioned JSON envelope on stdout.
    #[arg(long, global = true)]
    pub json: bool,

    /// Serve the RPC interface instead of running a command.
    #[arg(long, global = true)]
    pub serve: bool,

    /// The subcommand, if any.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// The subcommands of the first slice.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Greet someone.
    Greet {
        /// The name to greet.
        #[arg(long, default_value = "world")]
        name: String,
    },
    /// Show the resolved configuration and where each value came from.
    Config {
        /// The configuration action.
        #[command(subcommand)]
        action: ConfigAction,
    },
}

/// The configuration subcommands.
#[derive(Debug, Subcommand)]
pub enum ConfigAction {
    /// List every resolved setting with its provenance.
    List,
}

/// How the process runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    /// The interactive TUI. Not wired in the first slice.
    InteractiveTui,
    /// A one-shot, promptless, machine-readable result.
    PrintHeadless,
    /// A named subcommand.
    Subcommand,
    /// The RPC server. Not wired in the first slice.
    ServeRpc,
}

/// Choose the execution mode.
///
/// `is_tty` is the caller's answer to "is stdout a terminal?". A piped
/// invocation never gets the interactive mode: a CLI that prompts into a
/// pipe hangs (`PLAYBOOK_CLI_RUST.md` section 4.1).
#[must_use]
pub fn select_mode(cli: &Cli, is_tty: bool) -> ExecutionMode {
    if cli.serve {
        return ExecutionMode::ServeRpc;
    }
    if cli.command.is_some() {
        return ExecutionMode::Subcommand;
    }
    if cli.print || !is_tty {
        return ExecutionMode::PrintHeadless;
    }
    ExecutionMode::InteractiveTui
}

/// Run the parsed command line and return the process exit code.
///
/// stdout carries data only; stderr carries diagnostics.
pub fn dispatch(cli: &Cli, io: &mut dyn Io) -> i32 {
    let mode = select_mode(cli, io.stdout_is_tty());

    match mode {
        ExecutionMode::Subcommand => container::run_subcommand(cli, io),
        ExecutionMode::PrintHeadless => {
            io.write_stderr("error: no command given (try '<app> --help')\n");
            cli_contracts::ExitCode::Usage.code()
        }
        ExecutionMode::InteractiveTui => {
            io.write_stderr(
                "error: the interactive TUI is not wired in this slice; pass --print or a subcommand\n",
            );
            cli_contracts::ExitCode::GeneralError.code()
        }
        ExecutionMode::ServeRpc => {
            io.write_stderr("error: the RPC server is not wired in this slice\n");
            cli_contracts::ExitCode::GeneralError.code()
        }
    }
}
