//! The `<app>` GPUI desktop entrypoint.
//!
//! The GPUI 0.2.2 API shape is VERIFIED against the crate source — see
//! ADR-0003 and `AGENTS.md`:
//!
//! - the entrypoint is `Application::new().run(...)`, NOT `App::new()`;
//! - `impl Render::render` takes THREE parameters in 0.2.2 —
//!   `fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>)`
//!   — not the two-parameter Zed-internal shape;
//! - `div()` is `gpui::div()`, re-exported by `gpui::prelude::*`, not a
//!   prelude import of its own;
//! - `Application::headless()` exists for the headless test harness.
//!
//! The fast CLI flags are handled BEFORE `Application::new()` so that
//! `--version`, `--help` and `--doctor` never open a window and never need
//! a GPU.

#![forbid(unsafe_code)]

mod actions;
mod app_bootstrap;
mod router;
mod viewmodels;
mod views;

use contracts::UserExperience;
use services::PolicyLayers;
use ui_kit::gpui::prelude::*;
use ui_kit::gpui::{App, Application, SharedString, TitlebarOptions, WindowOptions};

use app_bootstrap::{Bootstrap, GpuMode};
use router::{Destination, Screen};
use views::AppShell;

/// What the process was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Request {
    /// Print the version and exit.
    Version,
    /// Print the usage and exit.
    Help,
    /// Print the diagnostics and exit.
    Doctor,
    /// Open the window.
    Run {
        /// The `--disable-gpu` flag.
        disable_gpu: bool,
        /// The deep link the platform handed to the process.
        deep_link: Option<String>,
    },
}

fn main() {
    match parse(std::env::args().skip(1)) {
        Request::Version => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }
        Request::Help => print_help(),
        Request::Doctor => doctor(),
        Request::Run {
            disable_gpu,
            deep_link,
        } => run(disable_gpu, deep_link),
    }
}

/// Reads the command line.
///
/// A deep link is any argument that carries a scheme: the platform hands
/// it to the process when the user clicks a link.
fn parse(args: impl IntoIterator<Item = String>) -> Request {
    let mut disable_gpu = false;
    let mut deep_link = None;
    for arg in args {
        match arg.as_str() {
            "--version" | "-V" => return Request::Version,
            "--help" | "-h" => return Request::Help,
            "--doctor" => return Request::Doctor,
            "--disable-gpu" => disable_gpu = true,
            link if link.contains("://") => deep_link = Some(link.to_string()),
            _ => {}
        }
    }
    Request::Run {
        disable_gpu,
        deep_link,
    }
}

/// Prints the usage.
fn print_help() {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!(
        "\nUSAGE:\n    {} [--version] [--help] [--doctor] [--disable-gpu] [deep-link]",
        env!("CARGO_PKG_NAME")
    );
}

/// Prints the diagnostics bundle: the effective policy and the GPU mode.
fn doctor() {
    let boot = Bootstrap::new(PolicyLayers::default(), false);
    let policy = boot.policy();
    println!("doctor: api base url: {}", policy.api_base_url.value);
    println!("doctor: realtime: {:?}", policy.realtime_mode.value);
    println!("doctor: updates: {}", policy.updates_enabled.value);
    println!(
        "doctor: gpu: {}",
        match boot.gpu_mode() {
            GpuMode::Auto => "auto",
            GpuMode::Software => "software",
        }
    );
}

/// The screen the app opens on.
fn destination(deep_link: Option<String>) -> Destination {
    match deep_link {
        Some(link) => match router::resolve_deep_link(&link) {
            Ok(destination) => destination,
            Err(error) => {
                eprintln!("the deep link was refused: {error}");
                default_destination()
            }
        },
        None => default_destination(),
    }
}

/// The screen the app opens on when no deep link names one.
fn default_destination() -> Destination {
    Destination {
        shell: UserExperience::App,
        screen: Screen::Projects,
    }
}

/// Opens the window and runs the app.
fn run(disable_gpu: bool, deep_link: Option<String>) {
    let boot = Bootstrap::new(PolicyLayers::default(), disable_gpu);
    // The clone shares the token: cancelling it stops every background
    // task, including the ones the shell spawned.
    let cancel = boot.cancel_token();
    let destination = destination(deep_link);

    Application::new().run(move |cx: &mut App| {
        cx.bind_keys(actions::key_bindings());
        cx.on_action::<actions::Quit>(|_action, cx| cx.quit());
        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from(env!("CARGO_PKG_NAME"))),
                    ..TitlebarOptions::default()
                }),
                ..WindowOptions::default()
            },
            move |_window, cx| {
                cx.new(|view_cx| {
                    let mut shell = AppShell::new(destination, boot);
                    shell.start_bridge(view_cx);
                    shell
                })
            },
        )
        .expect("the window opens");
        cx.activate(true);
    });

    cancel.cancel();
}

#[cfg(test)]
mod tests {
    use super::{Request, parse};

    fn parse_args(args: &[&str]) -> Request {
        parse(args.iter().map(|arg| (*arg).to_string()))
    }

    #[test]
    fn the_fast_flags_answer_without_a_window() {
        assert_eq!(parse_args(&["--version"]), Request::Version);
        assert_eq!(parse_args(&["--help"]), Request::Help);
        assert_eq!(parse_args(&["--doctor"]), Request::Doctor);
    }

    #[test]
    fn a_deep_link_is_an_argument_with_a_scheme() {
        assert_eq!(
            parse_args(&["app://app/projects/p-1"]),
            Request::Run {
                disable_gpu: false,
                deep_link: Some("app://app/projects/p-1".to_string()),
            }
        );
    }

    #[test]
    fn the_gpu_flag_is_remembered() {
        assert_eq!(
            parse_args(&["--disable-gpu"]),
            Request::Run {
                disable_gpu: true,
                deep_link: None,
            }
        );
    }
}
