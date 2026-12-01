//! Pattern: Command (one named write: set `yanked: true` in ONE index line; the receiver is the library `reg-index`, we add the guards and the record).
//!
//! Why: an index line cannot be repaired after it is entered (a version already in the index is never replaced). A version that cargo cannot resolve (for example a dependency on an own
//! crate with `registry = crates.io`) is therefore withdrawn by YANK, and a fixed higher version is entered. Cargo then no longer picks the yanked version for a NEW resolution; every
//! existing `Cargo.lock` that names it stays valid and still downloads the `.crate`. Nothing is deleted: the line stays (only `yanked` changes), the `.crate` stays.
//!
//! The index format has NO field for the reason, so it is written into the commit message (`git log` of the registry is the record) and printed.
//! An already yanked version is RED (exit code 1, clear text, nothing changed); there is no un-yank.
//!
//! The second part is the gate on a finished index line ([`check_line`], `check-index-lines`): no dependency on an own crate through another registry.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, ensure, Context, Result};
use semver::Version;

use crate::guard::index_file;

/// The arguments of `yank`.
#[derive(clap::Args, Clone)]
pub struct YankArgs {
    /// Checkout of the registry repo (git repository with `config.json`).
    #[arg(long)]
    pub registry_dir: PathBuf,
    /// The crate name.
    #[arg(name = "crate")]
    pub krate: String,
    /// The version to withdraw (`0.2.0`).
    pub version: Version,
    /// Why (required): goes into the commit message and the output, not into the index line.
    #[arg(long)]
    pub reason: String,
}

/// Sets `yanked: true` in the line of `crate` `version`, ONE commit (no push), reason in the commit message.
///
/// # Errors
/// Empty reason, crate or version not in the index, version already yanked (nothing changed), git fails.
pub fn yank(a: &YankArgs) -> Result<String> {
    ensure!(
        !a.reason.trim().is_empty(),
        "--reason must say why the version is withdrawn"
    );
    let file = a.registry_dir.join(index_file(&a.krate));
    ensure!(
        file.is_file(),
        "crate `{}` is not in the index ({})",
        a.krate,
        file.display()
    );
    let line = reg_index::list(&a.registry_dir, &a.krate, None)?
        .into_iter()
        .find(|p| p.vers == a.version)
        .with_context(|| format!("version {} of `{}` is not in the index", a.version, a.krate))?;
    if line.yanked {
        bail!(
            "`{}` {} is ALREADY yanked: nothing changed",
            a.krate,
            a.version
        );
    }
    reg_index::yank(&a.registry_dir, &a.krate, &a.version.to_string())?; // sets only `yanked`, one commit
    let msg = format!(
        "Yanking crate `{}:{}`\n\nreason: {}",
        a.krate,
        a.version,
        a.reason.trim()
    );
    let out = Command::new("git")
        .arg("-C")
        .arg(&a.registry_dir)
        .args(["commit", "--amend", "-q", "--no-edit", "-m", &msg])
        .output()
        .context("cannot start git")?;
    ensure!(
        out.status.success(),
        "git commit --amend: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = std::fs::remove_file(a.registry_dir.join(".cargo-index-lock"));
    Ok(format!(
        "{} {} yanked (line and .crate stay; reason in the commit message: {})",
        a.krate,
        a.version,
        a.reason.trim()
    ))
}

/// True when a dependency on an own crate (a name starting with `fs-`, or one that has an index file in this registry) names another registry (`registry` set, not null):
/// cargo then resolves it in the OTHER registry (crates.io) and does not find the own crate there.
fn bad_dep(registry_dir: &Path, d: &reg_index::IndexDependency) -> bool {
    let real = d.package.as_deref().unwrap_or(&d.name);
    let own = real.starts_with("fs-") || registry_dir.join(index_file(real)).is_file();
    own && d.registry.is_some()
}

/// Gate on a finished index line: no dependency on an own crate that points to another registry. Used by `publish` (before the line is committed) and by `check-index-lines`.
///
/// # Errors
/// The first bad dependency, with crate, version and dependency named.
pub fn check_line(registry_dir: &Path, pkg: &reg_index::IndexPackage) -> Result<()> {
    for d in &pkg.deps {
        ensure!(
            !bad_dep(registry_dir, d),
            "index line {} {}: dependency `{}` is an own crate but points to registry {}: cargo cannot resolve it (path dependencies must carry `registry = \"freesynergy\"` and the crate `publish = [\"freesynergy\"]`)",
            pkg.name,
            pkg.vers,
            d.name,
            d.registry.as_ref().map_or(String::new(), ToString::to_string)
        );
    }
    Ok(())
}

/// The arguments of `check-index-lines`.
#[derive(clap::Args, Clone)]
pub struct CheckLinesArgs {
    /// Checkout of the registry repo.
    #[arg(long)]
    pub registry_dir: PathBuf,
    /// Only this crate (default: every crate of the index).
    #[arg(long = "crate")]
    pub krate: Option<String>,
}

/// Reads the index and reports every line that fails [`check_line`]; a yanked line is named as already withdrawn and not counted.
///
/// # Errors
/// At least one live (not yanked) line is bad; the text lists them all.
pub fn check_lines(a: &CheckLinesArgs) -> Result<String> {
    let mut bad = Vec::new();
    let mut known = Vec::new();
    let mut seen = 0usize;
    reg_index::list_all(&a.registry_dir, a.krate.as_deref(), None, |v| {
        for p in v {
            seen += 1;
            if let Err(e) = check_line(&a.registry_dir, &p) {
                if p.yanked {
                    known.push(format!("{} {}", p.name, p.vers));
                } else {
                    bad.push(format!("{e}"));
                }
            }
        }
    })?;
    ensure!(
        bad.is_empty(),
        "{} bad index line(s):\n{}",
        bad.len(),
        bad.join("\n")
    );
    Ok(format!(
        "{seen} line(s) checked, no live line depends on an own crate through another registry{}",
        if known.is_empty() {
            String::new()
        } else {
            format!("; already yanked: {}", known.join(", "))
        }
    ))
}
