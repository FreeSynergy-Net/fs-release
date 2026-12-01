//! Pattern: Adapter (the settings of a program are `catalog/settings.toml`, read by the ONE reader of fs-settings; this file only turns its findings into the codes of the tool and asks for the words).
//!
//! The file is the Pflicht-file of every program, an empty list is valid (`version = "0.1"`, `setting = []`). The check is: the file is there, the reader accepts it,
//! every entry is owned by `program.<name>`, and every key has its label (`setting-label-<key>`) in `texts/en.mf2` and `texts/de.mf2`.

use crate::error::Coded;
use crate::model::Blueprint;
use crate::sink::Sink;
use fs_settings::{CatalogFile, ChoiceSource, Declares, Owner, OwnerKind, SettingCode};
use fs_types::coded::{Coded as Foreign, Param};

/// The path of the declaration, the same in every package (`CatalogPlace::FILE` of fs-settings).
pub const PATH: &str = fs_settings::CatalogPlace::FILE;

/// The languages the words of the settings must exist in (en and de until the language packages exist; as `texts/` of a module).
const LANGUAGES: [&str; 2] = ["en", "de"];

/// The tool does not know the sources of `enum-from`: every source is empty, the entry keeps its default (the check is about the shape, not about the names).
struct NoNames;

impl ChoiceSource for NoNames {
    fn choices(&self, _: &str) -> Option<Vec<String>> {
        Some(Vec::new())
    }
}

/// A finding of the reader of fs-settings as the code of the tool: `catalog-invalid{file, cause}`; the code of the reader is the cause when it is not `catalog-invalid` itself.
fn passed(c: Foreign<SettingCode>) -> Coded {
    let code = c.erase();
    let cause = match code.param("cause") {
        Some(Param::Text(t)) if code.name == "catalog-invalid" => t.clone(),
        _ => code.name.to_string(),
    };
    Coded::new("catalog-invalid")
        .with("file", PATH)
        .with("cause", cause)
}

/// `catalog/settings.toml`: there, readable, owned by the program, every key worded in both languages.
pub fn settings(s: &mut Sink, bp: &Blueprint) {
    let Some(text) = s.view.read(PATH) else {
        s.err(Coded::new("settings-missing").with("path", PATH));
        return;
    };
    let file = match CatalogFile::parse(&text, PATH).and_then(|f| f.fill(&NoNames)) {
        Ok(f) => f,
        Err(c) => {
            s.err(passed(c));
            return;
        }
    };
    // a program name that is no owner name is `name-rule` (`program` check): there is no owner to hold the entries against
    let Ok(owner) = Owner::new(OwnerKind::Program, &bp.program.name) else {
        return;
    };
    if !file.owned_by(&owner) {
        s.err(
            Coded::new("catalog-invalid")
                .with("file", PATH)
                .with("cause", "owner"),
        );
        return;
    }
    let Ok(list) = file.declarations() else {
        return;
    };
    for lang in LANGUAGES {
        let ids = s
            .view
            .read(&format!("texts/{lang}.mf2"))
            .map(|t| fs_texts_pack::ids(&t))
            .unwrap_or_default();
        for d in &list {
            let id = d.label_key();
            if !ids.contains(&id) {
                s.err(
                    Coded::new("text-pair")
                        .with("key", id)
                        .with("missing", lang),
                );
            }
        }
    }
}
