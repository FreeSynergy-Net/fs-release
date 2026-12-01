//! Pattern: Specification (why a file is code: the reasons and the predicate by path, then by content).

use crate::content::looks_like_rust;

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
    /// `.gitmodules`: a submodule would hold code that no checkout of the gate sees.
    Submodules,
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
            Self::Submodules => ".gitmodules (a submodule hides code from the checkout)",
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
        ".gitmodules" => return Some(Forbidden::Submodules),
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

/// The whole rule: by path first, then (when a `head` of the file is given) by content.
#[must_use]
pub fn forbidden(path: &str, head: Option<&str>) -> Option<Forbidden> {
    forbidden_by_path(path).or_else(|| {
        head.filter(|h| looks_like_rust(h))
            .map(|_| Forbidden::RustContent)
    })
}
