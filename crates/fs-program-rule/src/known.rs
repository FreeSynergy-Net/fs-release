//! Pattern: Specification (the files a data package may hold; the rest is only a warning).

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// True when the file name ends in `.<ext>`, any case.
fn has_ext(name: &str, ext: &str) -> bool {
    std::path::Path::new(name)
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case(ext))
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
        "forms" => has_ext(name, "toml"),
        "schema" => has_ext(name, "capnp") || has_ext(name, "sql"),
        "texts" => has_ext(name, "mf2"),
        ".github" => path.starts_with(".github/workflows/"),
        "icons" | "sample-data" | "packaging" | "docs" => true,
        _ => false,
    }
}
