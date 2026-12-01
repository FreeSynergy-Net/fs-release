//! Pattern: Specification (types of the gate `program-code`: one finding per forbidden file, the counts the list is held against).

use fs_program_rule::Forbidden;

/// How a finding counts: `Red` makes rc 1, `Warn` is only printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Red,
    Warn,
    /// The scan could not read something: never green (rc 2).
    Error,
}

/// One finding: the file (relative to the checkout) and the reason.
#[derive(Clone, Debug)]
pub struct Finding {
    pub level: Level,
    pub file: String,
    pub message: String,
}

impl Finding {
    pub(crate) fn red(file: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level: Level::Red,
            file: file.into(),
            message: message.into(),
        }
    }

    pub(crate) fn error(file: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level: Level::Error,
            file: file.into(),
            message: message.into(),
        }
    }

    pub(crate) fn warn(file: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            level: Level::Warn,
            file: file.into(),
            message: message.into(),
        }
    }
}

/// What the scan counted: the forbidden files (with the reason) and the lines of them, and the files that are neither known data nor code.
#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub forbidden: Vec<(String, Forbidden)>,
    pub lines: u64,
    pub unknown: Vec<String>,
    /// Paths the scan could not read (an unreadable folder or file is no green).
    pub unreadable: Vec<String>,
}

impl Counts {
    /// Number of forbidden files.
    #[must_use]
    pub fn files(&self) -> u64 {
        self.forbidden.len() as u64
    }
}

/// Why the repo counts as a program (any one is enough, so deleting one mark does not help).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signal {
    /// `scaffold.toml` with a table `[program]` (or a `scaffold.toml` that cannot be read: fail closed).
    Scaffold,
    /// The repository id is in the list.
    Listed,
    /// `fs-<x>` without a prefix or name of the naming scheme.
    BareName,
}

impl Signal {
    /// Name in the output.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Scaffold => "scaffold.toml [program]",
            Self::Listed => "listed in program-code-legacy.toml",
            Self::BareName => "bare name fs-<x> without a prefix of the naming scheme",
        }
    }
}
