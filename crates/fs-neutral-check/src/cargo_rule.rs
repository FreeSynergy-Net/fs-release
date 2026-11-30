//! Pattern: Strategy (rule C, the one rule over a graph instead of text: the dependency graph of the checkout).
//!
//! A workspace package that is not on the allowlist (`.fs-rules.toml`, `[neutral] blinc-crates = [...]`) must not reach a package named `blinc*`, neither
//! directly nor through other packages (normal dependencies only; dev and build dependencies are not part of what a program ships). The rule only runs
//! when the repo has that list; a repo without it has not been migrated yet.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use cargo_metadata::camino::Utf8PathBuf;
use cargo_metadata::{CargoOpt, DependencyKind, MetadataCommand};

use crate::finding::Finding;

/// The id in the output.
pub const ID: &str = "C";

/// The shortest chain `from -> ... -> blinc*` over normal dependencies, if there is one (`edges`: package id to the ids it depends on).
fn chain(
    from: &str,
    edges: &BTreeMap<String, Vec<String>>,
    names: &BTreeMap<String, String>,
) -> Option<Vec<String>> {
    let mut prev: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
    let mut queue: VecDeque<&str> = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        for next in edges.get(at).into_iter().flatten() {
            if !seen.insert(next) {
                continue;
            }
            prev.insert(next, at);
            if names[next.as_str()].starts_with("blinc") {
                let mut path = vec![names[next.as_str()].clone()];
                let mut cur = next.as_str();
                while let Some(p) = prev.get(cur) {
                    path.push(names[*p].clone());
                    cur = p;
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(next);
        }
    }
    None
}

/// The findings of rule C for the checkout `root` (no `Cargo.toml` = none) or why `cargo metadata` failed.
///
/// # Errors
/// `cargo metadata` could not read the workspace.
pub fn check(root: &Path, allowed: &[String]) -> Result<Vec<Finding>, String> {
    if !root.join("Cargo.toml").is_file() {
        return Ok(Vec::new());
    }
    let root_u = Utf8PathBuf::from_path_buf(
        root.canonicalize()
            .map_err(|e| format!("{}: {e}", root.display()))?,
    )
    .map_err(|p| format!("{}: not UTF-8", p.display()))?;
    // All features: the graph a user can build, not only the default one (a toolkit behind an optional feature counts).
    let meta = MetadataCommand::new()
        .features(CargoOpt::AllFeatures)
        .current_dir(root)
        .exec()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    let Some(resolve) = &meta.resolve else {
        return Ok(Vec::new());
    };
    let names: BTreeMap<String, String> = meta
        .packages
        .iter()
        .map(|p| (p.id.to_string(), p.name.clone()))
        .collect();
    let edges: BTreeMap<String, Vec<String>> = resolve
        .nodes
        .iter()
        .map(|n| {
            let deps = n
                .deps
                .iter()
                .filter(|d| d.dep_kinds.iter().any(|k| k.kind == DependencyKind::Normal))
                .map(|d| d.pkg.to_string())
                .collect();
            (n.id.to_string(), deps)
        })
        .collect();
    let mut out = Vec::new();
    for p in meta.workspace_packages() {
        if allowed.contains(&p.name) {
            continue;
        }
        if let Some(path) = chain(&p.id.to_string(), &edges, &names) {
            let manifest = p.manifest_path.strip_prefix(&root_u).map_or_else(
                |_| p.manifest_path.to_string(),
                |r| r.as_str().replace('\\', "/"),
            );
            out.push(Finding {
                path: manifest,
                line: 1,
                key: None,
                rule: ID,
                word: path.join(" -> "),
                fix: "keep the toolkit out of this crate, or put it on `[neutral] blinc-crates` in .fs-rules.toml",
            });
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}
