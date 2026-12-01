//! Pattern: none (test). Gate `program-code`: every mutant of the specification is red, the clean and the shrunk cases are green; the one rule is shared with `fs-blueprint`.

mod pcode;

use fs_release::program_code::{check, Level, List, Signal};
use pcode::*;

#[test]
fn a_clean_program_is_green() {
    let d = tree(CLEAN);
    let (f, s, line) = check(d.path(), ID, "FreeSynergy-Net/fs-clean", &list());
    assert!(f.iter().all(|f| f.level != Level::Red), "{f:?}");
    assert!(s.contains(&Signal::Scaffold));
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
    // prose and a shell shebang without an execute bit or a script name are no Rust (a `.sh` name is red as a script, see below)
    assert_eq!(
        red_of(&with(&[
            ("notes.txt", "Notes on this file\n"),
            ("sh-script", "#!/bin/sh\necho\n")
        ])),
        Vec::<String>::new()
    );
}

#[test]
fn mutant_a_deleted_scaffold_is_still_a_program_by_list_or_by_name() {
    // no scaffold.toml, but listed by id: a program
    let d = tree(&[("src/lib.rs", "x\n")]);
    let (_, s, _) = check(d.path(), 777, "FreeSynergy-Net/lib-thing", &list());
    assert!(!s.is_empty(), "listed id is a signal");
    // no scaffold.toml, not listed, bare name: a program, red
    let (r, _) = run(d.path(), ID, "FreeSynergy-Net/fs-bare", &list());
    assert_eq!(r.len(), 1, "{r:?}");
    // with a prefix, a name of the scheme, or a library name: not a program
    for n in ["fs-lib-x", "fs-forms", "fs-oldlib", "other"] {
        let (r, line) = run(d.path(), ID, &format!("FreeSynergy-Net/{n}"), &list());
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
    let (r, line) = listed(&old(3, 3));
    assert!(r.is_empty(), "{r:?}");
    assert_eq!(
        line,
        "program-code: FreeSynergy-Net/fs-old legacy files 3/3 lines 9/10"
    );
}

#[test]
fn mutant_a_listed_program_with_more_files_or_lines_is_red() {
    let (r, _) = listed(&old(4, 1));
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("4 forbidden files"));
    let (r, _) = listed(&old(2, 6));
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(r[0].contains("12 lines"));
}

#[test]
fn a_listed_program_that_shrank_is_green() {
    let (r, line) = listed(&old(1, 2));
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
fn the_shipped_list_names_the_known_replacements_as_lists_and_has_no_successor_field() {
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
    assert_eq!(rep("/fs-packages"), ["fs-installer"]);
    assert_eq!(rep("/fs-people"), ["fs-contacts"]);
    assert_eq!(rep("/fs-texts"), ["fs-documents", "fs-wikis", "fs-editors"]);
    assert!(
        rep("/fs-draw").is_empty(),
        "empty is allowed until the replacement is named"
    );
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
        let (r, _) = run(d.path(), ID, "FreeSynergy-Net/fs-clean", &list());
        assert_eq!(r.len(), 1, "{t:?}: {r:?}");
    }
}

#[test]
fn mutant_gitmodules_is_red_not_a_warning() {
    let r = red_of(&with(&[(".gitmodules", "[submodule \"a\"]\n\tpath = a\n")]));
    assert!(r.iter().any(|m| m.starts_with(".gitmodules:")), "{r:?}");
}

// ---- 01.12. (8e): no `end`, replaced_by is a list, file-unknown is red only for code ----

#[test]
fn a_listed_program_has_no_date_at_all_it_is_held_to_its_numbers_whenever_it_runs() {
    assert_eq!(listed(&old(1, 1)).0, Vec::<String>::new());
    assert_eq!(listed(&old(4, 1)).0.len(), 1);
}

fn exec_tree(files: &[(&str, &str)], exec: &[&str]) -> tempfile::TempDir {
    let d = tree(files);
    #[cfg(unix)]
    for e in exec {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(d.path().join(e), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    #[cfg(not(unix))]
    let _ = exec;
    d
}

#[test]
fn mutant_py_sh_js_and_other_code_extensions_are_red() {
    for p in [
        "tools/a.py",
        "run.sh",
        "docs/x.js",
        "a.ts",
        "b.c",
        "c.cpp",
        "d.h",
        "e.go",
        "f.wasm",
    ] {
        let r = red_of(&with(&[(p, "x\n")]));
        assert!(
            r.iter().any(|m| m.starts_with(&format!("{p}:"))),
            "{p}: {r:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn mutant_an_executable_file_without_an_extension_is_red_even_in_a_known_folder() {
    let d = exec_tree(
        &with(&[("run", "x\n"), ("docs/tool", "x\n")]),
        &["run", "docs/tool"],
    );
    let (r, _) = run(d.path(), ID, "FreeSynergy-Net/fs-clean", &list());
    assert_eq!(r.len(), 2, "{r:?}");
}

#[test]
fn mutant_binary_magic_and_a_cargo_table_under_other_names_are_red() {
    let d = tree(&with(&[
        ("lib.dat", "\u{7f}ELFxxxx"),
        ("forms/x.toml", "[package]\nname = \"x\"\n"),
    ]));
    let (r, _) = run(d.path(), ID, "FreeSynergy-Net/fs-clean", &list());
    assert_eq!(r.len(), 2, "{r:?}");
    let ok = red_of(&with(&[("forms/y.toml", "a = 1\n[table]\nb = 2\n")]));
    assert_eq!(ok, Vec::<String>::new());
}

#[test]
fn an_unknown_extension_is_only_a_hint_with_the_file_list_never_red() {
    let d = tree(&with(&[("data/a.xyz", "x\n"), ("b.unknown", "x\n")]));
    let (f, _, line) = check(d.path(), ID, "FreeSynergy-Net/fs-clean", &list());
    assert!(f.iter().all(|f| f.level != Level::Red), "{f:?}");
    let hint = f.iter().find(|f| f.level == Level::Warn).expect("a hint");
    assert!(
        hint.message.contains("data/a.xyz") && hint.message.contains("b.unknown"),
        "{hint:?}"
    );
    assert_eq!(line, "program-code: FreeSynergy-Net/fs-clean clean");
}

#[test]
fn the_kinds_of_data_live_in_one_extendable_file() {
    use fs_release::program_code::Kinds;
    let k = Kinds::embedded();
    for p in [
        "scaffold.toml",
        "README.md",
        "forms/a.toml",
        "schema/a.capnp",
        "texts/de/a.mf2",
        ".github/workflows/check.yml",
        "icons/a.svg",
        "docs/x.md",
    ] {
        assert!(k.is_known(p), "{p}");
    }
    for p in ["a.xyz", "forms/a.json", "texts/a.txt", "sub/README.md"] {
        assert!(!k.is_known(p), "{p}");
    }
    let more = Kinds::parse(
        "root_files = [\"x.dat\"]\n[[dir]]\npath = \"media/\"\nextensions = [\"ogg\"]\n",
    )
    .unwrap();
    assert!(
        more.is_known("x.dat") && more.is_known("media/a.OGG") && !more.is_known("media/a.mp3")
    );
}
