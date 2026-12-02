//! Pattern: Builder (turns a checked blueprint folder, or the definition of `freesynergy-release`, into an `RpmSpec` (`replaces` of the manifest becomes `Obsoletes`, Adapter manifest to rpm relation); the file format is the adapter's job).
//!
//! ADR 0094 table (b): a program is a noarch package `fs-<name>` with its data below `/usr/share/freesynergy/programs/<name>/`, a `.desktop` entry
//! (`Exec=fs-starter --program <name>`), and `Requires` taken from the blueprint (`fs-starter`, `freesynergy-filesystem`, and `fs-module-<x> >= version` per `[[module]]` of kind standard or toolkit; a component needs no package) and the two licence files below `/usr/share/licenses/fs-<name>/`.

use crate::emit::slot::pascal;
use crate::kit::Kind;
use crate::model::Blueprint;
use crate::package_module::{dir, read_plain, FORM_SOURCE};
use crate::rpm_spec::{Obsolete, Req, RpmSpec, SpecFile};
use std::path::Path;

pub use crate::package_module::{
    filesystem_spec, module_package, module_spec, ModuleInput, FILESYSTEM, MODULES_LIBEXEC,
    MODULES_SHARE,
};
pub use crate::release_args::{check_fingerprint, checked_key, checked_pages_url};

/// Where the data of programs lives on the target system.
pub const PROGRAMS_DIR: &str = "/usr/share/freesynergy/programs";
/// The default licence of the project (`workspace.package.license`).
pub const LICENSE: &str = "MIT OR Apache-2.0";
/// The address of the data repo that serves the dnf source (decision 2026-11-23: FreeSynergy-Net/Repository).
pub const REPOSITORY_URL: &str = "https://github.com/FreeSynergy-Net/Repository";
/// The Pages address of that repo. NOT KNOWN YET (Pages is switched on in order 4): a placeholder, `release_spec` refuses to build with it.
pub const PAGES_URL: &str = "PAGES-URL-NOT-SET";
/// The place of the public key on the target system.
pub const KEY_PATH: &str = "/etc/pki/rpm-gpg/RPM-GPG-KEY-freesynergy";
/// The place of the dnf source on the target system.
pub const REPO_FILE: &str = "/etc/yum.repos.d/freesynergy.repo";

/// The first `fs-starter` that knows `--program NAME` (v0.0.5; v0.0.4 takes the bare word for a path). The `.desktop` entry needs it, so `Requires` never goes below it.
pub(crate) const STARTER_WITH_PROGRAM: &str = "0.0.5";

/// The numbers of a version `x.y.z` (compared part by part, never as text: 0.0.10 > 0.0.9); `None` when it is no such version.
pub(crate) fn version_nums(v: &str) -> Option<Vec<u64>> {
    v.split('.').map(|p| p.parse().ok()).collect()
}

/// The version `fs-starter` must have at least: the highest of [`STARTER_WITH_PROGRAM`], `starter_min` of the manifest (`[program]`) and the option `--starter-min` (the option can only raise it, never lower what the manifest says).
fn starter_floor(manifest: Option<&str>, asked: Option<&str>) -> Result<String, String> {
    let mut best = STARTER_WITH_PROGRAM.to_string();
    for (what, v) in [
        ("starter_min of the manifest", manifest),
        ("--starter-min", asked),
    ] {
        let Some(v) = v else { continue };
        let (Some(a), Some(b)) = (version_nums(v), version_nums(&best)) else {
            return Err(format!("{what} {v:?} is no version x.y.z"));
        };
        if a > b {
            best = v.to_string();
        }
    }
    Ok(best)
}

