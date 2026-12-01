//! Pattern: Value object table (what a skeleton version means: the commit SHA the generated CI is pinned to; a new skeleton version is a new row).

/// The facts of one skeleton version.
#[derive(Debug, PartialEq, Eq)]
pub struct Skeleton {
    /// The version as `[program] skeleton` names it.
    pub id: &'static str,
    /// The commit SHA of fs-release the CI callers of the generated program are pinned to.
    pub release_pin: &'static str,
}

/// The commit of fs-release (full 40-digit SHA, never a tag) that holds this generator: the one place the generated CI callers and the `cargo install` of fs-blueprint take it from.
/// It must be a commit that contains the data mode of `check.yml` and reads the `scaffold.toml` syntax of this generator; the drift check of an older commit cannot match the output of this one.
pub const DEFAULT_RELEASE: &str = "6d7cf265e6ed5cc94e529a17d4bec5b60afcb494";

const TABLE: &[Skeleton] = &[Skeleton {
    id: "0.1.0",
    release_pin: DEFAULT_RELEASE,
}];

/// The skeleton of a version, or `None` when there is no such version.
#[must_use]
pub fn of(id: &str) -> Option<&'static Skeleton> {
    TABLE.iter().find(|s| s.id == id)
}

/// True for a full commit SHA: exactly 40 lower case hex digits (a tag, a branch, an abbreviation and upper case are refused).
#[must_use]
pub fn is_release_sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
