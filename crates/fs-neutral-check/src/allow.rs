//! Pattern: Value Object (one exception of `.fs-rules.toml`, section `[[neutral.allow]]`: `path`, `key` (optional), `reason`).

use std::path::Path;

/// One exception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Allow {
    /// File, relative to the checkout, with `/`.
    pub path: String,
    /// Only findings under this TOML key; none = the whole file.
    pub key: Option<String>,
}

impl Allow {
    /// Does this exception cover a finding at `path` under `key`?
    #[must_use]
    pub fn covers(&self, path: &str, key: Option<&str>) -> bool {
        self.path == path && self.key.as_deref().is_none_or(|k| Some(k) == key)
    }
}

/// What `<root>/.fs-rules.toml` says: the exceptions, the allowlist of rule C (`[neutral] blinc-crates`, `None` = the section has none, rule C is off) and the errors in the file.
#[derive(Debug, Default)]
pub struct Settings {
    /// `[[neutral.allow]]`.
    pub allows: Vec<Allow>,
    /// `[neutral] blinc-crates`.
    pub blinc_crates: Option<Vec<String>>,
    /// Entries without `path` or `reason`, broken TOML.
    pub errors: Vec<String>,
}

/// Reads the settings (no file = nothing set; an entry without `path` or `reason` is an error).
#[must_use]
pub fn load(root: &Path) -> Settings {
    let file = root.join(".fs-rules.toml");
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Settings::default();
    };
    let doc: toml::Table = match text.parse() {
        Ok(d) => d,
        Err(e) => {
            return Settings {
                errors: vec![format!(".fs-rules.toml: not valid TOML ({e})")],
                ..Settings::default()
            };
        }
    };
    let neutral = doc.get("neutral");
    let mut errors = Vec::new();
    if let Some(t) = neutral.and_then(toml::Value::as_table) {
        for k in t
            .keys()
            .filter(|k| !["allow", "blinc-crates"].contains(&k.as_str()))
        {
            errors.push(format!(
                ".fs-rules.toml: unknown key `[neutral] {k}` (known: blinc-crates, allow)"
            ));
        }
    }
    let blinc_crates = neutral
        .and_then(|n| n.get("blinc-crates"))
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        });
    let entries = neutral
        .and_then(|n| n.get("allow"))
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut allows = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let text_of = |k: &str| {
            e.get(k)
                .and_then(toml::Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
        };
        match (text_of("path"), text_of("reason")) {
            (Some(path), Some(_)) => allows.push(Allow {
                path: path.to_string(),
                key: text_of("key").map(str::to_string),
            }),
            (None, _) => errors.push(format!(
                ".fs-rules.toml: [[neutral.allow]] no. {} has no `path`",
                i + 1
            )),
            (Some(path), None) => errors.push(format!(
                ".fs-rules.toml: [[neutral.allow]] `{path}` has no `reason`"
            )),
        }
    }
    Settings {
        allows,
        blinc_crates,
        errors,
    }
}
