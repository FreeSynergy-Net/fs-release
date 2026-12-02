//! Pattern: Guard (fail-closed) – a tag enters the registry only if the CI gate (`check`) of the source repo is green at the EXACT tag commit; the runs are read from the GitHub API, never taken from the tag name or from a branch.
//!
//! Source of truth: `gh api repos/<owner>/<repo>/actions/runs?head_sha=<tag commit>&event=push`. Rule: at least one run of the workflow, and EVERY run of it
//! (reruns of the same commit included) completed with `success`. Red, cancelled, running, missing or unreadable = NOT entered, named with the run numbers.
//! Threat model: stops a version whose check was red or never ran (e.g. fs-components 0.2.0, check run 46822333440 red, entered anyway); does NOT stop
//! someone who controls the source repo's workflow (they decide what `check` runs) – that is the allow list's job.

use std::process::Command;

use anyhow::{Context, Result};
use serde_json::Value;

/// Verdict over the `actions/runs` JSON for one commit: `Ok(run ids)` if green, `Err(reason with run numbers)` otherwise.
///
/// # Errors
/// (as `Err(String)`) no run of `workflow`, or any run that is not `completed` + `success`.
pub fn verdict(json: &str, workflow: &str) -> std::result::Result<Vec<u64>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("runs not readable: {e}"))?;
    let runs: Vec<&Value> = v["workflow_runs"]
        .as_array()
        .ok_or("runs not readable: no workflow_runs")?
        .iter()
        .filter(|r| r["name"] == workflow)
        .collect();
    if runs.is_empty() {
        return Err(format!("no `{workflow}` run at the tag commit"));
    }
    let id = |r: &Value| r["id"].as_u64().unwrap_or(0);
    let bad: Vec<String> = runs
        .iter()
        .filter(|r| !(r["status"] == "completed" && r["conclusion"] == "success"))
        .map(|r| {
            format!(
                "run {} {}/{}",
                id(r),
                r["status"].as_str().unwrap_or("?"),
                r["conclusion"].as_str().unwrap_or("-")
            )
        })
        .collect();
    if bad.is_empty() {
        Ok(runs.iter().map(|r| id(r)).collect())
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
    Ok(verdict(&String::from_utf8_lossy(&out.stdout), workflow))
}
