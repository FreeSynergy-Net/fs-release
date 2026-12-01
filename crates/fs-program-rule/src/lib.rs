//! Pattern: Specification (one predicate over a path and, where the name does not decide, the head of the file: "is this file code in a program?"; callers combine the answers).
//!
//! Single source of the rule (CLAUDE.md section 12, no exception counts). Used by `fs-release check-program-code` (the CI gate) and by `fs-blueprint check`
//! (rule `code-in-program`, the local hint). No dependency: the two callers must not drift apart, so neither keeps a copy.

mod content;
mod forbidden;
mod known;
mod name;
#[cfg(test)]
mod tests_rule;

pub use content::looks_like_rust;
pub use forbidden::{forbidden, forbidden_by_path, Forbidden};
pub use known::is_known_data;
pub use name::is_bare_program_name;
