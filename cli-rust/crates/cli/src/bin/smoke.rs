//! smoke — the per-target CI smoke binary (`PLAYBOOK_CLI_RUST.md` Appendix I).
//!
//! It prints the version and exits 0. The three-OS matrix runs it after the
//! release build, so the shipped artifact is proven to *start* on every
//! OS/arch — a binary that boots nowhere is a build log, not a release.

fn main() {
    println!("smoke {}", env!("CARGO_PKG_VERSION"));
}
