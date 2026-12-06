//! The outbound adapters: the only layer that touches the outside world.
//!
//! * [`io`] — the process streams (stdout data, stderr diagnostics).
//! * [`config`] — the config source chain (files + environment).
//! * [`paths`] — the platform directories, behind `cfg(target_os)`.

pub mod config;
pub mod io;
pub mod paths;
