//! Pattern: Strategy (the glob decides the reader, the readers hand tokens to the rules, the exceptions filter the findings).

use std::path::Path;

use globset::{Glob, GlobBuilder, GlobSetBuilder};
use walkdir::WalkDir;

use crate::allow::{self, Allow};
use crate::capnp_reader::CapnpReader;
use crate::cargo_rule;
use crate::finding::Finding;
use crate::mode::Mode;
use crate::reader::Reader;
use crate::rule::{self, Rule};
use crate::toml_reader::TomlReader;

/// What is scanned: glob and the kind of source (`mapping/` of the contract is not a contract and is left out).
pub const GLOBS: [(&str, Kind); 6] = [
    ("schema/**/*.capnp", Kind::Capnp),
    ("schema/*.txt", Kind::Capnp),
    ("forms/**/*.toml", Kind::Toml),
    ("frontends/**/*.toml", Kind::Toml),
    ("contract/blocks/*.toml", Kind::Toml),
    ("contract/contract.toml", Kind::Toml),
];

/// The kind of source, which picks the reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// capnp and the `|` list: lexical.
    Capnp,
    /// TOML: parsed.
    Toml,
}

/// The result of a run.
#[derive(Debug, Default)]
pub struct Report {
    /// Toolkit leaks not covered by an exception.
    pub findings: Vec<Finding>,
    /// Unused exceptions.
    pub warnings: Vec<String>,
    /// Bad input: unreadable file, broken `.fs-rules.toml`, exception without reason.
    pub errors: Vec<String>,
}

impl Report {
    /// The exit code: 2 bad input, 1 a finding (not in `warn`), else 0; `off` is always 0.
    #[must_use]
    pub fn code(&self, mode: Mode) -> i32 {
        match mode {
            Mode::Off => 0,
            _ if !self.errors.is_empty() => 2,
            Mode::Block if !self.findings.is_empty() => 1,
            _ => 0,
        }
    }
}

fn reader(kind: Kind) -> Box<dyn Reader> {
    match kind {
        Kind::Capnp => Box::new(CapnpReader),
        Kind::Toml => Box::new(TomlReader),
    }
}

fn kind_of(path: &str) -> Option<Kind> {
    GLOBS.iter().find_map(|(g, k)| {
        let m = GlobBuilder::new(g)
            .literal_separator(true)
            .build()
            .ok()
            .map(|g: Glob| g.compile_matcher());
        m.filter(|m| m.is_match(path)).map(|_| *k)
    })
}

fn files(root: &Path) -> Vec<String> {
    let mut set = GlobSetBuilder::new();
    for (g, _) in GLOBS {
        if let Ok(g) = GlobBuilder::new(g).literal_separator(true).build() {
            set.add(g);
        }
    }
    let Ok(set) = set.build() else {
        return Vec::new();
    };
    let mut out: Vec<String> = WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".git" && e.file_name() != "target")
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.path().strip_prefix(root).ok().map(Path::to_path_buf))
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .filter(|p| set.is_match(p))
        .collect();
    out.sort();
    out
}

/// Scans the checkout `root` with all rules and the exceptions of its `.fs-rules.toml`.
#[must_use]
pub fn scan(root: &Path) -> Report {
    let rules: Vec<Box<dyn Rule>> = rule::all();
    scan_with(root, &rules)
}

/// The same with a chosen set of rules (the tests switch a rule off to see the check go red).
#[must_use]
pub fn scan_with(root: &Path, rules: &[Box<dyn Rule>]) -> Report {
    let settings = allow::load(root);
    let mut report = Report {
        errors: settings.errors,
        ..Report::default()
    };
    let mut found = Vec::new();
    for path in files(root) {
        match scan_file(root, &path, rules) {
            Ok(f) => found.extend(f),
            Err(e) => report.errors.push(format!("{path}: {e}")),
        }
    }
    if let Some(allowed) = &settings.blinc_crates {
        match cargo_rule::check(root, allowed) {
            Ok(f) => found.extend(f),
            Err(e) => report.errors.push(e),
        }
    }
    found.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    let mut used = vec![false; settings.allows.len()];
    for f in found {
        let hit = settings
            .allows
            .iter()
            .position(|a: &Allow| a.covers(&f.path, f.key.as_deref()));
        match hit {
            Some(i) => used[i] = true,
            None => report.findings.push(f),
        }
    }
    for (a, u) in settings.allows.iter().zip(used) {
        if !u {
            report.warnings.push(format!(
                ".fs-rules.toml: unused exception path `{}`{}",
                a.path,
                a.key
                    .as_ref()
                    .map_or(String::new(), |k| format!(" key `{k}`"))
            ));
        }
    }
    report
}

/// The findings of one file (before the exceptions).
fn scan_file(root: &Path, path: &str, rules: &[Box<dyn Rule>]) -> Result<Vec<Finding>, String> {
    let Some(kind) = kind_of(path) else {
        return Ok(Vec::new());
    };
    let text = std::fs::read_to_string(root.join(path)).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for t in reader(kind).tokens(&text)? {
        for r in rules {
            for word in r.words(&t.text) {
                out.push(Finding {
                    path: path.to_string(),
                    line: t.line,
                    key: t.key.clone(),
                    rule: r.id(),
                    word,
                    fix: r.fix(),
                });
            }
        }
    }
    Ok(out)
}
