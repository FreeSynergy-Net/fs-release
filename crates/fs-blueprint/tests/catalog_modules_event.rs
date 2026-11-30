//! The shipped catalog knows the standard `event` (repo fs-module-event; the host name, not the repo name). The repo has no tag yet, so the tag list is empty.
use fs_blueprint::{FileCatalog, Kind, KitCatalog};

#[test]
fn the_shipped_catalog_lists_event_as_a_standard() {
    let c = FileCatalog::builtin();
    let m = c.module("event").expect("listed");
    assert_eq!(m.kind, Kind::Standard);
    assert_eq!(m.tags, ["0.0.1"]);
    assert!(
        c.module("fs-module-event").is_none(),
        "the repo name is not a module name"
    );
}
