//! Pattern: none (test). Gate `program-code`: every mutant of the specification is red, the clean and the shrunk cases are green; the one rule is shared with `fs-blueprint`.

mod support;

use fs_release::program_code::{check, Level, List};
use support::pcode::*;

#[test]
fn a_clean_program_is_green() {
    let d = tree(CLEAN);
    let (f, s, line) = check(d.path(), ID, "FreeSynergy-Net/fs-clean", &list(), TODAY);
    assert!(f.iter().all(|f| f.level != Level::Red), "{f:?}");
    assert!(!s.is_empty());
    assert_eq!(line, "program-code: FreeSynergy-Net/fs-clean clean");
}

#[test]
fn mutant_a_new_rs_file_in_a_clean_program_is_red() {
    let r = red_of(&with(&[("src/lib.rs", "// nothing\n")]));
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].starts_with("src/lib.rs:"), "{r:?}");
}

#[test]
fn mutant_a_cargo_toml_with_a_lib_table_is_red() {
    let r = red_of(&with(&[("Cargo.toml", "[lib]\nname = \"x\"\n")]));
    assert!(r.iter().any(|m| m.starts_with("Cargo.toml:")), "{r:?}");
}

#[test]
fn mutant_an_empty_cargo_toml_is_red() {
    let r = red_of(&with(&[("sub/Cargo.toml", "")]));
    assert!(r.iter().any(|m| m.starts_with("sub/Cargo.toml:")), "{r:?}");
}

#[test]
fn mutant_build_rs_is_red() {
    let r = red_of(&with(&[("build.rs", "fn main() {}\n")]));
    assert!(r.iter().any(|m| m.starts_with("build.rs:")), "{r:?}");
}

#[test]
fn mutant_cargo_lock_cargo_dir_and_toolchain_are_red() {
    let r = red_of(&with(&[
        ("Cargo.lock", ""),
        (".cargo/config.toml", ""),
        ("rust-toolchain.toml", ""),
        ("rust-toolchain", ""),
    ]));
    assert_eq!(r.len(), 4, "{r:?}");
}

#[test]
fn mutant_an_rs_file_renamed_to_txt_is_red_by_its_content() {
    let r = red_of(&with(&[(
        "notes.txt",
        "// header\n\nuse std::fs;\nfn main() {}\n",
    )]));
    assert!(r.iter().any(|m| m.starts_with("notes.txt:")), "{r:?}");
    let r = red_of(&with(&[(
        "run",
        "#!/usr/bin/env -S cargo +nightly -Zscript\nfn main() {}\n",
    )]));
    assert_eq!(r.len(), 1, "{r:?}");
    // prose and a shell shebang are no Rust (a shell script is only a warning file-unknown)
    assert!(red_of(&with(&[
        ("notes.txt", "Notes on this file\n"),
        ("a.sh", "#!/bin/sh\necho\n")
    ]))
    .is_empty());
}

#[test]
fn mutant_a_deleted_scaffold_is_still_a_program_by_list_or_by_name() {
    // no scaffold.toml, but listed by id: a program
    let d = tree(&[("src/lib.rs", "x\n")]);
    let (_, s, _) = check(d.path(), 777, "FreeSynergy-Net/lib-thing", &list(), TODAY);
    assert!(!s.is_empty(), "listed id is a signal");
    // no scaffold.toml, not listed, bare name: a program, red
    let (r, _) = run(d.path(), ID, "FreeSynergy-Net/fs-bare", &list(), TODAY);
    assert_eq!(r.len(), 1, "{r:?}");
    // with a prefix, a name of the scheme, or a library name: not a program
    for n in ["fs-lib-x", "fs-forms", "fs-oldlib", "other"] {
        let (r, line) = run(
            d.path(),
            ID,
            &format!("FreeSynergy-Net/{n}"),
            &list(),
            TODAY,
        );
        assert!(r.is_empty(), "{n}: {r:?}");
        assert!(line.contains("not a program"), "{line}");
    }
}

#[test]
fn mutant_an_exception_over_rs_does_not_help() {
    let sc = "[program]\nname = \"x\"\n[[exception]]\nwhat = \"a\"\nwhy = \"b\"\nchecked = \"c\"\npaths = [\"src/\"]\ntalk = \"t.md\"\n";
    let r = red_of(&[("scaffold.toml", sc), ("src/extra.rs", "pub fn x() {}\n")]);
    assert_eq!(r.len(), 1, "{r:?}");
}

