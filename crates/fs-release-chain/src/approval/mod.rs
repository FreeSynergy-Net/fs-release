//! Pattern: Strategy – how an approval is proven is one `ApprovalVerifier`; the chain asks every verifier of
//! `verifiers()` and goes on only when all say yes. The one verifier today is `RunnerProof` (no file of ours decides).

use crate::ctx::Ctx;
use crate::outcome::Stop;

mod runner_proof;
pub mod verdict;

pub use runner_proof::{RunnerProof, RUNNER_DIR};
pub use verdict::{Relation, Verdict};

/// What a proven approval says: the commit the review named, the runner run that reviewed it, and whether that commit
/// is only tree-equal to the head (a rebuilt commit with identical content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    /// The commit named in the first line of the verdict (`JA am <sha>`).
    pub approved: String,
    pub run_id: String,
    /// True when `approved` is not the head but has exactly the same tree.
    pub tree_equal: bool,
}

impl Proof {
    /// The line printed in the evidence block when the approval is for another commit with the same tree.
    #[must_use]
    pub fn tree_equal_line(&self, head: &str) -> Option<String> {
        self.tree_equal
            .then(|| format!("tree-equal: {} \u{2261} {head}", self.approved))
    }
}

/// One way to tell that an approval is real.
pub trait ApprovalVerifier {
    /// # Errors
    /// [`Stop::Halt`] when something is missing that somebody has to supply, [`Stop::Red`] when the proof is wrong.
    fn check(&self, ctx: &Ctx, head: &str) -> Result<Proof, Stop>;
}

/// The verifiers every approval has to pass, in order. A signature check is another entry here, nothing else changes.
#[must_use]
pub fn verifiers() -> Vec<Box<dyn ApprovalVerifier>> {
    vec![Box::new(RunnerProof)]
}

/// Checks the approval of `head` with every verifier; the proof of the first one is returned.
///
/// # Errors
/// What the first failing verifier says.
pub fn verify(ctx: &Ctx, head: &str) -> Result<Proof, Stop> {
    let mut first = None;
    for v in verifiers() {
        let p = v.check(ctx, head)?;
        first.get_or_insert(p);
    }
    first.ok_or_else(|| Stop::red("no approval verifier configured"))
}
