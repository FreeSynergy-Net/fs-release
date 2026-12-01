//! Pattern: Specification (`[ci] release` of the manifest is mandatory and a full commit SHA; one rule, one place).

use crate::error::Coded;
use crate::model::Blueprint;
use crate::sink::Sink;

/// `[ci] release` is mandatory (`ci-release-missing`) and is a full commit SHA: exactly 40 lower case hex digits (`ci-release-invalid`).
pub fn ci(s: &mut Sink, bp: &Blueprint) {
    match &bp.ci {
        None => s.err(
            Coded::new("ci-release-missing")
                .with("release", crate::emit::skeleton::DEFAULT_RELEASE),
        ),
        Some(c) if !crate::emit::skeleton::is_release_sha(&c.release) => {
            s.err(Coded::new("ci-release-invalid").with("found", c.release.as_str()));
        }
        Some(_) => {}
    }
}
