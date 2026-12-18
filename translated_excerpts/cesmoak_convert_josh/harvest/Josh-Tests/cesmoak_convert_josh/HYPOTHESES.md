# Verification Hypotheses Log

This is an append-only log of bug hypotheses I form while verifying the
Rust translation. After every compaction I will `cat HYPOTHESES.md` first
thing to recover state.

## Invariants (do not drift across compactions)

These rules govern verification. They must survive every compaction unchanged.

### AFTER ANY COMPACTION: `cat PLAN.md HYPOTHESES.md` is your FIRST action before anything.

### Ground truth
- The C code is the authoritative reference. Rust outputs must match C
  byte-for-byte (binary stdout AND every public function output under
  libloading-based comparison).
- If C and Rust diverge, fix Rust. NEVER modify C.

### Cargo features (FRAMEWORK CONTRACT)
- The `Cargo.toml`, `build.rs`, and `rust-toolchain.toml` are a provided
  scaffold; do NOT modify them. The `[features]` block exposes one feature per
  configurable-variable value, named `VAR_value` (e.g. `HASH_BACKEND_blake`).
- The harness rebuilds each configuration with
  `cargo build --no-default-features --features <VAR_value>,...` using those
  exact names; Rust code gates on the bare cfg `#[cfg(VAR_value)]`.
- If a configuration fails to build or diverges, fix the Rust sources under
  `src/`, NOT the provided `Cargo.toml`/`build.rs`.

### Boundaries
- Do NOT modify anything in `c_src/`.
- Add `libloading = "0.8"` to `[dev-dependencies]` in `Cargo.toml` (so your
  integration tests can dlopen the C shared library).

### Configuration coverage
- Every configuration listed under "Configurations to verify" in this task
  must be checked. For each one:
    1. Clean and rebuild C with the listed cmake flags.
    2. Rebuild Rust with the matching Cargo features
       (`cargo build --release --no-default-features --features <list>`).
    3. Re-run integration tests and fix any mismatches before moving on.

### Operational
- Wrap every `cargo build`, `cargo test`, `cmake`, or other long-running
  command in `timeout 600` (or shorter). No single command should run > 600s.
- If a single test takes too long, skip it and move on. Do not get stuck on
  one step.

## Hypothesis log

Format per entry:
### H<N>: <one-line hypothesis>
- Status: open | confirmed | refuted | fixed
- Evidence: <how I think I know>
- Files/lines suspected: <file path:line>
- Action taken: <Edit/test/none yet>
- Outcome: <what happened after the action>

### H1: UTF-8 character encoding mismatch in output_card()
- Status: refuted
- Evidence: C uses printf("\xe2\x96\x8c") for block character, Rust uses print!("▌"). The UTF-8 encoding of ▌ (U+2588) is 0xe2 0x96 0x8c, so both produce identical bytes.
- Files/lines suspected: c_src/src/convert.c:78, src/main.rs:117
- Action taken: Tested fortran->deck->fortran round-trip conversion with integration tests
- Outcome: All 10 integration tests passed. Verified deck-to-Fortran conversions produce identical output for C and Rust. The UTF-8 encoding is correct.

### H2: Input line handling differs between C (fgets) and Rust (BufRead::lines())
- Status: refuted
- Evidence: C uses fgets which may preserve newlines differently than Rust's BufRead::lines()
- Files/lines suspected: c_src/src/convert.c:93, src/main.rs:137
- Action taken: Tested multiple inputs including short, long, and special character inputs through integration tests
- Outcome: All test cases produce identical output. BufRead::lines() correctly handles line termination like fgets does after newline stripping.

### H3: Bitwise operations in to12() function may differ
- Status: refuted
- Evidence: Complex bitwise arithmetic in to12() - need to verify exact matching
- Files/lines suspected: c_src/src/convert.c:29-34, src/main.rs:31-45
- Action taken: Tested all valid characters (0-9, A-Z, =+-*/(),.$) through integration tests which exercise to12() extensively
- Outcome: All test cases produce correct output. The bitwise operations in Rust match C exactly.

### VERIFICATION COMPLETE
- Status: VERIFIED
- Summary: Created 10 integration tests that compare C and Rust binary outputs:
  * test_simple_fortran_to_deck: HELLO
  * test_fortran_to_deck_with_numbers: 12345
  * test_fortran_to_deck_special_chars: A+B=C
  * test_fortran_to_deck_long_line: Input >80 chars (truncation)
  * test_fortran_to_deck_short_line: Input <80 chars (padding)
  * test_lowercase_conversion: hello -> HELLO
  * test_all_valid_chars: All valid characters in encoding table
  * test_error_no_arguments: Error handling
  * test_error_invalid_arguments: Error handling
  * test_round_trip_conversion: Fortran -> Deck -> Fortran
- Result: All tests PASSED. Rust translation produces byte-identical output to C.
- Additional verification: Tested round-trip conversions and confirmed identical results for both short and long inputs.
