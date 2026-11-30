//! The three rules, each positive and negative.

use fs_neutral_check::rule::{Rule, ToolkitNames, ToolkitTypes, ToolkitUnits};

fn t1(s: &str) -> Vec<String> {
    ToolkitNames.words(s)
}
fn t2(s: &str) -> Vec<String> {
    ToolkitTypes.words(s)
}
fn t3(s: &str) -> Vec<String> {
    ToolkitUnits.words(s)
}

#[test]
fn t1_names_every_toolkit_case_insensitive() {
    for n in [
        "blinc", "egui", "bevy", "winit", "wgpu", "gtk", "qt", "iced", "slint", "taffy",
    ] {
        assert_eq!(t1(&format!("uses {n} here")), vec![n.to_string()], "{n}");
        assert_eq!(t1(&n.to_uppercase()).len(), 1, "{n} upper");
    }
}

#[test]
fn t1_word_boundary_and_camel_case() {
    assert_eq!(t1("the Blinc GUI"), vec!["Blinc"]);
    assert_eq!(t1("BlincMounted"), vec!["Blinc"]);
    assert_eq!(t1("blinc_cn gtk4 Qt6"), vec!["blinc", "gtk", "Qt"]);
    assert_eq!(t1("WGPUContext"), vec!["WGPU"]);
}

#[test]
fn t1_inside_other_words_is_no_hit() {
    assert!(
        t1("enforced reduced bequeath equity quit").is_empty(),
        "expected none"
    );
    assert!(t1("a neutral contract").is_empty(), "expected none");
}

#[test]
fn t2_types_and_apis() {
    assert_eq!(t2("Div"), vec!["Div"]);
    assert_eq!(
        t2("a: ElementBuilder, AppWidget"),
        vec!["ElementBuilder", "AppWidget"]
    );
    assert_eq!(
        t2("Stateful flex_row flex_col"),
        vec!["Stateful", "flex_row", "flex_col"]
    );
    assert_eq!(t2("call div(x)"), vec!["div("]);
    assert_eq!(t2("cn-button"), vec!["cn-button"]);
    assert_eq!(t2("[\"fs-\", \"cn-\"]"), vec!["cn-"]);
}

#[test]
fn t2_look_alikes_are_no_hit() {
    assert!(
        t2("Division Divider divine subdiv( condiv(").is_empty(),
        "expected none"
    );
    assert!(
        t2("flex_rows StatefulX my-cn-x fcn-x").is_empty(),
        "expected none"
    );
}

#[test]
fn t3_units_are_findings() {
    for u in ["px", "sp", "dp", "pt", "rem", "vh", "vw"] {
        assert_eq!(t3(&format!("12{u}")), vec![format!("12{u}")], "{u}");
    }
    assert_eq!(t3("min 550sp and 1.5rem"), vec!["550sp", "1.5rem"]);
}

#[test]
fn t3_lpx_and_em_are_allowed() {
    assert!(t3("12lpx 40em 1.5em 0em").is_empty(), "expected none");
}

#[test]
fn t3_space_and_case_are_still_units() {
    assert_eq!(
        t3("12 px and 12PX and 3 Rem"),
        vec!["12 px", "12PX", "3 Rem"]
    );
    assert!(t3("12 em 12 lpx 5 points 7 x").is_empty(), "expected none");
}

#[test]
fn t3_no_number_or_no_unit_is_no_hit() {
    assert!(
        t3("px sp 12 12x 12pxx x86px 3 points").is_empty(),
        "expected none"
    );
}

#[test]
fn disabled_rule_finds_nothing() {
    // The mutant: with T3 off the same text is clean, so a test that expects the finding goes red.
    let rules: Vec<Box<dyn Rule>> = vec![Box::new(ToolkitNames), Box::new(ToolkitTypes)];
    assert!(rules.iter().all(|r| r.words("12px").is_empty()));
}
