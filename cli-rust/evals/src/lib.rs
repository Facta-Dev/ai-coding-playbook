//! claude-layer-evals — pure-std contract validator for the `.claude` layer.
//!
//! Hand-rolled frontmatter parser + body-section checker for agents, skills,
//! and commands. Zero external dependencies: no serde, no serde_yaml, no
//! markdown crate. The required fields, required sections, allowed divisions,
//! and failure modes are static arrays in
//! `required_frontmatter()` / `required_sections()` / `allowed_divisions()`
//! below — this validator does NOT read `.claude/schemas/*.schema.md` while
//! validating, because a pure-std validator must check a string without
//! touching the filesystem.
//!
//! The schema docs are the source of truth: the bash linters
//! (`scripts/lint-agents.sh`, `scripts/lint-skills.sh`,
//! `scripts/lint-commands.sh`) parse them at runtime, and
//! `tests/schema_parity.rs` parses them with the same extraction and asserts
//! the static arrays above match — so a list changed in a schema doc without
//! a matching change here fails the gate instead of drifting.
//!
//! The contract surface is exercised by `tests/contracts.rs` over
//! `fixtures/valid/*.md` and `fixtures/invalid/*.md`, and by `tests/tree.rs`
//! over the live `.claude/` tree.
//!
//! This file carries NO literal template substitution token: the leak
//! detector's tokens are assembled at runtime in `placeholder_tokens()`, so
//! the rename pass cannot defuse the detector.

#![deny(unsafe_code)]
#![forbid(unsafe_code)]

use std::path::Path;

/// Which `.claude` module kind a document belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An agent (a role).
    Agent,
    /// A skill (a reusable workflow).
    Skill,
    /// A command (a slash shim delegating to a skill).
    Command,
}

impl Kind {
    /// The frontmatter keys this kind must carry.
    ///
    /// Public so `tests/tree.rs` can assert this mirror against the schema
    /// doc at runtime — the schema doc is the source of truth, this table is
    /// the mirror, and the parity test is what keeps them from drifting.
    pub fn required_frontmatter(&self) -> &'static [&'static str] {
        match self {
            Kind::Agent => &["name", "description", "color", "division"],
            Kind::Skill | Kind::Command => &["name", "description", "division"],
        }
    }

    /// The body sections this kind must carry.
    pub fn required_sections(&self) -> &'static [&'static str] {
        match self {
            Kind::Agent => &[
                "Core Mission",
                "Expertise Areas",
                "Output Format",
                "Quality Standards",
                "Guiding Principles",
            ],
            Kind::Skill => &[
                "When to Activate",
                "Core Principles",
                "Rules",
                "Research References",
                "Output Format",
            ],
            Kind::Command => &["Delegate"],
        }
    }

    /// The allowed `division` values, shared across the three kinds.
    pub fn allowed_divisions(&self) -> &'static [&'static str] {
        &["client", "security", "testing", "core"]
    }

    /// The schema doc that defines this kind: the source of truth the bash
    /// linters parse at runtime.
    pub fn schema_file(&self) -> &'static str {
        match self {
            Kind::Agent => "agents.schema.md",
            Kind::Skill => "skills.schema.md",
            Kind::Command => "commands.schema.md",
        }
    }
}

/// Result of validating one document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationResult {
    /// Whether the document passed.
    pub ok: bool,
    /// Every failure found.
    pub errors: Vec<String>,
}

impl ValidationResult {
    fn pass() -> Self {
        Self {
            ok: true,
            errors: Vec::new(),
        }
    }
    fn push(&mut self, err: impl Into<String>) {
        self.ok = false;
        self.errors.push(err.into());
    }
}

/// The three template substitution tokens, assembled from parts so this file
/// never spells one out literally (the rename pass would rewrite it and
/// defuse the leak detector).
fn placeholder_tokens() -> [&'static str; 3] {
    [
        concat!("<", "app", ">"),
        concat!("<", "APP", ">"),
        concat!("<", "scope", ">"),
    ]
}

