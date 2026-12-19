//! Tests funcionales de la CLI: ayuda, versión, errores y subcomandos.
use assert_cmd::Command;
use predicates::prelude::*;

fn bin() -> Command {
    Command::cargo_bin("codetune").unwrap()
}

#[test]
fn help_lists_subcommands() {
    let assert = bin().arg("--help").assert().success();
    let out = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(out.contains("Usage"), "help should contain Usage:\n{out}");
    assert!(
        out.contains("analyze"),
        "help should list subcommand analyze"
    );
    assert!(out.contains("rules"), "help should list subcommand rules");
    assert!(out.contains("sample"), "help should list subcommand sample");
    assert!(out.contains("base"), "help should list subcommand base");
    assert!(
        out.contains("compose"),
        "help should list subcommand compose"
    );
    assert!(out.contains("bench"), "help should list subcommand bench");
}

#[test]
fn version_flag_prints_version() {
    bin()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"\d+\.\d+\.\d+").unwrap());
}

#[test]
fn unknown_subcommand_is_rejected() {
    bin().arg("definitely-not-a-subcommand").assert().failure();
}

#[test]
fn unknown_flag_is_rejected() {
    bin().arg("--definitely-not-a-flag").assert().failure();
}

#[test]
fn missing_input_file_fails_with_error() {
    bin()
        .args(["analyze", "/nonexistent/file.rs"])
        .assert()
        .failure();
}
