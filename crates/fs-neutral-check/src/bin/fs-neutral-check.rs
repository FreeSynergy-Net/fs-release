//! Pattern: Facade (command line of the small binary the CI installs: `fs-neutral-check [DIR] [--mode off|warn|block]`, same output and codes as `fs-release check-neutral`).

use std::path::PathBuf;
use std::process::ExitCode;

use fs_neutral_check::{cli, Mode};

fn main() -> ExitCode {
    let mut dir = PathBuf::from(".");
    let mut mode = "block".to_string();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--mode" {
            mode = args.next().unwrap_or_default();
        } else {
            dir = PathBuf::from(a);
        }
    }
    let Some(mode) = Mode::parse(&mode) else {
        eprintln!("fs-neutral-check: --mode {mode}: use off, warn or block");
        return ExitCode::from(2);
    };
    ExitCode::from(u8::try_from(cli::run(&dir, mode)).unwrap_or(2))
}
