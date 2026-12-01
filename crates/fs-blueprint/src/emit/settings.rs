//! Pattern: Strategy (the emitter of the empty declaration of settings: `catalog/settings.toml`, made once by `new`, then the program's).
//!
//! The settings of a program are DATA in ONE format and at ONE place (`catalog/settings.toml`, read by fs-settings, ADR 0100 and the cut E0/S2a). The file is a
//! seed: `new` writes the empty one (`version = "0.1"`, `setting = []`; an empty list is valid), the author fills it, the tool never overwrites it.

use super::artifact::{Artifact, Class, Emitter};
use crate::error::Coded;
use crate::kit::KitCatalog;
use crate::model::Blueprint;

/// The path of the declaration of the settings of a program (`CatalogPlace::FILE` of fs-settings).
pub use crate::check_settings::PATH;

/// The empty declaration.
pub const EMPTY: &str = "version = \"0.1\"\nsetting = []\n";

/// The declaration of the settings of the program, empty.
pub struct Settings;

impl Emitter for Settings {
    fn emit(&self, _: &Blueprint, _: &dyn KitCatalog) -> Result<Vec<Artifact>, Coded> {
        Ok(vec![Artifact::new(PATH, Class::Seed, EMPTY)])
    }
}
