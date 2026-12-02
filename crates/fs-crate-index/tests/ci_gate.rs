//! Pattern: none (integration test): the CI gate at the exact tag commit is fail-closed (fs-components 0.2.0: run 46822333440 red, entered anyway).
use fs_crate_index::ci::verdict;

fn runs(items: &[(u64, &str, &str, &str)]) -> String {
    let v: Vec<String> = items
        .iter()
        .map(|(i, n, s, c)| {
            format!(r#"{{"id":{i},"name":"{n}","status":"{s}","conclusion":"{c}"}}"#)
        })
        .collect();
    format!(r#"{{"workflow_runs":[{}]}}"#, v.join(","))
}

#[test]
fn green_only_if_every_check_run_is_green() {
    assert_eq!(
        verdict(&runs(&[(1, "check", "completed", "success")]), "check"),
        Ok(vec![1])
    );
    let e = verdict(
        &runs(&[
            (1, "check", "completed", "success"),
            (2, "check", "completed", "failure"),
        ]),
        "check",
    )
    .unwrap_err();
    assert!(e.contains("run 2"), "{e}");
}

#[test]
fn missing_running_or_unreadable_is_red() {
    assert!(verdict(&runs(&[(3, "windows", "completed", "success")]), "check").is_err());
    assert!(verdict(&runs(&[(4, "check", "in_progress", "")]), "check").is_err());
    assert!(verdict("not json", "check").is_err());
    assert!(verdict("{}", "check").is_err());
}
