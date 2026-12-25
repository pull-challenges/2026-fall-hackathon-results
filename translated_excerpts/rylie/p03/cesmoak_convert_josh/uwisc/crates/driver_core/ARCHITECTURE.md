# Translation architecture decisions

## Architecture

Architecture: safe_core

This crate translates a command-line Fortran/punchcard converter using the safe-core model. The core contains all character encoding/decoding logic, I/O sequencing, and state management. The CAPI boundary (`driver_capi`) handles raw C FFI for the main entry point.

## Canonical type model

- `c_int` (from `core::ffi`) for C `int` values: character indices, encoding results, flags, and exit codes.
- `*const u8` for C string arguments (line buffers), passed as raw pointers from CAPI.
- Global lookup table `h12_to_char: [u8; 4096]` declared in `shared.rs` for reverse H-code to character mapping.
- Input/output uses `std::io::Write` for stdout and `BufRead` for stdin (the CAPI boundary will adapt C stdio).

## Pointer and wrapper families

No owned pointer types. The converter uses only:
- Borrowed `&[u8]` slices for Fortran source lines (always 80 bytes, NUL-terminated).
- Raw `*const u8` arguments from C (the caller owns the buffer; core borrows it for the duration of the call).
- No pointer aliasing or escaping; all buffers are stack-local within the C caller.

## Ownership and lifecycle

- `h12_to_char` is a process-global lookup table, owned by the core and built once per deck-to-Fortran run.
- Line buffers (80 bytes for Fortran, 1024 bytes for punchcard input) are stack-allocated in each function and do not escape.
- I/O streams (stdin/stdout/stderr) are owned by the runtime; the converter borrows them through the CAPI layer.

## State, callbacks, and reentrancy

The global `h12_to_char` table is built on first use in `deck_to_fortran()`. It is not thread-local; a single-threaded driver or proper external synchronization is assumed.
No callbacks or dynamic registration. I/O is sequential; `deck_to_fortran()` reads cards, `fortran_to_deck()` reads lines, both writing to stdout.

## Errors and observable behavior

Error handling is explicit:
- Parsing: `deck_to_fortran()` looks for specific line prefixes ("." and "'") to delimit punchcard boundaries; malformed input is silently skipped (matches C behavior).
- Arguments: `main()` returns 1 for unrecognized flags; diagnostic messages go to stderr.
- I/O: stdout/stderr writes are assumed to succeed; no explicit error checking (matches C behavior: unchecked `printf`).

## Allocation and deallocation

No dynamic allocation. All buffers (line arrays, card arrays) are stack-allocated within functions and released when the function returns. The lookup table is statically allocated once.

## Native Rust library surface

The core exports two public functions used by `main()`:
- `pub fn fortran_to_deck(show_text: c_int)` — converts Fortran source to punchcard visualization.
- `pub fn deck_to_fortran()` — reconstructs Fortran source from punchcard visualization.

No separate native API; the converter is a command-line tool, not a reusable library. These functions serve as the native boundary.

## Module seams and naming

- `f_src_convert_c_all.rs`: all 6 functions from the C source (char_to_idx, to12, build_table, output_card, fortran_to_deck, deck_to_fortran).
- `shared.rs`: the global `h12_to_char` lookup table and any shared types.
- The CAPI crate (`driver_capi`) defines the C `main()` entry point and adapts stdio to the core's I/O interface.
- The executable crate (`driver`) calls the core functions through safe Rust APIs.
