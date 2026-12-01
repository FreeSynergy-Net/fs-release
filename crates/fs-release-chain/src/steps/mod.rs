//! Pattern: Strategy (one type per command behind the `Step` trait; the registry hands them out in chain order).

use crate::ctx::Ctx;
use crate::ledger::Ledger;
use crate::meta::Meta;
use crate::outcome::StepResult;

mod all_green;
mod catalog;
mod ci;
mod first_tag;
mod head_ff;
mod identity;
mod local;
mod proof;
mod publish;
mod version;

pub use all_green::{AllGreen, AllGreenMain};
pub use catalog::{Bump, Check, Sign, PROJECT_KEY_FPR};
pub use ci::{Release, WaitCi};
pub use first_tag::FirstTag;
pub use head_ff::HeadFf;
pub use identity::Identity;
pub use local::{Approval, Gates, Report};
pub use proof::LsRemoteProof;
pub use publish::{MergeFf, Push, Tag};
pub use version::Version;

/// What a command sees: the run context, the log, and the commit the branch head is at right now.
pub struct Frame<'a> {
    pub ctx: &'a Ctx<'a>,
    pub ledger: &'a Ledger,
    pub head: &'a str,
}

/// One command of the chain. Every command is idempotent: it first checks whether its result already exists and then
/// reports it as done without doing it a second time.
pub trait Step {
    /// Fixed facts: name, risk, reach, preview sentence, undo.
    fn meta(&self) -> Meta;

    /// Does the work or finds it done.
    ///
    /// # Errors
    /// A [`Stop`](crate::outcome::Stop): halt (somebody else has to act) or red (a check failed).
    fn run(&self, f: &Frame) -> StepResult;
}

/// The landing commands accept only repos of the current organisation (the dead one is refused like a stranger).
///
/// # Errors
/// [`Stop::Red`](crate::outcome::Stop::Red) when the slug of the run is not `FreeSynergy-Net/<name>`.
pub fn require_current_org(f: &Frame) -> Result<(), crate::outcome::Stop> {
    let slug = &f.ctx.target.slug;
    if crate::owner::is_current_org(slug) {
        Ok(())
    } else {
        Err(crate::outcome::Stop::red(format!(
            "{slug} is not a repo of {} (owner check)",
            crate::owner::CURRENT_ORG
        )))
    }
}
