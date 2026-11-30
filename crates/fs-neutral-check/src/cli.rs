//! Pattern: Facade (one run of the gate: scan, print, exit code; the same code behind `fs-release check-neutral` and the small `fs-neutral-check` binary the CI installs).

use std::path::Path;

use crate::{scan, Mode};

/// Scans `dir`, prints the findings, warnings and errors and returns the exit code (see [`crate::Report::code`]).
#[must_use]
pub fn run(dir: &Path, mode: Mode) -> i32 {
    if mode == Mode::Off {
        println!("check-neutral: off");
        return 0;
    }
    let report = scan(dir);
    for f in &report.findings {
        println!("{f}");
    }
    for w in &report.warnings {
        println!("WARNING {w}");
    }
    for e in &report.errors {
        println!("ERROR {e}");
    }
    if report.findings.is_empty() && report.errors.is_empty() {
        println!("GREEN check-neutral: no toolkit in contracts and data");
    } else if mode == Mode::Warn {
        println!(
            "WARN check-neutral: {} finding(s), mode warn",
            report.findings.len()
        );
    }
    report.code(mode)
}