/// Parse a YAML frontmatter block into an ordered map of key -> value.
///
/// Accepts the leading `---\n` fence, reads until the closing `---`, and
/// parses `key: value` lines (stripping surrounding single/double quotes from
/// the value). Returns `(frontmatter, body, rest_ok)` where `rest_ok` is false
/// if the frontmatter is missing or malformed.
pub fn parse_frontmatter(text: &str) -> (Vec<(String, String)>, String, bool) {
    let mut lines = text.lines();
    let first = lines.next();
    if first.map(str::trim) != Some("---") {
        return (Vec::new(), text.to_owned(), false);
    }
    let mut fm: Vec<(String, String)> = Vec::new();
    let mut body_lines: Vec<String> = Vec::new();
    let mut closed = false;
    for line in lines {
        if !closed {
            if line.trim() == "---" {
                closed = true;
                continue;
            }
            // Skip blank lines and comments inside frontmatter.
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                let key = k.trim().to_owned();
                let mut val = v.trim().to_owned();
                // Strip one layer of matching surrounding quotes.
                if val.len() >= 2 {
                    let b = val.as_bytes();
                    let q = b[0];
                    if (q == b'"' || q == b'\'') && b[b.len() - 1] == q {
                        val = val[1..val.len() - 1].to_owned();
                    }
                }
                fm.push((key, val));
            }
        } else {
            body_lines.push(line.to_owned());
        }
    }
    let body = body_lines.join("\n");
    (fm, body, closed)
}

/// Look up a frontmatter value by key (first match).
pub fn fm_get<'a>(fm: &'a [(String, String)], key: &str) -> Option<&'a str> {
    fm.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// Check whether the body contains a heading matching `section`
/// (case-insensitive), accepting `#`, `##`, or `###` prefixes.
pub fn has_section(body: &str, section: &str) -> bool {
    let needle = section.to_ascii_lowercase();
    for line in body.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix('#') {
            let heading = rest.trim_start_matches('#').trim();
            if heading.to_ascii_lowercase() == needle {
                return true;
            }
        }
    }
    false
}

/// Check for residual literal placeholders.
pub fn has_placeholder_leak(text: &str) -> bool {
    placeholder_tokens().iter().any(|tok| text.contains(tok))
}

/// Validate a single document against the rules for `kind`.
///
/// `check_placeholders` mirrors the bash linters' `ALLOW_PLACEHOLDERS=1`
/// escape: pre-rename, the canonical template legitimately carries
/// placeholder vocabulary in its agent and skill names, so the leak rule is
/// skipped. Post-rename it is enforced.
pub fn validate_with(text: &str, kind: Kind, check_placeholders: bool) -> ValidationResult {
    let mut result = ValidationResult::pass();

    // CRLF check.
    if text.contains('\r') {
        result.push("CRLF line endings — convert to LF");
    }

    let (fm, body, closed) = parse_frontmatter(text);
    if !closed {
        result.push("missing or malformed frontmatter (no closing ---)");
        return result;
    }
    if fm.is_empty() {
        result.push("empty frontmatter");
    }

    // Required frontmatter fields.
    for field in kind.required_frontmatter() {
        if fm_get(&fm, field).is_none() {
            result.push(format!("missing frontmatter key '{field}'"));
        }
    }

    // Division membership in the allowed enum.
    if let Some(div) = fm_get(&fm, "division")
        && !kind.allowed_divisions().contains(&div)
    {
        result.push(format!("bad division '{div}'"));
    }

    // Required body sections.
    for section in kind.required_sections() {
        if !has_section(&body, section) {
            result.push(format!("missing body section '{section}'"));
        }
    }

    // Literal placeholder leak (post-rename contract: 0 residual).
    if check_placeholders && has_placeholder_leak(text) {
        result.push("literal placeholder leak");
    }

    result
}

/// Validate a single document, enforcing the placeholder-leak rule.
pub fn validate(text: &str, kind: Kind) -> ValidationResult {
    validate_with(text, kind, true)
}

/// Extract the `- item` bullets under a `## <heading>` section of a schema
/// doc, mirroring what `scripts/lint-agents.sh` does with awk: the heading
/// line opens the section, blank lines are skipped, a bullet is collected
/// with its `- ` prefix stripped, and any other line closes the section.
pub fn schema_section_items(text: &str, heading: &str) -> Vec<String> {
    let want = format!("## {heading}");
    let mut items = Vec::new();
    let mut capturing = false;
    for line in text.lines() {
        if line.trim_end() == want {
            capturing = true;
            continue;
        }
        if !capturing {
            continue;
        }
        if let Some(item) = line.strip_prefix("- ") {
            items.push(item.trim_end().to_owned());
        } else if line.trim().is_empty() {
            continue;
        } else {
            break;
        }
    }
    items
}

/// Read a fixture file relative to the crate manifest dir.
pub fn read_fixture(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {}", path.display(), e))
}

/// The template root: the parent of the `evals/` package.
pub fn template_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the evals package has a parent directory")
        .to_path_buf()
}

/// Every file under `dir` whose name ends with `suffix`, recursively, sorted.
pub fn list_files(dir: &Path, suffix: &str) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    collect(dir, suffix, &mut out);
    out.sort();
    out
}

fn collect(dir: &Path, suffix: &str, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, suffix, out);
        } else if path.to_string_lossy().ends_with(suffix) {
            out.push(path);
        }
    }
}
