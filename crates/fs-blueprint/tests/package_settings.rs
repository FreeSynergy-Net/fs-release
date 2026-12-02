#![cfg(target_os = "linux")]
//! `catalog/settings.toml` is packed (Pflicht, an empty list is valid) into the program package and the module package at the same relative path; `catalog/settings.json` is refused; the reader is fs-settings.
mod common;
use common::{cli, data, have_rpm, rpm, scratch};
use std::path::{Path, PathBuf};

const EMPTY: &str = "version = \"0.1\"\nsetting = []\n";
const ONE: &str = "version = \"0.1\"\n\n[[setting]]\nowner = \"OWNER\"\nkey = \"KEY\"\ngroup = \"view\"\n\n[setting.schema]\ntype = \"boolean\"\ndefault = false\n";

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

fn program(name: &str) -> PathBuf {
    let d = scratch(name);
    copy(&data("ok"), &d);
    d
}

fn make_program(d: &Path) -> (i32, String, PathBuf) {
    let out = d.join("out");
    let (code, o, e) = cli(&[
        "package",
        "rpm",
        d.join("scaffold.toml").to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    (
        code,
        format!("{o}{e}"),
        out.join("fs-demo-0.0.1-1.noarch.rpm"),
    )
}

fn module(name: &str) -> (PathBuf, PathBuf) {
    let d = scratch(name);
    std::fs::create_dir_all(d.join("catalog")).unwrap();
    for (f, t) in [
        ("catalog/commands.json", "[]"),
        ("catalog/forms.json", "{}"),
        ("catalog/settings.toml", EMPTY),
        ("metainfo.xml", "<component/>"),
        ("LICENSE-MIT", "MIT"),
        ("LICENSE-APACHE", "Apache"),
        ("service", "\u{7f}ELF"),
    ] {
        std::fs::write(d.join(f), t).unwrap();
    }
    let bin = d.join("service");
    (d, bin)
}

fn make_module(d: &Path, bin: &Path) -> (i32, String, PathBuf) {
    let out = d.join("out");
    let (code, o, e) = cli(&[
        "package",
        "module",
        d.to_str().unwrap(),
        "--name",
        "planning",
        "--pkg-version",
        "0.0.4",
        "--binary",
        bin.to_str().unwrap(),
        "--arch",
        "x86_64",
        "--out",
        out.to_str().unwrap(),
    ]);
    (
        code,
        format!("{o}{e}"),
        out.join("fs-module-planning-0.0.4-1.x86_64.rpm"),
    )
}

#[test]
fn the_program_package_carries_the_declaration_and_its_texts() {
    if !have_rpm() {
        return;
    }
    let d = program("ps-ok");
    let (code, msg, f) = make_program(&d);
    assert_eq!(code, 0, "{msg}");
    let list = rpm(&["-qpl"], &f);
    assert!(
        list.lines()
            .any(|l| l == "/usr/share/freesynergy/programs/demo/catalog/settings.toml"),
        "{list}"
    );
    // with a text folder the words go to catalog/texts, as in a module
    std::fs::create_dir_all(d.join("texts")).unwrap();
    std::fs::write(d.join("texts/en.mf2"), "hello = Hello\n").unwrap();
    std::fs::write(d.join("texts/de.mf2"), "hello = Hallo\n").unwrap();
    std::fs::remove_dir_all(d.join("out")).unwrap();
    let (code, msg, f) = make_program(&d);
    assert_eq!(code, 0, "{msg}");
    assert!(
        rpm(&["-qpl"], &f)
            .lines()
            .any(|l| l.starts_with("/usr/share/freesynergy/programs/demo/catalog/texts/")),
        "texts not packed"
    );
}

#[test]
fn a_program_without_the_declaration_or_with_one_of_another_owner_is_no_package() {
    let d = program("ps-bad");
    let file = d.join("catalog/settings.toml");
    std::fs::remove_file(&file).unwrap();
    let (code, msg, f) = make_program(&d);
    // `package rpm` runs the check first: the refusal is the finding of the check (exit 1)
    assert_eq!(code, 1, "{msg}");
    assert!(msg.contains("settings-missing"), "{msg}");
    assert!(!f.exists());
    std::fs::write(
        &file,
        ONE.replace("OWNER", "program.other")
            .replace("KEY", "program.other.x"),
    )
    .unwrap();
    let (code, msg, _) = make_program(&d);
    assert_eq!(code, 1, "{msg}");
    assert!(
        msg.contains("catalog-invalid{file=catalog/settings.toml, cause=owner}"),
        "{msg}"
    );
    // an entry of its own owner is fine, once its words are there (the check wants them)
    std::fs::create_dir_all(d.join("texts")).unwrap();
    std::fs::write(
        d.join("texts/en.mf2"),
        "setting-label-program-demo-x = Flag\n",
    )
    .unwrap();
    std::fs::write(
        d.join("texts/de.mf2"),
        "setting-label-program-demo-x = Schalter\n",
    )
    .unwrap();
    std::fs::write(
        &file,
        ONE.replace("OWNER", "program.demo")
            .replace("KEY", "program.demo.x"),
    )
    .unwrap();
    assert_eq!(make_program(&d).0, 0);
}

#[test]
fn the_module_package_needs_the_toml_and_refuses_the_json() {
    if !have_rpm() {
        return;
    }
    let (d, bin) = module("ps-mod");
    let (code, msg, f) = make_module(&d, &bin);
    assert_eq!(code, 0, "{msg}");
    assert!(rpm(&["-qpl"], &f)
        .lines()
        .any(|l| l == "/usr/libexec/freesynergy/modules/planning/catalog/settings.toml"));
    // the old file is refused, also next to the new one
    std::fs::write(d.join("catalog/settings.json"), "{}").unwrap();
    let (code, msg, _) = make_module(&d, &bin);
    assert_eq!(code, 2, "{msg}");
    assert!(msg.contains("settings-json-refused"), "{msg}");
    // no file at all
    std::fs::remove_file(d.join("catalog/settings.json")).unwrap();
    std::fs::remove_file(d.join("catalog/settings.toml")).unwrap();
    let (code, msg, _) = make_module(&d, &bin);
    assert_eq!(code, 2, "{msg}");
    assert!(msg.contains("settings-missing"), "{msg}");
    // an entry of another module is refused, one of its own passes
    std::fs::write(
        d.join("catalog/settings.toml"),
        ONE.replace("OWNER", "module.other")
            .replace("KEY", "module.other.x"),
    )
    .unwrap();
    assert_eq!(make_module(&d, &bin).0, 2);
    std::fs::write(
        d.join("catalog/settings.toml"),
        ONE.replace("OWNER", "module.planning")
            .replace("KEY", "module.planning.x"),
    )
    .unwrap();
    assert_eq!(make_module(&d, &bin).0, 0);
}

#[test]
fn the_install_roots_of_the_packers_are_the_places_of_fs_settings() {
    use fs_settings::{CatalogPlace, OwnerKind};
    assert_eq!(
        CatalogPlace::of(OwnerKind::Program).root(),
        fs_blueprint::package_rpm::PROGRAMS_DIR
    );
    assert_eq!(
        CatalogPlace::of(OwnerKind::Module).root(),
        fs_blueprint::package_module::MODULES_LIBEXEC
    );
}
