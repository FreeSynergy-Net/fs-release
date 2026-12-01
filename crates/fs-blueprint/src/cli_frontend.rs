//! Pattern: Template method (the shared first half of `package rpm` and `package frontend`: read the blueprint, check it, hand back blueprint and folder).

use crate::cli::{print, read_catalog, Options};
use crate::emit::generate::planned_paths;
use crate::kit::KitCatalog;
use crate::model::Blueprint;
use crate::repo_fs::FsRepo;
use crate::verified::verify;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The checked blueprint and its folder; `Err(1)` (findings already printed) when the blueprint is refused.
///
/// # Errors
/// A text when the words are wrong or the file cannot be read.
pub(crate) fn load(
    o: &Options,
    kind: &str,
    out: &mut dyn Write,
) -> Result<Result<(Blueprint, PathBuf), i32>, String> {
    let [file] = o.positional.as_slice() else {
        return Err(format!(
            "package {kind} needs the blueprint: fs-blueprint package {kind} BAUPLAN [--out DIR]"
        ));
    };
    let catalog = read_catalog(o.catalog.as_ref())?;
    let file = Path::new(file);
    let text = std::fs::read_to_string(file)
        .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let folder = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let bp = match Blueprint::from_toml(&text) {
        Ok(bp) => bp,
        Err(code) => {
            print(
                &crate::error::Report {
                    errors: vec![code],
                    warnings: Vec::new(),
                },
                o.lang,
                out,
            );
            return Ok(Err(1));
        }
    };
    let repo = FsRepo::new(
        folder,
        planned_paths(&bp, &catalog as &dyn KitCatalog),
        o.talks.clone(),
    );
    if let Err(report) = verify(&bp, &catalog, &repo, &o.rules) {
        print(&report, o.lang, out);
        return Ok(Err(1));
    }
    Ok(Ok((bp, folder.to_path_buf())))
}
