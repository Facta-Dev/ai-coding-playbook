//! The composition root: the only place that knows every layer.
//!
//! It builds the config stack, wires the use cases to the IO adapter and
//! maps a use-case result onto the versioned exit-code table. No other
//! module in the binary composes layers.

use cli_contracts::{ENVELOPE_VERSION, Envelope, ExitCode};
use serde_json::Value;

use crate::adapters::config::ConfigSources;
use crate::adapters::io::Io;
use crate::app::{Cli, Command, ConfigAction};

/// The clock the greet use case reads. The real one is the wall clock; the
/// core never reads a clock itself.
struct WallClock;

impl cli_core::greet::GreetPorts for WallClock {
    fn now(&self) -> u64 {
        let Ok(duration) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        else {
            return 0;
        };
        u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
    }
}

/// Run the named subcommand and return the process exit code.
pub fn run_subcommand(cli: &Cli, io: &mut dyn Io) -> i32 {
    match cli.command.as_ref() {
        Some(Command::Greet { name }) => run_greet(cli, io, name),
        Some(Command::Config {
            action: ConfigAction::List,
        }) => run_config_list(cli, io),
        None => {
            io.write_stderr("error: no command given\n");
            ExitCode::Usage.code()
        }
    }
}

/// The `greet` subcommand.
fn run_greet(cli: &Cli, io: &mut dyn Io, name: &str) -> i32 {
    let result = cli_core::greet::greet(
        &cli_core::greet::GreetInput {
            name: name.to_owned(),
        },
        &WallClock,
    );

    let envelope: Envelope<Value> = match result {
        Ok(ok) => Envelope::ok(serde_json::json!({
            "greeting": ok.data.greeting,
            "at": ok.data.at,
        })),
        Err(err) => Envelope::err(err),
    };

    if cli.json {
        // The envelope is versioned and self-describing: data and errors
        // share one shape on stdout, so a pipeline never parses stderr.
        let text = serde_json::to_string(&envelope).unwrap_or_else(|_| "{}".to_owned());
        io.write_stdout(&format!("{text}\n"));
        if let Envelope::Err(e) = &envelope {
            io.write_stderr(&format!("error: {}\n", e.error.message));
            // The exit code comes from the error itself, not from a
            // hardcoded number: one table, one place to change.
            return e.error.exit_code().code();
        }
        return ExitCode::Ok.code();
    }

    match envelope {
        Envelope::Ok(ok) => {
            let greeting = ok
                .data
                .get("greeting")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            // The greeting carries user-supplied text: sanitize before it
            // reaches the terminal.
            io.write_stdout(&format!("{}\n", cli_core::sanitize::sanitize(&greeting)));
            ExitCode::Ok.code()
        }
        Envelope::Err(e) => {
            io.write_stderr(&format!("error: {}\n", e.error.message));
            e.error.exit_code().code()
        }
    }
}

/// The `config list` subcommand.
fn run_config_list(cli: &Cli, io: &mut dyn Io) -> i32 {
    let home = std::env::var_os("HOME")
        .map_or_else(|| std::path::PathBuf::from("."), std::path::PathBuf::from);
    let project_dir = std::env::current_dir().unwrap_or_else(|_| home.clone());
    let paths = crate::adapters::paths::resolve(crate::adapters::paths::APP_DIR_NAME, &home);
    let sources = ConfigSources::discover(
        &paths.config_dir,
        &project_dir,
        crate::adapters::config::current_env(),
    );
    let resolved = crate::adapters::config::resolve(&sources, &serde_json::Map::new());

    if cli.json {
        let payload: serde_json::Map<String, Value> = resolved
            .settings
            .iter()
            .map(|(key, setting)| {
                (
                    key.clone(),
                    serde_json::json!({
                        "value": setting.value,
                        "source": setting.source.label(),
                        "lockedByPolicy": setting.locked_by_policy,
                    }),
                )
            })
            .collect();
        let envelope = Envelope::ok(Value::Object(payload));
        let text = serde_json::to_string(&envelope).unwrap_or_else(|_| "{}".to_owned());
        io.write_stdout(&format!("{text}\n"));
        return ExitCode::Ok.code();
    }

    for (key, setting) in &resolved.settings {
        let lock = if setting.locked_by_policy {
            " (locked by policy)"
        } else {
            ""
        };
        io.write_stdout(&format!(
            "{key} = {}{lock}  [{}]\n",
            setting.value,
            setting.source.label()
        ));
    }
    // The managed-policy reader is not wired: say so instead of implying a
    // policy that is not read.
    io.write_stderr(&format!(
        "note: the managed-policy reader is not wired in this slice (envelope v{ENVELOPE_VERSION})\n"
    ));
    ExitCode::Ok.code()
}
