//! smoke — the per-target CI smoke binary (`PLAYBOOK_DESKTOP_GPUI.md`
//! Appendix I).
//!
//! It prints the version and exits 0. The three-OS matrix runs it after
//! the release build, so the shipped artifact is proven to *start* on every
//! OS/arch — a binary that boots nowhere is a build log, not a release.
//!
//! It has NO required-features, so it builds in the default gate too. That
//! matters: the default gate never links a GPU binary, but it must still
//! prove the smoke path compiles.

fn main() {
    println!("smoke {}", env!("CARGO_PKG_VERSION"));
}
