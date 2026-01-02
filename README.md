# jsonfmt

A fast, lightweight CLI tool for formatting JSON according to the ECMA-404 specification.

## Overview

`jsonfmt` is a command-line JSON formatter written in Rust that validates and pretty-prints JSON data. It strictly adheres to the ECMA-404 standard, ensuring your JSON is correctly formatted with:

- Properly formatted objects with `{` `}` braces
- Properly formatted arrays with `[` `]` brackets
- Correct separation of name/value pairs with `:` colons and `,` commas
- Proper string quoting and escaping
- Support for all JSON value types (strings, numbers, booleans, null, objects, arrays)
- Configurable whitespace and indentation

## Features

- **ECMA-404 Compliant**: Validates and formats JSON according to the official standard
- **Fast**: Built with Rust for optimal performance
- **Flexible Input**: Read from stdin or files
- **Customizable**: Configure indentation levels
- **Compact Mode**: Minify JSON by removing unnecessary whitespace
- **Clear Error Messages**: Helpful feedback for invalid JSON

## Installation

### From Source

```bash
git clone <repository-url>
cd rust-cli-tool
cargo build --release
```

The binary will be available at `target/release/jsonfmt`.

### Install Locally

```bash
cargo install --path .
```

## Usage

All commands below assume you are running them from the repository root (the directory containing `Cargo.toml`).

### Basic Usage

```bash
# Format JSON from stdin
echo '{"name":"John","age":30}' | cargo run --quiet -- -

# Format JSON from a file
cargo run --quiet -- jsonfmt/tests/fixtures/needs_formatting_messy.json

# Read from stdin explicitly
cargo run --quiet -- -
```

### Options

```
-i, --indent <INDENT>    Number of spaces for indentation [default: 2]
-c, --compact            Compact output (no extra whitespace)
-h, --help              Print help
```

## Examples

### Pretty Print (Default)

**Input:**

```bash
echo '{"name":"John","age":30,"city":"New York","items":[1,2,3]}' | cargo run --quiet -- -
```

**Output:**

```json
{
  "age": 30,
  "city": "New York",
  "items": [
    1,
    2,
    3
  ],
  "name": "John"
}
```

### Custom Indentation

**Input:**

```bash
echo '{"name":"John","items":[1,2,3]}' | cargo run --quiet -- --indent 4 -
```

**Output:**

```json
{
    "items": [
        1,
        2,
        3
    ],
    "name": "John"
}
```

### Compact Mode

**Input:**

```bash
echo '{"name": "John", "age": 30}' | cargo run --quiet -- --compact -
```

**Output:**

```json
{"age":30,"name":"John"}
```

### Format a File

```bash
cargo run --quiet -- data.json > formatted.json
```

### Messy Input File -> Clean Output File

Messy input:

```bash
cat jsonfmt/tests/fixtures/needs_formatting_messy.json
```

Format it and write the cleaned JSON to a separate file:

```bash
cargo run --quiet -- jsonfmt/tests/fixtures/needs_formatting_messy.json > jsonfmt/tests/fixtures/needs_formatting_clean.json
```

Clean output:

```bash
cat jsonfmt/tests/fixtures/needs_formatting_clean.json
```

### Validate JSON

```bash
# Invalid JSON will produce an error
echo '{"invalid json' | cargo run --quiet -- -
# Output: Error formatting JSON: Invalid JSON: control character (\u0000-\u001F) found while parsing a string at line 2 column 0
```

## ECMA-404 Compliance

This tool implements the JSON data interchange syntax as specified in [ECMA-404](https://www.ecma-international.org/publications-and-standards/standards/ecma-404/):

- **Objects**: Unordered sets of name/value pairs enclosed in `{}` braces
- **Arrays**: Ordered collections of values enclosed in `[]` brackets
- **Values**: Strings, numbers, booleans (`true`/`false`), `null`, objects, or arrays
- **Strings**: Unicode character sequences in double quotes with backslash escapes
- **Numbers**: Decimal numbers (no octal or hexadecimal)
- **Whitespace**: Can be inserted between any pair of tokens

## Use Cases

- Format messy or minified JSON for readability
- Validate JSON syntax before processing
- Standardize JSON formatting across projects
- Debug JSON data structures
- Prepare JSON for version control with consistent formatting

## Testing

jsonfmt includes a comprehensive test suite with **34 tests** that verify full ECMA-404 compliance:

### Run All Tests

```bash
cargo test
```

### Run ECMA-404 Compliance Test Script

```bash
./jsonfmt/tests/run_ecma404_tests.sh
```

This script runs all tests and verifies every aspect of ECMA-404:

- ✓ Objects with `{}` braces
- ✓ Arrays with `[]` brackets
- ✓ Strings in double quotes
- ✓ Numbers (integers, floats, negative, exponential)
- ✓ Booleans (`true`/`false`)
- ✓ Null values
- ✓ Nested structures
- ✓ Proper separators (`:` and `,`)
- ✓ Escape sequences (`\n`, `\t`, `\"`)
- ✓ Unicode support
- ✓ Invalid JSON rejection

See [jsonfmt/tests/TESTING.md](jsonfmt/tests/TESTING.md) for detailed test documentation.

## Dependencies

- `serde` - Serialization framework
- `serde_json` - JSON support for Serde
- `clap` - Command-line argument parser

## License

This project is open source and available under your chosen license.

## Contributing

Contributions are welcome! Feel free to submit issues or pull requests.
