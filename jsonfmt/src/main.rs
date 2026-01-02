use clap::Parser;
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "jsonfmt")]
#[command(about = "Format JSON according to ECMA-404 specification", long_about = None)]
struct Cli {
    #[arg(value_name = "FILE", help = "Input JSON file (omit or use '-' for stdin)")]
    input: Option<PathBuf>,

    #[arg(short, long, default_value_t = 2, help = "Number of spaces for indentation")]
    indent: usize,

    #[arg(short, long, help = "Compact output (no extra whitespace)")]
    compact: bool,
}

fn main() {
    let cli = Cli::parse();

    let input = match read_input(&cli.input) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading input: {}", e);
            std::process::exit(1);
        }
    };

    match format_json(&input, cli.indent, cli.compact) {
        Ok(formatted) => println!("{}", formatted),
        Err(e) => {
            eprintln!("Error formatting JSON: {}", e);
            std::process::exit(1);
        }
    }
}

fn read_input(path: &Option<PathBuf>) -> io::Result<String> {
    match path {
        Some(p) if p.to_str() != Some("-") => fs::read_to_string(p),
        _ => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            Ok(buffer)
        }
    }
}

fn format_json(input: &str, indent: usize, compact: bool) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(input)
        .map_err(|e| format!("Invalid JSON: {}", e))?;

    if compact {
        serde_json::to_string(&parsed)
            .map_err(|e| format!("Failed to serialize JSON: {}", e))
    } else {
        let indent_bytes = vec![b' '; indent];
        let formatter = serde_json::ser::PrettyFormatter::with_indent(&indent_bytes);
        let mut buf = Vec::new();
        let mut serializer = serde_json::Serializer::with_formatter(&mut buf, formatter);

        parsed.serialize(&mut serializer)
            .map_err(|e| format!("Failed to serialize JSON: {}", e))?;

        String::from_utf8(buf)
            .map_err(|e| format!("Failed to convert to UTF-8: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ECMA-404: Test object formatting (unordered name/value pairs with {})
    #[test]
    fn test_format_simple_object() {
        let input = r#"{"name":"John","age":30}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify object uses braces
        assert!(result.starts_with('{'));
        assert!(result.ends_with('}'));

        // Verify it contains the name/value pairs
        assert!(result.contains("\"name\""));
        assert!(result.contains("\"John\""));
        assert!(result.contains("\"age\""));
        assert!(result.contains("30"));
    }

    // ECMA-404: Test array formatting (ordered collection with [])
    #[test]
    fn test_format_array() {
        let input = r#"[1,2,3,4,5]"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify array uses brackets
        assert!(result.starts_with('['));
        assert!(result.ends_with(']'));

        // Verify values are preserved in order
        assert!(result.contains("1"));
        assert!(result.contains("5"));
    }

    // ECMA-404: Test all JSON value types
    #[test]
    fn test_all_value_types() {
        let input = r#"{"string":"text","number":42,"float":3.14,"bool_true":true,"bool_false":false,"null_value":null,"object":{},"array":[]}"#;
        let result = format_json(input, 2, false).unwrap();

        // String value
        assert!(result.contains("\"text\""));

        // Number values
        assert!(result.contains("42"));
        assert!(result.contains("3.14"));

        // Boolean values
        assert!(result.contains("true"));
        assert!(result.contains("false"));

        // Null value
        assert!(result.contains("null"));

        // Nested object and array
        assert!(result.contains("{}"));
        assert!(result.contains("[]"));
    }

    // ECMA-404: Test nested structures
    #[test]
    fn test_nested_structures() {
        let input = r#"{"user":{"name":"Alice","addresses":[{"city":"NYC"},{"city":"LA"}]}}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify nested objects and arrays are properly formatted
        assert!(result.contains("\"user\""));
        assert!(result.contains("\"addresses\""));
        assert!(result.contains("\"city\""));
        assert!(result.contains("\"NYC\""));
        assert!(result.contains("\"LA\""));
    }

    // ECMA-404: Test string escaping
    #[test]
    fn test_string_with_escapes() {
        let input = r#"{"text":"Line 1\nLine 2\tTabbed\"Quoted\""}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify escaped characters are preserved
        assert!(result.contains("\\n"));
        assert!(result.contains("\\t"));
        assert!(result.contains("\\\""));
    }

    // ECMA-404: Test number formats (no octal/hex)
    #[test]
    fn test_number_formats() {
        let input = r#"{"int":42,"negative":-17,"float":3.14159,"exp":1.5e10,"neg_exp":2.5e-3}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify various number formats
        assert!(result.contains("42"));
        assert!(result.contains("-17"));
        assert!(result.contains("3.14159"));
        assert!(result.contains("1.5e10") || result.contains("15000000000"));
        assert!(result.contains("0.0025") || result.contains("2.5e-3"));
    }

    // Test custom indentation
    #[test]
    fn test_custom_indentation() {
        let input = r#"{"a":1,"b":2}"#;
        let result_2 = format_json(input, 2, false).unwrap();
        let result_4 = format_json(input, 4, false).unwrap();

        // 4-space indent should be longer
        assert!(result_4.len() > result_2.len());
    }

    // Test compact mode (minimal whitespace)
    #[test]
    fn test_compact_mode() {
        let input = r#"  {  "name"  :  "John"  ,  "age"  :  30  }  "#;
        let result = format_json(input, 2, true).unwrap();

        // Compact mode should have no unnecessary whitespace
        assert!(!result.contains("  "));
        assert!(result.starts_with('{'));
        assert!(result.contains("\"name\":\"John\""));
    }

    // Test invalid JSON is rejected
    #[test]
    fn test_invalid_json_rejected() {
        let invalid_inputs = vec![
            r#"{"invalid"}"#,
            r#"{name:"no quotes"}"#,
            r#"{'single':'quotes'}"#,
            r#"[1,2,3,]"#, // trailing comma
            r#"{,}"#,
        ];

        for input in invalid_inputs {
            assert!(format_json(input, 2, false).is_err());
        }
    }

    // ECMA-404: Test Unicode strings
    #[test]
    fn test_unicode_strings() {
        let input = r#"{"emoji":"🦀","chinese":"你好","arabic":"مرحبا"}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify Unicode is preserved
        assert!(result.contains("🦀") || result.contains("\\u"));
        assert!(result.contains("你好") || result.contains("\\u"));
    }

    // ECMA-404: Test empty structures
    #[test]
    fn test_empty_structures() {
        assert!(format_json(r#"{}"#, 2, false).unwrap().contains("{}"));
        assert!(format_json(r#"[]"#, 2, false).unwrap().contains("[]"));
    }

    // Test large nested structure
    #[test]
    fn test_deeply_nested() {
        let input = r#"{"a":{"b":{"c":{"d":{"e":"deep"}}}}}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify deep nesting works
        assert!(result.contains("\"e\""));
        assert!(result.contains("\"deep\""));
    }

    // ECMA-404: Test colon and comma separators
    #[test]
    fn test_separators() {
        let input = r#"{"a":1,"b":2,"c":3}"#;
        let result = format_json(input, 2, false).unwrap();

        // Verify colons separate names from values
        assert!(result.contains(":"));

        // In pretty mode, there should be proper formatting
        assert!(result.len() > input.len());
    }
}