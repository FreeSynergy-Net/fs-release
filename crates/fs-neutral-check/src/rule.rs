//! Pattern: Strategy (one rule per kind of toolkit leak; each answers "which words of this text are a leak?").

/// A rule of the gate.
pub trait Rule {
    /// Short id in the output (`T1` ...).
    fn id(&self) -> &'static str;
    /// What to do about a finding.
    fn fix(&self) -> &'static str;
    /// The offending words of `text`.
    fn words(&self, text: &str) -> Vec<String>;
}

/// T1: a toolkit name as a word (case does not matter; `BlincMounted` has the word `Blinc`).
pub struct ToolkitNames;
/// T2: a toolkit type or API (`Div`, `flex_row`, `div(`, the prefix `cn-`).
pub struct ToolkitTypes;
/// T3: a toolkit unit (`12px`); `lpx` and `em` are the contract's own.
pub struct ToolkitUnits;

/// The toolkit names of T1.
pub const NAMES: [&str; 10] = [
    "blinc", "egui", "bevy", "winit", "wgpu", "gtk", "qt", "iced", "slint", "taffy",
];
/// The types and functions of T2 (exact, case-sensitive identifiers).
pub const TYPES: [&str; 6] = [
    "Div",
    "ElementBuilder",
    "AppWidget",
    "Stateful",
    "flex_row",
    "flex_col",
];
/// The units of T3.
pub const UNITS: [&str; 7] = ["px", "sp", "dp", "pt", "rem", "vh", "vw"];

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Alphabetic words, split at non-letters and at camel-case joints (`BlincMounted` -> `Blinc`, `Mounted`; `WGPUContext` -> `WGPU`, `Context`).
fn camel_words(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if !c.is_alphabetic() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let prev = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1).copied();
        let joint = c.is_uppercase()
            && prev.is_some_and(|p| {
                p.is_lowercase() || (p.is_uppercase() && next.is_some_and(char::is_lowercase))
            });
        if joint && !cur.is_empty() {
            words.push(std::mem::take(&mut cur));
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

impl Rule for ToolkitNames {
    fn id(&self) -> &'static str {
        "T1"
    }
    fn fix(&self) -> &'static str {
        "name no toolkit; say what it is (the GUI, a runner)"
    }
    fn words(&self, text: &str) -> Vec<String> {
        camel_words(text)
            .into_iter()
            .filter(|w| NAMES.contains(&w.to_lowercase().as_str()))
            .collect()
    }
}

impl Rule for ToolkitTypes {
    fn id(&self) -> &'static str {
        "T2"
    }
    fn fix(&self) -> &'static str {
        "use the neutral contract name instead of a toolkit type or class"
    }
    fn words(&self, text: &str) -> Vec<String> {
        let mut out: Vec<String> = text
            .split(|c: char| !is_ident(c))
            .filter(|w| TYPES.contains(w))
            .map(str::to_string)
            .collect();
        for (at, _) in text.match_indices("div(") {
            if !text[..at].chars().next_back().is_some_and(is_ident) {
                out.push("div(".to_string());
            }
        }
        for (at, _) in text.match_indices("cn-") {
            if !text[..at]
                .chars()
                .next_back()
                .is_some_and(|c| is_ident(c) || c == '-')
            {
                let tail = &text[at..];
                let end = tail
                    .find(|c: char| !(is_ident(c) || c == '-'))
                    .unwrap_or(tail.len());
                out.push(tail[..end].to_string());
            }
        }
        out
    }
}

impl Rule for ToolkitUnits {
    fn id(&self) -> &'static str {
        "T3"
    }
    fn fix(&self) -> &'static str {
        "use lpx or em, the units of the contract"
    }
    fn words(&self, text: &str) -> Vec<String> {
        let chars: Vec<char> = text.chars().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            if !chars[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let glued = start > 0 && is_ident(chars[start - 1]);
            let number_end = i;
            while i < chars.len() && chars[i] == ' ' {
                i += 1;
            }
            let unit_start = i;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            let unit: String = chars[unit_start..i]
                .iter()
                .collect::<String>()
                .to_lowercase();
            if !glued && UNITS.contains(&unit.as_str()) {
                out.push(chars[start..i].iter().collect());
            } else {
                i = number_end;
            }
        }
        out
    }
}

/// All rules, in the order of their ids.
#[must_use]
pub fn all() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ToolkitNames),
        Box::new(ToolkitTypes),
        Box::new(ToolkitUnits),
    ]
}
