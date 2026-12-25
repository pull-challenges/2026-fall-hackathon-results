# Translation architecture decisions

## Architecture

Architecture: safe_core

This is a standalone executable maze-generation program with no exported C ABI.
The core library (`driver_core`) contains pure algorithms and state management;
the executable (`driver/main.rs`) handles I/O, process calls (getpid), and
terminal interaction. No unsafe code is permitted in the core.

## Canonical type model

- **Maze state**: `Vec<i32>` replaces the C array `s[1<<20]`. Index arithmetic
  is preserved; the vector owns the allocation lifetime.
- **Pointers as indices**: C pointer arithmetic (`p++`, `q`, array subscripting)
  becomes slice/Vec indexing. Local loop variables (`x`, `y`, `z`, `i`, `j`)
  remain as stack values.
- **Terminal dimensions**: `w` (width) and `h` (height) are parameters to the
  core functions; they are not global compile-time constants.
- **PRNG seed**: the executable passes `std::process::id()` as `u32` to core;
  core applies the LCG formula with wrapping arithmetic.

## Pointer and wrapper families

No pointer-bearing public API. The core accepts copied values and returns owned
`Vec<u8>` or `String` for formatted output. Array indexing replaces C pointer
arithmetic internally. No lifetime-bearing handles or wrappers are exported.

## Ownership and lifecycle

- **Maze state** (`Vec<i32>`): owned by the core function, allocated once per
  generation, dropped on return.
- **Output**: formatted bytes returned as `Vec<u8>` or `String` from the core,
  owned by the caller (the executable).
- **Process lifetime**: the executable's `main` runs once and exits; no persistent
  state across invocations.

## State, callbacks, and reentrancy

No global mutable state. The core is stateless; maze generation is a pure function
that takes dimensions, seed, and returns formatted output. No callbacks or
reentrancy concerns. The executable's main is single-threaded and sequential.

## Errors and observable behavior

- **Exit code**: the executable returns 0 on success. The C program has no error
  paths; output is printed to stdout regardless.
- **Output**: ANSI-escaped colored text to stdout, one line per row of the maze,
  exact format: `\x1b[{attr};33;{color}m{char}\x1b[0m`. Byte-exact parity with
  the C program is required.
- **Stderr**: the C program writes nothing to stderr; the Rust version does not
  add diagnostic output.

## Allocation and deallocation

- The core allocates a `Vec<i32>` of size 1<<20 (2^20) once per call and drops
  it on return. No allocator hooks or failure handling; allocation failure is
  an out-of-memory condition, not a recoverable error in the C model.
- Output is formatted into a buffer (Vec or String) and returned; the caller
  owns deallocation.

## Native Rust library surface

Not applicable. This is an executable, not a library. The driver_core crate
builds as a rlib for the executable's internal use only. No public API is
exposed to external Rust consumers.

## Module seams and naming

- **driver_core/src/lib.rs**: contains maze-generation algorithms (state
  initialization, main generation loops, output formatting). Functions are
  `pub(crate)` or private; the public interface is minimal (likely a single
  `pub fn` for the core algorithm).
- **driver/src/main.rs**: the executable entry point. Calls `driver_core::` to
  generate the maze, reads environment variables or defaults for dimensions,
  obtains a seed from `std::process::id()`, and prints the result.
- **c_stdio**: a support crate for byte-accurate stdout/stderr interaction
  (optional; standard Rust I/O may suffice if no buffering issues arise).
