//! Pattern: Parameter Object (`[ci] release` of the manifest is the one value of the fs-release state) + Template Method (the generator fills the same templates with it; deviation: the steps are slots, no subclasses).
//! The pin is a value of the program, not a constant of the tool: the generator writes `@<sha>` of the manifest, the data job installs the tool from the same `<sha>`, so the drift check is an exact comparison.
mod support;
use fs_blueprint::cli::run;
use fs_blueprint::emit::skeleton::DEFAULT_RELEASE;
use fs_blueprint::Blueprint;
use std::path::{Path, PathBuf};
use support::{generate, FakeCatalog};

const PROBE: &str = include_str!("data/probe/scaffold.toml");
const OTHER: &str = "0123456789abcdef0123456789abcdef01234567";

fn with_ci(release: &str) -> String {
    format!("{PROBE}\n[ci]\nrelease = \"{release}\"\n")
}

fn file(text: &str, path: &str) -> String {
    let bp = Blueprint::from_toml(text).unwrap();
    generate(&bp, &FakeCatalog)
        .unwrap()
        .into_iter()
        .find(|a| a.path == path)
        .unwrap_or_else(|| panic!("no {path}"))
        .content
}

#[test]
fn a_manifest_without_ci_keeps_the_default_pin_of_the_tool() {
    for p in [
        ".github/workflows/check.yml",
        ".github/workflows/windows.yml",
    ] {
        let t = file(PROBE, p);
        assert!(t.contains(&format!("@{DEFAULT_RELEASE}")), "{p}");
    }
}

#[test]
fn the_release_of_the_manifest_is_the_pin_in_every_generated_line_and_the_default_is_gone() {
    for p in [
        ".github/workflows/check.yml",
        ".github/workflows/windows.yml",
    ] {
        let t = file(&with_ci(OTHER), p);
        assert!(
            !t.contains(DEFAULT_RELEASE),
            "{p}: the constant leaked: {t}"
        );
        for line in t.lines().filter(|l| l.contains("/fs-release")) {
            assert!(
                line.contains("FreeSynergy-Net/fs-release"),
                "{p}: wrong org: {line}"
            );
            assert!(
                line.ends_with(OTHER) || line.contains(&format!("--rev {OTHER} ")),
                "{p}: {line}"
            );
        }
    }
    // the data job installs the tool from the very value the callers are pinned to
    let w = file(&with_ci(OTHER), ".github/workflows/windows.yml");
    assert!(w.contains(&format!("--rev {OTHER} --locked")), "{w}");
}

#[test]
fn only_a_full_lower_case_sha_is_a_release() {
    for bad in [
        "",
        "v0.0.18",
        "main",
        "0123456789abcdef0123456789abcdef0123456",
        "0123456789abcdef0123456789abcdef012345678",
        "0123456789ABCDEF0123456789abcdef01234567",
        "0123456789abcdef0123456789abcdef0123456g",
    ] {
        let r = fs_blueprint::check_source(
            &with_ci(bad),
            &fs_blueprint::FileCatalog::builtin(),
            &support::FakeView::standard().with_talk(),
            &fs_blueprint::Rules::projekt(),
        );
        assert!(
            r.errors
                .iter()
                .any(|e| e.to_string() == format!("ci-release-invalid{{found={bad}}}")),
            "{bad:?}: {:?}",
            r.errors
        );
    }
    let ok = fs_blueprint::check_source(
        &with_ci(OTHER),
        &fs_blueprint::FileCatalog::builtin(),
        &support::FakeView::standard().with_talk(),
        &fs_blueprint::Rules::projekt(),
    );
    assert!(
        !ok.errors
            .iter()
            .any(|e| e.to_string().starts_with("ci-release-invalid")),
        "{:?}",
        ok.errors
    );
}

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/repos/ok")
}

fn cli(words: &[&str]) -> (i32, String) {
    let words: Vec<String> = words.iter().map(|w| (*w).to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&words, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap() + &String::from_utf8(err).unwrap(),
    )
}

fn new_with(name: &str, manifest: &str, extra: &[&str]) -> (i32, String, PathBuf) {
    let base =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ci-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (src, dir) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(src.join("forms")).unwrap();
    std::fs::write(src.join("scaffold.toml"), manifest).unwrap();
    std::fs::copy(
        example().join("forms/demo.toml"),
        src.join("forms/demo.toml"),
    )
    .unwrap();
    let mut words = vec![
        "new".to_string(),
        src.join("scaffold.toml").to_string_lossy().into_owned(),
        "--out".to_string(),
        dir.to_string_lossy().into_owned(),
    ];
    words.extend(extra.iter().map(|w| (*w).to_string()));
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    let (code, out) = cli(&refs);
    (code, out, dir)
}

fn manifest() -> String {
    std::fs::read_to_string(example().join("scaffold.toml")).unwrap()
}

#[test]
fn new_writes_the_known_pin_as_the_start_value_and_the_drift_check_is_exact() {
    let (code, out, dir) = new_with("start", &manifest(), &[]);
    assert_eq!(code, 0, "{out}");
    let written = std::fs::read_to_string(dir.join("scaffold.toml")).unwrap();
    assert!(
        written.ends_with(&format!("[ci]\nrelease = \"{DEFAULT_RELEASE}\"\n")),
        "{written}"
    );
    let (code, out) = cli(&["check", "--repo", &dir.to_string_lossy(), "--drift"]);
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("generated-changed"), "{out}");
}

#[test]
fn new_release_writes_that_value_and_the_generated_files_follow_it() {
    let (code, out, dir) = new_with("flag", &manifest(), &["--release", OTHER]);
    assert_eq!(code, 0, "{out}");
    let written = std::fs::read_to_string(dir.join("scaffold.toml")).unwrap();
    assert!(
        written.contains(&format!("release = \"{OTHER}\"")),
        "{written}"
    );
    let w = std::fs::read_to_string(dir.join(".github/workflows/windows.yml")).unwrap();
    assert!(w.contains(&format!("--rev {OTHER} --locked")), "{w}");
    assert!(!w.contains(DEFAULT_RELEASE), "{w}");
    let (code, out) = cli(&["check", "--repo", &dir.to_string_lossy(), "--drift"]);
    assert_eq!(code, 0, "{out}");
}

#[test]
fn changing_the_release_in_the_manifest_alone_is_drift_without_any_exception() {
    let (_, _, dir) = new_with("drift", &manifest(), &["--release", OTHER]);
    let p = dir.join("scaffold.toml");
    let t = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, t.replace(OTHER, DEFAULT_RELEASE)).unwrap();
    let (code, out) = cli(&["check", "--repo", &dir.to_string_lossy(), "--drift"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("generated-changed"), "{out}");
}

#[test]
fn new_refuses_a_release_flag_that_contradicts_the_manifest_and_a_bad_one() {
    let (code, out, _) = new_with(
        "clash",
        &with_ci(OTHER).replace(PROBE, &manifest()),
        &["--release", DEFAULT_RELEASE],
    );
    assert_ne!(code, 0, "{out}");
    let (code, out, _) = new_with("bad", &manifest(), &["--release", "v0.0.18"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("ci-release-invalid"), "{out}");
}

#[test]
fn a_manifest_that_has_the_value_is_kept_as_it_is() {
    let m = format!("{}\n[ci]\nrelease = \"{OTHER}\"\n", manifest());
    let (code, out, dir) = new_with("keep", &m, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        std::fs::read_to_string(dir.join("scaffold.toml")).unwrap(),
        m
    );
}
