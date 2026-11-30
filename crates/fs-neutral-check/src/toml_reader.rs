//! Pattern: Strategy (reader for forms and block files: parsed with the `toml` crate, only keys and string values become tokens, so comments fall away).

use toml::de::{DeTable, DeValue};
use toml::Spanned;

use crate::reader::{Reader, Token};

/// TOML reader (forms, frontends, blocks, contract).
pub struct TomlReader;

fn line_of(text: &str, offset: usize) -> usize {
    text.get(..offset).unwrap_or(text).matches('\n').count() + 1
}

fn walk(text: &str, key: &str, value: &Spanned<DeValue<'_>>, out: &mut Vec<Token>) {
    let push = |out: &mut Vec<Token>, at: usize, key: &str, s: &str| {
        out.push(Token {
            line: line_of(text, at),
            key: Some(key.to_string()),
            text: s.to_string(),
        });
    };
    match value.get_ref() {
        DeValue::String(s) => push(out, value.span().start, key, s),
        DeValue::Array(items) => {
            for item in items {
                walk(text, key, item, out);
            }
        }
        DeValue::Table(t) => walk_table(text, t, out),
        _ => {}
    }
}

fn walk_table(text: &str, table: &DeTable<'_>, out: &mut Vec<Token>) {
    for (k, v) in table {
        let name: &str = k.get_ref();
        out.push(Token {
            line: line_of(text, k.span().start),
            key: Some(name.to_string()),
            text: name.to_string(),
        });
        walk(text, name, v, out);
    }
}

impl Reader for TomlReader {
    fn tokens(&self, text: &str) -> Result<Vec<Token>, String> {
        let root = DeTable::parse(text).map_err(|e| format!("not valid TOML: {e}"))?;
        let mut out = Vec::new();
        walk_table(text, root.get_ref(), &mut out);
        Ok(out)
    }
}