/// A program name that is safe as a file name and as a package name.
pub(crate) fn valid_name(n: &str) -> bool {
    n.split('-').all(|p| {
        !p.is_empty()
            && p.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

pub(crate) fn tree(from: &Path, to: &str, out: &mut Vec<SpecFile>) -> Result<(), String> {
    let mut list: Vec<_> = std::fs::read_dir(from)
        .map_err(|e| format!("{}: {e}", from.display()))?
        .flatten()
        .collect();
    list.sort_by_key(std::fs::DirEntry::file_name);
    for e in list {
        let meta = std::fs::symlink_metadata(e.path()).map_err(|x| x.to_string())?;
        let name = e.file_name().to_string_lossy().into_owned();
        let dest = format!("{to}/{name}");
        if meta.file_type().is_symlink() {
            return Err(format!("{}: a link is not packaged", e.path().display()));
        } else if meta.is_dir() {
            out.push(SpecFile {
                dest: dest.clone(),
                bytes: None,
                mode: 0o755,
                config: false,
            });
            tree(&e.path(), &dest, out)?;
        } else {
            let bytes = std::fs::read(e.path()).map_err(|x| x.to_string())?;
            out.push(SpecFile {
                dest,
                bytes: Some(bytes),
                mode: 0o644,
                config: false,
            });
        }
    }
    Ok(())
}

/// The licence files a program carries (as the module package does, `/usr/share/licenses/<package>/`).
const LICENSE_FILES: [&str; 2] = ["LICENSE-MIT", "LICENSE-APACHE"];

/// Rule (Pattern: Specification, one predicate): only a module of kind `standard` or `toolkit` is a package of its own and a `Requires`; a `component` is display-only data of the host and fs-starter (no package `fs-module-<component>` exists).
#[must_use]
pub fn needs_package(kind: &str) -> bool {
    matches!(Kind::parse(kind), Some(Kind::Standard | Kind::Toolkit))
}

/// The `Requires` (and the weak `Recommends` of the recommended frontend) of the program package.
fn program_requires(bp: &Blueprint, starter_min: Option<&str>) -> Result<Vec<Req>, String> {
    let p = &bp.program;
    let mut requires = vec![
        Req {
            name: "fs-starter".into(),
            at_least: Some(starter_floor(p.starter_min.as_deref(), starter_min)?),
            ..Req::default()
        },
        Req {
            name: FILESYSTEM.into(),
            at_least: None,
            ..Req::default()
        },
    ];
    for m in bp.module.iter().filter(|m| needs_package(&m.kind)) {
        requires.push(Req {
            name: module_package(&m.name)?,
            at_least: Some(m.version.clone()),
            ..Req::default()
        });
    }
    if let Some(name) = crate::package_frontend::recommended_package(bp) {
        // a weak dependency: dnf takes the frontend along, the person may leave it out (`--setopt=install_weak_deps=False`)
        requires.push(Req {
            name,
            at_least: Some(p.version.clone()),
            kind: crate::rpm_spec::ReqKind::Recommends,
        });
    }
    Ok(requires)
}

/// The package `fs-<name>` of a blueprint folder (`scaffold.toml`, `forms/`, `LICENSE-MIT`, `LICENSE-APACHE`). The lowest `fs-starter` version is the highest of [`STARTER_WITH_PROGRAM`], `[program] starter_min` and `starter_min` (the option), which can only raise it.
///
/// # Errors
/// A text when the name is unsafe, a file cannot be read, a licence file is missing or a link is in the folder.
pub fn program_spec(
    bp: &Blueprint,
    folder: &Path,
    starter_min: Option<&str>,
    release: &str,
) -> Result<RpmSpec, String> {
    let p = &bp.program;
    if !valid_name(&p.name) {
        return Err(format!(
            "the program name {:?} is not usable as a package name",
            p.name
        ));
    }
    let base = format!("{PROGRAMS_DIR}/{}", p.name);
    let file = |dest: String, bytes: Vec<u8>, mode| SpecFile {
        dest,
        bytes: Some(bytes),
        mode,
        config: false,
    };
    let scaffold = std::fs::read(folder.join("scaffold.toml")).map_err(|e| e.to_string())?;
    let mut files = vec![
        SpecFile {
            dest: base.clone(),
            bytes: None,
            mode: 0o755,
            config: false,
        },
        file(format!("{base}/scaffold.toml"), scaffold, 0o644),
    ];
    if folder.join("forms").is_dir() {
        files.push(SpecFile {
            dest: format!("{base}/forms"),
            bytes: None,
            mode: 0o755,
            config: false,
        });
        tree(&folder.join("forms"), &format!("{base}/forms"), &mut files)?;
        // N3 (card in FEATURES-OFFEN): once the starter looks into the frontend package, `[[frontend]]` layouts leave this package (files.retain). Until then the layout is in BOTH packages (paths differ: programs/<p>/forms/.. and frontends/<p>/forms/.., no conflict).
    }
    // the declaration of the settings (Pflicht, an empty list is valid) and the words of the program: the same relative paths as in a module package
    let settings =
        crate::package_settings::checked(folder, crate::package_settings::Art::Program, &p.name)?;
    files.push(dir(&format!("{base}/catalog")));
    // the place of the file is asked of fs-settings (`CatalogPlace`), not kept in a second table here
    let owner = fs_settings::Owner::new(fs_settings::OwnerKind::Program, &p.name)
        .map_err(|_| format!("the program name {:?} is no owner name", p.name))?;
    let dest = fs_settings::CatalogPlace::of(fs_settings::OwnerKind::Program)
        .installed(&owner)
        .ok_or("no install place for a program")?;
    files.push(file(dest, settings, 0o644));
    crate::package_texts::pack_texts(folder, &base, &mut files)?;
    let lic = format!("/usr/share/licenses/fs-{}", p.name);
    files.push(dir(&lic));
    for l in LICENSE_FILES {
        files.push(file(
            format!("{lic}/{l}"),
            read_plain(&folder.join(l))?,
            0o644,
        ));
    }
    let app = format!(
        "/usr/share/applications/net.freesynergy.{}.desktop",
        pascal(&p.name)
    );
    let entry = crate::emit::files::desktop_entry(bp).map_err(|e| e.to_string())?;
    files.push(file(app, entry.into_bytes(), 0o644));
    let requires = program_requires(bp, starter_min)?;
    let text = |t: &Option<String>| {
        t.as_deref()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    Ok(RpmSpec {
        name: format!("fs-{}", p.name),
        arch: "noarch".into(),
        version: p.version.clone(),
        release: release.into(),
        license: LICENSE.into(),
        summary: text(&p.summary.en),
        description: text(&p.description.en),
        url: Some(REPOSITORY_URL.into()),
        files,
        requires,
        provides: match bp.contract.form_source_level {
            None => Vec::new(),
            Some(0) => return Err("contract.form_source_level must be a whole number >= 1".into()),
            Some(l) => vec![(FORM_SOURCE.into(), l.to_string())],
        },
        obsoletes: obsoletes(p),
        source_date: None,
    })
}

/// `replaces` of the manifest as the relation of the package (the RPM writes `Obsoletes`, the MSI the Upgrade table).
fn obsoletes(p: &crate::model::Program) -> Vec<Obsolete> {
    p.replaces
        .iter()
        .map(|r| Obsolete {
            name: r.id.clone(),
            below: r.below.clone(),
            kind: r.kind.clone(),
        })
        .collect()
}

/// The dnf source: ONE section `[freesynergy]`, on (decision 9f, 2026-11-23: one channel, it holds pre-releases too; no nightly section, no `enabled=0`). Packages and the repo data are checked (`gpgcheck`, `repo_gpgcheck`).
#[must_use]
pub fn repo_file(pages: &str) -> String {
    format!(
        "[freesynergy]\nname=FreeSynergy\nbaseurl={pages}/rpm/stable\nenabled=1\ngpgcheck=1\nrepo_gpgcheck=1\ngpgkey=file://{KEY_PATH}\n"
    )
}

/// The package `freesynergy-release`: the dnf source and the PUBLIC key. Its version follows the fs-blueprint version; when the key or the URL changes, `--pkg-version` MUST be raised (else dnf sees no update).
///
/// # Errors
/// A text when `pages` is refused (see `checked_pages_url`), or `key` is not an armored public key with the expected fingerprint (a secret key must never end up in a package).
pub fn release_spec(
    pages: &str,
    key: &[u8],
    fingerprint: &str,
    version: &str,
    release: &str,
) -> Result<RpmSpec, String> {
    let pages = checked_pages_url(pages)?;
    let pages = pages.as_str();
    let key = checked_key(key, fingerprint)?;
    let cfg = |dest: &str, bytes: Vec<u8>| SpecFile {
        dest: dest.into(),
        bytes: Some(bytes),
        mode: 0o644,
        config: true,
    };
    Ok(RpmSpec {
        name: "freesynergy-release".into(),
        arch: "noarch".into(),
        version: version.into(),
        release: release.into(),
        license: LICENSE.into(),
        summary: "FreeSynergy package source and signing key".into(),
        description: "The package source of FreeSynergy (one channel; it holds pre-releases too).\nAnd the public key that signs the packages and the repo data.".into(),
        url: Some(REPOSITORY_URL.into()),
        files: vec![
            cfg(REPO_FILE, repo_file(pages).into_bytes()),
            SpecFile { dest: KEY_PATH.into(), bytes: Some(key), mode: 0o644, config: false },
        ],
        requires: Vec::new(),
        provides: Vec::new(),
        obsoletes: Vec::new(),
        source_date: None,
    })
}
