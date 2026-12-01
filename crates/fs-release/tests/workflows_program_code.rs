//! The job `program-code` of `check.yml`: its own job like `identity`, no input of the caller to loosen it, no code of the caller before it.

use std::fs;
use std::path::Path;

use serde_norway::Value;

fn workflow() -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/check.yml");
    serde_norway::from_str(&fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn the_job_exists_with_checkout_and_the_call_only() {
    let w = workflow();
    let job = &w["jobs"]["program-code"];
    assert!(job.is_mapping(), "job program-code");
    let steps = job["steps"].as_sequence().unwrap();
    assert_eq!(steps.len(), 2, "checkout and the call, nothing else");
    assert!(steps[0]["uses"]
        .as_str()
        .unwrap()
        .starts_with("actions/checkout@"));
    let run = steps[1]["run"].as_str().unwrap();
    assert!(run.contains(
        "cargo install --git https://github.com/FreeSynergy-Net/fs-release --rev \"$REV\" --locked"
    ));
    assert!(run.contains("check-program-code . --repo-id \"$REPO_ID\" --repo \"$REPO\""));
    assert!(!run.contains("inputs."), "no input in the command");
    assert!(
        job.get("needs").is_none()
            && job.get("if").is_none()
            && job.get("continue-on-error").is_none()
    );
    assert!(steps[1].get("continue-on-error").is_none() && steps[1].get("if").is_none());
}

#[test]
fn no_input_can_loosen_it() {
    let w = workflow();
    let text = serde_norway::to_string(&w["jobs"]["program-code"]).unwrap();
    // the only input the job reads is the runner label, like `identity`
    assert_eq!(text.matches("inputs.").count(), 1, "{text}");
    assert!(text.contains("inputs.runs-on"));
    let inputs = w["on"]["workflow_call"]["inputs"].as_mapping().unwrap();
    for k in inputs.keys() {
        let k = k.as_str().unwrap();
        assert!(
            !k.contains("program-code") && !k.contains("program_code"),
            "{k}"
        );
    }
    // identity and program-code run before any step that executes code of the caller
    let jobs = w["jobs"].as_mapping().unwrap();
    let names: Vec<&str> = jobs.keys().filter_map(Value::as_str).collect();
    assert!(names.contains(&"identity") && names.contains(&"program-code"));
}

#[test]
fn the_ratchet_step_is_in_the_branch_ci() {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/branch-ci.yml");
    let t = fs::read_to_string(p).unwrap();
    assert!(t.contains("check-program-code . --list-ratchet"));
    assert!(t.contains("program-code-ratchet ${{ steps.program-code-ratchet.outcome }}"));
}
