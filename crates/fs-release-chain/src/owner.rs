//! Pattern: Specification (the ONE place that names the owner of our repos; every owner comparison of the chain asks it).
//!
//! Security boundary: only the owner `FreeSynergy-Net` counts as "ours". It is never "any owner". The old organisation
//! `FreeSynergy` is dead (name protection only) and is refused like a stranger: a freed or foreign name must never be able to
//! serve a release, a pin or an approval list.

use crate::slug;

/// The owners of our repos: exactly one.
pub const OWNERS: [&str; 1] = ["FreeSynergy-Net"];

/// The name of the release repo (the only repo whose `.fs/preapproved.toml` counts).
pub const RELEASE_REPO: &str = "fs-release";

/// The owner part of a slug (`FreeSynergy-Net` of `FreeSynergy-Net/fs-x`), when the slug is valid.
fn owner_of(s: &str) -> Option<&str> {
    slug::validate(s).ok()?;
    s.split_once('/').map(|(o, _)| o)
}

/// True when the slug is valid and its owner is one of [`OWNERS`] (exact, case sensitive).
#[must_use]
pub fn is_ours(s: &str) -> bool {
    owner_of(s).is_some_and(|o| OWNERS.contains(&o))
}

/// True for the release repo of our owner (`FreeSynergy-Net/fs-release`), nothing else.
#[must_use]
pub fn is_release_repo(s: &str) -> bool {
    is_ours(s) && slug::name(s) == RELEASE_REPO
}

/// True when both slugs are the same repo: identical (any owner: it only equals itself), or both ours with the same name.
#[must_use]
pub fn same_repo(a: &str, b: &str) -> bool {
    a == b || (is_ours(a) && is_ours(b) && slug::name(a) == slug::name(b))
}
