//! Pattern: Strategy (how a finding is treated: not looked at, shown, or red).

/// The switch of the gate (`--mode`; the shared `check.yml` passes it as input `neutral`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Nothing is scanned.
    Off,
    /// Findings are printed, the exit code stays 0.
    Warn,
    /// A finding is rc 1.
    Block,
}

impl Mode {
    /// `off`, `warn` or `block`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "off" => Some(Self::Off),
            "warn" => Some(Self::Warn),
            "block" => Some(Self::Block),
            _ => None,
        }
    }
}
