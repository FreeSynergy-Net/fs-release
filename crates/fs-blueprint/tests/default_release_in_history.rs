//! The start value `DEFAULT_RELEASE` names a commit of fs-release that is in the history of this checkout, and (after the one-line commit that sets it to the landing head) a commit whose generator already has the manifest logic.
//! Without the git history the test is red with `NICHT-GELAUFEN`: a check that could not run is never green.
use fs_blueprint::emit::skeleton::DEFAULT_RELEASE;
use std::process::Command;

fn git(args: &[&str]) -> Option<(bool, String)> {
    let out = Command::new("git")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

fn history_or_not_run() {
    let known = git(&["cat-file", "-e", &format!("{DEFAULT_RELEASE}^{{commit}}")]);
    assert!(
        known.is_some_and(|(ok, _)| ok),
        "NICHT-GELAUFEN: git or the history up to {DEFAULT_RELEASE} is not available (shallow clone?); fetch the full history"
    );
}

#[test]
fn the_default_release_is_an_ancestor_of_this_checkout() {
    history_or_not_run();
    let (ok, _) = git(&["merge-base", "--is-ancestor", DEFAULT_RELEASE, "HEAD"]).unwrap();
    assert!(
        ok,
        "DEFAULT_RELEASE {DEFAULT_RELEASE} is not an ancestor of HEAD (a pin of another line)"
    );
}

/// RED BY DESIGN until the one-line commit `DEFAULT_RELEASE = landing head` follows the fast-forward of `release-pin-in-manifest`: the commit named today is the main commit BEFORE the manifest logic exists. That commit removes the `ignore`.
#[test]
#[ignore = "red until DEFAULT_RELEASE is set to the landing head (one-line commit after the ff)"]
fn the_commit_named_by_the_default_release_already_has_the_manifest_logic() {
    history_or_not_run();
    for (path, needle) in [
        ("crates/fs-blueprint/src/check_ci.rs", "ci-release-missing"),
        ("crates/fs-blueprint/src/model.rs", "pub struct Ci"),
        (
            "crates/fs-blueprint/templates/program/windows.yml.tmpl",
            "{{release_pin}}",
        ),
    ] {
        let (ok, text) = git(&["show", &format!("{DEFAULT_RELEASE}:{path}")]).unwrap();
        assert!(
            ok && text.contains(needle),
            "{path} at {DEFAULT_RELEASE} lacks {needle}"
        );
    }
}
