//! Pattern: Specification (tests of the rule).

use crate::{forbidden_by_path, looks_like_rust, Forbidden};

#[test]
fn crate_roots_with_attributes_and_a_bom_are_rust() {
    for t in [
        "#![deny(missing_docs)]\nuse a;\n",
        "//! doc\n\n#[derive(Debug)]\nstruct A;\n",
        "pub(crate) fn f() {}\n",
        "\u{feff}use std::fs;\n",
        "macro_rules! m { () => {} }\n",
        "extern crate alloc;\n",
    ] {
        assert!(looks_like_rust(t), "{t:?}");
    }
    assert!(!looks_like_rust("# title\n"));
    assert!(!looks_like_rust("#!/bin/sh\necho\n"));
    assert!(!looks_like_rust(""));
}

#[test]
fn gitmodules_is_forbidden() {
    assert_eq!(
        forbidden_by_path(".gitmodules"),
        Some(Forbidden::Submodules)
    );
}

#[test]
fn scripts_and_binaries_are_code_data_is_not() {
    for p in [
        "a.py", "x/run.sh", "b.JS", "c.ts", "d.c", "e.cpp", "f.h", "g.go", "h.wasm",
    ] {
        assert_eq!(forbidden_by_path(p), Some(Forbidden::CodeFile), "{p}");
    }
    for p in ["a.xyz", "forms/x.toml", "README.md", "icons/a.svg"] {
        assert_eq!(forbidden_by_path(p), None, "{p}");
    }
    assert_eq!(
        crate::forbidden_by_bytes(b"\x7fELF\x02"),
        Some(Forbidden::Binary)
    );
    assert_eq!(crate::forbidden_by_bytes(b"hello"), None);
}

#[test]
fn a_shebang_first_line_is_code_whatever_the_name_the_inner_attribute_is_rust() {
    for t in [
        "#!/usr/bin/env python3\nprint()\n",
        "#!/bin/sh\necho\n",
        "\u{feff}#!/usr/bin/perl\n",
    ] {
        assert_eq!(
            crate::forbidden("tools/gen", Some(t)),
            Some(Forbidden::CodeFile),
            "{t:?}"
        );
    }
    // `#![..]` is Rust (by content), not a shebang case; `# title` is data
    assert_eq!(
        crate::forbidden("a.dat", Some("#![allow(dead_code)]\n")),
        Some(Forbidden::RustContent)
    );
    assert_eq!(crate::forbidden("README", Some("# title\n")), None);
}

#[test]
fn mz_as_the_start_of_a_text_is_no_binary() {
    assert_eq!(crate::forbidden_by_bytes(b"MZ is a name\n"), None);
    assert_eq!(
        crate::forbidden_by_bytes(b"MZ\x90\0\x03\0\0\0"),
        Some(Forbidden::Binary)
    );
}

#[test]
fn the_declaration_of_the_settings_and_the_texts_are_data_in_a_program() {
    // `catalog/settings.toml` (data read by fs-settings) and `texts/<lang>.mf2` are descriptions, not code (CLAUDE.md section 12)
    for p in ["catalog/settings.toml", "texts/en.mf2", "texts/de.mf2"] {
        assert_eq!(forbidden_by_path(p), None, "{p}");
        assert_eq!(
            crate::forbidden(p, Some("version = \"0.1\"\nsetting = []\n")),
            None,
            "{p}"
        );
    }
}
