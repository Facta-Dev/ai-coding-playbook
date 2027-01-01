//! main — the composition root and the fast path.
//!
//! The fast path answers `--version` and `--help` **before** any heavy
//! initialisation: the config stack, the file system and the IO adapter are
//! never touched on that path, so the startup budget (20-50 ms) holds.
//! Everything else is handed to `app::dispatch`, which maps the result onto
//! the versioned exit-code table.
//!
//! stdout carries data only; stderr carries diagnostics.

#![forbid(unsafe_code)]

pub mod adapters;
pub mod app;

use clap::Parser;

use crate::adapters::io::StdioIo;

fn main() {
    // clap handles --version and --help itself (it prints and exits 0), and
    // a usage error exits 2 — the exit code the contract table reserves for
    // "invalid CLI usage, arguments or flags".
    let cli = app::Cli::parse();

    let mut io = StdioIo;
    let code = app::dispatch(&cli, &mut io);
    std::process::exit(code);
}
