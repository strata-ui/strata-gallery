//! The gallery opens every page in every style and mode without a warning or error from the
//! core. One process per style, so the styles are checked in parallel.
#![expect(
    clippy::expect_used,
    reason = "tests fail loudly on an unexpected error"
)]

use std::process::{Command, Output};

fn gallery(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_strata-gallery"))
        .args(args)
        .output()
        .expect("the gallery binary starts")
}

/// Every page in light and dark mode of `style`.
fn check(style: &str) {
    let out = gallery(&["--headless-check", "--style", style]);
    assert!(
        out.status.success(),
        "{style}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn every_page_opens_in_strata_standard() {
    check("strata-standard");
}

#[test]
fn every_page_opens_in_fluent_2() {
    check("fluent-2");
}

#[test]
fn every_page_opens_in_material_3() {
    check("material-3");
}

#[test]
fn every_page_opens_in_fusion() {
    check("fusion");
}

#[test]
fn a_narrowed_check_passes_and_unknown_values_are_rejected() {
    let out = gallery(&["--headless-check", "--page", "lists", "--mode", "dark"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = gallery(&["--headless-check", "--style", "nope"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown style `nope`"));
}
