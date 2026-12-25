# Translation architecture decisions

## Architecture

Architecture: safe_core

This is a standalone executable with no exposed C library ABI. The program reads routing directives from stdin, maintains them in a sorted list, and outputs filtered results to stdout. All data structures are internal to main.

## Canonical type model

**RoutingDirective** — Rust owned struct with owned String fields and linked-list structure:
- `time_stamp: u32` — parsed from decimal input (unsigned)
- `luggage_id: String` — up to 8 alphanumeric characters
- `flight_id: String` — up to 6 alphanumeric characters
- `departure: String` — up to 3 alphabetic characters
- `arrival: String` — up to 3 alphabetic characters
- `comments: String` — up to 80 characters or empty
- `next_directive: Option<Box<RoutingDirective>>` — linked list link implementing the C placeholder head pattern (luggage.c:12)

Defined in `shared.rs`; no C layout exposed. The core owns full Rust representation. The next_directive field supports the placeholder head pattern used in luggage.c:126: the C caller passes &directive_list_head and reads directive_list_head.next_directive after addRoutingDirectiveToList returns.

## Pointer and wrapper families

No C pointers in core. The list of directives is heap-allocated via the next_directive field chain. Functions receive:
- `&mut RoutingDirective` for the placeholder head (insertion modifies next_directive)
- `&[RoutingDirective]` for iteration and queries (no mutable traversal)

## Ownership and lifecycle

Main owns the head directive. Functions that insert receive `&mut RoutingDirective` for the head and a RoutingDirective by value for the new directive to insert. The function moves the new directive into the linked list via Box allocation. No global state; all data passed as explicit arguments. No shared handles or reference-counted ownership needed beyond the Box links in next_directive.

## State, callbacks, and reentrancy

No callbacks, no global mutable state, no reentrancy concerns. The stateless declaration applies (see shared.rs representation contract): every function is pure over its inputs except addRoutingDirectiveToList, which mutates its Vec argument in place.

## Errors and observable behavior

stdin/stdout I/O errors: reported to stderr and exit non-zero.
Argument count errors: exact stderr message "Command line error: 4 arguments expected\n", exit 1.
Output formatting: `%010u` for timestamp (10-digit zero-padded decimal). Filtering by wildcard match (- matches any char) and supersession logic.
Character class validation: performed during parsing; invalid input skipped with no stderr message in the loop (C behavior).

**errno handling**: The safe core does not set errno. The driver executable (main in luggage.c) owns the relationship with stdin parsing and errno. Any errno set by scanf in main is preserved by main's error checks (scanf return value checking for EOF). The safe core functions (addRoutingDirectiveToList, matches, supersedes, superseded, printMatchingDirectives) are pure value operations with no I/O side effects and do not read or modify errno. If main needs to preserve errno state across calls, it handles that in the executable's main function.

## Allocation and deallocation

Rust Vec handles all allocation. The plan specifies Vec insertion to maintain timestamp order. No allocation failure path exists in the executable (Rust panics on OOM); C's unchecked allocation is not replicated.

## Native Rust library surface

This is an executable, not a library. The safe core (driver_core crate as a library) exports the five helper functions for the driver/main.rs executable to call:
- `pub fn matches(expected: &str, actual: &str) -> bool` — wildcard pattern matching
- `pub fn addRoutingDirectiveToList(head: &mut RoutingDirective, new_directive: RoutingDirective)` — inserts new_directive into the sorted list reachable from head.next_directive, implementing the C placeholder head pattern
- `pub fn supersedes(directive: Option<&RoutingDirective>, luggage_id: &str, departure: &str) -> bool` — checks if any directive in the list (starting from directive) matches
- `pub fn superseded(directive: &RoutingDirective, list: &[RoutingDirective]) -> bool` — checks if directive is superseded by any in the list
- `pub fn printMatchingDirectives(directives: &[RoutingDirective], expected_luggage_id: &str, expected_flight_id: &str, expected_departure: &str, expected_arrival: &str)` — prints matching directives

## Module seams and naming

- `driver_core/src/shared.rs` — RoutingDirective struct and representation contract
- `driver_core/src/f_luggage_c_all.rs` — the five helper functions from luggage.c
- `driver/src/main.rs` — the executable entry point from luggage.c:main
