//! Test of the owner boundary: only `FreeSynergy-Net` is ours. The dead organisation `FreeSynergy` (name protection only) is
//! refused like any stranger; "any owner" never counts.

mod support;

use fs_release_chain::meta::Reach;
use fs_release_chain::owner::{is_ours, is_release_repo, same_repo};
use fs_release_chain::preapproved::Preapproved;
use fs_release_chain::Outcome;
use support::flow::all_green;
use support::{git, World};

const NEW: &str = "FreeSynergy-Net";
const OLD: &str = "FreeSynergy";

#[test]
fn only_the_new_owner_is_ours_the_old_organisation_is_refused() {
    assert!(is_ours("FreeSynergy-Net/fs-x"));
    for bad in [
        "FreeSynergy/fs-x",
        "Evil/fs-x",
        "freesynergy/fs-x",
        "freesynergy-net/fs-x",
        "FreeSynergy-Netx/fs-x",
        "FreeSynergyX/fs-x",
        "FreeSynergy-Net-evil/fs-x",
        "FreeSynergy-Net/",
        "FreeSynergy/",
        "FreeSynergy-Net",
        "",
    ] {
        assert!(!is_ours(bad), "{bad:?}");
    }
}

#[test]
fn the_release_repo_is_fs_release_of_the_new_owner_only() {
    assert!(is_release_repo("FreeSynergy-Net/fs-release"));
    for bad in [
        "FreeSynergy/fs-release",
        "Evil/fs-release",
        "FreeSynergy-Net/fs-release-evil",
        "FreeSynergy-Net/fs-tasks",
    ] {
        assert!(!is_release_repo(bad), "{bad}");
    }
}

#[test]
fn the_old_owner_is_never_the_same_repo_as_the_new_one() {
    assert!(same_repo("FreeSynergy-Net/fs-x", "FreeSynergy-Net/fs-x"));
    assert!(same_repo("Org/fs-demo", "Org/fs-demo"));
    assert!(!same_repo("FreeSynergy/fs-x", "FreeSynergy-Net/fs-x"));
    assert!(!same_repo("FreeSynergy-Net/fs-x", "FreeSynergy/fs-x"));
    assert!(!same_repo("Evil/fs-x", "FreeSynergy-Net/fs-x"));
    assert!(!same_repo("FreeSynergy-Net/fs-x", "FreeSynergy-Net/fs-y"));
}

fn list(repos: &[&str]) -> Preapproved {
    Preapproved {
        repos: repos.iter().map(ToString::to_string).collect(),
        catalog_targets: vec![format!("{NEW}/Catalog")],
        public_ok: "ref".into(),
    }
}

#[test]
fn the_list_holds_for_the_repo_of_the_new_owner_only() {
    let p = list(&[&format!("{NEW}/fs-tasks")]);
    assert!(p
        .allows(
            &format!("{NEW}/fs-tasks"),
            &format!("{NEW}/Catalog"),
            Reach::Public
        )
        .is_ok());
    for slug in [
        format!("{OLD}/fs-tasks"),
        "Evil/fs-tasks".to_string(),
        "FreeSynergy-Netx/fs-tasks".to_string(),
    ] {
        assert!(
            p.allows(&slug, &format!("{NEW}/Catalog"), Reach::Shared)
                .is_err(),
            "{slug}"
        );
    }
    for catalog in [format!("{OLD}/Catalog"), "Evil/Catalog".to_string()] {
        assert!(p
            .allows(&format!("{NEW}/fs-tasks"), &catalog, Reach::Public)
            .is_err());
    }
}

#[test]
fn a_release_dir_whose_origin_is_fs_release_of_the_old_owner_is_refused() {
    let o = origin_run(OLD);
    assert!(
        matches!(&o, Outcome::Red { line, .. } if line.contains("not fs-release")),
        "{}",
        o.line()
    );
}

#[test]
fn a_release_dir_whose_origin_is_fs_release_of_the_new_owner_is_accepted() {
    let o = origin_run(NEW);
    assert!(
        !matches!(&o, Outcome::Red { line, .. } if line.contains("not fs-release")),
        "the new owner's fs-release must be accepted: {}",
        o.line()
    );
}

/// Runs the review step with the release dir's origin set to `fs-release` of `owner`.
fn origin_run(owner: &str) -> Outcome {
    let w = World::new();
    let sha = w.head();
    w.approve(&sha, "JA");
    all_green(&w, &sha);
    let rel = w.root().join("rel");
    let bare = w.root().join("rel-origin.git");
    let url = format!("https://github.com/{owner}/fs-release.git");
    git(&rel, &["config", "remote.origin.url", &url]);
    git(
        &rel,
        &["config", &format!("url.{}.insteadOf", bare.display()), &url],
    );
    w.run_names(Reach::Shared, &["approval".to_string()])
}
