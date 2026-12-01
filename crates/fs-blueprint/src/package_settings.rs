//! Pattern: Specification (one predicate for a package folder: has it a valid `catalog/settings.toml` of its own owner; the reader is fs-settings, the packager asks, never parses by hand).
//!
//! Every program and every module package carries `catalog/settings.toml` (an empty list is valid), the same relative path in all of them (the cut E0/S2a).
//! A package without it is no package; the old `catalog/settings.json` of a module is refused with its own code.

use crate::check_settings::PATH;
use crate::package_module::read_plain;
use fs_settings::{CatalogFile, ChoiceSource, Owner, OwnerKind};
use std::path::Path;

/// Settings of a module are named by the module (`module.<name>`), those of a program by the program (`program.<name>`).
#[derive(Clone, Copy)]
pub(crate) enum Art {
    Program,
    Module,
}

/// The tool does not know the sources of `enum-from`: the check is about the shape.
struct NoNames;

impl ChoiceSource for NoNames {
    fn choices(&self, _: &str) -> Option<Vec<String>> {
        Some(Vec::new())
    }
}

/// The bytes of `catalog/settings.toml` of `folder`, after the reader of fs-settings accepted them and every entry names `owner` (`<art>.<name>`).
///
/// # Errors
/// A text with the code: `settings-json-refused` (a `catalog/settings.json` is there), `settings-missing`, or `catalog-invalid` with the cause (a link in the way, the reader refuses the file, an entry of another owner).
pub(crate) fn checked(folder: &Path, art: Art, name: &str) -> Result<Vec<u8>, String> {
    let json = folder.join("catalog/settings.json");
    if std::fs::symlink_metadata(&json).is_ok() {
        return Err(format!(
            "settings-json-refused{{path=catalog/settings.json}}: {} is refused, declare the settings in catalog/settings.toml (TOML, read by fs-settings)",
            json.display()
        ));
    }
    let file = folder.join(PATH);
    if std::fs::symlink_metadata(&file).is_err() {
        return Err(format!(
            "settings-missing{{path={PATH}}}: {PATH} is missing in {} (an empty list is valid: version = \"0.1\", setting = [])",
            folder.display()
        ));
    }
    let bytes = read_plain(&file)?;
    let invalid = |cause: &str| {
        format!(
            "catalog-invalid{{file={PATH}, cause={cause}}}: {} is not a valid declaration of settings",
            file.display()
        )
    };
    let text = String::from_utf8(bytes.clone()).map_err(|_| invalid("toml"))?;
    let parsed = CatalogFile::parse(&text, PATH)
        .and_then(|f| f.fill(&NoNames))
        .map_err(|c| invalid(c.erase().name))?;
    let kind = match art {
        Art::Program => OwnerKind::Program,
        Art::Module => OwnerKind::Module,
    };
    let owner = Owner::new(kind, name).map_err(|_| invalid("owner"))?;
    if !parsed.owned_by(&owner) {
        return Err(invalid("owner"));
    }
    Ok(bytes)
}
