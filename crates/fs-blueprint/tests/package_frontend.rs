#![cfg(target_os = "linux")]
//! Pattern: none (test). Work package N1: every `[[frontend]]` is a package of its own `fs-frontend-<program>-<id>` (read back with the system `rpm -qp`): `Provides:
//! fs-frontend(<program>) = <version>`, `Requires: fs-<program> >= <version>`, manifest and layout below `/usr/share/freesynergy/frontends/<program>/`; until N3 the program package still
//! carries the layout too (both packages) and `Recommends:` the frontend with `recommended = true` (at most one per program).
mod common;
use common::{cli, data, have_rpm, rpm, scratch};
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let t = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &t);
        } else {
            std::fs::copy(e.path(), t).unwrap();
        }
    }
}

/// The demo folder; `extra` is written after the `layout` line of its one frontend.
fn folder(name: &str, extra: &str) -> PathBuf {
    let dir = scratch(name);
    copy(&data("ok"), &dir);
    let file = dir.join("scaffold.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    let text = text.replacen(
        "layout = \"forms/demo.toml\"\n",
        &format!("layout = \"forms/demo.toml\"\n{extra}\n"),
        1,
    );
    std::fs::write(&file, text).unwrap();
    dir
}

fn make(dir: &Path, kind: &str) -> (i32, String) {
    let bp = dir.join("scaffold.toml");
    let (code, o, e) = cli(&[
        "package",
        kind,
        bp.to_str().unwrap(),
        "--out",
        dir.join("out").to_str().unwrap(),
    ]);
    (code, format!("{o}{e}"))
}

fn files(dir: &Path, rpm_file: &str) -> String {
    rpm(&["-qpl"], &dir.join("out").join(rpm_file))
}

const FRONTEND: &str = "fs-frontend-demo-board-0.0.1-1.noarch.rpm";
const PROGRAM: &str = "fs-demo-0.0.1-1.noarch.rpm";

#[test]
fn the_frontend_is_a_package_of_its_own_that_provides_and_requires_the_program() {
    if !have_rpm() {
        return;
    }
    let dir = folder("fe-own", "");
    let (code, text) = make(&dir, "frontend");
    assert_eq!(code, 0, "{text}");
    let f = dir.join("out").join(FRONTEND);
    let pr = rpm(&["-qp", "--provides"], &f);
    assert!(pr.lines().any(|l| l == "fs-frontend(demo) = 0.0.1"), "{pr}");
    let rq = rpm(&["-qpR"], &f);
    assert!(rq.lines().any(|l| l == "fs-demo >= 0.0.1"), "{rq}");
    let ls = files(&dir, FRONTEND);
    for want in [
        "/usr/share/freesynergy/frontends/demo/board.metainfo.xml",
        "/usr/share/freesynergy/frontends/demo/forms/demo.toml",
    ] {
        assert!(ls.lines().any(|l| l == want), "{want}: {ls}");
    }
}

#[test]
fn the_layout_is_in_both_packages_until_n3_and_the_other_forms_stay_in_the_program() {
    if !have_rpm() {
        return;
    }
    let dir = folder("fe-none", "");
    std::fs::write(dir.join("forms/other.toml"), "x = 1\n").unwrap();
    let (code, text) = make(&dir, "rpm");
    assert_eq!(code, 0, "{text}");
    let ls = files(&dir, PROGRAM);
    // until N3 (the starter looks into the frontend package) the layout is in BOTH packages; the paths differ, so no file conflict
    assert!(ls.contains("programs/demo/forms/demo.toml"), "{ls}");
    assert!(ls.contains("programs/demo/forms/other.toml"), "{ls}");
    assert_eq!(make(&dir, "frontend").0, 0);
    let fe = files(&dir, FRONTEND);
    assert!(fe.contains("frontends/demo/forms/demo.toml"), "{fe}");
    assert_eq!(
        rpm(&["-qp", "--recommends"], &dir.join("out").join(PROGRAM)).trim(),
        ""
    );
}

