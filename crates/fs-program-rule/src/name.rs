//! Pattern: Specification (the name signal: only programs carry a bare name `fs-<x>`).

/// Name signal: `fs-<x>` whose `<x>` neither starts with one of the `prefixes` nor equals one of the `names` (the naming scheme of 30.11.: only programs are bare).
#[must_use]
pub fn is_bare_program_name(repo: &str, prefixes: &[String], names: &[String]) -> bool {
    let repo = repo.rsplit('/').next().unwrap_or(repo);
    let Some(x) = repo.strip_prefix("fs-") else {
        return false;
    };
    !x.is_empty()
        && !prefixes.iter().any(|p| x.starts_with(p.as_str()))
        && !names.iter().any(|n| n == x)
}
