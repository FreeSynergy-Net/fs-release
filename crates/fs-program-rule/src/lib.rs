//! Pattern: Specification (one predicate over a path and, where the name does not decide, the head of the file: "is this file code in a program?"; callers combine the answers).
//!
//! Single source of the rule (CLAUDE.md section 12, no exception counts). Used by `fs-release check-program-code` (the CI gate) and by `fs-blueprint check`
//! (rule `code-in-program`, the local hint). No dependency: the two callers must not drift apart, so neither keeps a copy.

/// Why a file is code in a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forbidden {
    /// A `*.rs` file (also `build.rs`, `tests/`, `examples/`).
    RustSource,
    /// Any `Cargo.toml`: a program is never compiled, so it needs none.
    CargoManifest,
    /// A `Cargo.lock`.
    CargoLock,
    /// Anything below a `.cargo/` folder.
    CargoConfig,
    /// `rust-toolchain` or `rust-toolchain.toml`.
    Toolchain,
    /// Rust text under another file name (first line that is no comment starts like Rust, or a cargo / rust-script shebang).
    RustContent,
}

impl Forbidden {
    /// Short reason for the output line.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::RustSource => "Rust source file",
            Self::CargoManifest => "Cargo.toml (a program is never compiled)",
            Self::CargoLock => "Cargo.lock (a program is never compiled)",
            Self::CargoConfig => ".cargo/ configuration (a program is never compiled)",
            Self::Toolchain => "rust-toolchain file (a program is never compiled)",
            Self::RustContent => "Rust code under another file name",
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Decides by the path alone (no content needed).
#[must_use]
pub fn forbidden_by_path(path: &str) -> Option<Forbidden> {
    let name = file_name(path);
    if path.split('/').any(|c| c == ".cargo") {
        return Some(Forbidden::CargoConfig);
    }
    match name {
        "Cargo.toml" => return Some(Forbidden::CargoManifest),
        "Cargo.lock" => return Some(Forbidden::CargoLock),
        "rust-toolchain" | "rust-toolchain.toml" => return Some(Forbidden::Toolchain),
        _ => {}
    }
    if name.starts_with("rust-toolchain") {
        return Some(Forbidden::Toolchain);
    }
    if std::path::Path::new(name)
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("rs"))
    {
        return Some(Forbidden::RustSource);
    }
    None
}

/// True when the text is Rust: the first line that is not blank and not a comment starts with `use `, `fn `, `mod ` or `pub `, or it is a shebang naming cargo or rust-script.
#[must_use]
pub fn looks_like_rust(text: &str) -> bool {
    for line in text.lines() {
        let l = line.trim_start();
        if l.is_empty() || l.starts_with("//") || l.starts_with("/*") || l.starts_with('*') {
            continue;
        }
        if l.starts_with("#!") {
            return !l.starts_with("#![") && (l.contains("cargo") || l.contains("rust-script"));
        }
        return ["use ", "fn ", "mod ", "pub "]
            .iter()
            .any(|p| l.starts_with(p));
    }
    false
}

/// The whole rule: by path first, then (when a `head` of the file is given) by content.
#[must_use]
pub fn forbidden(path: &str, head: Option<&str>) -> Option<Forbidden> {
    forbidden_by_path(path).or_else(|| {
        head.filter(|h| looks_like_rust(h))
            .map(|_| Forbidden::RustContent)
    })
}

/// A file a data package may hold (the list of the specification); everything else is only a warning (`file-unknown`), never code.
#[must_use]
pub fn is_known_data(path: &str) -> bool {
    let name = file_name(path);
    let top = path.split('/').next().unwrap_or("");
    let nested = path.contains('/');
    if !nested {
        return name == "scaffold.toml"
            || name.starts_with("README")
            || name.starts_with("CHANGELOG")
            || name.starts_with("LICENSE")
            || name.starts_with("LICENCE")
            || name.starts_with("NOTICE")
            || matches!(name, ".gitignore" | ".gitattributes" | "CODEOWNERS");
    }
    match top {
        "forms" => name.ends_with(".toml"),
        "schema" => name.ends_with(".capnp") || name.ends_with(".sql"),
        "texts" => name.ends_with(".mf2"),
        ".github" => path.starts_with(".github/workflows/"),
        "icons" | "sample-data" | "packaging" | "docs" => true,
        _ => false,
    }
}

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
