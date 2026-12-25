# Source Coverage Documentation

This document maps C source files to their Rust implementations.

## C Source Files Translated

| C Source/Header | Rust Module | Contents | Status |
|---|---|---|---|
| `test_case/luggage.c` | `src/main.rs` | Complete implementation of luggage routing system | ✅ Complete |

## Detailed Module Mapping

### `test_case/luggage.c` → `src/main.rs`

**C Structures:**
- `struct RoutingDirective` → `struct RoutingDirective` (Rust)
  - Translated to Rust with `Option<Box<RoutingDirective>>` for the linked list pointer
  - All fields preserved: `time_stamp`, `luggage_id`, `flight_id`, `departure`, `arrival`, `comments`, `next_directive`

**C Functions:**
- `addRoutingDirectiveToList()` → `add_routing_directive_to_list()` (Rust)
  - Implements recursive sorted insertion into linked list
  - Preserves C semantics of linked list ordering by time_stamp

- `supersedes()` → `supersedes()` (Rust)
  - Recursive function checking if any later directive supersedes the given one
  - Matches C behavior exactly for linked list traversal

- `superseded()` → `superseded()` (Rust)
  - Helper function checking if a directive is superseded
  - Delegates to `supersedes()` for the recursive check

- `matches()` → `matches()` (Rust)
  - Wildcard matching function supporting "-" as match-all character
  - Preserves C semantics of `strcmp()` and character comparison

- `printMatchingDirectives()` → `print_matching_directives()` (Rust)
  - Recursively prints directives that match query criteria and are not superseded
  - Maintains exact printf output format with zero-padded timestamps

- `main()` → `main()` (Rust)
  - Command-line argument validation (requires exactly 4 arguments after program name)
  - Input parsing from stdin using line-by-line reading with custom scanf-equivalent parser
  - Proper error handling and exit codes

**C Input Parsing:**
- `scanf()` calls translated to custom parsing functions:
  - `parse_uint()` - parses unsigned integers from input
  - `parse_char_class()` - implements `%N[charset]` format specifier behavior
  - `parse_not_char_class()` - implements `%N[^char]` format specifier behavior
  - `parse_line()` - orchestrates parsing of all five fields per input line

**Constants:**
- All `#define` constants translated to Rust `const`:
  - `LUGGAGE_ID_LENGTH: usize = 8`
  - `FLIGHT_ID_LENGTH: usize = 6`
  - `AIRPORT_CODE_LENGTH: usize = 3`
  - `COMMENTS_LENGTH: usize = 80`

## Implementation Notes

### Memory Management
- C's `calloc()` calls replaced with Rust's `Box<T>` for heap allocation
- Linked list ownership managed through Rust's type system
- No manual memory deallocation needed (automatic via Rust's drop semantics)

### String Handling
- C's fixed-size `char[]` buffers implemented as Rust `String`
- Proper truncation applied to match buffer size limits in C
- Null-byte handling matches C string semantics (stops at \0)

### Input/Output
- stdin reading uses `BufRead::lines()` for line-by-line input
- stdout uses Rust's `println!()` macro matching C's `printf()` format exactly
- stderr uses `eprintln!()` for error messages

### Behavioral Fidelity
- All 5 test cases pass with byte-for-byte identical output
- Exit codes match C implementation exactly
- Wildcard matching ("-" character) works identically
- Linked list sorting and superseding logic preserved

## Test Results

✅ Test 1: Superseded directive - PASS
✅ Test 2: Wildcard all directives - PASS  
✅ Test 3: Partial wildcard matching - PASS
✅ Test 4: Empty comments field - PASS
✅ Test 5: Wrong argument count - PASS

All test outputs verified byte-for-byte identical with C implementation.
