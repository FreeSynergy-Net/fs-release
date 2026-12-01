//! Pattern: Builder – assembles the ONE evidence block of a run from the run log: every proof the steps left (all-green
//! blocks, the ls-remote lines, the approval), so a person copies one block, not eleven lines. tree-equal is named outright.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::git::short;
use crate::ledger::{Entry, Ledger};

/// The block for the newest commit in the log, or `None` when nothing ran yet. Per command id the newest `ok` entry counts.
#[must_use]
pub fn block(ledger: &Ledger) -> Option<String> {
    let all = ledger.entries();
    let head = all.last()?.sha.clone();
    let mut last: BTreeMap<&str, &Entry> = BTreeMap::new();
    for e in all.iter().filter(|e| e.sha == head && e.result == "ok") {
        last.insert(e.step.as_str(), e);
    }
    if last.is_empty() {
        return None;
    }
    let mut out = format!("EVIDENCE for {}\n", short(&head));
    let mut equal = Vec::new();
    for (id, e) in &last {
        let _ = writeln!(out, "-- {id}: {}", e.detail);
        for key in ["evidence", "proof-branch", "proof-tag"] {
            if let Some(v) = e.data.get(key) {
                let _ = writeln!(out, "{v}");
            }
        }
        let texts = std::iter::once(e.detail.as_str())
            .chain(e.data.values().map(String::as_str))
            .flat_map(str::lines);
        equal.extend(
            texts
                .filter(|l| l.contains("tree-equal"))
                .map(|l| format!("{id}: {}", l.trim())),
        );
    }
    equal.sort();
    equal.dedup();
    for l in equal {
        let _ = writeln!(
            out,
            "NOTE tree-equal (same content, not the identical commit): {l}"
        );
    }
    Some(out)
}
