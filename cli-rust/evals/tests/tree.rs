//! The tree-wide sweep over the live `.claude/` layer.
//!
//! Ports the tree sweep of the cli kit's `evals/contracts.test.mjs` into the
//! native `cargo test` runner. Three obligations:
//!
//! 1. every `.claude/agents/**/*.md` satisfies the agent schema;
//! 2. every `.claude/skills/*/SKILL.md` satisfies the skill schema;
//! 3. every `.claude/commands/*.md` satisfies the command schema, its
//!    `name` equals the command slug, and every command has a matching
//!    skill directory.
//!
//! Plus the rename-state sweep: after `scripts/rename.sh` has run, no
//! placeholder token may survive outside the frozen fixtures and the
//! machinery scripts.
//!
//! The rename-state marker is the `repository` field of
//! `crates/cli/Cargo.toml`: pre-rename it carries the placeholder token, and
//! post-rename it carries the substituted name. That is the same trick the
//! cli kit uses with `evals/package.json`, and it needs no extra file.

use claude_layer_evals::{
    Kind, fm_get, list_files, parse_frontmatter, template_root, validate_with,
};
use std::path::{Path, PathBuf};

/// The directories the sweep skips.
const SKIP_DIRS: [&str; 6] = [
    ".git",
    "scripts",
    "evals",
    "fixtures",
    "target",
    "node_modules",
];

/// The binary/asset extensions the sweep skips.
const BINARY_EXT: [&str; 8] = ["png", "jpg", "jpeg", "ico", "gif", "woff", "woff2", "ttf"];

fn rel(path: &Path) -> String {
    path.strip_prefix(template_root())
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Whether the tree has been through `scripts/rename.sh`.
///
/// The marker is the `repository` field of `crates/cli/Cargo.toml`: it
/// carries the placeholder token pre-rename and the substituted name
/// post-rename.
fn renamed() -> bool {
    let manifest = template_root()
        .join("crates")
        .join("cli")
        .join("Cargo.toml");
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        return false;
    };
    !claude_layer_evals::has_placeholder_leak(&text)
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn every_agent_file_satisfies_the_agent_schema() {
    let dir = template_root().join(".claude").join("agents");
    let files = list_files(&dir, ".md");
    assert!(
        !files.is_empty(),
        "no agent files found under .claude/agents — the agent tree is not written yet"
    );
    let check = renamed();
    for file in files {
        let result = validate_with(&read(&file), Kind::Agent, check);
        assert!(result.ok, "{}: {:?}", rel(&file), result.errors);
    }
}

#[test]
fn every_skill_file_satisfies_the_skill_schema() {
    let dir = template_root().join(".claude").join("skills");
    let files = list_files(&dir, "SKILL.md");
    assert!(
        !files.is_empty(),
        "no SKILL.md files found under .claude/skills — the skill tree is not written yet"
    );
    let check = renamed();
    for file in files {
        let result = validate_with(&read(&file), Kind::Skill, check);
        assert!(result.ok, "{}: {:?}", rel(&file), result.errors);
    }
}

#[test]
fn every_command_file_satisfies_the_command_schema() {
    let dir = template_root().join(".claude").join("commands");
    let files = list_files(&dir, ".md");
    assert!(
        !files.is_empty(),
        "no command files found under .claude/commands — the command tree is not written yet"
    );
    let check = renamed();
    for file in files {
        let text = read(&file);
        let result = validate_with(&text, Kind::Command, check);
        assert!(result.ok, "{}: {:?}", rel(&file), result.errors);

        // The command name is the slug it delegates to.
        let slug = file
            .file_stem()
            .map(std::ffi::OsStr::to_string_lossy)
            .unwrap_or_default()
            .into_owned();
        let (fm, _, _) = parse_frontmatter(&text);
        assert_eq!(
            fm_get(&fm, "name"),
            Some(slug.as_str()),
            "{}: name must equal the command slug '{slug}'",
            rel(&file)
        );
    }
}

#[test]
fn every_command_has_a_matching_skill_directory() {
    let dir = template_root().join(".claude").join("commands");
    let files = list_files(&dir, ".md");
    assert!(
        !files.is_empty(),
        "no command files found under .claude/commands"
    );
    for file in files {
        let slug = file
            .file_stem()
            .map(std::ffi::OsStr::to_string_lossy)
            .unwrap_or_default()
            .into_owned();
        let skill = template_root()
            .join(".claude")
            .join("skills")
            .join(&slug)
            .join("SKILL.md");
        assert!(
            skill.is_file(),
            "command '{slug}' has no matching skill at .claude/skills/{slug}/SKILL.md"
        );
    }
}

/// Collect every file under the template root, skipping the frozen fixtures,
/// the machinery scripts and the build artifacts.
fn tree_files() -> Vec<PathBuf> {
    let root = template_root();
    let mut out = Vec::new();
    walk(&root, &mut out);
    out.sort();
    out
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(&path, out);
        } else {
            let ext = path
                .extension()
                .map(std::ffi::OsStr::to_string_lossy)
                .unwrap_or_default()
                .to_ascii_lowercase();
            if BINARY_EXT.contains(&ext.as_str()) || name == "Cargo.lock" {
                continue;
            }
            out.push(path);
        }
    }
}

#[test]
fn no_placeholder_leak_outside_the_frozen_fixtures_and_the_scripts() {
    if !renamed() {
        // Pre-rename the tree legitimately carries placeholder vocabulary.
        return;
    }
    let mut leaks = Vec::new();
    for file in tree_files() {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        if bytes.contains(&0) {
            continue; // binary
        }
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if claude_layer_evals::has_placeholder_leak(&text) {
            leaks.push(rel(&file));
        }
    }
    assert!(
        leaks.is_empty(),
        "literal placeholder leak outside the frozen fixtures and the scripts: {}",
        leaks.join("\n")
    );
}
