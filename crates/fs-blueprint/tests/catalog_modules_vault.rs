//! The shipped catalog knows the capability key `vault` (fs-interfaces v0.4.0, planned) and the module `vault` (repo fs-module-vault, no tag yet): a blueprint of fs-vault gets no `capability-unknown` and no `module-unknown`; the version stays refused until the repo is tagged.
mod support;
use fs_blueprint::{check_source, FileCatalog, KitCatalog, Report, Rules};
use support::{FakeView, TASKS};

fn blueprint(module: &str, version: &str) -> String {
    TASKS
        .replace("capability = \"tasks\"", "capability = \"vault\"")
        .replace("fs-todo", module)
        .replace(
            &format!("name = \"{module}\"\nkind = \"standard\"\nversion = \"0.0.1\""),
            &format!("name = \"{module}\"\nkind = \"standard\"\nversion = \"{version}\""),
        )
}

fn check(src: &str) -> Report {
    check_source(
        src,
        &FileCatalog::builtin(),
        &FakeView::standard().with_talk(),
        &Rules::projekt(),
    )
}

fn has(r: &Report, code: &str) -> bool {
    r.errors.iter().any(|e| e.to_string() == code)
}

#[test]
fn the_shipped_catalog_lists_the_capability_vault_and_the_module_vault_without_a_tag() {
    let c = FileCatalog::builtin();
    assert!(c.capability_known("vault"));
    let m = c.module("vault").expect("listed");
    assert!(m.tags.is_empty(), "the repo has no tag: {:?}", m.tags);
    assert!(
        c.module("fs-module-vault").is_none(),
        "the repo name is not a module name"
    );
}

#[test]
fn the_check_knows_the_capability_and_the_module() {
    let r = check(&blueprint("vault", "0.0.1"));
    assert!(!has(&r, "capability-unknown{key=vault}"), "{:?}", r.errors);
    assert!(!has(&r, "module-unknown{name=vault}"), "{:?}", r.errors);
}

#[test]
fn a_version_is_refused_until_the_repo_has_a_tag() {
    let r = check(&blueprint("vault", "0.0.1"));
    assert!(
        has(&r, "version-unknown{module=vault, version=0.0.1}"),
        "{:?}",
        r.errors
    );
}

/// The catalog lists every key of `capabilities.txt` of fs-interfaces v0.4.0 that the vault, the messenger and the render modules need (a sample, not the whole file).
#[test]
fn the_catalog_follows_fs_interfaces_v0_4_0() {
    let c = FileCatalog::builtin();
    for key in [
        "vault",
        "vault.input",
        "vault.read",
        "messenger",
        "groups",
        "render.html",
        "identity.oidc",
        "settings",
    ] {
        assert!(c.capability_known(key), "{key}");
    }
    assert!(c.capability_known("forms"));
    assert!(!c.capability_known("calendars"));
}
