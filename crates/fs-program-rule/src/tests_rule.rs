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
