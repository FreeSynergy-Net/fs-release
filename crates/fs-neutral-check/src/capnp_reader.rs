//! Pattern: Strategy (reader for capnp schemas and the `|` capability list: lexical, `#` to the end of the line outside strings is a comment).

use crate::reader::{Reader, Token};

/// Lexical reader; a full parse (fs-capnpc) would be more than this check needs.
pub struct CapnpReader;

/// The line without its comment; a `#` inside a string `"..."` (with `\` escapes) does not start one.
fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
        } else if c == '#' {
            return &line[..i];
        }
    }
    line
}

impl Reader for CapnpReader {
    fn tokens(&self, text: &str) -> Result<Vec<Token>, String> {
        Ok(text
            .lines()
            .enumerate()
            .map(|(n, l)| (n + 1, strip_comment(l)))
            .filter(|(_, code)| !code.trim().is_empty())
            .map(|(line, code)| Token {
                line,
                key: None,
                text: code.to_string(),
            })
            .collect())
    }
}
