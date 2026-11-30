//! Rule C: the dependency graph of a throw-away workspace (path dependencies only, no network).

use std::fs;
use std::path::Path;

use fs_neutral_check::{scan, Mode};
use tempfile::TempDir;

/// `crates`: (name, dependencies text); every crate is a member, `blinc-stub` is the toolkit.
fn workspace(crates: &[(&str, &str)], rules: &str) -> TempDir {
    let d = TempDir::new().unwrap();
    let members: Vec<String> = crates
        .iter()
        .map(|(n, _)| format!("\"crates/{n}\""))
        .collect();
    fs::write(
        d.path().join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [{}]\n",
            members.join(", ")
        ),
    )
    .unwrap();
    for (name, deps) in crates {
        let dir = d.path().join("crates").join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{deps}\n"
            ),
        )
        .unwrap();
    }
    if !rules.is_empty() {
        fs::write(d.path().join(".fs-rules.toml"), rules).unwrap();
    }
    d
}

fn lines(root: &Path) -> Vec<String> {
    scan(root)
        .findings
        .iter()
        .map(ToString::to_string)
        .collect()
}

const TOOLKIT: (&str, &str) = ("blinc-stub", "");
const GUI: (&str, &str) = (
    "gui",
    "[dependencies]\nblinc-stub = { path = \"../blinc-stub\" }\n",
);

#[test]
fn without_the_list_the_rule_is_off() {
    let d = workspace(&[TOOLKIT, GUI], "");
    assert_eq!(
        lines(d.path()).len(),
        0,
        "rule C needs `[neutral] blinc-crates`"
    );
    let d = workspace(
        &[TOOLKIT, GUI],
        "[[neutral.allow]]\npath = \"x\"\nreason = \"r\"\n",
    );
    assert_eq!(
        lines(d.path()).len(),
        0,
        "an allow entry alone does not switch rule C on"
    );
}

#[test]
fn listed_crates_may_use_the_toolkit() {
    let d = workspace(
        &[TOOLKIT, GUI],
        "[neutral]\nblinc-crates = [\"gui\", \"blinc-stub\"]\n",
    );
    assert_eq!(lines(d.path()).len(), 0, "listed");
}

#[test]
fn direct_dependency_of_an_unlisted_crate_is_a_finding() {
    let d = workspace(
        &[TOOLKIT, GUI],
        "[neutral]\nblinc-crates = [\"blinc-stub\"]\n",
    );
    let got = lines(d.path());
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].starts_with("crates/gui/Cargo.toml:1: C: gui -> blinc-stub"),
        "{}",
        got[0]
    );
}

#[test]
fn transitive_dependency_is_a_finding_with_the_chain() {
    let form = ("form", "[dependencies]\ngui = { path = \"../gui\" }\n");
    let d = workspace(
        &[TOOLKIT, GUI, form],
        "[neutral]\nblinc-crates = [\"gui\", \"blinc-stub\"]\n",
    );
    let got = lines(d.path());
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].contains("C: form -> gui -> blinc-stub"),
        "{}",
        got[0]
    );
}

#[test]
fn dev_and_build_dependencies_do_not_count() {
    let dev = (
        "dev",
        "[dev-dependencies]\nblinc-stub = { path = \"../blinc-stub\" }\n",
    );
    let build = (
        "bld",
        "[build-dependencies]\nblinc-stub = { path = \"../blinc-stub\" }\n",
    );
    let d = workspace(
        &[TOOLKIT, dev, build],
        "[neutral]\nblinc-crates = [\"blinc-stub\"]\n",
    );
    assert_eq!(lines(d.path()).len(), 0, "normal dependencies only");
}

#[test]
fn a_neutral_crate_is_green_and_an_exception_covers_a_finding() {
    let pure = ("pure", "");
    let rules = "[neutral]\nblinc-crates = [\"blinc-stub\"]\n[[neutral.allow]]\npath = \"crates/gui/Cargo.toml\"\nreason = \"moves next week\"\n";
    let d = workspace(&[TOOLKIT, GUI, pure], rules);
    let r = scan(d.path());
    assert_eq!(r.findings.len(), 0, "{:?}", r.findings);
    assert_eq!(r.code(Mode::Block), 0);
}

#[test]
fn a_broken_workspace_is_an_error_not_silence() {
    let d = TempDir::new().unwrap();
    fs::write(d.path().join("Cargo.toml"), "[workspace\n").unwrap();
    fs::write(
        d.path().join(".fs-rules.toml"),
        "[neutral]\nblinc-crates = []\n",
    )
    .unwrap();
    let r = scan(d.path());
    assert_eq!(r.errors.len(), 1, "{:?}", r.errors);
    assert_eq!(r.code(Mode::Block), 2);
}

#[test]
fn toolkit_behind_an_optional_feature_is_found() {
    // The default build has no toolkit; the feature `headless` pulls it in (fs-components-replay): the graph of all features counts.
    let deps = "[dependencies]\nblinc-stub = { path = \"../blinc-stub\", optional = true }\n[features]\nheadless = [\"dep:blinc-stub\"]\n";
    let d = workspace(
        &[TOOLKIT, ("replay", deps)],
        "[neutral]\nblinc-crates = [\"blinc-stub\"]\n",
    );
    let got = lines(d.path());
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("C: replay -> blinc-stub"), "{}", got[0]);
}
