//! Pattern: none (test). Gate `program-code`: every mutant of the specification is red, the clean and the shrunk cases are green; the ratchet; the one rule is shared with `fs-blueprint`.

use std::fs;
use std::path::Path;

use fs_release::program_code::{check, ratchet, Level, List};
use tempfile::TempDir;

const TODAY: &str = "2026-12-01";
const ID: u64 = 4242;

const LIST: &str = r#"
prefixes = ["lib-", "module-"]
names = ["forms"]
[[library]]
repo = "FreeSynergy-Net/fs-oldlib"
[[legacy]]
repo = "FreeSynergy-Net/fs-old"
repository_id = 777
max_files = 3
max_lines = 10
end = 2027-01-31
"#;

fn list() -> List {
    List::parse(LIST).unwrap()
}

fn tree(files: &[(&str, &str)]) -> TempDir {
    let d = tempfile::tempdir().unwrap();
    for (p, t) in files {
        let f = d.path().join(p);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, t).unwrap();
    }
    d
}

const SCAFFOLD: &str = "[program]\nname = \"x\"\n";
const CLEAN: &[(&str, &str)] = &[
    ("scaffold.toml", SCAFFOLD),
    ("forms/board.toml", "a = 1\n"),
    ("README.md", "# x\n"),
];

/// (red lines, closing line) for a checkout.
fn run(d: &Path, id: u64, repo: &str, list: &List, today: &str) -> (Vec<String>, String) {
    let (f, _, line) = check(d, id, repo, list, today);
    let red = f
        .into_iter()
        .filter(|f| f.level == Level::Red)
        .map(|f| format!("{}: {}", f.file, f.message))
        .collect();
    (red, line)
}

fn red_of(files: &[(&str, &str)]) -> Vec<String> {
    let d = tree(files);
    run(d.path(), ID, "FreeSynergy-Net/fs-clean", &list(), TODAY).0
}

fn with(extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    CLEAN.iter().chain(extra).copied().collect()
}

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

fn old(n: usize, lines_each: usize) -> Vec<(String, String)> {
    (0..n)
        .map(|i| (format!("src/m{i}.rs"), "x\n".repeat(lines_each)))
        .collect()
}

fn listed(files: &[(String, String)], today: &str) -> (Vec<String>, String) {
    let d = tempfile::tempdir().unwrap();
    for (p, t) in files {
        let f = d.path().join(p);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(f, t).unwrap();
    }
    run(d.path(), 777, "FreeSynergy-Net/fs-old", &list(), today)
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

fn changed(f: impl Fn(&str) -> String) -> List {
    List::parse(&f(LIST)).unwrap()
}

#[test]
fn ratchet_lets_it_shrink_and_end_earlier_and_vanish() {
    let base = list();
    let better = changed(|t| {
        t.replace("max_files = 3", "max_files = 2")
            .replace("max_lines = 10", "max_lines = 5")
            .replace("2027-01-31", "2026-12-31")
    });
    assert!(ratchet(&base, &better).is_empty());
    let gone = changed(|t| t.split("[[legacy]]").next().unwrap().to_string());
    assert!(ratchet(&base, &gone).is_empty());
    assert!(ratchet(&base, &base).is_empty());
}

#[test]
fn mutant_ratchet_is_red_for_higher_later_new_and_loosened() {
    let base = list();
    let cases: [(&str, List); 6] = [
        (
            "files",
            changed(|t| t.replace("max_files = 3", "max_files = 4")),
        ),
        (
            "lines",
            changed(|t| t.replace("max_lines = 10", "max_lines = 11")),
        ),
        ("end", changed(|t| t.replace("2027-01-31", "2027-02-01"))),
        (
            "new legacy",
            changed(|t| {
                format!("{t}\n[[legacy]]\nrepo = \"o/n\"\nrepository_id = 5\nmax_files = 1\nmax_lines = 1\nend = 2026-12-31\n")
            }),
        ),
        (
            "new library",
            changed(|t| format!("{t}\n[[library]]\nrepo = \"o/l\"\n")),
        ),
        (
            "new prefix",
            changed(|t| t.replace("\"module-\"", "\"module-\", \"x-\"")),
        ),
    ];
    for (what, new) in cases {
        let r = ratchet(&base, &new);
        assert_eq!(r.len(), 1, "{what}: {r:?}");
    }
}

#[test]
fn the_shipped_list_parses_every_end_is_a_plain_date_and_ratchets_against_itself() {
    let text = include_str!("../../../data/program-code-legacy.toml");
    let l = List::parse(text).unwrap();
    assert!(!l.legacy.is_empty());
    assert!(ratchet(&l, &l).is_empty());
    for e in &l.legacy {
        assert!(e.repository_id > 0, "{}", e.repo);
    }
    // the end dates are placeholders set by 8e / the user, not by the worker
    assert_eq!(
        text.matches("end = 2027-01-31 # VORLÄUFIG").count(),
        l.legacy.len()
    );
}

fn cli(args: &[&str]) -> (i32, String) {
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_fs-release"))
        .arg("check-program-code")
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr),
    )
}

