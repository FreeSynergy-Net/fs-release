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
    /// A script or source file of another language (py, sh, js, ts, c, cpp, h, go, wasm ...): a program holds data, not code.
    CodeFile,
    /// A binary (ELF, PE, Mach-O, wasm magic bytes) under any name.
    Binary,
    /// A file with an execute bit.
    Executable,
    /// A `.toml` with a `[package]` or `[workspace]` table (Cargo under another name).
    CargoTable,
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
            Self::CodeFile => "source file or script of a programming language",
            Self::Binary => "binary file (executable magic bytes)",
            Self::Executable => "executable file (execute bit set)",
            Self::CargoTable => "toml with [package] or [workspace] (Cargo under another name)",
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
    if std::path::Path::new(name)
        .extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| CODE_EXTENSIONS.iter().any(|c| x.eq_ignore_ascii_case(c)))
    {
        return Some(Forbidden::CodeFile);
    }
    None
}

/// The whole rule: by path first, then (when a `head` of the file is given) by content.
#[must_use]
pub fn forbidden(path: &str, head: Option<&str>) -> Option<Forbidden> {
    forbidden_by_path(path).or_else(|| {
        let h = head?;
        if looks_like_rust(h) {
            Some(Forbidden::RustContent)
        } else if has_shebang(h) {
            Some(Forbidden::CodeFile)
        } else {
            None
        }
    })
}

/// A first line `#!` that is not the inner attribute `#![`: a script of some interpreter, whatever the file is called and wherever it lies.
fn has_shebang(text: &str) -> bool {
    let t = text.trim_start_matches('\u{feff}');
    t.starts_with("#!") && !t.starts_with("#![")
}

/// Extensions of programming languages and scripts (besides `rs`, which is `RustSource`): code under a name that says so.
const CODE_EXTENSIONS: &[&str] = &[
    "py", "pyw", "sh", "bash", "zsh", "ps1", "bat", "cmd", "js", "mjs", "cjs", "ts", "tsx", "jsx",
    "c", "cc", "cpp", "cxx", "h", "hpp", "go", "wasm", "rb", "pl", "php",
];

/// Decides by the first bytes of a file: executable magic (ELF, PE `MZ`, Mach-O, wasm).
#[must_use]
pub fn forbidden_by_bytes(head: &[u8]) -> Option<Forbidden> {
    const MAGIC: &[&[u8]] = &[
        b"\x7fELF",
        b"MZ",
        b"\0asm",
        &[0xfe, 0xed, 0xfa, 0xce],
        &[0xfe, 0xed, 0xfa, 0xcf],
        &[0xce, 0xfa, 0xed, 0xfe],
        &[0xcf, 0xfa, 0xed, 0xfe],
    ];
    // the two letters `MZ` open a PE file, but also a text: only with a NUL byte in the first 64 bytes is it binary
    let binary = head.iter().take(64).any(|b| *b == 0);
    MAGIC
        .iter()
        .any(|m| head.starts_with(m) && (*m != b"MZ" || binary))
        .then_some(Forbidden::Binary)
}