#[test]
fn a_listed_program_within_its_numbers_is_green_and_says_the_numbers() {
    let (r, line) = listed(&old(3, 3), TODAY);
    assert!(r.is_empty(), "{r:?}");
    assert_eq!(
        line,
        "program-code: FreeSynergy-Net/fs-old legacy files 3/3 lines 9/10 end 2027-01-31"
    );
}

#[test]
fn mutant_a_listed_program_with_more_files_or_lines_is_red() {
    let (r, _) = listed(&old(4, 1), TODAY);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("4 forbidden files"));
    let (r, _) = listed(&old(2, 6), TODAY);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("12 lines"));
}

#[test]
fn a_listed_program_past_its_end_date_stays_green_but_not_above_its_numbers() {
    // deviation from the schnitt (user decision 01.12.): the old stock is replaced, a passed date is only a note
    assert!(listed(&old(1, 1), "2027-02-01").0.is_empty());
    assert!(listed(&old(1, 1), "2027-01-31").0.is_empty());
    assert_eq!(listed(&old(4, 1), "2027-02-01").0.len(), 1);
}

#[test]
fn a_listed_program_that_shrank_is_green() {
    let (r, line) = listed(&old(1, 2), TODAY);
    assert!(r.is_empty(), "{r:?}");
    assert!(line.contains("files 1/3 lines 2/10"), "{line}");
}

#[test]
fn the_blueprint_hint_and_this_gate_use_the_one_rule() {
    // the same predicate answers for both callers; `fs-blueprint` has no copy (its test `findings.rs` pins the code-in-program finding)
    let src = include_str!("../../fs-blueprint/src/check_exc.rs");
    assert!(src.contains("fs_program_rule::forbidden"));
    assert!(!src.contains("fn is_rust_source"));
    let scan = include_str!("../src/program_code/scan.rs");
    assert!(scan.contains("fs_program_rule::{forbidden"));
}

#[test]
fn the_shipped_list_names_the_known_replacements_and_has_no_successor_field() {
    let text = include_str!("../../../data/program-code-legacy.toml");
    assert!(!text.contains("successor"));
    let l = List::parse(text).unwrap();
    let rep = |n: &str| {
        l.legacy
            .iter()
            .find(|e| e.repo.ends_with(n))
            .unwrap()
            .replaced_by
            .clone()
    };
    assert_eq!(rep("/fs-packages"), "fs-installer");
    assert_eq!(rep("/fs-people"), "fs-contacts");
    assert_eq!(rep("/fs-texts"), "fs-documents");
}

#[test]
fn mutant_rs_below_a_target_folder_is_not_hidden() {
    for p in [
        "target/x.rs",
        "crates/a/target/lib.rs",
        "target/debug/Cargo.toml",
    ] {
        let r = red_of(&with(&[(p, "x\n")]));
        assert!(
            r.iter().any(|m| m.starts_with(&format!("{p}:"))),
            "{p}: {r:?}"
        );
    }
}

#[test]
fn mutant_renamed_crate_roots_are_found_by_their_content() {
    for (i, t) in [
        "#![deny(missing_docs)]\n//! doc\nuse a;\n",
        "#[derive(Debug)]\nstruct A;\n",
        "pub(crate) fn f() {}\n",
        "\u{feff}use std::fs;\n",
        "macro_rules! m { () => {} }\n",
        "//! crate doc\n#![forbid(unsafe_code)]\n",
    ]
    .into_iter()
    .enumerate()
    {
        let name = format!("renamed{i}.dat");
        let d = tree(&[("scaffold.toml", SCAFFOLD), (name.as_str(), t)]);
        let (r, _) = run(d.path(), ID, "FreeSynergy-Net/fs-clean", &list(), TODAY);
        assert_eq!(r.len(), 1, "{t:?}: {r:?}");
    }
}

#[test]
fn mutant_gitmodules_is_red_not_a_warning() {
    let r = red_of(&with(&[(".gitmodules", "[submodule \"a\"]\n\tpath = a\n")]));
    assert!(r.iter().any(|m| m.starts_with(".gitmodules:")), "{r:?}");
}
