# Translation architecture decisions

## Architecture

Architecture: safe_core

The translation uses safe Rust values, borrowing, and standard containers for all logic. Raw C layout and pointer operations remain outside the safe core. The C source is a sound synthesis program that operates on primitive types (f64 arrays, integers) and allocated buffers. All mutable process-global state is managed through an explicit context (ProgramState struct) passed as a parameter to functions that need access.

## Canonical type model

- C `double` (D macro) maps to Rust `f64`
- C `double *` (array pointer) maps to `Option<Vec<f64>>` in ProgramState or `&mut [f64]` when borrowed
- C `int` maps to Rust `i32`
- C arrays of `double` (K, M, N, O) map to `Vec<f64>` or `Vec<Vec<f64>>` depending on dimensions
- C arrays of `int` (U, V, W) map to `Vec<i32>`
- Global static pointers (I, J) are stored as `Vec<Option<Vec<f64>>>` in ProgramState
- sizeof(double) constant (L in C) is a field in ProgramState (always 8)
- Sample rate and voice count (H, P) are fields in ProgramState

## Pointer and wrapper families

No reference-counted or interior-mutable wrappers are needed. All pointers in the C source either:
- Point to stack-allocated buffers (function-local arrays) which are borrowed as `&[f64]`, `&mut [f64]`
- Point to dynamically allocated buffers owned by ProgramState, accessed through owned `Vec<f64>`
- Are read-only C arrays (K, M, N, O) stored directly as fields in ProgramState

No pointers escape from the core, and no callbacks or complex C graphs exist. All mutable state flows through ProgramState.

## Ownership and lifecycle

Main function:
- Initializes ProgramState with default values (zero-initialized buffers, default constants)
- Owns the state for the duration of the program
- Passes mutable references to helper functions (G, F) that need access
- Allocates dynamic buffers via calloc (C) → Vec (Rust), which are stored in ProgramState
- Deallocates at scope exit (Rust automatically via drop)

G function (voice generator):
- Receives mutable reference to ProgramState
- Allocates buffers for voice synthesis (via calloc in C → Vec in Rust)
- Modifies indices and generator state (V, W, I, J fields)
- Called with flag a=0 (initialize) and a=1 (finalize)

F function (rotation transformation):
- Pure computation on a single 6-element array
- No access to global state
- Accepts borrowed input array, returns computed f64 value

## State, callbacks, and reentrancy

All mutable process-global state is centralized in ProgramState:
- I[13], J[195]: dynamically allocated audio buffers (Option<Vec<f64>>)
- K[18][6], M[6], N[3], O[10]: fixed-size generator state (Vec<f64>)
- Q, S, T: accumulator floats (f64 fields)
- U[6], V[13], W[195]: indices and counters (Vec<i32>)
- H: sample rate (i32, constant 44100)
- P: number of voices (i32, constant 13)
- L: sizeof(double) (i32, constant 8)
- X: duration samples (i32, computed from argv or default)

The program contains no callbacks or true reentrancy. All access is explicit through the ProgramState parameter. Main coordinates all execution sequentially.

## Errors and observable behavior

Error handling:
- C library calls (strtol, fopen) may set errno; this is managed by the caller (driver executable) through platform_errno
- strtol: used to parse X parameter from argv; errno (ERANGE) set on overflow, managed by caller
- fopen: used to open output file; errno (ENOENT, EACCES, etc.) set on failure, returned as FILE* (NULL on error) in C, handled by caller
- malloc/calloc: unchecked in C (would cause NULL dereference crash), in Rust may panic or return error (not modeled here)
- The program produces binary audio output to a file or stdout and always returns 0 (success)

Observable behavior:
- WAV header and audio data written to file or stdout
- Output size depends on X samples (default 300 seconds at sample rate H)
- Random number generation seeded from time(0) produces deterministic output per seed

Errno handling decision: The driver (executable) crate is responsible for managing errno. When the core main function calls C library functions that set errno (strtol, fopen), the errno value is set by the C library boundary (through platform_errno support crate). The driver executable can query errno after main returns if error handling is needed. Currently, the program does not explicitly check errno; it relies on C return values (NULL from fopen, consumed length from strtol).

## Allocation and deallocation

Dynamic allocation in the C source (calloc calls for I, J buffers) is translated to Vec allocation in Rust:
- Vec::with_capacity or vec![] for allocations
- Automatic deallocation at scope exit or when ProgramState is dropped
- No explicit free calls; allocation failure panics (default Rust behavior)

The C program does not handle allocation failure; a NULL return from calloc would cause undefined behavior. The Rust implementation does not attempt to replicate this but instead propagates the panic at allocation time. This is acceptable because the C behavior (crash) is preserved, though the mechanism differs.

## Native Rust library surface

The core provides safe Rust functions:
- `pub fn main(argv: &[&[u8]], state: &mut ProgramState) -> i32` — Translation of C main; callable from driver or tests with explicit state
- `pub fn g(a: i32, state: &mut ProgramState)` — Translation of C G; initializes/finalizes voice buffers
- `pub fn f(s: &mut [f64; 6], e: f64, x: f64, y: f64, v: f64) -> f64` — Translation of C F; pure rotation transformation

ProgramState is public and can be constructed by callers (driver, tests) to manage the full audio synthesis pipeline.

## Module seams and naming

- `crate::f_src_prog_c_all::main` — Translation of C `src/prog.c::main`
- `crate::f_src_prog_c_all::g` — Translation of C `src/prog.c::G`
- `crate::f_src_prog_c_all::f` — Translation of C `src/prog.c::F`
- `crate::shared::ProgramState` — Centralized mutable state struct (not in original C, but required by safe_core pattern)

The driver (executable) crate provides the actual entry point (Rust fn main()) that initializes ProgramState and calls driver_core::main.

## Type ownership

```type-ownership
Reserved for type ownership refinement; do not edit.
```
