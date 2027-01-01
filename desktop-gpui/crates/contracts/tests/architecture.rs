//! The layer walls of `PLAYBOOK_DESKTOP_GPUI.md` section 5.2, asserted as a
//! test.
//!
//! The allowed direction is:
//!
//! ```text
//! contracts <- core <- viewmodels <- services
//!                             ^            |
//!                             |            +-- platform
//!                             |
//!                   ui_kit (the GPUI half, behind the `ui` feature)
//!                             ^
//!                             |
//!                        gpui_app
//! ```
//!
//! The test reads the workspace manifests, the crate sources and the
//! committed lockfile, and fails on any forbidden edge. A regression is
//! caught even if the lint configuration is bypassed. Hermetic: no network,
//! no process execution beyond the test binary itself.
//!
//! It also asserts the two invariants the lockfile and the feature gate
//! exist for:
//!
//! 1. **The default graph contains no gpui.** `gpui` is an optional
//!    dependency of `ui_kit` alone; the `ui` feature is off by default
//!    everywhere. One stray `--all-features` in a recipe pulls the whole
//!    GPUI tree back in (ADR-0002).
//! 2. **The four mandatory pins stay pinned.** `libc 0.2.189`, `mio 1.1.0`,
//!    `tokio 1.44.0`, `tokio-util 0.7.15` — `xattr 0.2.3` (via
//!    `gpui_http_client` -> `zed-async-tar`) references `libc::ENOATTR`,
//!    which libc removed from the Linux targets in 0.2.190 (ADR-0001).

use std::path::{Path, PathBuf};

/// Every crate in the workspace, in dependency order.
const CRATES: [&str; 7] = [
    "contracts",
    "core",
    "viewmodels",
    "services",
    "platform",
    "ui_kit",
    "gpui_app",
];

/// The crates whose sources must stay free of every effect and every
/// framework: the pure half of the tree.
const PURE_CRATES: [&str; 3] = ["contracts", "core", "viewmodels"];

/// The internal crates a crate is allowed to depend on.
fn allowed_internal_deps(crate_name: &str) -> &'static [&'static str] {
    match crate_name {
        "contracts" => &[],
        "core" | "platform" | "ui_kit" => &["contracts"],
        "viewmodels" | "services" => &["contracts", "core"],
        "gpui_app" => &[
            "contracts",
            "core",
            "viewmodels",
            "services",
            "platform",
            "ui_kit",
        ],
        _ => panic!("unknown crate {crate_name}"),
    }
}

/// The external crates that carry an effect or a framework. A crate that
/// must stay pure never names one of them.
const EFFECT_CRATES: [&str; 4] = ["gpui", "reqwest", "rusqlite", "keyring"];

