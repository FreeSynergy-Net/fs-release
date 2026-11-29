//! `[[frontend]]` is a LIST (user rule: several working frontends per program): one table per frontend, at least one, unique standards and layout paths; the generator writes one manifest and one seed per frontend.
mod support;
use fs_blueprint::{Artifact, Blueprint, Class};
use support::{edit, generate, run, FakeCatalog, TASKS};

const BOARD: &str = "[[frontend]]\nstandard = \"board\"\nlayout = \"forms/board.toml\"\ncovers = [\"Items.list\", \"Items.query\", \"Items.create\", \"Items.editIf\", \"Items.readiness\"]\n";
const LIST: &str =
    "\n[[frontend]]\nstandard = \"list\"\nlayout = \"forms/list.toml\"\ncovers = \"all\"\n";

fn two() -> String {
    edit(TASKS, BOARD, &format!("{BOARD}{LIST}"))
}

fn has(src: &str, text: &str) -> bool {
    run(src, true).errors.iter().any(|e| e.to_string() == text)
}

fn out(src: &str) -> Vec<Artifact> {
    generate(&Blueprint::from_toml(src).unwrap(), &FakeCatalog).unwrap()
}

#[test]
fn two_frontends_are_a_valid_blueprint() {
    // the fake catalog does not know the module tags of the example: that is the only finding the example has
    let report = run(&two(), true);
    assert!(
        report.errors.iter().all(|e| e.code == "version-unknown"),
        "{:?}",
        report.errors
    );
}

#[test]
fn the_old_single_table_is_refused_there_is_no_old_format() {
    let old = edit(TASKS, "[[frontend]]", "[frontend]");
    assert!(run(&old, true).has("parse-error"));
}

#[test]
fn a_blueprint_without_a_frontend_or_with_an_empty_list_is_red() {
    let none = edit(TASKS, BOARD, "");
    assert!(
        has(&none, "field-missing{table=, field=frontend}"),
        "{:?}",
        run(&none, true).errors
    );
    let empty = edit(&none, "schema = 2\n", "schema = 2\nfrontend = []\n");
    assert!(has(&empty, "field-empty{table=blueprint, field=frontend}"));
}

#[test]
fn a_finding_names_the_index_of_its_frontend() {
    let src = edit(&two(), "standard = \"list\"", "standard = \"\"");
    assert!(has(&src, "field-empty{table=frontend[1], field=standard}"));
    let src = edit(&two(), "standard = \"list\"", "standard = \"Not Kebab\"");
    assert!(has(
        &src,
        "name-case{key=frontend[1].standard, found=Not Kebab}"
    ));
    let src = edit(&two(), "covers = \"all\"", "covers = []");
    assert!(has(&src, "field-empty{table=frontend[1], field=covers}"));
}

#[test]
fn a_finding_of_a_layout_names_its_path() {
    let src = edit(
        &two(),
        "layout = \"forms/list.toml\"",
        "layout = \"forms/missing.toml\"",
    );
    assert!(has(&src, "layout-not-found{path=forms/missing.toml}"));
    assert!(!has(&src, "layout-not-found{path=forms/board.toml}"));
}

#[test]
fn standards_and_layout_paths_are_unique() {
    let same_standard = edit(&two(), "standard = \"list\"", "standard = \"board\"");
    assert!(has(
        &same_standard,
        "duplicate{table=frontend.standard, name=board}"
    ));
    let same_layout = edit(
        &two(),
        "layout = \"forms/list.toml\"",
        "layout = \"forms/board.toml\"",
    );
    assert!(has(
        &same_layout,
        "duplicate{table=frontend.layout, name=forms/board.toml}"
    ));
}

#[test]
fn every_frontend_gets_its_manifest_its_seed_and_an_entry_in_the_package_layout() {
    let a = out(&two());
    for path in [
        "packaging/frontends/fs-tasks-board.metainfo.xml",
        "packaging/frontends/fs-tasks-list.metainfo.xml",
        "packaging/layout/fs-tasks-layout.toml",
    ] {
        assert!(a.iter().any(|x| x.path == path), "{path}");
    }
    for path in ["forms/board.toml", "forms/list.toml"] {
        let seed = a
            .iter()
            .find(|x| x.path == path)
            .unwrap_or_else(|| panic!("no seed {path}"));
        assert_eq!(seed.class, Class::Seed, "{path}");
    }
    let pkg = a
        .iter()
        .find(|x| x.path == "packaging/layout/fs-tasks-layout.toml")
        .unwrap();
    let t: toml::Table = toml::from_str(pkg.content.split_once('\n').unwrap().1).unwrap();
    let files = t["file"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["frontend"].as_str(), Some("board"));
    assert_eq!(files[1]["frontend"].as_str(), Some("list"));
    assert_eq!(files[1]["path"].as_str(), Some("forms/list.toml"));
    assert_eq!(files[1]["covers"].as_str(), Some("all"));
    let seed = a.iter().find(|x| x.path == "forms/list.toml").unwrap();
    assert!(seed.content.contains("id = \"list\""), "{}", seed.content);
}
