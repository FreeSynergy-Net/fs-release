//! Pattern: Value object table (what a skeleton version means: the commit SHA the generated CI is pinned to; a new skeleton version is a new row).

/// The facts of one skeleton version.
#[derive(Debug, PartialEq, Eq)]
pub struct Skeleton {
    /// The version as `[program] skeleton` names it.
    pub id: &'static str,
}

/// The START VALUE of `[ci] release` for `fs-blueprint new` (a full commit SHA of fs-release, never a tag): `new` writes it into the manifest copy it makes, so it always stands in the repo. Nothing else reads it: a manifest without `[ci] release` is an error (`ci-release-missing`), the generator has no silent default.
pub const DEFAULT_RELEASE: &str = "6d7cf265e6ed5cc94e529a17d4bec5b60afcb494";

const TABLE: &[Skeleton] = &[Skeleton { id: "0.1.0" }];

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
