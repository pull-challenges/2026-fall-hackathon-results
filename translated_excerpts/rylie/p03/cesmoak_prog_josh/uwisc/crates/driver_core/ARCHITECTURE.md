# Translation Architecture: Safe Core for src/prog.c

## Architecture

Architecture: safe_core

This crate translates the C program `src/prog.c` to safe Rust with no `unsafe` code. Global state and I/O are explicitly managed by callers; core functions are stateless value transformers.

## Canonical type model

- `int` → `i32` (signed 32-bit integers)
- `float` → `f32` (IEEE 754 single-precision)
- `char *` → `&[u8]` (byte slices for C strings, preserving non-UTF-8)
- `typedef float _Complex p` → `struct P { real: f32, imag: f32 }` (complex number)

## Pointer and wrapper families

No wrappers in the core. Safe borrowing only:
- Input: `&[u8]` borrows for call duration
- Output: values or `Vec<u8>` for collections
- `P` (complex) is a Copy type passed by value

## Ownership and lifecycle

Functions own nothing beyond local variables:
- `c(z: i32) → i32` computes a lookup
- `e() → i32` parses input (global state passed by caller)
- `f() → f32` parses float via caller-managed input
- `g(v: i32) → P` recursively evaluates expressions

Global parser state (`l`, `q`, arrays `A`, `B`, etc.) is caller-managed, passed as needed during fill.

## State, callbacks, and reentrancy

Stateless design:
- No mutable global state (forbid(unsafe_code))
- Functions are value transformers, state passed by caller
- No callbacks; synchronous computation only
- Safe for concurrent calls (stateless)

## Errors and observable behavior

Value-only error handling:
- Parsing functions return computed values (default on error)
- Output is via `printf` on stdout (managed by CAPI)
- Floating-point operations use IEEE 754 semantics (addition, multiply, sqrt, trig, fmod, cabs, complex power)

## Allocation and deallocation

Minimal allocation:
- Core functions use only stack-allocated values
- No dynamic allocation in core (forbid(unsafe_code))
- Collections allocated at CAPI boundary if needed

## Native Rust library surface

Safe public API (CAPI-agnostic):
- `pub fn c(z: i32) -> i32`
- `pub fn e() -> i32`
- `pub fn f() -> f32`
- `pub fn g(v: i32) -> P`

Direct translations; native surface is the same as the primary C mapping (no separate companion API).

## Module seams and naming

- `crate::shared`: `P` type (struct with `real: f32, imag: f32`)
- `crate::f_src_prog_c_all`: implementations of `c`, `e`, `f`, `g`
- Driver `main` in executable crate, calls core functions with global state passed explicitly
