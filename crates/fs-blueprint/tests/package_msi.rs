//! Pattern: Golden master (also the rows of the Upgrade table for `replaces`: read back as XML, the old `UpgradeCode` compared with the one of the built old package; the `WiX` source and the stage folder of `package msi app|module|data` are read back as XML and as files; the `UpgradeCode` is pinned) – runs on every system, no `WiX` needed.
mod common;
use common::{cli, data, scratch};
use fs_blueprint::package_msi::{upgrade_code, Art};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn module_folder(name: &str) -> (PathBuf, PathBuf) {
    let d = scratch(name);
    std::fs::create_dir_all(d.join("catalog")).unwrap();
    for (f, t) in [
        ("catalog/commands.json", "[]"),
        ("catalog/forms.json", "{}"),
        ("metainfo.xml", "<component/>"),
        ("LICENSE-MIT", "MIT"),
        ("LICENSE-APACHE", "Apache"),
        ("service.exe", "MZ"),
    ] {
        std::fs::write(d.join(f), t).unwrap();
    }
    (d.clone(), d.join("service.exe"))
}

fn wxs(out: &Path) -> String {
    std::fs::read_to_string(out.join("main.wxs")).unwrap()
}

/// Every id is unique, every Component is referenced exactly once, and the file sources are the ones asked for.
fn check_wxs(text: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(text).expect("the WiX source is well formed XML");
    let mut ids = HashSet::new();
    let (mut comps, mut refs, mut sources) = (HashSet::new(), HashSet::new(), Vec::new());
    for n in doc.descendants().filter(roxmltree::Node::is_element) {
        if let Some(id) = n.attribute("Id") {
            if n.tag_name().name() != "ComponentRef" {
                assert!(ids.insert(id.to_string()), "duplicate id {id}");
            }
        }
        match n.tag_name().name() {
            "Component" => {
                comps.insert(n.attribute("Id").unwrap().to_string());
            }
            "ComponentRef" => {
                assert!(refs.insert(n.attribute("Id").unwrap().to_string()));
            }
            "File" => sources.push(n.attribute("Source").unwrap().to_string()),
            "Permission" | "PermissionEx" => panic!("no explicit rights: files inherit"),
            _ => {}
        }
    }
    assert_eq!(comps, refs, "every component is in the feature once");
    sources
}

#[test]
fn the_upgrade_code_is_fixed_per_kind_and_name() {
    assert_eq!(
        upgrade_code(Art::Module, "fs-module-planning"),
        upgrade_code(Art::Module, "fs-module-planning")
    );
    assert_ne!(
        upgrade_code(Art::Module, "fs-module-planning"),
        upgrade_code(Art::Module, "fs-module-person")
    );
    assert_ne!(upgrade_code(Art::App, "x"), upgrade_code(Art::Data, "x"));
    // pinned: a change of this value breaks the update of every installed package (a new product instead of an upgrade)
    assert_eq!(
        upgrade_code(Art::Module, "fs-module-planning"),
        "551A1E0F-8ABD-5BF2-95F9-3A6BD3132633"
    );
}

#[test]
fn a_module_goes_to_modules_name_service_exe() {
    let (d, bin) = module_folder("msi-module");
    let out = scratch("msi-module-out");
    let (code, _, e) = cli(&[
        "package",
        "msi",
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
    assert_eq!(code, 0, "{e}");
    let text = wxs(&out);
    let sources = check_wxs(&text);
    assert!(
        sources.contains(&"$(var.Stage)\\service.exe".to_string()),
        "{sources:?}"
    );
    assert!(sources.contains(&"$(var.Stage)\\catalog\\commands.json".to_string()));
    assert!(text.contains(&format!(
        "UpgradeCode=\"{}\"",
        upgrade_code(Art::Module, "fs-module-planning")
    )));
    assert!(
        text.contains("Name=\"FreeSynergy\"")
            && text.contains("Name=\"modules\"")
            && text.contains("Name=\"planning\"")
    );
    assert!(
        text.contains("Id=\"ProgramFiles64Folder\"")
            && text.contains("Platform=\"x64\"")
            && text.contains("perMachine")
    );
    assert!(!text.contains("fs-starter\\bin") && !text.contains("Name=\"bin\""));
    for f in [
        "service.exe",
        "catalog/commands.json",
        "catalog/forms.json",
        "metainfo.xml",
        "LICENSE-MIT",
        "LICENSE-APACHE",
    ] {
        assert!(out.join("stage").join(f).is_file(), "{f} is staged");
    }
    // the version is no part of the source: the same UpgradeCode and the same text for the next version
    let again = scratch("msi-module-out2");
    let (code, ..) = cli(&[
        "package",
        "msi",
        "module",
        d.to_str().unwrap(),
        "--name",
        "planning",
        "--pkg-version",
        "0.0.5",
        "--binary",
        bin.to_str().unwrap(),
        "--arch",
        "x86_64",
        "--out",
        again.to_str().unwrap(),
    ]);
    assert_eq!(code, 0);
    assert_eq!(text, wxs(&again));
}

#[test]
fn a_data_package_goes_to_programs_name_and_has_no_desktop_file() {
    let out = scratch("msi-data-out");
    let bp = data("ok").join("scaffold.toml");
    let (code, _, e) = cli(&[
        "package",
        "msi",
        "data",
        bp.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{e}");
    let text = wxs(&out);
    let sources = check_wxs(&text);
    assert!(
        sources.contains(&"$(var.Stage)\\scaffold.toml".to_string()),
        "{sources:?}"
    );
    assert!(text.contains("Name=\"programs\"") && text.contains("Name=\"demo\""));
    assert!(sources.iter().all(|s| !s.ends_with(".desktop")));
    assert!(out.join("stage/scaffold.toml").is_file());
    assert!(text.contains(&format!(
        "UpgradeCode=\"{}\"",
        upgrade_code(Art::Data, "fs-demo")
    )));
}

#[test]
fn an_app_goes_to_the_anchor_not_to_a_bin_folder() {
    let out = scratch("msi-app-out");
    let (code, _, e) = cli(&[
        "package",
        "msi",
        "app",
        "--name",
        "fs-starter",
        "--bin",
        "fs-starter",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{e}");
    let text = wxs(&out);
    let sources = check_wxs(&text);
    assert_eq!(
        sources,
        vec!["$(var.CargoTargetBinDir)\\fs-starter.exe".to_string()]
    );
    assert!(
        text.contains("Name=\"FreeSynergy\"")
            && !text.contains("Name=\"bin\"")
            && !text.contains("<Directory Id=\"r2\"")
    );
    assert!(!out.join("stage").exists());
}

#[test]
fn wrong_words_are_refused() {
    let out = scratch("msi-bad");
    let o = out.to_str().unwrap();
    assert_eq!(cli(&["package", "msi", "--out", o]).0, 2);
    assert_eq!(cli(&["package", "msi", "tar", "--out", o]).0, 2);
    assert_eq!(
        cli(&["package", "msi", "app", "--out", o]).0,
        2,
        "an app needs --name and --bin"
    );
    assert_eq!(
        cli(&["package", "msi", "app", "--name", "x", "--bin", "x"]).0,
        2,
        "no --out"
    );
    assert!(!out.exists(), "nothing is written on an error");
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
    assert!(upgrade_rows(&source).is_empty());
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
    check_wxs(&source);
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