/// The workspace root.
fn workspace_root() -> PathBuf {
    // crates/<crate>/tests/architecture.rs -> crates/<crate> -> crates -> root
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

/// The raw text of a crate's manifest.
fn manifest_text(crate_name: &str) -> String {
    let path = workspace_root()
        .join("crates")
        .join(crate_name)
        .join("Cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The raw text of the workspace manifest.
fn workspace_manifest() -> String {
    let path = workspace_root().join("Cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The raw text of the committed lockfile.
fn lockfile_text() -> String {
    let path = workspace_root().join("Cargo.lock");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Every `.rs` source file under `crates/<crate_name>/src`.
fn sources(crate_name: &str) -> Vec<PathBuf> {
    let root = workspace_root().join("crates").join(crate_name).join("src");
    let mut out = Vec::new();
    collect_rs(&root, &mut out);
    out.sort();
    out
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn rel(path: &Path) -> String {
    path.strip_prefix(workspace_root())
        .unwrap_or(path)
        .display()
        .to_string()
}

/// A manifest with its comments removed.
///
/// Cargo's comment syntax is `#`. A comment may name a forbidden crate in
/// prose ("no gpui in this crate"), so the comments come off before the
/// scan. A `#` inside a quoted string is kept.
fn strip_toml_comments(manifest: &str) -> String {
    let mut out = String::with_capacity(manifest.len());
    for line in manifest.lines() {
        let mut in_string = false;
        let mut cut = line.len();
        for (index, character) in line.char_indices() {
            match character {
                '"' => in_string = !in_string,
                '#' if !in_string => {
                    cut = index;
                    break;
                }
                _ => {}
            }
        }
        out.push_str(&line[..cut]);
        out.push('\n');
    }
    out
}

/// The `[dependencies]` section of a manifest, as raw text.
///
/// The section ends at the next `[` header. This is a deliberate substring
/// scan rather than a TOML parse: the kit has no TOML dependency, and a
/// parse failure in a test is worse than a slightly loose scan.
fn dependencies_section(manifest: &str) -> String {
    section(manifest, "[dependencies]")
}

/// The `[features]` section of a manifest, as raw text.
fn features_section(manifest: &str) -> String {
    section(manifest, "[features]")
}

/// The `[workspace.dependencies]` section of the workspace manifest.
fn workspace_dependencies_section(manifest: &str) -> String {
    section(manifest, "[workspace.dependencies]")
}

/// The named section of a manifest, comments removed.
fn section(manifest: &str, header: &str) -> String {
    let manifest = strip_toml_comments(manifest);
    let start = manifest
        .find(&format!("\n{header}"))
        .map_or(0, |index| index + 1);
    let rest = &manifest[start..];
    let end = rest.find("\n[").unwrap_or(rest.len());
    rest[..end].to_string()
}

/// The code of a source file, with the comments removed.
///
/// A comment may name a forbidden crate in prose ("no gpui in this crate").
/// The invariant is about the CODE, so the comments come off first.
fn code_without_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| line.find("//").map_or(line, |at| &line[..at]))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_crate_ships_at_least_one_source() {
    for crate_name in CRATES {
        assert!(
            !sources(crate_name).is_empty(),
            "no sources under crates/{crate_name}/src"
        );
    }
}

#[test]
fn a_crate_depends_only_on_the_crates_below_it() {
    for crate_name in CRATES {
        let manifest = manifest_text(crate_name);
        let section = dependencies_section(&manifest);
        let allowed = allowed_internal_deps(crate_name);
        for dependency in CRATES {
            if allowed.contains(&dependency) {
                continue;
            }
            assert!(
                !section.contains(&format!("{dependency} =")),
                "crates/{crate_name} must not depend on {dependency}:\n{manifest}"
            );
        }
    }
}

#[test]
fn gpui_is_optional_and_lives_in_ui_kit_alone() {
    // The `ui` feature lives on the member, not on the workspace entry:
    // cargo rejects an optional workspace dependency ("error: gpui is
    // optional, but workspace dependencies cannot be optional"). The
    // workspace entry therefore carries the pin and the feature list, and
    // the member carries `optional = true`.
    let root_manifest = workspace_manifest();
    let workspace = workspace_dependencies_section(&root_manifest);
    assert!(
        workspace.contains("gpui = {"),
        "the workspace must declare the gpui dependency:\n{workspace}"
    );
    assert!(
        !workspace.contains("optional = true"),
        "a workspace dependency must not be optional (cargo rejects it):\n{workspace}"
    );
    assert!(
        workspace.contains("version = \"=0.2.2\""),
        "gpui must be pinned to an exact version:\n{workspace}"
    );
    assert!(
        workspace.contains("test-support"),
        "the gpui dependency must enable the test-support feature:\n{workspace}"
    );

    for crate_name in CRATES {
        let manifest = manifest_text(crate_name);
        let section = dependencies_section(&manifest);
        if crate_name == "ui_kit" {
            assert!(
                section.contains("gpui = {"),
                "ui_kit must declare gpui:\n{section}"
            );
            assert!(
                section.contains("optional = true"),
                "gpui must be an OPTIONAL dependency of ui_kit:\n{section}"
            );
        } else {
            assert!(
                !section.contains("gpui"),
                "only ui_kit may depend on gpui:\n{section}"
            );
        }
    }
}

#[test]
fn the_ui_feature_is_off_by_default_everywhere() {
    for crate_name in CRATES {
        let manifest = manifest_text(crate_name);
        let features = features_section(&manifest);
        if crate_name == "gpui_app" {
            // The binary crate forwards the gate to ui_kit and keeps its own
            // feature off by default too.
            assert!(
                features.contains("default = []"),
                "gpui_app must default to no features:\n{features}"
            );
            assert!(
                features.contains("ui = [\"ui_kit/ui\"]"),
                "gpui_app must forward the ui feature to ui_kit:\n{features}"
            );
            continue;
        }
        if crate_name == "ui_kit" {
            assert!(
                features.contains("default = []"),
                "ui_kit must default to no features:\n{features}"
            );
            assert!(
                features.contains("ui = [\"dep:gpui\"]"),
                "ui_kit must gate gpui behind its ui feature:\n{features}"
            );
        }
    }
}

#[test]
fn the_gpu_binary_needs_the_ui_feature_and_the_smoke_binary_does_not() {
    let manifest = manifest_text("gpui_app");
    let manifest = strip_toml_comments(&manifest);

    // The `[[bin]]` block of the application carries required-features; the
    // smoke binary must not, or the default gate could not build it.
    //
    // The application binary is identified by its required-features, NOT by
    // its name: scripts/rename.sh rewrites that name to the product token
    // (`gpui_app` -> `exampletool`), so a name-based lookup fails on every
    // renamed copy that the template gate stages.
    let blocks: Vec<&str> = manifest.split("[[bin]]").skip(1).collect();
    let gpu = blocks
        .iter()
        .find(|block| block.contains("required-features = [\"ui\"]"))
        .expect("gpui_app must ship a GPU binary behind the ui feature");
    assert!(
        gpu.contains("path = \"src/main.rs\""),
        "the GPU binary must be the application entry point:\n{gpu}"
    );

    let smoke = blocks
        .iter()
        .find(|block| {
            block
                .lines()
                .any(|line| line.trim_start().starts_with("name = \"smoke\""))
        })
        .expect("gpui_app must ship the smoke binary");
    assert!(
        !smoke.contains("required-features"),
        "the smoke binary must build in the default gate:\n{smoke}"
    );
}

#[test]
fn the_pure_crates_name_no_effect_and_no_framework() {
    for crate_name in PURE_CRATES {
        for file in sources(crate_name) {
            let source = std::fs::read_to_string(&file).expect("read source");
            let code = code_without_comments(&source);
            for effect in EFFECT_CRATES {
                assert!(
                    !code.contains(effect),
                    "{}: the pure crate must not name {effect}",
                    rel(&file)
                );
            }
            for effect in ["std::fs", "std::env", "std::process"] {
                assert!(
                    !code.contains(effect),
                    "{}: the pure crate must not name {effect}",
                    rel(&file)
                );
            }
        }
    }
}

#[test]
fn the_lockfile_carries_the_four_mandatory_pins() {
    let lockfile = lockfile_text();
    for (name, version) in [
        ("libc", "0.2.189"),
        ("mio", "1.1.0"),
        ("tokio", "1.44.0"),
        ("tokio-util", "0.7.15"),
        ("gpui", "0.2.2"),
    ] {
        let entry = format!("name = \"{name}\"\nversion = \"{version}\"");
        assert!(
            lockfile.contains(&entry),
            "Cargo.lock must pin {name} to {version} (ADR-0001)"
        );
    }
}
