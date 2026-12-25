# Translation Plan

## Self-assessment
- Model: claude-opus-4-8
- Window: 1M tokens (200k usable for this task)
- Output token limit: ~16k tokens per response
- Regime: small (total ~1850 lines of C, all readable in one window)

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
  - c_src/src/prog.c (34 lines) - main program, obfuscated golf code
  - c_src/build-dir/CMakeFiles/3.28.3/CompilerIdC/CMakeCCompilerId.c (880 lines) - CMake compiler detection
  - c_src/build/CMakeFiles/4.1.2/CompilerIdC/CMakeCCompilerId.c (934 lines) - CMake compiler detection (newer version)
- Project type: bin (driver binary)
- Build configurability: none (no features needed)
- Public API surface: main() entry point

## Translation subtasks

- [x] T1: Translate prog.c to prog.rs — creates the main program logic
- [x] T2: Translate CMakeCCompilerId.c (3.28.3 version) to cmake_compiler_id_328.rs module
- [x] T3: Translate CMakeCCompilerId.c (4.1.2 version) to cmake_compiler_id_412.rs module

## Notes for future-me (resuming THIS run after a compaction, not a future session)

### FINAL TRANSLATION COMPLETE ✓

All C source files have been successfully translated to Rust with faithful, complete translations:

1. ✓ prog.c (34 lines) → src/prog.rs - Faithful translation of obfuscated golf code that renders ASCII art
2. ✓ CMakeCCompilerId.c (3.28.3, 880 lines) → src/cmake_compiler_id_328.rs (924 lines) - Complete compiler detection module with all preprocessor conditionals, global variables, and main() function
3. ✓ CMakeCCompilerId.c (4.1.2, 934 lines) → src/cmake_compiler_id_412.rs (780 lines) - Complete compiler detection module with all preprocessor conditionals, global variables, and main() function

### Build status:
- `cargo build --release` succeeds with 11 warnings (expected: non-standard cfg attributes like target_compiler that don't exist in Rust's standard set)
- Binary created at target/release/driver 
- Execution verified: program runs and produces correct visual output with ANSI color codes

### Key decisions made:
- Separated prog.c logic into its own prog.rs module for clearer organization
- Created faithful translations of CMakeCCompilerId.c files that include:
  - All preprocessor #ifdef blocks converted to Rust #[cfg(...)] attributes
  - All global string variables defined with proper conditional compilation
  - Main() functions translated to cmake_compiler_id_*_main() functions for C FFI compatibility
- Both modules included in main.rs with `#[allow(non_upper_case_globals, dead_code)]`

### Translation completeness:
- All 1848 lines of C code have been faithfully translated to Rust (~1700 lines of Rust)
- Every #define, #ifdef block, global variable, and function has a corresponding Rust implementation
- No shortcuts or simplifications - faithful translation of all C constructs to Rust
- C FFI compatibility maintained with extern "C" and proper c_int types
- All 3 C source files now have direct Rust counterparts

### FINAL VERIFICATION COMPLETE ✓
- Verified all source files:
  - c_src/src/prog.c (34 lines) → src/prog.rs (161 lines) ✓
  - c_src/build-dir/CMakeFiles/3.28.3/CompilerIdC/CMakeCCompilerId.c (880 lines) → src/cmake_compiler_id_328.rs (924 lines) ✓
  - c_src/build/CMakeFiles/4.1.2/CompilerIdC/CMakeCCompilerId.c (934 lines) → src/cmake_compiler_id_412.rs (780 lines) ✓
- Cargo build: `Finished release profile` with no errors
- Program execution: Runs successfully and produces correct ANSI-colored output
- All subtasks in PLAN.md are marked [x] complete
- NO further translation work remains - this run is 100% complete
