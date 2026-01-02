use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("jsonfmt")
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn read_fixture(name: &str) -> String {
    std::fs::read_to_string(fixture_path(name)).unwrap()
}

// Test ECMA-404 compliance with objects fixture
#[test]
fn test_fixture_ecma404_objects() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_objects.json"))
        .assert()
        .success()
        .stdout(predicate::str::starts_with("{"))
        .stdout(predicate::str::ends_with("}\n"))
        .stdout(predicate::str::contains("\"name\""))
        .stdout(predicate::str::contains("\"John Doe\""))
        .stdout(predicate::str::contains(":"));
}

// Test ECMA-404 compliance with arrays fixture
#[test]
fn test_fixture_ecma404_arrays() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_arrays.json"))
        .assert()
        .success()
        .stdout(predicate::str::starts_with("["))
        .stdout(predicate::str::ends_with("]\n"))
        .stdout(predicate::str::contains("\"string\""))
        .stdout(predicate::str::contains("true"))
        .stdout(predicate::str::contains("false"))
        .stdout(predicate::str::contains("null"));
}

// Test ECMA-404 compliance with nested structures
#[test]
fn test_fixture_ecma404_nested() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_nested.json"))
        .assert()
        .success()
        .stdout(predicate::str::contains("\"company\""))
        .stdout(predicate::str::contains("\"employees\""))
        .stdout(predicate::str::contains("\"Alice\""))
        .stdout(predicate::str::contains("\"Rust\""))
        .stdout(predicate::str::contains("\"coordinates\""));
}

// Test ECMA-404 compliance with all value types
#[test]
fn test_fixture_ecma404_all_types() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    let output = cmd.arg(fixture_path("ecma404_all_types.json"))
        .assert()
        .success();

    output
        .stdout(predicate::str::contains("\"Hello, World!\""))
        .stdout(predicate::str::contains("42"))
        .stdout(predicate::str::contains("-17"))
        .stdout(predicate::str::contains("3.14159"))
        .stdout(predicate::str::contains("true"))
        .stdout(predicate::str::contains("false"))
        .stdout(predicate::str::contains("null"))
        .stdout(predicate::str::contains("{}"))
        .stdout(predicate::str::contains("[]"))
        .stdout(predicate::str::contains("\\n"))
        .stdout(predicate::str::contains("\\t"))
        .stdout(predicate::str::contains("\\\""));
}

// Test invalid JSON fixture is rejected
#[test]
fn test_fixture_invalid_json() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("invalid.json"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error formatting JSON"));
}

// Test compact mode with nested fixture
#[test]
fn test_fixture_nested_compact() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_nested.json"))
        .arg("--compact")
        .assert()
        .success()
        .stdout(predicate::function(|s: &str| !s.contains("\n  ")));
}

// Test custom indentation with arrays fixture
#[test]
fn test_fixture_arrays_custom_indent() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_arrays.json"))
        .arg("--indent")
        .arg("4")
        .assert()
        .success()
        .stdout(predicate::str::contains("    "));
}

// Test that objects maintain all key-value pairs
#[test]
fn test_fixture_objects_complete() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_objects.json"))
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\""))
        .stdout(predicate::str::contains("\"age\""))
        .stdout(predicate::str::contains("\"email\""))
        .stdout(predicate::str::contains("\"active\""))
        .stdout(predicate::str::contains("30"));
}

// Test Unicode handling from fixture
#[test]
fn test_fixture_unicode() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(fixture_path("ecma404_all_types.json"))
        .assert()
        .success()
        .stdout(predicate::function(|s: &str| {
            s.contains("世界") || s.contains("\\u")
        }));
}

#[test]
fn test_fixture_needs_formatting_messy_to_clean() {
    let expected: Value = serde_json::from_str(&read_fixture("needs_formatting_clean.json")).unwrap();

    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    let assert = cmd
        .arg(fixture_path("needs_formatting_messy.json"))
        .assert()
        .success();

    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let actual: Value = serde_json::from_str(&stdout).unwrap();

    assert_eq!(actual, expected);
}
