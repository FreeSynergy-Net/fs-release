//! The settings of a program are DATA in `catalog/settings.toml` (version "0.1", read by fs-settings): there, readable, owned by the program, every key worded in en and de; `[[setting]]` in scaffold.toml is `setting-moved`.
mod support;
use fs_blueprint::emit::artifact::{Class, Emitter};
use fs_blueprint::emit::settings::{Settings, EMPTY, PATH};
use fs_blueprint::{Blueprint, Rules};
use support::{generate, run_with, FakeCatalog, FakeView, TASKS};

const ONE: &str = "version = \"0.1\"\n\n[[setting]]\nowner = \"program.tasks\"\nkey = \"program.tasks.view\"\ngroup = \"view\"\n\n[setting.schema]\ntype = \"string\"\nenum = [\"board\", \"list\"]\ndefault = \"board\"\n";
const LABEL_EN: &str = "setting-label-program-tasks-view = View\n";
const LABEL_DE: &str = "setting-label-program-tasks-view = Ansicht\n";

fn view(settings: Option<&str>, en: Option<&str>, de: Option<&str>) -> FakeView {
    let mut v = FakeView::standard();
    v.files.remove(PATH);
    v.contents.remove(PATH);
    for (p, c) in [(PATH, settings), ("texts/en.mf2", en), ("texts/de.mf2", de)] {
        if let Some(c) = c {
            v.files.insert(p.to_string());
            v.contents.insert(p.to_string(), c.to_string());
        }
    }
    v
}

fn codes(v: FakeView) -> Vec<String> {
    let r = run_with(TASKS, v.with_talk(), &Rules::projekt());
    // the fake catalog has no tag of fs-todo: the two version findings are there without any setting, the settings add nothing
    r.errors
        .iter()
        .filter(|e| !e.code.starts_with("version-unknown"))
        .map(ToString::to_string)
        .collect()
}

#[test]
fn an_empty_declaration_is_valid_and_needs_no_words() {
    assert_eq!(codes(view(Some(EMPTY), None, None)), Vec::<String>::new());
}

#[test]
fn a_missing_declaration_is_settings_missing() {
    assert_eq!(
        codes(view(None, None, None)),
        ["settings-missing{path=catalog/settings.toml}"]
    );
}

#[test]
fn a_declaration_of_the_program_with_both_words_is_valid() {
    assert_eq!(
        codes(view(Some(ONE), Some(LABEL_EN), Some(LABEL_DE))),
        Vec::<String>::new()
    );
}

#[test]
fn a_key_without_its_word_in_one_language_is_text_pair() {
    assert_eq!(
        codes(view(Some(ONE), Some(LABEL_EN), None)),
        ["text-pair{key=setting-label-program-tasks-view, missing=de}"]
    );
    assert_eq!(
        codes(view(Some(ONE), None, None)).len(),
        2,
        "both languages are asked for"
    );
}

#[test]
fn a_declaration_of_another_owner_is_catalog_invalid_owner() {
    let other = ONE.replace("program.tasks", "program.other");
    assert_eq!(
        codes(view(Some(&other), Some(LABEL_EN), Some(LABEL_DE))),
        ["catalog-invalid{file=catalog/settings.toml, cause=owner}"]
    );
}

#[test]
fn a_file_the_reader_refuses_is_passed_on_as_catalog_invalid() {
    let broken = ONE.replace("version = \"0.1\"", "version = \"9\"");
    assert_eq!(
        codes(view(Some(&broken), Some(LABEL_EN), Some(LABEL_DE))),
        ["catalog-invalid{file=catalog/settings.toml, cause=field}"]
    );
    let twice = format!("{ONE}\n{}", &ONE[ONE.find("[[setting]]").unwrap()..]);
    assert_eq!(
        codes(view(Some(&twice), Some(LABEL_EN), Some(LABEL_DE))),
        ["catalog-invalid{file=catalog/settings.toml, cause=duplicate-key}"]
    );
}

#[test]
fn a_setting_table_in_scaffold_toml_is_setting_moved() {
    let old = format!("{TASKS}\n[[setting]]\nkey = \"theme\"\ntype = \"choice\"\ndefault = \"dark\"\nlabel = {{ en = \"Theme\", de = \"Darstellung\" }}\n");
    let r = support::run(&old, true);
    assert_eq!(r.codes(), ["setting-moved"]);
}

#[test]
fn the_emitter_makes_the_empty_declaration_once_as_a_seed() {
    let bp = Blueprint::from_toml(TASKS).unwrap();
    let a = generate(&bp, &FakeCatalog).unwrap();
    let f = a.iter().find(|x| x.path == PATH).expect("settings.toml");
    assert_eq!(f.class, Class::Seed);
    assert!(f.content.ends_with(EMPTY), "{}", f.content);
    // what it writes is valid for the reader
    assert!(fs_settings::CatalogFile::parse(&f.content, PATH).is_ok());
    assert_eq!(Settings.emit(&bp, &FakeCatalog).unwrap()[0].content, EMPTY);
}
