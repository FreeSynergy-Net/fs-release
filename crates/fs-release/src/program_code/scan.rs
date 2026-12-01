//! Pattern: Specification (the scan: every file of the checkout is put to the predicate of `fs-program-rule`, forbidden ones are counted with their lines).

use std::fs;
use std::path::Path;

use fs_program_rule::{forbidden, is_known_data};

use super::model::Counts;

/// Bytes of a file head that are read for the content check.
const HEAD: usize = 4096;

/// All files below `dir` (never `.git`, `target`), links are not followed but their name counts.
#[must_use]
pub fn scan(dir: &Path) -> Counts {
    let mut c = Counts::default();
    walk(dir, "", &mut c);
    c.forbidden.sort_by(|a, b| a.0.cmp(&b.0));
    c.unknown.sort();
    c
}

fn walk(root: &Path, rel: &str, c: &mut Counts) {
    let at = if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    };
    let Ok(rd) = fs::read_dir(&at) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let Ok(meta) = fs::symlink_metadata(e.path()) else {
            continue;
        };
        if meta.is_dir() {
            if name != ".git" && name != "target" {
                walk(root, &path, c);
            }
            continue;
        }
        let text = if meta.is_file() {
            fs::read(e.path())
                .ok()
                .and_then(|b| String::from_utf8(b).ok())
        } else {
            None
        };
        let head = text.as_deref().map(|t| &t[..floor(t, HEAD)]);
        if let Some(why) = forbidden(&path, head) {
            c.lines += text.as_deref().map_or(0, |t| t.lines().count() as u64);
            c.forbidden.push((path, why));
        } else if !is_known_data(&path) {
            c.unknown.push(path);
        }
    }
}

/// The largest index `<= max` that is a char boundary.
fn floor(t: &str, max: usize) -> usize {
    let mut i = max.min(t.len());
    while !t.is_char_boundary(i) {
        i -= 1;
    }
    i
}
