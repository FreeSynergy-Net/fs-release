//! Pattern: Golden master (the rows of the Upgrade table that `replaces` adds to the `WiX` source, read back as XML; the old `UpgradeCode` is compared with the one of a really generated old package) – runs on every system, no `WiX` needed.
mod common;
use common::{cli, data, scratch};
use fs_blueprint::package_msi::{upgrade_code, Art};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn wxs(out: &Path) -> String {
    std::fs::read_to_string(out.join("main.wxs")).unwrap()
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let t = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &t);
        } else {
            std::fs::copy(e.path(), t).unwrap();
        }
    }
}

/// The demo program with `extra` written after the `[program]` line; the MSI source goes to `<dir>/out`.
fn demo_msi(name: &str, extra: &str) -> (i32, String, PathBuf) {
    let dir = scratch(name);
    copy_dir(&data("ok"), &dir);
    let file = dir.join("scaffold.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        text.replacen("[program]\n", &format!("[program]\n{extra}\n"), 1),
    )
    .unwrap();
    let out = dir.join("out");
    let (code, o, e) = cli(&[
        "package",
        "msi",
        "data",
        file.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    (code, format!("{o}{e}"), out)
}

/// The rows `<Upgrade Id=..><UpgradeVersion ../></Upgrade>` of the source: (id, attributes of the version row).
fn upgrade_rows(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let doc = roxmltree::Document::parse(text).unwrap();
    doc.descendants()
        .filter(|n| n.tag_name().name() == "Upgrade")
        .map(|n| {
            let v = n
                .children()
                .find(|c| c.tag_name().name() == "UpgradeVersion")
                .expect("an UpgradeVersion in every Upgrade");
            (
                n.attribute("Id").unwrap().to_string(),
                v.attributes()
                    .map(|a| (a.name().to_string(), a.value().to_string()))
                    .collect(),
            )
        })
        .collect()
}

fn attr<'a>(row: &'a [(String, String)], name: &str) -> &'a str {
    &row.iter().find(|(k, _)| k == name).unwrap().1
}

#[test]
fn without_replaces_there_is_no_upgrade_row() {
    let (code, text, out) = demo_msi("msi-repl-none", "");
    assert_eq!(code, 0, "{text}");
    let source = wxs(&out);
    assert_eq!(upgrade_rows(&source), Vec::new());
    assert!(!source.contains("<Upgrade") && !source.contains("FSREPLACED"));
    assert!(source.contains("<MajorUpgrade "));
}

#[test]
fn replaces_becomes_a_row_of_the_upgrade_table_for_the_old_upgrade_code() {
    let (code, text, out) = demo_msi(
        "msi-repl-one",
        "replaces = [{ id = \"fs-packages\", below = \"0.0.23\" }]",
    );
    assert_eq!(code, 0, "{text}");
    let source = wxs(&out);
    let rows = upgrade_rows(&source);
    assert_eq!(rows.len(), 1, "{source}");
    let (id, v) = &rows[0];
    // no kind given: the old package is of the kind of the new one (data), made by the same function as the build of the old package
    assert_eq!(id, &upgrade_code(Art::Data, "fs-packages"));
    assert_eq!(attr(v, "Minimum"), "0.0.0");
    assert_eq!(attr(v, "IncludeMinimum"), "yes");
    assert_eq!(attr(v, "Maximum"), "0.0.23");
    assert_eq!(
        attr(v, "IncludeMaximum"),
        "no",
        "the version below is not replaced"
    );
    assert_eq!(attr(v, "OnlyDetect"), "no");
    assert_eq!(attr(v, "Property"), "FSREPLACED1");
    // the package never finds itself, and its own line stays
    let own = upgrade_code(Art::Data, "fs-demo");
    assert_ne!(id, &own);
    assert!(source.contains(&format!("UpgradeCode=\"{own}\"")));
    assert!(source.contains("<MajorUpgrade "));
}

#[test]
fn the_old_code_is_the_one_the_old_package_was_built_with() {
    // the old fs-packages was an app (cargo package fs-packages): build it as before and read its UpgradeCode
    let old = scratch("msi-repl-old-app");
    let (c, _, e) = cli(&[
        "package",
        "msi",
        "app",
        "--name",
        "fs-packages",
        "--bin",
        "fs-packages",
        "--out",
        old.to_str().unwrap(),
    ]);
    assert_eq!(c, 0, "{e}");
    let built = wxs(&old);
    let (code, text, out) = demo_msi(
        "msi-repl-app",
        "replaces = [{ id = \"fs-packages\", below = \"0.0.23\", kind = \"app\" }, { id = \"fs-old-data\", below = \"1.2.3\" }]",
    );
    assert_eq!(code, 0, "{text}");
    let rows = upgrade_rows(&wxs(&out));
    assert_eq!(rows.len(), 2);
    assert!(
        built.contains(&format!("UpgradeCode=\"{}\"", rows[0].0))
            || built.contains(&format!("UpgradeCode=\"{}\"", rows[1].0)),
        "the row of the app is the UpgradeCode of the built old app"
    );
    let props: HashSet<&str> = rows.iter().map(|(_, v)| attr(v, "Property")).collect();
    assert_eq!(props.len(), 2, "one property for each row");
    for p in props {
        assert!(p
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'));
    }
    let ids: HashSet<&String> = rows.iter().map(|(i, _)| i).collect();
    assert_eq!(ids.len(), 2);
    assert!(rows.iter().any(
        |(i, v)| i == &upgrade_code(Art::App, "fs-packages") && attr(v, "Maximum") == "0.0.23"
    ));
    assert!(rows.iter().any(
        |(i, v)| i == &upgrade_code(Art::Data, "fs-old-data") && attr(v, "Maximum") == "1.2.3"
    ));
}

#[test]
fn an_unknown_kind_in_replaces_is_refused() {
    let (code, text, _) = demo_msi(
        "msi-repl-kind",
        "replaces = [{ id = \"fs-packages\", below = \"0.0.23\", kind = \"exe\" }]",
    );
    assert_ne!(code, 0);
    assert!(text.contains("replaces-kind-invalid{found=exe}"), "{text}");
}
