//! The shipped catalog knows the capability key `events` (fs-interfaces `schema/capabilities.txt`: "events | Events | stable | Events (`JSCalendar` Event)"); `calendars` is a program name, not a capability, and stays unknown.
mod support;
use fs_blueprint::{check_source, FileCatalog, KitCatalog, Report, Rules};
use support::{FakeView, TASKS};

fn check(capability: &str) -> Report {
    let src = TASKS.replace(
        "capability = \"tasks\"",
        &format!("capability = \"{capability}\""),
    );
    assert!(src.contains(&format!("capability = \"{capability}\"")));
    check_source(
        &src,
        &FileCatalog::builtin(),
        &FakeView::standard().with_talk(),
        &Rules::projekt(),
    )
}

fn has(r: &Report, code: &str) -> bool {
    r.errors.iter().any(|e| e.to_string() == code)
}

#[test]
fn the_shipped_catalog_lists_events_and_not_calendars() {
    let c = FileCatalog::builtin();
    assert!(c.capability_known("events"));
    assert!(!c.capability_known("calendars"));
}

#[test]
fn a_blueprint_with_the_capability_events_is_accepted() {
    let r = check("events");
    assert!(!has(&r, "capability-unknown{key=events}"), "{:?}", r.errors);
}

#[test]
fn a_blueprint_with_the_capability_calendars_is_refused() {
    let r = check("calendars");
    assert!(
        has(&r, "capability-unknown{key=calendars}"),
        "{:?}",
        r.errors
    );
}
