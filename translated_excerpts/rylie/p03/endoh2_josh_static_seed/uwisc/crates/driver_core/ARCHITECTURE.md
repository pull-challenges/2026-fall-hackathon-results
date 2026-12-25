# Translation architecture decisions

## Architecture

Architecture: safe_core

This crate translates the computational logic of the C executable `driver` (from `src/prog.c::main`). The safe core implements the algorithm using ordinary Rust values and borrowing, with no unsafe code. The executable crate (`driver`) contains only the entry point that calls into this logic.

## Canonical type model

The C program uses global variables and local `int*` pointers within `main`:
- `int s[1<<20]`: translated as `Vec<i32>` or `Box<[i32]>` (owned array)
- `int *p, *q`: translated as local `&mut` and owned indices into the vector
- Scalar globals `j, x, y, z`: translated as local variables or struct fields

No C struct types are defined; all state is primitive integers and pointers. Rust equivalents are built-in types (`i32`, `usize`) and `Vec<i32>`.

## Pointer and wrapper families

The C program does not export pointer-bearing APIs. All `int*` pointers are internal to the main function: they point into the `s` array and are used for traversal and swaps. These are translated as:
- Indices (`usize`) into the `Vec<i32>`, or
- Mutable borrows (`&mut i32`) valid only within the function scope

No wrappers or handle types are needed. All pointer semantics (dereference, increment) are replaced with indexing or slice operations on the owned array.

## Ownership and lifecycle

The C program operates on file-scope globals that are zero-initialized. The Rust translation:
1. Allocates a `Vec<i32>` or `Box<[i32; 1<<20]>` once at startup (owned by the executable)
2. Passes it to the core logic function as `&mut [i32]` or by moving it into the core function
3. The core function performs all swaps and writes through the slice
4. No state escapes the function; all values are stack-local or in the vector

Ownership is straightforward: the executable owns the array, the core function borrows it for computation.

## State, callbacks, and reentrancy

The C program reads and writes global integers and an array, performing the computation in a single call to `main`. There are no callbacks, no reentrancy, and no shared mutable state across calls (since there is only one call—the program's entry point).

Reentrancy is not a concern: the core logic is a pure function relative to its inputs (the array and the state values passed as arguments). Once `main` returns, the program exits.

## Errors and observable behavior

The C `main` function returns `int` (specifically, 0 on the success path). There are no error codes or error paths in the original C program.

Observable behavior is limited to stdout writes: the program calls `printf` with formatted strings (ANSI escape codes, characters, and newlines). Rust's `std::io::stdout()` is the equivalent; the core logic receives a `&mut dyn Write` or directly uses `println!` / `print!` macros to match byte output.

The program reads no input (no `stdin`, `scanf`, `getchar`), writes only to `stdout`, and exits with code 0.

## Allocation and deallocation

The array `s[1<<20]` is allocated once when the program starts. In Rust:
- `Vec::with_capacity(1<<20)` or `Box::new([0i32; 1<<20])` allocates the storage
- The vector/box is owned by the main function (or the executable)
- It is deallocated when the function returns or the program exits (Rust's Drop)

No dynamic allocation happens within the main computation loop; the array is allocated once and reused. Allocation failure is handled by the allocator (panics, in Rust's default); the C program has no allocation-failure path.

## Native Rust library surface

The `driver_core` crate is not a public library; it is part of a single-target translation. The safe core provides a function (or module) that encapsulates the main logic:

```
pub fn run_driver(state: &mut [i32]) -> i32
```

or similar. The executable (`driver` crate) is the only consumer. No other crate imports from `driver_core`, and there is no public API beyond what is needed for the executable to call into the logic.

The safe core builds as a library (`lib.rs`), but its public surface is minimal and internal to the workspace.

## Module seams and naming

The core crate (`driver_core`) defines:
- `lib.rs`: Entry point and public functions
- `src/main.rs`: Would contain the translated main logic, or a submodule `algo.rs` containing it

Function naming follows Rust conventions: snake_case for functions. The C `main` function's logic is preserved as a Rust function with an idiomatic name (e.g., `main`, `run`, or the actual algorithm's name if identifiable).

No FFI or CAPI layer is needed for an executable; the boundary is simply Rust-to-Rust function calls within the workspace.
