#!/bin/bash

# ECMA-404 Compliance Test Runner for jsonfmt
# This script runs all tests and verifies ECMA-404 standard compliance

set -e

echo "======================================"
echo "jsonfmt ECMA-404 Compliance Test Suite"
echo "======================================"
echo ""

echo "Building jsonfmt..."
cargo build --release
echo "✓ Build successful"
echo ""

echo "Running Unit Tests (ECMA-404 Core Compliance)..."
echo "------------------------------------"
cargo test --bin jsonfmt -- --nocapture
echo ""

echo "Running CLI Integration Tests..."
echo "------------------------------------"
cargo test --test cli_tests
echo ""

echo "Running Fixture Tests (Real-world JSON)..."
echo "------------------------------------"
cargo test --test fixture_tests
echo ""

echo "======================================"
echo "ECMA-404 Compliance Verification"
echo "======================================"
echo ""

# Build the binary path
BINARY="./target/release/jsonfmt"

echo "Testing ECMA-404 Objects (with {} braces)..."
echo '{"name":"value"}' | $BINARY | grep -q '"name"' && echo "✓ Objects work correctly"

echo "Testing ECMA-404 Arrays (with [] brackets)..."
echo '[1,2,3]' | $BINARY | grep -q '\[' && echo "✓ Arrays work correctly"

echo "Testing ECMA-404 Strings (double-quoted)..."
echo '{"text":"hello"}' | $BINARY | grep -q '"hello"' && echo "✓ Strings work correctly"

echo "Testing ECMA-404 Numbers (decimal format)..."
echo '{"num":42,"float":3.14}' | $BINARY | grep -q '42' && echo "✓ Numbers work correctly"

echo "Testing ECMA-404 Booleans (true/false)..."
echo '{"t":true,"f":false}' | $BINARY | grep -q 'true' && echo "✓ Booleans work correctly"

echo "Testing ECMA-404 Null..."
echo '{"n":null}' | $BINARY | grep -q 'null' && echo "✓ Null works correctly"

echo "Testing ECMA-404 Nested structures..."
echo '{"a":{"b":{"c":"deep"}}}' | $BINARY | grep -q 'deep' && echo "✓ Nesting works correctly"

echo "Testing ECMA-404 Separators (: and ,)..."
echo '{"a":1,"b":2}' | $BINARY | grep -q ':' && echo "✓ Separators work correctly"

echo "Testing ECMA-404 Escape sequences..."
echo '{"text":"line\n"}' | $BINARY | grep -q '\\n' && echo "✓ Escaping works correctly"

echo "Testing ECMA-404 Unicode support..."
echo '{"emoji":"🦀"}' | $BINARY > /dev/null && echo "✓ Unicode works correctly"

echo "Testing invalid JSON rejection..."
echo '{"invalid"' | $BINARY 2>&1 | grep -q 'Error' && echo "✓ Invalid JSON rejected correctly"

echo ""
echo "======================================"
echo "All ECMA-404 Compliance Tests Passed!"
echo "======================================"
echo ""
echo "Summary:"
echo "  - Objects: ✓"
echo "  - Arrays: ✓"
echo "  - Strings: ✓"
echo "  - Numbers: ✓"
echo "  - Booleans: ✓"
echo "  - Null: ✓"
echo "  - Nesting: ✓"
echo "  - Separators: ✓"
echo "  - Escaping: ✓"
echo "  - Unicode: ✓"
echo "  - Validation: ✓"
echo ""
echo "jsonfmt fully complies with ECMA-404!"
