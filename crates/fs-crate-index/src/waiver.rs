//! Pattern: Specification (a pass is a data record; the gate asks "does it cover this finding?"; no special-case logic per crate).
//!
//! The one-time passes of the semver gate. `semver-waivers.toml` lists (crate, version, baseline, lint, types, reason). When `cargo-semver-checks` is red, EVERY finding
//! (lint + type) must be covered by a pass for exactly this crate, exactly this new version and exactly this baseline. One uncovered finding, text that cannot be
//! parsed, or a version that does not match = RED as before. The reason is returned and printed by the gate: never silent.

use anyhow::{bail, ensure, Context, Result};
use semver::Version;

/// The passes shipped with this tool (read at build time, so the tool of the checked branch is the tool of the action).
pub const SHIPPED: &str = include_str!("../semver-waivers.toml");

/// One pass.
#[derive(Debug, Clone)]
pub struct Waiver {
    pub krate: String,
    pub version: Version,
    pub baseline: Version,
    pub lint: String,
    pub types: Vec<String>,
    pub reason: String,
}

/// Parses a pass file.
///
/// # Errors
/// The text is not valid TOML of the expected shape.
pub fn parse(text: &str) -> Result<Vec<Waiver>> {
    let doc: toml::Table = text.parse().context("semver-waivers.toml is not TOML")?;
    let Some(list) = doc.get("waiver") else {
        return Ok(Vec::new());
    };
    let list = list
        .as_array()
        .context("`waiver` must be an array of tables")?;
    list.iter().map(one).collect()
}

fn text(t: &toml::Value, key: &str) -> Result<String> {
    Ok(t.get(key)
        .and_then(toml::Value::as_str)
        .with_context(|| format!("waiver: `{key}` missing or not a string"))?
        .to_string())
}

fn one(t: &toml::Value) -> Result<Waiver> {
    let types = t
        .get("types")
        .and_then(toml::Value::as_array)
        .context("waiver: `types` missing")?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .context("waiver: a type is not a string")
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Waiver {
        krate: text(t, "crate")?,
        version: text(t, "version")?.parse()?,
        baseline: text(t, "baseline")?.parse()?,
        lint: text(t, "lint")?,
        types,
        reason: text(t, "reason")?,
    })
}

/// Removes ANSI colour sequences (`ESC [ ... letter`): the CI runner forces colour (`CARGO_TERM_COLOR=always`), so the real output has them around `Failed in:`.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\u{1b}' {
            for d in it.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// All `(lint, type)` findings of a `cargo-semver-checks` output.
fn findings(out: &str) -> Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    let mut lint: Option<String> = None;
    let mut in_list = false;
    let mut headers = 0;
    let mut with_items = 0;
    let mut had_item = false;
    let clean = strip_ansi(out);
    for line in clean.lines() {
        if let Some(rest) = line.strip_prefix("--- failure ") {
            with_items += usize::from(had_item);
            headers += 1;
            had_item = false;
            in_list = false;
            lint = rest.split(':').next().map(|l| l.trim().to_string());
        } else if line.trim() == "Failed in:" {
            in_list = true;
        } else if line.trim().is_empty() {
            in_list = false;
        } else if in_list {
            let w: Vec<&str> = line.split_whitespace().collect();
            // the list has no blank line at its end: the progress lines of the tool follow directly (`    Building fs-types ...`), they end it
            if w.len() < 3 || w[2] != "in" {
                in_list = false;
                continue;
            }
            found.push((lint.clone().unwrap_or_default(), w[1].to_string()));
            had_item = true;
        }
    }
    with_items += usize::from(had_item);
    ensure!(
        headers > 0 && headers == with_items,
        "no complete findings in the output ({headers} failure headers, {with_items} with a type list)"
    );
    Ok(found)
}

/// Decides a RED run. Returns the visible sentence if every finding is covered by a pass.
///
/// # Errors
/// A finding is not covered, or the output cannot be read.
pub fn decide(
    pkg: &str,
    new: Option<&Version>,
    base: &Version,
    out: &str,
    passes: &[Waiver],
) -> Result<String> {
    let Some(new) = new else {
        bail!("no pass: the new version is not known");
    };
    let mut why: Vec<String> = Vec::new();
    for (lint, ty) in findings(out)? {
        let hit = passes.iter().find(|w| {
            w.krate == pkg
                && &w.version == new
                && &w.baseline == base
                && w.lint == lint
                && w.types.contains(&ty)
        });
        let Some(w) = hit else {
            bail!("finding `{lint}` on `{ty}` has no pass for {pkg} {new} against {base}");
        };
        let line = format!(
            "passed on purpose ({pkg} {new} vs {base}, {lint}, {ty}), because: {}",
            w.reason
        );
        if !why.contains(&line) {
            why.push(line);
        }
    }
    Ok(why.join("\n"))
}
