//! Pattern: Guard (fail-closed) – a tag enters the registry only if the CI gate (`check`) of the source repo is green at the EXACT tag commit; the runs are read from the GitHub API, never taken from the tag name or from a branch.
//!
//! Source of truth: `gh api repos/<owner>/<repo>/actions/runs?head_sha=<tag commit>&event=push&per_page=100`. Rule (review r1, M1-M3):
//! (a) the run(s) of the workflow with `head_branch == <tag name>` must exist and ALL be `completed`/`success`, and none may be a rerun (`run_attempt > 1`:
//! "never rerun until green", fix it with a new tag); (b) no run of the workflow at this sha on ANY ref may be anything but `success`/`cancelled`/`skipped`
//! once completed (a `cancelled` main run, killed by `cancel-in-progress` when main moved on, does not block a green tag); (c) `total_count` must equal the
//! number of runs read (more than one page = RED, not all read). Unreadable, missing, running = NOT entered, named with the run numbers.
//! Threat model: stops a version whose check was red or never ran (e.g. fs-components 0.2.0, check run 46822333440 red, entered anyway); does NOT stop
//! someone who controls the source repo's workflow (they decide what `check` runs) – that is the allow list's job.

use std::process::Command;

use anyhow::{Context, Result};
use serde_json::Value;

/// Verdict over the `actions/runs` JSON for one commit and tag: `Ok(run ids)` if green, `Err(reason with run numbers)` otherwise.
///
/// # Errors
/// (as `Err(String)`) not all runs read, no run of `workflow` on the tag ref, a tag run that is not `completed`/`success` or is a rerun, or a failed run on another ref.
pub fn verdict(json: &str, workflow: &str, tag: &str) -> std::result::Result<Vec<u64>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("runs not readable: {e}"))?;
    let all = v["workflow_runs"]
        .as_array()
        .ok_or("runs not readable: no workflow_runs")?;
    let total = v["total_count"]
        .as_u64()
        .ok_or("runs not readable: no total_count")?;
    if total != all.len() as u64 {
        return Err(format!(
            "more than one page of runs ({total} at the commit, {} read): not all read",
            all.len()
        ));
    }
    let id = |r: &Value| r["id"].as_u64().map_or("?".to_string(), |i| i.to_string());
    let (tag_runs, others): (Vec<&Value>, Vec<&Value>) = all
        .iter()
        .filter(|r| r["name"] == workflow)
        .partition(|r| r["head_branch"] == tag);
    if tag_runs.is_empty() {
        return Err(format!(
            "no `{workflow}` run on the tag `{tag}` at the commit"
        ));
    }
    let mut bad: Vec<String> = Vec::new();
    for r in &tag_runs {
        let (st, co) = (
            r["status"].as_str().unwrap_or("?"),
            r["conclusion"].as_str().unwrap_or("-"),
        );
        if !(st == "completed" && co == "success") {
            bad.push(format!("run {} {st}/{co}", id(r)));
        } else if r["run_attempt"].as_u64().unwrap_or(1) > 1 {
            bad.push(format!(
                "run {} attempt {}: rerun, new tag needed",
                id(r),
                r["run_attempt"]
            ));
        }
    }
    for r in &others {
        let co = r["conclusion"].as_str().unwrap_or("");
        if r["status"] == "completed" && !["success", "cancelled", "skipped"].contains(&co) {
            bad.push(format!(
                "run {} on `{}` completed/{co}",
                id(r),
                r["head_branch"].as_str().unwrap_or("?")
            ));
        }
    }
    if bad.is_empty() {
        Ok(tag_runs.iter().filter_map(|r| r["id"].as_u64()).collect())
    } else {
        Err(format!(
            "`{workflow}` not green at the tag commit: {}",
            bad.join(", ")
        ))
    }
}

/// Reads the runs of `repo` at `commit` with `cmd` (`gh`) and gives the verdict; an unreadable answer is red (fail-closed).
///
/// # Errors
/// Only if `cmd` cannot be started; every other problem is the `Err(String)` verdict.
pub fn check(
    cmd: &str,
    repo: &str,
    commit: &str,
    workflow: &str,
    tag: &str,
) -> Result<std::result::Result<Vec<u64>, String>> {
    let out = Command::new(cmd)
        .args([
            "api",
            &format!("repos/{repo}/actions/runs?head_sha={commit}&event=push&per_page=100"),
        ])
        .output()
        .with_context(|| format!("cannot start `{cmd}`"))?;
    if !out.status.success() {
        return Ok(Err(format!(
            "runs not readable: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(verdict(
        &String::from_utf8_lossy(&out.stdout),
        workflow,
        tag,
    ))
}
