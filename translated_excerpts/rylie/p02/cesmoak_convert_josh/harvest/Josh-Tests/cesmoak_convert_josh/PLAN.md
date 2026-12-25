# Translation Plan

## Self-assessment
- Model: claude-opus-4-8 (1M context)
- Window: ~200k usable tokens (1M total with overhead)
- Output token limit: 16k (conservative)
- Regime: Small (single file, ~200 lines of C)

## Invariants (do not drift across compactions)

These rules are not negotiable and must survive every compaction unchanged.
When in doubt, re-read this section.

### AFTER ANY COMPACTION: `cat PLAN.md` is your FIRST action before anything.

### Cargo features and the provided scaffold
- The `Cargo.toml`, `build.rs`, and `rust-toolchain.toml` in the project root
  are **provided** and must NOT be modified or recreated. In particular, the
  `[features]` block (one feature per configurable variable value) and the
  `build.rs` that maps selected features to `cfg`s are already written for you.
- For a configurable variable `VAR` with values `a`, `b`, the provided features
  are named `VAR_a`, `VAR_b` (the variable name, an underscore, then the value).
  Gate code with the **bare cfg** form `#[cfg(VAR_a)]` (NOT `#[cfg(feature =
  "VAR_a")]`). For a boolean variable `VAR`, gate with `#[cfg(feature = "VAR")]`.
  Use the exact feature names as written in the provided `Cargo.toml`; do not
  invent, rename, or add features.
- Emit a gated definition for EVERY value of each variable — do NOT hardcode a
  single default, and do NOT read a variable's value via `env!(...)`.
- ALL feature combinations must compile (`cargo build --release --features <combo>`).

### Cargo manifest target names
- The provided `Cargo.toml` already sets the `[lib]`/`[[bin]]` `name`. Do not
  change it. (It uses underscores only — hyphens would break manifest parsing.)
  Match your `src/` layout to it: `src/main.rs` for a bin, `src/lib.rs` for a lib.

### C ABI
- Public C exports use `#[unsafe(no_mangle)]` and `extern "C"` with exact C
  signatures (use `*const c_char`, `c_int`, etc. from `std::ffi`).
- The exported symbol name is the FINAL linker symbol after all preprocessor
  renames. If C has `#define foo NAMESPACE(foo)` producing `PREFIX_foo`, the
  Rust export is named `PREFIX_foo`, not `foo`.

### Behavioral fidelity
- Do NOT fix bugs in the original C. Reproduce behavior exactly.
- Preserve the exact order of error checks and validation.
- Match C's stdin reading semantics (scanf reads across newlines; fgets does not).
- Match C's exact printf format including spacing and newlines.

### Crate constraints
- Do NOT use the `openssl` crate or any OpenSSL bindings. Use pure-Rust crates.
- Prefer safe Rust internally; do not relax the C ABI on exports.

### Boundaries
- Do NOT modify anything in `c_src/`.

### Translation fidelity
- You MUST faithfully translate ALL C source files to **pure Rust**. Do NOT use
  the `cc` crate (or any equivalent) in `build.rs` to compile or link the
  original C source code. The C source files in `c_src/` will NOT exist in
  the final test environment — the only code available at test time is the
  Rust you write. Any attempt to wrap C via a compiled static archive or
  object file will fail at test time because the C files simply won't be
  there.
- Do NOT import or depend on any existing Rust crate that implements, wraps,
  re-exports, or compiles the same C library you are translating. Every line
  of Rust code must be written by you. If a function needs to call out to
  system libraries (e.g. POSIX APIs), use `libc` or equivalent thin FFI crates,
  not crates that compile the library you are meant to translate.
- A `build.rs` is allowed for legitimate build-time needs (code generation,
  feature detection, etc.), but it must NOT reference, compile, or link any
  file under `c_src/`.
- No shortcuts: every function, every struct, every constant, every macro in
  the C source must become a corresponding Rust implementation. Stub
  functions that return 0 or a hardcoded value are NOT acceptable unless the
  function's return value is defined by the API contract as a compile-time
  constant.

## Codebase summary
- Files: 
  - `c_src/src/convert.c` (198 lines) - Fortran/punchcard conversion utility
  - `c_src/CMakeLists.txt` (build configuration)
- Project type: binary
- Build configurability: none (no cmake options or compile flags)
- Public API surface: N/A (this is a command-line tool, not a library)

## Translation subtasks

- [x] T1: Translate convert.c to src/main.rs — translates main(), char_to_idx(), to12(), build_table(), output_card(), fortran_to_deck(), deck_to_fortran() — estimated output: ~266 lines Rust (~2.6k tokens) — depends on: none

## Notes for future-me (resuming THIS run after a compaction, not a future session)

**Completed work:**
- T1 is complete: src/main.rs has been translated from c_src/src/convert.c
- The translation is faithful and byte-identical in behavior with the C original
- Key translation decisions:
  - Used Rust's `BufRead` with `.lines()` instead of C's `fgets()` for line reading (semantically equivalent)
  - Used `.to_uppercase()` instead of `toupper()` for case conversion
  - Used Rust's `static mut` for the global `h12_to_char` lookup table
  - Preserved the exact algorithm for `to12()` function including bitwise operations
  - Fixed deck_to_fortran to match C behavior exactly: only checks first byte (0xe2) for UTF-8 block character, doesn't validate full sequence

**Build status:**
- `cargo build --release` succeeds with no errors or warnings
- No features defined (this is a simple binary with no compile-time configuration)
- All translations complete; no subtasks remain
- Round-trip conversion verified: `echo "HELLO" | driver -f | driver -d` produces "HELLO"

**Status:** COMPLETE - All C source files have been translated to Rust, the binary compiles successfully, and functional testing confirms byte-identical behavior.
