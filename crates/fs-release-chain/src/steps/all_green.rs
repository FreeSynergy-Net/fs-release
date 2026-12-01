//! Pattern: Facade – one command in front of the GitHub, git and profile calls that decide whether a head is green; the
//! decision itself is the pure Specification in `green`.

use std::collections::BTreeSet;
use std::fs;

use crate::git::{self, short};
use crate::green::{self, Input};
use crate::meta::{Meta, Reach, Risk};
use crate::outcome::{Note, StepResult, Stop};
use crate::profile::Profile;
use crate::steps::{Frame, Step};
use crate::{gh, owner};

/// Every run of the exact head commit must be green: nothing that did not run counts.
pub struct AllGreen;

/// Commits (other than the head) among the runs whose tree is the tree of the head.
fn tree_equal(f: &Frame, runs: &[gh::Run]) -> BTreeSet<String> {
    let dir = &f.ctx.target.repo_dir;
    let tree = |sha: &str| {
        let spec = format!("{sha}^{{tree}}");
        git::raw(f.ctx, dir, &["rev-parse", "--verify", "--quiet", &spec])
            .ok()
            .filter(crate::sys::Out::ok)
            .map(|o| o.stdout.trim().to_string())
    };
    let Some(mine) = tree(f.head) else {
        return BTreeSet::new();
    };
    let others: BTreeSet<&str> = runs
        .iter()
        .map(|r| r.head_sha.as_str())
        .filter(|s| !s.is_empty() && *s != f.head)
        .collect();
    others
        .into_iter()
        .filter(|s| tree(s).as_deref() == Some(mine.as_str()))
        .map(str::to_string)
        .collect()
}

/// Leaves the evidence block next to the run log, so a person can copy it whatever the result was.
fn keep(f: &Frame, block: &str) -> String {
    let path = f
        .ctx
        .target
        .state_dir
        .join(format!("all-green-{}.txt", short(f.head)));
    let _ = fs::create_dir_all(&f.ctx.target.state_dir);
    match fs::write(&path, block) {
        Ok(()) => path.display().to_string(),
        Err(_) => "(evidence file not written)".to_string(),
    }
}

impl Step for AllGreen {
    fn meta(&self) -> Meta {
        Meta {
            name: "all-green",
            risk: Risk::View,
            reach: Reach::Shared,
            preview: "Every run of {{sha}} on GitHub is looked at; only success counts.",
            undo: "none",
        }
    }

    fn run(&self, f: &Frame) -> StepResult {
        let slug = &f.ctx.target.slug;
        if !owner::is_current_org(slug) {
            return Err(Stop::red(format!(
                "{slug} is not a repo of FreeSynergy-Net (owner check): nothing counts as green there"
            )));
        }
        let profile = Profile::load_optional(f.ctx, f.head)?;
        let runs = gh::list_runs(f.ctx, slug)?;
        let equal = tree_equal(f, &runs);
        let none = Vec::new();
        let input = Input {
            slug,
            head: f.head,
            runs: &runs,
            tree_equal: &equal,
            required: profile.as_ref().map_or(&none, |p| &p.required),
            not_applicable: profile.as_ref().map_or(&none, |p| &p.not_applicable),
            defaulted: profile.is_none(),
        };
        match green::judge(&input) {
            Ok(e) => {
                let file = keep(f, e.block());
                Ok(Note::text(format!(
                    "all runs of {} green, evidence in {file}",
                    short(f.head)
                ))
                .with("evidence", e.block()))
            }
            Err(stop) => {
                let verdict = if matches!(stop, Stop::Red { .. }) {
                    "RED"
                } else {
                    "HALT"
                };
                let file = keep(f, &green::explain(&input, verdict));
                Err(match stop {
                    Stop::Red { line } => Stop::red(format!("{line}; evidence in {file}")),
                    Stop::Halt { reason, needs } => {
                        Stop::halt(&reason, format!("{needs}; evidence in {file}"))
                    }
                })
            }
        }
    }
}
