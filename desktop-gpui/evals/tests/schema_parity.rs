//! The schema doc is the source of truth; the Rust validator mirrors it.
//!
//! The bash linters (`scripts/lint-agents.sh`, `scripts/lint-skills.sh`,
//! `scripts/lint-commands.sh`) parse `.claude/schemas/*.schema.md` at
//! runtime, so they cannot drift from it. The native validator in
//! `evals/src/lib.rs` keeps the same lists as static slices — a pure-std
//! validator must not need a filesystem to check a string.
//!
//! Those two representations could drift: change a list in a schema doc and
//! the evals would keep enforcing the old one while the linters enforce the
//! new one — the evals would pass a file the linters reject, or reject a
//! file the linters accept.
//!
//! This test closes that gap. It parses the schema docs with the SAME
//! extraction the linters use (`schema_section_items`) and asserts the
//! mirror matches, so a schema change that is not mirrored fails the gate
//! instead of silently diverging.

use claude_layer_evals::{Kind, schema_section_items, template_root};
use std::path::PathBuf;

fn schema_path(kind: Kind) -> PathBuf {
    template_root()
        .join(".claude")
        .join("schemas")
        .join(kind.schema_file())
}

fn read_schema(kind: Kind) -> String {
    let path = schema_path(kind);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn as_strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

/// Assert that the mirror in `evals/src/lib.rs` equals the schema doc.
fn assert_parity(kind: Kind) {
    let text = read_schema(kind);
    let file = kind.schema_file();

    let expected_fm = schema_section_items(&text, "Required Frontmatter Fields");
    let expected_sections = schema_section_items(&text, "Required Body Sections");
    let expected_divisions = schema_section_items(&text, "Allowed Divisions");

    assert!(
        !expected_fm.is_empty(),
        "{file}: could not parse 'Required Frontmatter Fields' — the schema doc's headings changed"
    );
    assert!(
        !expected_sections.is_empty(),
        "{file}: could not parse 'Required Body Sections' — the schema doc's headings changed"
    );
    assert!(
        !expected_divisions.is_empty(),
        "{file}: could not parse 'Allowed Divisions' — the schema doc's headings changed"
    );

    assert_eq!(
        as_strings(kind.required_frontmatter()),
        expected_fm,
        "{file}: the required frontmatter fields drifted — update evals/src/lib.rs"
    );
    assert_eq!(
        as_strings(kind.required_sections()),
        expected_sections,
        "{file}: the required body sections drifted — update evals/src/lib.rs"
    );
    assert_eq!(
        as_strings(kind.allowed_divisions()),
        expected_divisions,
        "{file}: the allowed divisions drifted — update evals/src/lib.rs"
    );
}

#[test]
fn the_agent_schema_and_the_validator_agree() {
    assert_parity(Kind::Agent);
}

#[test]
fn the_skill_schema_and_the_validator_agree() {
    assert_parity(Kind::Skill);
}

#[test]
fn the_command_schema_and_the_validator_agree() {
    assert_parity(Kind::Command);
}
