//! The start value of `[ci] release` (what `new` writes into the manifest copy) is a full commit SHA and no tag; a manifest without the value is refused.
mod support;
use fs_blueprint::emit::skeleton::{is_release_sha, DEFAULT_RELEASE};
use fs_blueprint::{check_source, FileCatalog, Rules};
use support::FakeView;

const PROBE: &str = include_str!("data/probe/scaffold.toml");

#[test]
fn the_start_value_is_a_full_commit_sha_and_no_tag() {
    assert!(is_release_sha(DEFAULT_RELEASE), "{DEFAULT_RELEASE}");
}

#[test]
fn a_manifest_without_the_release_is_refused_with_the_command_that_writes_it() {
    let without = PROBE.replacen(&format!("[ci]\nrelease = \"{DEFAULT_RELEASE}\"\n"), "", 1);
    assert!(!without.contains("[ci]"));
    let r = check_source(
        &without,
        &FileCatalog::builtin(),
        &FakeView::standard().with_talk(),
        &Rules::projekt(),
    );
    assert!(
        r.errors
            .iter()
            .any(|e| e.to_string().starts_with("ci-release-missing")),
        "{:?}",
        r.errors
    );
    // the message names the finished command, word for word
    let text = fs_blueprint::messages::render(
        &fs_blueprint::Coded::new("ci-release-missing").with("release", DEFAULT_RELEASE),
        "en",
    )
    .unwrap();
    assert!(
        text.contains(&format!("scripts/set-ci-release {DEFAULT_RELEASE} .")),
        "{text}"
    );
}

#[test]
fn there_is_no_pin_for_a_building_block_nobody_uses() {
    // B5: the pin of fs-rpc was dead (no template used it): the slot is gone, so a template that names it is refused
    assert!(fs_blueprint::emit::slot::Slot::parse("pin_rpc").is_none());
}

/// The guard in the generator itself (not only the check before it): the values of the slots cannot be made without `[ci] release`.
#[test]
fn the_slot_values_cannot_be_made_without_the_release() {
    let without = PROBE.replacen(&format!("[ci]\nrelease = \"{DEFAULT_RELEASE}\"\n"), "", 1);
    let bp = fs_blueprint::Blueprint::from_toml(&without).unwrap();
    let err = fs_blueprint::emit::slot::Values::of(&bp).expect_err("no release, no values");
    assert!(err.to_string().starts_with("ci-release-missing"), "{err}");
}
