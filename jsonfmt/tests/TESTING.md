# Testing jsonfmt - ECMA-404 Compliance

This document describes the comprehensive test suite for jsonfmt that ensures full compliance with the ECMA-404 JSON specification.

## Test Overview

The test suite consists of **34 tests** organized in three categories:

- **Unit Tests** (13 tests) - Test the core formatting functions
- **CLI Integration Tests** (12 tests) - Test the command-line interface
- **Fixture Tests** (9 tests) - Test with real-world JSON files

## Running Tests

### Run All Tests

```bash
cargo test
```

### Run Specific Test Categories

```bash
# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test cli_tests

# Run only fixture tests
cargo test --test fixture_tests
```

### Run a Specific Test

```bash
# Run a single test by name
cargo test test_format_simple_object

# Run tests matching a pattern
cargo test ecma404
```

### Verbose Output

```bash
# Show output from passing tests
cargo test -- --nocapture

# Show test names as they run
cargo test -- --test-threads=1
```

## ECMA-404 Compliance Tests

### Objects (Unordered Name/Value Pairs)

**ECMA-404 Requirement:** "An object is an unordered set of name/value pairs. An object begins with { left brace and ends with } right brace. Each name is followed by : colon and the name/value pairs are separated by , comma."

**Tests:**
- `test_format_simple_object` - Verifies objects use `{}`
- `test_ecma404_objects` - CLI test for object formatting
- `test_fixture_ecma404_objects` - Real-world object fixture
- `test_separators` - Verifies `:` and `,` separators

### Arrays (Ordered Collections)

**ECMA-404 Requirement:** "An array is an ordered collection of values. An array begins with [ left bracket and ends with ] right bracket. Values are separated by , comma."

**Tests:**
- `test_format_array` - Verifies arrays use `[]`
- `test_ecma404_arrays` - CLI test for array formatting
- `test_fixture_ecma404_arrays` - Real-world array fixture

### Value Types

**ECMA-404 Requirement:** "A value can be a string in double quotes, or a number, or true or false or null, or an object or an array."

**Tests:**
- `test_all_value_types` - Tests all value types (strings, numbers, booleans, null, objects, arrays)
- `test_ecma404_value_types` - CLI test for all value types
- `test_fixture_ecma404_all_types` - Comprehensive fixture with all types
- `test_number_formats` - Tests integers, floats, negative numbers, exponential notation

### Strings

**ECMA-404 Requirement:** "A string is a sequence of zero or more Unicode characters, wrapped in double quotes, using backslash escapes."

**Tests:**
- `test_string_with_escapes` - Tests escape sequences (`\n`, `\t`, `\"`)
- `test_unicode_strings` - Tests Unicode characters (emoji, Chinese, Arabic)
- `test_fixture_unicode` - Real-world Unicode fixture

### Nested Structures

**ECMA-404 Requirement:** "These structures can be nested."

**Tests:**
- `test_nested_structures` - Tests nested objects and arrays
- `test_deeply_nested` - Tests deeply nested structures
- `test_ecma404_nested` - CLI test for nested structures
- `test_fixture_ecma404_nested` - Complex real-world nested fixture

### Whitespace

**ECMA-404 Requirement:** "Whitespace can be inserted between any pair of tokens."

**Tests:**
- `test_custom_indentation` - Tests configurable indentation (2, 4 spaces)
- `test_compact_mode` - Tests minimal whitespace mode
- `test_cli_custom_indent` - CLI test for custom indentation
- `test_fixture_nested_compact` - Compact mode with nested data

### Empty Structures

**Tests:**
- `test_empty_structures` - Tests empty objects `{}` and arrays `[]`

## Invalid JSON Detection

**Tests:**
- `test_invalid_json_rejected` - Tests various invalid JSON inputs
- `test_cli_invalid_json` - CLI test for invalid JSON error handling
- `test_fixture_invalid_json` - Invalid JSON fixture

## CLI Functionality Tests

### Input Methods

- `test_cli_stdin_input` - Read from stdin
- `test_cli_file_input` - Read from file
- `test_cli_dash_for_stdin` - Explicit dash for stdin
- `test_cli_nonexistent_file` - Error handling for missing files

### Options

- `test_cli_compact_mode` - Compact output flag
- `test_cli_custom_indent` - Custom indentation flag
- `test_cli_help` - Help message display

## Test Fixtures

Test fixtures are located in `tests/fixtures/` and represent real-world JSON data:

### `ecma404_objects.json`
Simple object with various key-value pairs (name, age, email, boolean).

### `ecma404_arrays.json`
Array containing all JSON value types including nested structures.

### `ecma404_nested.json`
Complex nested structure representing a company with employees, locations, and coordinates.

### `ecma404_all_types.json`
Comprehensive example with:
- All primitive types (string, number, boolean, null)
- Empty structures
- Escape sequences
- Unicode characters
- Exponential notation

### `invalid.json`
Intentionally malformed JSON for error testing.

## Test Results

All 34 tests pass successfully:

```
test result: ok. 13 passed (unit tests)
test result: ok. 12 passed (CLI tests)
test result: ok. 9 passed (fixture tests)
```

## Continuous Testing

To run tests automatically on file changes during development:

```bash
cargo watch -x test
```

## Test Coverage

To generate test coverage reports:

```bash
# Install cargo-tarpaulin
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --out Html
```

## Adding New Tests

When adding new tests:

1. **Unit tests** - Add to `src/main.rs` in the `#[cfg(test)]` module
2. **CLI tests** - Add to `tests/cli_tests.rs`
3. **Fixture tests** - Add fixture file to `tests/fixtures/` and test to `tests/fixture_tests.rs`

Ensure all new tests verify ECMA-404 compliance by:
- Testing structure delimiters (`{}`, `[]`)
- Verifying separators (`:`, `,`)
- Validating value types
- Checking proper escaping and encoding

## Quick Reference

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_format_simple_object

# Run ECMA-404 compliance tests only
cargo test ecma404

# Build and run tests
cargo build && cargo test
```

## Verification Checklist

When validating ECMA-404 compliance:

- [x] Objects use `{` and `}` braces
- [x] Arrays use `[` and `]` brackets
- [x] Names followed by `:` colons
- [x] Name/value pairs separated by `,` commas
- [x] Array values separated by `,` commas
- [x] All value types supported (string, number, boolean, null, object, array)
- [x] Strings in double quotes
- [x] Backslash escapes working
- [x] Unicode support
- [x] Numbers in decimal format (no octal/hex)
- [x] Nested structures supported
- [x] Whitespace configurable
- [x] Invalid JSON rejected with clear errors