#[test]
fn the_recommended_frontend_becomes_a_recommends_of_the_program_package() {
    if !have_rpm() {
        return;
    }
    let dir = folder("fe-rec", "recommended = true");
    let (code, text) = make(&dir, "rpm");
    assert_eq!(code, 0, "{text}");
    let rc = rpm(&["-qp", "--recommends"], &dir.join("out").join(PROGRAM));
    assert_eq!(
        rc.lines().collect::<Vec<_>>(),
        ["fs-frontend-demo-board >= 0.0.1"],
        "{rc}"
    );
    // a weak dependency: never a hard Requires
    let rq = rpm(&["-qpR"], &dir.join("out").join(PROGRAM));
    assert!(!rq.contains("fs-frontend"), "{rq}");
}

#[test]
fn two_recommended_frontends_stop_the_check_with_a_code_in_both_languages() {
    let dir = folder("fe-two", "recommended = true");
    let file = dir.join("scaffold.toml");
    let mut text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        dir.join("forms/two.toml"),
        std::fs::read(dir.join("forms/demo.toml")).unwrap(),
    )
    .unwrap();
    text.push_str("\n[[frontend]]\nstandard = \"list\"\nlayout = \"forms/two.toml\"\ncovers = \"all\"\nrecommended = true\n");
    std::fs::write(&file, text).unwrap();
    let (code, text) = make(&dir, "frontend");
    assert_ne!(code, 0, "{text}");
    assert!(
        text.contains("frontend-recommended-twice{names=board, list}"),
        "{text}"
    );
    assert!(!dir.join("out").exists());
    for lang in ["en", "de"] {
        let m = fs_blueprint::messages::message("frontend-recommended-twice", lang).unwrap();
        assert!(m.contains("{$names}"), "{lang}");
    }
}

#[test]
fn one_recommended_and_one_plain_frontend_make_two_packages() {
    if !have_rpm() {
        return;
    }
    let dir = folder("fe-pair", "recommended = true");
    let file = dir.join("scaffold.toml");
    let mut text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        dir.join("forms/two.toml"),
        std::fs::read(dir.join("forms/demo.toml")).unwrap(),
    )
    .unwrap();
    text.push_str(
        "\n[[frontend]]\nstandard = \"list\"\nlayout = \"forms/two.toml\"\ncovers = \"all\"\n",
    );
    std::fs::write(&file, text).unwrap();
    let (code, text) = make(&dir, "frontend");
    assert_eq!(code, 0, "{text}");
    assert!(dir.join("out").join(FRONTEND).exists());
    assert!(dir
        .join("out/fs-frontend-demo-list-0.0.1-1.noarch.rpm")
        .exists());
}

#[test]
fn the_manifest_in_the_package_passes_appstreamcli_validate() {
    if !have_rpm() {
        return;
    }
    if Command::new("appstreamcli")
        .arg("--version")
        .output()
        .is_err()
    {
        eprintln!("NOT RUN: appstreamcli is not installed");
        return;
    }
    let dir = folder("fe-as", "");
    let (code, text) = make(&dir, "frontend");
    assert_eq!(code, 0, "{text}");
    let out = Command::new("sh")
        .arg("-c")
        .arg(format!(
            "rpm2cpio '{}' | cpio -i --to-stdout '*.metainfo.xml' 2>/dev/null",
            dir.join("out").join(FRONTEND).display()
        ))
        .output()
        .unwrap();
    let xml = dir.join("board.metainfo.xml");
    std::fs::write(&xml, &out.stdout).unwrap();
    let v = Command::new("appstreamcli")
        .args(["validate", "--no-net"])
        .arg(&xml)
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&v.stdout),
        String::from_utf8_lossy(&v.stderr)
    );
    // errors fail; a pedantic note (no screenshots, no developer) is not asked for an addon
    assert!(!said.contains("E:"), "{said}");
}
