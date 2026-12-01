//! Pattern: Guard – the owner precondition of the landing commands (only repos of the current organisation).

use super::Frame;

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
