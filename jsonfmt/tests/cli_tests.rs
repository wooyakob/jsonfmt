use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::NamedTempFile;
use std::io::Write;

// Test CLI with stdin input
#[test]
fn test_cli_stdin_input() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"{"name":"John","age":30}"#)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\""))
        .stdout(predicate::str::contains("\"John\""));
}

// Test CLI with file input
#[test]
fn test_cli_file_input() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, r#"{{"test":"value"}}"#).unwrap();

    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg(temp_file.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("\"test\""))
        .stdout(predicate::str::contains("\"value\""));
}

// Test compact mode
#[test]
fn test_cli_compact_mode() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"{"a": 1, "b": 2}"#)
        .arg("--compact")
        .assert()
        .success()
        .stdout(predicate::str::contains("{\""))
        .stdout(predicate::function(|s: &str| !s.contains("  ")));
}

// Test custom indentation
#[test]
fn test_cli_custom_indent() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"{"a":1}"#)
        .arg("--indent")
        .arg("4")
        .assert()
        .success()
        .stdout(predicate::str::contains("    \"a\""));
}

// Test invalid JSON produces error
#[test]
fn test_cli_invalid_json() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"{"invalid"#)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error formatting JSON"));
}

// Test help flag
#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Format JSON according to ECMA-404"));
}

// Test ECMA-404: Objects with braces
#[test]
fn test_ecma404_objects() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"{"key":"value"}"#)
        .assert()
        .success()
        .stdout(predicate::str::starts_with("{"))
        .stdout(predicate::str::ends_with("}\n"));
}

// Test ECMA-404: Arrays with brackets
#[test]
fn test_ecma404_arrays() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"[1,2,3]"#)
        .assert()
        .success()
        .stdout(predicate::str::starts_with("["))
        .stdout(predicate::str::ends_with("]\n"));
}

// Test ECMA-404: All value types
#[test]
fn test_ecma404_value_types() {
    let input = r#"{"str":"text","num":42,"bool":true,"null":null,"obj":{},"arr":[]}"#;
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(input)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"text\""))
        .stdout(predicate::str::contains("42"))
        .stdout(predicate::str::contains("true"))
        .stdout(predicate::str::contains("null"))
        .stdout(predicate::str::contains("{}"))
        .stdout(predicate::str::contains("[]"));
}

// Test ECMA-404: Nested structures
#[test]
fn test_ecma404_nested() {
    let input = r#"{"outer":{"inner":{"deep":"value"}}}"#;
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(input)
        .assert()
        .success()
        .stdout(predicate::str::contains("\"outer\""))
        .stdout(predicate::str::contains("\"inner\""))
        .stdout(predicate::str::contains("\"deep\""));
}

// Test reading from stdin with dash
#[test]
fn test_cli_dash_for_stdin() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.write_stdin(r#"{"test":true}"#)
        .arg("-")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"test\""));
}

// Test non-existent file produces error
#[test]
fn test_cli_nonexistent_file() {
    let mut cmd = Command::cargo_bin("jsonfmt").unwrap();
    cmd.arg("/nonexistent/file.json")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error reading input"));
}
