//! Pattern: Strategy – how an approval is proven is one `ApprovalVerifier`; the chain asks every verifier of
//! `verifiers()` and goes on only when all say yes. The one verifier today is `RunnerProof` (no file of ours decides).

mod proof;
mod runner_proof;
pub mod verdict;

pub use proof::{verifiers, verify, ApprovalVerifier, Proof};
pub use runner_proof::{RunnerProof, RUNNER_DIR};
pub use verdict::{Relation, Verdict};