#[test]
fn the_command_has_rc_0_1_2_and_the_ratchet_modes() {
    let d = tree(CLEAN);
    let p = d.path().to_string_lossy().into_owned();
    let lf = tree(&[("l.toml", LIST)]);
    let l = lf.path().join("l.toml").to_string_lossy().into_owned();
    let (rc, out) = cli(&[&p, "--repo-id", "1", "--repo", "fs-x", "--list", &l]);
    assert_eq!(rc, 0, "{out}");
    let bad = tree(&with(&[("a.rs", "")]));
    let (rc, out) = cli(&[
        &bad.path().to_string_lossy(),
        "--repo-id",
        "1",
        "--repo",
        "fs-x",
        "--list",
        &l,
    ]);
    assert_eq!(rc, 1, "{out}");
    assert!(out.contains("red: [program-code] a.rs:"), "{out}");
    let (rc, _) = cli(&[&p]);
    assert_eq!(rc, 2, "ids missing");
    let (rc, _) = cli(&["/no/such/dir", "--repo-id", "1", "--repo", "x"]);
    assert_eq!(rc, 2);
    // ratchet through the command: a grown list is red, the same list is green
    let grown = tree(&[("g.toml", &LIST.replace("max_files = 3", "max_files = 9"))]);
    let g = grown.path().join("g.toml").to_string_lossy().into_owned();
    let (rc, out) = cli(&[&p, "--list-ratchet", "--list", &g, "--baseline", &l]);
    assert_eq!(rc, 1, "{out}");
    let (rc, out) = cli(&[&p, "--list-ratchet", "--list", &l, "--baseline", &l]);
    assert_eq!(rc, 0, "{out}");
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

// ---- review of 01.12.: M2 target, M3 content, M4 submodules, S1 git show, S2 library id, S6 unreadable ----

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

#[cfg(unix)]
#[test]
fn an_unreadable_folder_or_file_is_never_green_rc_2() {
    use std::os::unix::fs::PermissionsExt;
    let d = tree(&with(&[("sealed/a.txt", "x\n"), ("locked.txt", "x\n")]));
    fs::set_permissions(d.path().join("sealed"), fs::Permissions::from_mode(0o000)).unwrap();
    fs::set_permissions(
        d.path().join("locked.txt"),
        fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    let readable = fs::read_dir(d.path().join("sealed")).is_ok();
    let (f, _, _) = check(d.path(), ID, "FreeSynergy-Net/fs-clean", &list(), TODAY);
    let (code, out) = cli(&[
        &d.path().to_string_lossy(),
        "--repo-id",
        "1",
        "--repo",
        "fs-clean",
    ]);
    fs::set_permissions(d.path().join("sealed"), fs::Permissions::from_mode(0o755)).unwrap();
    if readable {
        return; // running as root: the permission does not stop the read, nothing to prove
    }
    assert!(f.iter().any(|f| f.level == Level::Error), "{f:?}");
    assert_eq!(code, 2, "{out}");
}

#[test]
fn mutant_ratchet_is_red_when_a_library_repository_id_changes() {
    let base = changed(|t| {
        t.replace(
            "repo = \"FreeSynergy-Net/fs-oldlib\"",
            "repo = \"FreeSynergy-Net/fs-oldlib\"\nrepository_id = 5",
        )
    });
    let new = changed(|t| {
        t.replace(
            "repo = \"FreeSynergy-Net/fs-oldlib\"",
            "repo = \"FreeSynergy-Net/fs-oldlib\"\nrepository_id = 6",
        )
    });
    assert_eq!(ratchet(&base, &new).len(), 1);
    let to_zero = list();
    assert_eq!(ratchet(&base, &to_zero).len(), 1, "id dropped to 0");
}

fn git(dir: &Path, args: &[&str]) {
    let o = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.org")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.org")
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}

/// A repo whose `origin/main` holds `LIST` at `data/program-code-legacy.toml` (or nothing when `with_list` is false); returns the dir.
fn repo_with_origin_main(with_list: bool) -> TempDir {
    let d = tempfile::tempdir().unwrap();
    git(d.path(), &["init", "-q", "-b", "work"]);
    fs::write(d.path().join("README.md"), "x\n").unwrap();
    if with_list {
        fs::create_dir_all(d.path().join("data")).unwrap();
        fs::write(d.path().join("data/program-code-legacy.toml"), LIST).unwrap();
    }
    git(d.path(), &["add", "-A"]);
    git(d.path(), &["commit", "-q", "-m", "x"]);
    git(
        d.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    d
}

#[test]
fn the_ratchet_reads_origin_main_with_git_show_and_a_git_error_is_never_green() {
    let grown = tree(&[("g.toml", &LIST.replace("max_files = 3", "max_files = 9"))]);
    let g = grown.path().join("g.toml").to_string_lossy().into_owned();
    let same = tree(&[("l.toml", LIST)]);
    let l = same.path().join("l.toml").to_string_lossy().into_owned();
    // origin/main has the list: same = green, grown = red
    let r = repo_with_origin_main(true);
    let p = r.path().to_string_lossy().into_owned();
    assert_eq!(cli(&[&p, "--list-ratchet", "--list", &l]).0, 0);
    let (rc, out) = cli(&[&p, "--list-ratchet", "--list", &g]);
    assert_eq!(rc, 1, "{out}");
    // origin/main exists but has no list yet: a first list, green
    let r0 = repo_with_origin_main(false);
    let (rc, out) = cli(&[&r0.path().to_string_lossy(), "--list-ratchet", "--list", &g]);
    assert_eq!(rc, 0, "{out}");
    assert!(out.contains("first list"), "{out}");
    // no origin/main at all: rc 2
    let none = tempfile::tempdir().unwrap();
    git(none.path(), &["init", "-q"]);
    assert_eq!(
        cli(&[
            &none.path().to_string_lossy(),
            "--list-ratchet",
            "--list",
            &l
        ])
        .0,
        2
    );
    // not a git repo at all: rc 2, never green
    let plain = tempfile::tempdir().unwrap();
    assert_eq!(
        cli(&[
            &plain.path().to_string_lossy(),
            "--list-ratchet",
            "--list",
            &l
        ])
        .0,
        2
    );
    // a broken list on origin/main: rc 2
    let bad = repo_with_origin_main(true);
    fs::write(
        bad.path().join("data/program-code-legacy.toml"),
        "not = [toml\n",
    )
    .unwrap();
    git(bad.path(), &["commit", "-q", "-am", "bad"]);
    git(
        bad.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    assert_eq!(
        cli(&[
            &bad.path().to_string_lossy(),
            "--list-ratchet",
            "--list",
            &l
        ])
        .0,
        2
    );
}
