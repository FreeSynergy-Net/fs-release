//! Pattern: Value Object (one finding, immutable; prints as `file:line: rule: word - fix`).

use std::fmt;

/// One toolkit leak in a scanned file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Path relative to the scanned directory, with `/`.
    pub path: String,
    /// 1-based line.
    pub line: usize,
    /// The TOML key the text belongs to (`None` in capnp and txt files); an exception may name it.
    pub key: Option<String>,
    /// Rule id (`T1`, `T2`, `T3`).
    pub rule: &'static str,
    /// The word that was found.
    pub word: String,
    /// What to do about it.
    pub fix: &'static str,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}: {}: {} \u{2013} {}",
            self.path, self.line, self.rule, self.word, self.fix
        )
    }
}
