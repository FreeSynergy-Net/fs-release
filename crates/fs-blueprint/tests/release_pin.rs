//! The generated CI is pinned to ONE full commit SHA of fs-release (a tag of the old kind had no data mode and could not read the newer `scaffold.toml`).
use fs_blueprint::emit::skeleton::{of, DEFAULT_RELEASE};

#[test]
fn the_release_pin_is_a_full_commit_sha_and_no_tag() {
    assert_eq!(DEFAULT_RELEASE.len(), 40, "{DEFAULT_RELEASE}");
    assert!(
        DEFAULT_RELEASE
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{DEFAULT_RELEASE}"
    );
}

#[test]
fn the_skeleton_table_hands_out_that_one_pin() {
    assert_eq!(of("0.1.0").map(|s| s.release_pin), Some(DEFAULT_RELEASE));
}

#[test]
fn there_is_no_pin_for_a_building_block_nobody_uses() {
    // B5: the pin of fs-rpc was dead (no template used it): the slot is gone, so a template that names it is refused
    assert!(fs_blueprint::emit::slot::Slot::parse("pin_rpc").is_none());
}
