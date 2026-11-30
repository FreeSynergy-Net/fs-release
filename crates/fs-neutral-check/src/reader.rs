//! Pattern: Strategy (a reader turns one kind of source into the tokens the rules look at; comments never become tokens).

/// A piece of text with its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// 1-based line.
    pub line: usize,
    /// The TOML key the text belongs to (a key itself counts for its own name).
    pub key: Option<String>,
    /// The text.
    pub text: String,
}

/// Reads one kind of source.
pub trait Reader {
    /// The tokens of `text`, or why it cannot be read.
    ///
    /// # Errors
    /// The text is not valid for this kind of source.
    fn tokens(&self, text: &str) -> Result<Vec<Token>, String>;
}
