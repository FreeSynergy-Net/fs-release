//! Pattern: Template method (the check of the data table `[[help]]`: names unique, texts in both languages).

use crate::error::Coded;
use crate::model::Blueprint;
use crate::sink::Sink;

/// `[[help]]`: a topic once, a text in both languages (a missing one is an error, never an empty text).
pub fn help(s: &mut Sink, bp: &Blueprint) {
    s.unique("help", bp.help.iter().map(|x| x.topic.as_str()));
    for x in &bp.help {
        if x.topic.is_empty() {
            s.err(
                Coded::new("field-empty")
                    .with("table", "help")
                    .with("field", "topic"),
            );
        }
        s.text(&format!("help.{}.text", x.topic), &x.text);
    }
}
