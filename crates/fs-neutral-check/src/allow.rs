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

/// The exceptions of `<root>/.fs-rules.toml` and the errors in them (no file = no exceptions; an entry without `path` or `reason` is an error).
#[must_use]
pub fn load(root: &Path) -> (Vec<Allow>, Vec<String>) {
    let file = root.join(".fs-rules.toml");
    let Ok(text) = std::fs::read_to_string(&file) else {
        return (Vec::new(), Vec::new());
    };
    let doc: toml::Table = match text.parse() {
        Ok(d) => d,
        Err(e) => {
            return (
                Vec::new(),
                vec![format!(".fs-rules.toml: not valid TOML ({e})")],
            )
        }
    };
    let entries = doc
        .get("neutral")
        .and_then(|n| n.get("allow"))
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let (mut allows, mut errors) = (Vec::new(), Vec::new());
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
    (allows, errors)
}
