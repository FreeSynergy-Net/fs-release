//! Pattern: Specification (is this text Rust: the first code line decides).

/// What the first code line of Rust text may start with (items, attributes, crate-root attributes).
const RUST_STARTS: &[&str] = &[
    "use ",
    "fn ",
    "mod ",
    "pub ",
    "pub(",
    "#![",
    "#[",
    "macro_rules!",
    "impl ",
    "impl<",
    "struct ",
    "enum ",
    "const ",
    "static ",
    "extern crate",
    "unsafe ",
    "async fn",
    "trait ",
];

/// True when the text is Rust: the first line that is not blank and not a comment starts like a Rust item or attribute (BOM ignored), or it is a shebang naming cargo or rust-script.
#[must_use]
pub fn looks_like_rust(text: &str) -> bool {
    for line in text.trim_start_matches('\u{feff}').lines() {
        let l = line.trim_start();
        if l.is_empty() || l.starts_with("//") || l.starts_with("/*") || l.starts_with('*') {
            continue;
        }
        if l.starts_with("#!") && !l.starts_with("#![") {
            return l.contains("cargo") || l.contains("rust-script");
        }
        return RUST_STARTS.iter().any(|p| l.starts_with(p));
    }
    false
}
