//! The scan over a checkout: readers, globs, comments, exceptions, modes.

use std::fs;
use std::path::Path;

use fs_neutral_check::rule::{Rule, ToolkitNames, ToolkitTypes};
use fs_neutral_check::{scan, scan_with, Mode};
use tempfile::TempDir;

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn lines(root: &Path) -> Vec<String> {
    scan(root)
        .findings
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn comments_are_free_in_capnp_and_toml() {
    let d = TempDir::new().unwrap();
    put(
        d.path(),
        "schema/a.capnp",
        "# the Blinc GUI 12px\nstruct A { x @0 :Text; } # egui\n",
    );
    put(
        d.path(),
        "forms/f.toml",
        "# Div 12px\nname = \"ok\" # winit\n",
    );
    put(
        d.path(),
        "schema/caps.txt",
        "# gtk\nkey | Name | stable | text\n",
    );
    assert!(lines(d.path()).is_empty(), "expected none");
}

#[test]
fn hash_inside_a_string_is_not_a_comment() {
    let d = TempDir::new().unwrap();
    put(d.path(), "schema/a.capnp", "const c :Text = \"#blinc\";\n");
    assert_eq!(lines(d.path()), vec!["schema/a.capnp:1: T1: blinc \u{2013} name no toolkit; say what it is (the GUI, a runner)"]);
}

#[test]
fn toml_checks_keys_and_string_values_with_lines() {
    let d = TempDir::new().unwrap();
    put(
        d.path(),
        "forms/f.toml",
        "title = \"fine\"\n[block]\negui = 1\nsize = \"12px\"\nlist = [\"a\", \"flex_row\"]\nwidth = \"12em\"\nx = 12\n",
    );
    let got = lines(d.path());
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(got[0].starts_with("forms/f.toml:3: T1: egui"));
    assert!(got[1].starts_with("forms/f.toml:4: T3: 12px"));
    assert!(got[2].starts_with("forms/f.toml:5: T2: flex_row"));
}

#[test]
fn only_the_listed_globs_are_scanned() {
    let d = TempDir::new().unwrap();
    for rel in [
        "contract/mapping/m.toml",
        "contract/blocks/sub/x.toml",
        "src/lib.capnp",
        "schema/note.md",
        "target/forms/t.toml",
    ] {
        put(d.path(), rel, "a = \"cn-button blinc 12px\"\n");
    }
    assert!(lines(d.path()).is_empty(), "expected none");
    for rel in [
        "schema/deep/a.capnp",
        "schema/c.txt",
        "forms/a/b.toml",
        "frontends/f.toml",
        "contract/blocks/b.toml",
        "contract/contract.toml",
    ] {
        let d2 = TempDir::new().unwrap();
        let text = if rel.ends_with("toml") {
            "a = \"blinc\"\n"
        } else {
            "blinc\n"
        };
        put(d2.path(), rel, text);
        assert_eq!(lines(d2.path()).len(), 1, "{rel}");
    }
}

#[test]
fn exception_with_key_covers_only_that_key() {
    let d = TempDir::new().unwrap();
    put(
        d.path(),
        "contract/contract.toml",
        "prefixes = [\"fs-\", \"cn-\"]\nother = \"cn-x\"\n",
    );
    put(
        d.path(),
        ".fs-rules.toml",
        "[[neutral.allow]]\npath = \"contract/contract.toml\"\nkey = \"prefixes\"\nreason = \"setting of the checker\"\n",
    );
    let r = scan(d.path());
    assert_eq!(r.findings.len(), 1);
    assert_eq!(r.findings[0].key.as_deref(), Some("other"));
    assert!(
        r.errors.is_empty() && r.warnings.is_empty(),
        "expected none"
    );
}

#[test]
fn exception_without_key_covers_the_file() {
    let d = TempDir::new().unwrap();
    put(d.path(), "forms/f.toml", "a = \"blinc\"\nb = \"12px\"\n");
    put(
        d.path(),
        ".fs-rules.toml",
        "[[neutral.allow]]\npath = \"forms/f.toml\"\nreason = \"why\"\n",
    );
    assert!(scan(d.path()).findings.is_empty(), "expected none");
}

#[test]
fn exception_without_reason_is_an_error_and_does_not_cover() {
    let d = TempDir::new().unwrap();
    put(d.path(), "forms/f.toml", "a = \"blinc\"\n");
    put(
        d.path(),
        ".fs-rules.toml",
        "[[neutral.allow]]\npath = \"forms/f.toml\"\n",
    );
    let r = scan(d.path());
    assert_eq!(r.errors.len(), 1, "{:?}", r.errors);
    assert_eq!(r.findings.len(), 1);
    assert_eq!(r.code(Mode::Block), 2);
    let d = TempDir::new().unwrap();
    put(
        d.path(),
        ".fs-rules.toml",
        "[[neutral.allow]]\npath = \"x\"\nreason = \"  \"\n",
    );
    assert_eq!(scan(d.path()).errors.len(), 1);
}

#[test]
fn unused_exception_is_a_warning_only() {
    let d = TempDir::new().unwrap();
    put(d.path(), "forms/f.toml", "a = \"fine\"\n");
    put(
        d.path(),
        ".fs-rules.toml",
        "[[neutral.allow]]\npath = \"forms/f.toml\"\nkey = \"a\"\nreason = \"old\"\n",
    );
    let r = scan(d.path());
    assert_eq!(r.warnings.len(), 1);
    assert_eq!(r.code(Mode::Block), 0);
}

#[test]
fn broken_toml_is_an_error_not_silence() {
    let d = TempDir::new().unwrap();
    put(d.path(), "forms/f.toml", "a = = blinc\n");
    let r = scan(d.path());
    assert_eq!(r.errors.len(), 1);
    assert!(r.findings.is_empty(), "expected none");
}

#[test]
fn modes_decide_the_exit_code() {
    let d = TempDir::new().unwrap();
    put(d.path(), "forms/f.toml", "a = \"blinc\"\n");
    let r = scan(d.path());
    assert_eq!(r.code(Mode::Block), 1);
    assert_eq!(r.code(Mode::Warn), 0);
    assert_eq!(r.code(Mode::Off), 0);
    assert_eq!(Mode::parse("warn"), Some(Mode::Warn));
    assert_eq!(Mode::parse("loud"), None);
}

#[test]
fn clean_or_empty_checkout_is_green() {
    let d = TempDir::new().unwrap();
    assert_eq!(scan(d.path()).code(Mode::Block), 0);
    put(
        d.path(),
        "contract/blocks/f.toml",
        "min-width = \"12em\"\nsize = \"10lpx\"\n",
    );
    assert_eq!(scan(d.path()).code(Mode::Block), 0);
}

#[test]
fn a_rule_switched_off_hides_its_finding() {
    // Mutant check: the same file is red with all rules and green without T1.
    let d = TempDir::new().unwrap();
    put(d.path(), "forms/f.toml", "a = \"blinc\"\n");
    assert_eq!(scan(d.path()).findings.len(), 1);
    let without: Vec<Box<dyn Rule>> = vec![Box::new(ToolkitTypes)];
    assert!(
        scan_with(d.path(), &without).findings.is_empty(),
        "expected none"
    );
    let only: Vec<Box<dyn Rule>> = vec![Box::new(ToolkitNames)];
    assert_eq!(scan_with(d.path(), &only).findings.len(), 1);
}

#[test]
fn unknown_key_in_neutral_is_an_error() {
    let d = TempDir::new().unwrap();
    put(
        d.path(),
        ".fs-rules.toml",
        "[neutral]\nblinc-crate = [\"a\"]\n",
    );
    let r = scan(d.path());
    assert_eq!(r.errors.len(), 1, "{:?}", r.errors);
    assert!(r.errors[0].contains("blinc-crate"), "{}", r.errors[0]);
    assert_eq!(r.code(Mode::Warn), 2);
    put(
        d.path(),
        ".fs-rules.toml",
        "[neutral]\nblinc-crates = []\n[[neutral.allow]]\npath = \"x\"\nreason = \"r\"\n",
    );
    assert_eq!(scan(d.path()).errors.len(), 0, "known keys are fine");
}
