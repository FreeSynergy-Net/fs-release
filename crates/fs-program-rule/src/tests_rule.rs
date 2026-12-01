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
