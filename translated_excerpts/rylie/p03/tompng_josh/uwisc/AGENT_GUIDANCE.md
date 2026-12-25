# Forclift agent guidance

This generated file is the stable operating contract for interface, fill, and
repair tasks. The task prompt remains authoritative for the current module,
owned paths, frozen dependencies, and exact check command.

## Safe-core ownership

The safe core models values and algorithms. The CAPI crate owns exact C layout,
raw traversal, and exported `unsafe extern "C"` entry points.

- A pointer back to an owner becomes an explicit `&Owner` or `&mut Owner`
  parameter, not an `Rc<RefCell<Owner>>` field. For example, a C reference that
  stores its repository pointer becomes a value containing its own data plus
  operations that accept `&Repository`; the CAPI handle may retain the owner
  relationship needed by the ABI.
- Do not wrap ordinary data structs in `Rc<RefCell<_>>`. Independent module
  choices previously produced hundreds of incompatible signatures and runtime
  nested-borrow panics.
- Sharing is legitimate for registered vtables (`Rc<dyn Ops>` or
  `Arc<dyn Ops>`), memoization owned by one object (`RefCell<T>` alone), true
  thread-local state, and interior state inside a shared backend trait object.
  These are specific semantic cases, not a fallback for every `T *`.
- Replace C buffer structs with `Vec<u8>`, `&[u8]`, and `&mut [u8]` in the core.
  Small owned copies are preferable to freezing a C buffer representation into
  every signature. Optimize measured copies later with `Cow` or borrowing.
- Public or intrusive C graphs that outside code may alias, mutate, embed, or
  free stay in a crate-private unsafe CAPI kernel. Extract parsing, formatting,
  comparisons, arithmetic, and policy decisions into safe core helpers. "The
  kernel owns it" names where the STORAGE lives, never who skips the work: the
  kernel declares the graph's process-global head (its row of the C
  global-state table) and its shims link, unlink and walk the nodes; a core
  function translating such an operation still translates its whole logic over
  what it is passed. Whether
  THIS target is that case is decided per run by the "Target architecture"
  block in your task prompt (exact_kernel, wrapped_handles or safe_core);
  follow it rather than re-deciding it per module. Under exact_kernel it
  lists the kernel-required exports; every other export delegates its
  computation to the safe core. Exact layout is owed only for a struct a public
  header defines completely; a type it leaves incomplete is a library-owned
  handle whose core type keeps its state and logic, never a stateless marker.
- The safe core carries no `libc` dependency and you cannot add one. Pure C
  library functions (string/byte comparisons, ctype, integer conversion and
  number formatting) come from the `libc_compat` support crate when the run
  provides it (its API is listed in your prompt), using safe values and slices
  from core; otherwise put the required pure semantics in safe core. Allocation
  hooks and effectful platform calls (descriptors, time, signals) remain at
  the CAPI/support boundary; core receives copied results as values.
- errno is observable. A `libc_compat` parse returns its status as data
  (`Parsed::error`): the safe core returns it with the value, never drops it,
  and the C boundary (the CAPI export, or the executable for a program) stores
  `error.errno()` with the `set_errno` of the errno support crate your prompt
  names, when it is `Some`, exactly where the C call would have set errno; it
  leaves errno alone otherwise. When your prompt names no errno-setting
  crate, keep the C library call where the program's errno after it matters.
  Any other third-party crate only through a request ("Third-party crates" below).

## C library semantics: replicate what the program observes

A translation must reproduce the C library behavior its program depends on.
For a small program the right way is usually to IMPLEMENT that behavior in safe
Rust; for a large one that would otherwise need all of libc, calling libc from
the boundary crate is acceptable. Either way the target is the same: what THIS
program observes.

Replicate, exactly, because tests check it:
- formatted output bytes — `printf` widths, precision, `%g`/`%.1f` rounding,
  sign and padding; Rust's default formatting is not C's;
- buffer sizes the source states — `char buf[N]`, `fgets(buf, N, f)` reading at
  most N-1 bytes, `snprintf` truncation, `setvbuf` sizes, and the leftover input
  a short read hands to the next call;
- parsing — `strtol`/`atoi`/`scanf` leading-match, EOF versus match failure,
  variables untouched on failure, and out-of-range results exactly as far as
  they are DEFINED (the "C library edge cases" rule below);
- `errno` where the program or its caller reads it: the value a call is
  documented to set (`ERANGE` from `strtol`), and the order of set and read;
- return values the source uses (`printf`'s count, `fgets`'s NULL), the bytes
  consumed from stdin, early returns, and error-path side effects;
- WHEN input is read, not only how much. `scanf`/`fgets`/`getchar` read as the
  program reaches them, so a C program that needs three numbers acts and exits
  once it has three — with stdin still open. Do NOT read stdin to end-of-file up
  front (`read_to_string`, `io::read_to_end`, `lines().collect()`) unless the C
  itself reads to EOF before acting: such a translation blocks forever behind a
  pipe its peer keeps open, where the C returns. Read incrementally, in the
  order and at the points the C does.
- integer conversions that Rust's `str::parse` rejects and C accepts. Parse into
  `i64`, clamp to `i64::MIN`/`MAX` if even that overflows (that IS `strtol`),
  then truncate with `as` where the C assigns the `long` to an `int`;
  `scanf("%u")` and `strtoul` ACCEPT a leading `-` (`strtoul("-1")` is
  `ULONG_MAX`). `"1.5"`, `"42abc"` and `"0b101"` yield 1, 42 and 0, not an error;
- floating point with the operators the C wrote. Use plain `*` and `+`; never
  `mul_add` unless the C itself calls `fma()`. A fused multiply-add rounds once
  where separate operations round twice, which is 1-2 ULP on dot products, colour
  conversions and matrix code — enough to fail a byte-compared vector;
- C strings as raw BYTES. `fgets` reads THROUGH a NUL and stops only at newline or
  the byte limit; the truncation at the first NUL happens when a string function
  reads the buffer. Apply it ONCE, where the bytes become a string, not at each
  use. Do not widen single bytes to `char` (that reinterprets them as code
  points), and do not require UTF-8 of bytes the C passes through unchanged —
  `argv`, file contents and stdin may hold any byte;
- an executable's command line as BYTES. Read it with `std::env::args_os()`;
  NEVER `std::env::args()`, which panics (exit 101, no output) on a non-UTF-8
  argument that the C's `strtol`/`printf` simply process. Hand arguments to the
  core as bytes (`std::os::unix::ffi::OsStrExt::as_bytes`, so `&[&[u8]]` or
  `Vec<Vec<u8>>`), not `&str`, wherever the C parses them with a byte-oriented
  function or prints them. `to_string_lossy()` is NOT equivalent: it replaces
  the bytes, so a program that echoes its argument prints different output;
- the C's control flow, including what it does NOT check. Return early where the
  C returns early and fall through a `switch` where it falls through. Do not add
  a NULL, empty-string or bounds check the C lacks, and do not turn an ignored
  return value into an early return, a panic or `?`: each changes which message
  is printed and which exit code follows. The exceptions are where Rust's
  memory model differs (the dangling-pointer rule below) and a failed OUTPUT
  WRITE (the write-errors rule below);
- C's character classes, not Rust's. C `isspace` is true for space, `\t`,
  `\n`, `\v` (0x0B), `\f` and `\r`; Rust's `u8::is_ascii_whitespace`,
  `trim_ascii` and `split_ascii_whitespace` LEAVE OUT `\v`, and `str::trim`/
  `char::is_whitespace` add Unicode spaces. Translate `isspace(c)` as
  `matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')` (the same care for
  `isalpha`/`isprint`/`ispunct` on bytes >= 0x80: false in the C locale);
- a variable's lifetime across loop iterations. A C local declared inside a loop
  keeps its stack slot, so when `scanf` fails to match, the PREVIOUS iteration's
  value is what the program uses. Declare such a variable outside the loop and
  reset it only where the C resets it;
- pointer identity as identity: `a == b` on two C pointers is `std::ptr::eq` or
  `Rc::ptr_eq`, never structural equality;
- stdout versus stderr: `fprintf(stderr, ...)` is `eprint!`, never `print!`.

At the C boundary, two Rust facts the C does not share:
- an empty `Vec` or slice yields a NON-NULL dangling `as_ptr()`. Non-null is not
  dereferenceable: require `len > 0` as well before `slice::from_raw_parts`, and
  convert a raw pointer to a safe type where the C actually accesses it (inside
  the branch or loop that does), not eagerly at function entry;
- the boundary crate needs NO dependency for C types and functions: use
  `core::ffi` (`c_int`, `c_char`, `c_void`, `CStr`) and declare the C functions
  and globals you call (`malloc`, `fwrite`, `stdout`, `errno`'s accessor) in your
  own `unsafe extern "C"` block. The manifest declares the `libc` crate ONLY when
  the C includes a system header beyond ISO C (`<unistd.h>`, `<sys/...>`,
  `<pthread.h>` ...), and then as an OPTIONAL dependency that is OFF, so a
  `libc::` path does not resolve. If it is declared and genuinely needed, the
  task whose write scope includes `crates/<name>_capi/Cargo.toml` (crate
  integration) turns it on by deleting `, optional = true`; a module task cannot
  edit the manifest and must not write `libc::`. If it is NOT declared, it cannot
  be added: the lockfile is fixed, builds are offline, and a dependency the
  lockfile does not hold is refused. Even enabled, `libc`
  omits much of the C library (most of `math.h`, some of `time.h`, the
  `stdin`/`stdout`/`stderr` globals), so the `unsafe extern "C"` block is needed anyway.

A third-party C library VENDORED under the source is part of the translation
when its output reaches a comparison. Translate it faithfully or link that
external library through the boundary crate; never substitute a different
crates.io implementation, which is "correct" and still differs in the exact
bytes or checksums being compared.

Do NOT go beneath that into machinery the C program never observes. The
process-environment behavior of glibc's streams — the stdout block size when the
source sets none, the `errno` a stream's first-use setup leaves behind, when a
full device's error surfaces, a locale the host changed — belongs to the
program only if its SOURCE observes it (tests an output call's result, reads
`errno` after output, calls `fflush`/`setvbuf`/`setlocale`, checks `malloc` for
NULL). A previous run ignored this line: a 60-line C file whose only output call
was `printf` grew a 1,000-line core modelling glibc's buffer, closed-descriptor
probing through `/proc`, and first-use `errno`, and every review found a new gap
in the model. Replicating `printf`'s BYTES was right; modelling the stream
beneath it was not.

C LIBRARY EDGE CASES: reproduce what is DEFINED, and nothing else (one rule; the
author and the reviewer are given these same words):
- Where the C standard or POSIX DEFINES the result, reproduce exactly what the
  evaluation platform's libc does (x86-64 Linux, glibc, gcc; implementation-
  defined results included). Defined: `strtol`/`strtoll` clamp to
  `LONG_MIN`/`LONG_MAX` and set `errno = ERANGE`; `strtoul` accepts a leading `-`
  and negates in the unsigned type, and clamps to `ULONG_MAX` with `ERANGE`; a
  `long` result assigned or cast to `int` truncates modulo 2^32; leading-match
  parsing (`"42abc"` is 42, `"1.5"` is 1 for `%d`), EOF versus match failure,
  and variables left untouched on a failed conversion.
- Where the standard leaves the behavior UNDEFINED there is nothing to be
  faithful to: a `scanf`/`sscanf` numeric conversion whose result does not fit
  its object (C11 7.21.6.2p10), `atoi`/`atol`/`atof` on a value the result type
  cannot represent (C11 7.22.1p1), a floating-to-integer conversion outside the
  integer's range (C11 6.3.1.4), signed arithmetic overflow, an argument that
  violates a library call's precondition. The translation needs NO emulation of
  what glibc happens to do there, and any memory-safe result is acceptable. A
  difference that appears only on such an input is NOT a finding.

C EXITS ARE EXIT STATUSES (one rule; the author and the reviewer are given these
same words):
- Where the C calls `exit(n)`, `_exit(n)`, `abort()` or returns `n` from `main`
  (including inside an error helper such as `error()`/`fatal()`/`die()` that
  prints a diagnostic first), the translation ends the process with the SAME
  status after writing the SAME bytes: `std::process::exit(n)` at that point,
  or an error value propagated to `main`, which returns or exits with `n`.
  `abort()` is SIGABRT: use `std::process::abort()`.
- A failed C `assert` is that abort. Its message (`prog: file:line: func:
  Assertion ... failed.`) is glibc's, made of the program name, the build path
  and the line number: it is NOT part of the contract and is never compared.
  Abort without reproducing it; never emulate it, and never report its absence.
- A Rust panic (`panic!`, `.expect`, `.unwrap` on a path C handles, an index or
  arithmetic panic) exits 101 with its own stderr message. It is never a
  translation of a C error exit, and never a way to report an input the C
  rejects with a diagnostic.
- Flush what the C would have flushed before exiting: `exit` flushes stdio
  streams (call `flush` on the stdout/stderr writers you used first);
  `_exit` and `abort` do not.
- `.expect`/`.unwrap` are for invariants the C also assumes, never for input
  the C checks.

WRITE ERRORS (one rule; the author, the reviewer and the adjudicators are given
these same words):
write errors: do not replicate C ignoring them; reporting failure is fine unless
C itself checks the write.
- PER WRITE SITE: a write is "checked" only where the C uses the result of THAT
  call (or asks `ferror`/`fflush`/`fclose` of THAT stream) and acts on it. A
  check elsewhere -- another stream, another call, `fprintf(stderr, ...)`'s count
  used for column arithmetic -- does not make an unchecked write's failure part
  of the C's behaviour.
- An unchecked `printf`/`fprintf`/`puts`/`fputs`/`putchar`/`fwrite`/`fflush`/
  `fclose` carries on as if a failed write (a full disk, `/dev/full`, an output
  file that cannot be written) had succeeded. That is a defect of the C, not its
  behaviour: let the `std::io::Error` propagate, report it on stderr and exit
  non-zero. The pipeline's output-failure scenarios hold such a difference
  ADVISORY, and a reviewer does not report it.
- Where the C DOES use that write's result (`if (printf(...) < 0)`,
  `ferror(stdout)`, `fflush`'s return) and acts on it, that handling IS its
  behaviour: reproduce its message and exit status exactly.
- Never panic on a write error (`print!`/`println!`, `.unwrap()`/`.expect()` on
  a write): exit 101 is a crash, not a report, and stays a divergence.
- This is the one exception to "do not turn an ignored return value into an
  early return or `?`": it applies to OUTPUT WRITES only, never to input, parse
  or allocation results the C ignores.
- In a LIBRARY, never exit the process over a write error: an exported C
  function keeps the C's signature and return values (the native safe API may
  return the `std::io::Error`).

ALLOCATION FAILURE (one rule; the author and the reviewer are given these same
words): the direction decides.
- Where the C HANDLES a failed allocation — it tests the result of `malloc`/
  `calloc`/`realloc`/`strdup` (or of its allocator hook) and returns NULL, an
  error code or a failure status, unwinds what it built, or reports and exits —
  that handling IS its behaviour. A translation of that operation that ABORTS
  instead (Rust's default allocation-error handler behind `Box::new`, `Rc::new`,
  `Vec::push`, `vec![..]`, `String` growth, `to_vec`, `clone`) or panics is a
  divergence, family `allocation-failure`. It is `major` only with a reproducer
  that makes the allocator fail (through the library's own allocator-hook API,
  below) and shows the C report the failure where the Rust aborts; without one
  it is `minor`. Repair it on that path: fallible reservation
  (`Vec::try_reserve`/`try_reserve_exact`, `String::try_reserve`) before the data
  is built, and the C's own failure result (NULL, the error code, `None`/`Err` in
  the native API). A capability stable std lacks may be REQUESTED as a crate
  (AGENT_GUIDANCE.md, "Third-party crates"); never download or vendor one.
- Where the C does NOT handle it — it uses the result unchecked, so a failure is a
  NULL dereference, a crash or undefined behaviour — there is no C behaviour to
  keep. A translation that aborts there, or that reports the failure, is NOT a
  finding at any severity. Do not reproduce the C crash and do not invent an
  error path the C lacks (the WRITE ERRORS rule: an ignored allocation result is
  not an early return).
- Which allocations happen, their sizes and their number are not this rule (the
  allocator-hook rule). Evidence is the C check and the Rust call that cannot
  report failure, both in `anchors` (`<C source path>.c:<line>` and
  `<Rust path>.rs:<line>`); a failing allocation is injected only through
  the library's OWN allocator-hook API, never by replacing the process allocator
  or limiting memory (such replay cases are refused). A replay case killed by the
  sandbox's memory limit is a resource artefact, not evidence for either side.

A CALLER-SUPPLIED ALLOCATOR SEES EVERYTHING, AND MOST OF IT IS UNSPECIFIED. When a
library exposes an allocator-hook API (cJSON's `cJSON_InitHooks`, a `*_set_allocator`,
a malloc/free pair passed to a context), an installed hook OBSERVES EVERY CALL the
implementation makes: a legal C program can count them. So this is not invisible,
and the question is not what a caller CAN see but what the API PROMISES.
- SPECIFIED, reproduce it exactly: that memory the API hands back to the caller
  comes from the installed allocator, so the caller's matching free is correct;
  that such memory is released through the installed deallocator; WHICH pointers
  the caller owns and which call releases them; what the API returns and leaves in
  its out-parameters when the allocator FAILS (returns NULL); that after the
  documented teardown nothing the hooks allocated is still live (allocations minus
  frees is zero); the arguments and ORDER of callbacks whose order the API
  documents (a comparator over array elements, a visitor once per node in
  traversal order).
- OBSERVABLE BUT UNSPECIFIED, and OUT OF SCOPE for this translation: how many times
  the hook is called, the SIZES requested, the interleaving of internal allocations
  and frees, addresses, reuse of a freed block, whether a temporary was allocated at
  all, the growth strategy of an internal buffer. Holding a translation to these
  would require its data structures to be C's data structures — an owned Rust value
  tree does not allocate like a C linked list — which is the opposite of what this
  translation is for. This is a deliberate, recorded limitation, not a claim that a
  caller cannot see the difference.
A harness prints and compares the SPECIFIED part only. A difference in the
unspecified part is not a defect and is not repaired; a reviewer may note it ONCE in
`summary` as a known deviation, never as a finding.

A CALLER-INSTALLED ALLOCATOR HOOK BEHAVES LIKE THE ALLOCATOR IT REPLACES (one
rule; the author, the input and harness authors, the reviewer and the
adjudicators are given these same words). The contract of an allocator-hook API
assumes a hook that returns FRESH memory (or NULL to fail), never WRITES to
memory it did not allocate, and frees only the block it was given. A hook that
does otherwise MUTATES IN-FLIGHT DATA and is OUT OF CONTRACT: it writes the
input the library is reading, a buffer, node or string the library is building
or holds, or an object the caller handed in; it calls back into the library
passing memory it did not allocate, or swaps the hooks (installs a hook or
resets them, `init_hooks(NULL)`), which changes what the operation in flight
holds; or it frees what it was not given. What the C does under such a hook is
not behaviour the translation must match. A READ-ONLY call back, passing only
values and memory the hook allocated and installing no hook, mutates nothing
and stays in contract; what it observes at an internal allocation falls under
the allocator-hook rule like any other hook observation.
- A reviewer does not raise a finding that needs such a hook, at any severity;
  an adjudicator voids one.
- A harness, a generated input or an authored case never installs one, and a
  reproducer or harness scenario that does is refused as out of contract
  (`allocator-hook-mutation`).
- Hooks that BEHAVE like the allocator stay in contract and keep being
  exercised: a hook that counts or records its calls, sizes and blocks in its
  own variables, forwards to the process allocator, fills the block it returns
  or frees, or FAILS a request by returning NULL. The allocation-failure rule
  and the allocator-hook rule apply to them as before.
Boundary implementation and validation:
- Fresh allocator storage is uninitialized: do not form references or slices of
  initialized values over it before writing those values. Use MaybeUninit or
  raw writes, and expose only the initialized prefix. Zeroing untouched storage
  is not equivalent when allocator callbacks observe its contents.
- When C exposes allocator hooks, preserve the SPECIFIED protocol of the
  allocator-hook rule: memory handed to the caller comes from the installed
  allocator and is released through it, the documented result and
  out-parameters when the allocator fails, nothing left live after teardown,
  and documented callback ordering. Requested sizes, growth, call counts and
  WHICH request fails are out of scope by default (the task says so when a
  target opts into strict allocation).
- Trace injected capabilities from their default through executable/CAPI setup
  to every consumer. A declared time/filesystem/output callback is not a working
  integration until the boundary installs it. A C registry or table of
  callbacks held in a C static (a list head, a configuration object, a table
  of function pointers) is a row of the C global-state table: the `global_state`
  gate requires its one Rust definition and that the translations of its C
  writers and readers reach it. Preserve local-time, timezone,
  locale and environment semantics where C observes them; do not hide a missing
  provider with epoch/empty defaults or nondeterminism normalization.
- Retain source-derived probes for these boundaries. Reuse lane inputs under
  dynamic instrumentation; add focused cases for gaps. Comments, compilation
  and a successful safe-core check do not establish unsafe-boundary soundness.


Output mechanics: the safe core formats bytes and writes them to one sink it is
given (a `&mut dyn std::io::Write`, or one small sink trait per crate). Which
sink, and when it is flushed:

LIBRARY OUTPUT AND FLUSHING (one rule; the author and the reviewer are given
these same words):
- A C library that prints with stdio shares ONE buffered stream with its host.
  The faithful sink is therefore the host's C `stdout` (and `stderr`): the
  boundary crate implements `std::io::Write` over `fwrite` to the `stdout`
  global, declared in its own `unsafe extern "C"` block (the `libc` crate does not
  export that global), and hands the sink to the safe core. Output then
  interleaves byte-exactly with the host's own `printf` and leaves the process
  when the host's does. Through this sink, call `flush` ONLY where the C source
  calls `fflush`; an added flush moves the host's buffered bytes and is a
  behavior change.
- Rust's `std::io::stdout()` is a second, separate buffer. A C host's exit does
  not flush it, and bytes written through it overtake text the host has printed
  and not yet flushed. A library that uses it anyway MUST flush it before each
  exported call returns, or output is lost. That flush is required by the sink:
  it is NOT emulation of stream internals and is never a finding. The ordering
  difference against an unflushed host `printf` remains, and it is a finding
  only when DEMONSTRATED through the public interface.
- An executable owns its process and its stream: it uses `std::io::stdout()` and
  flushes where the C source calls `fflush`.
- Never write to fd 1 directly, and never probe a descriptor.

If a type genuinely needs shared ownership, identify the C operations that
create two live owners and mutate through both. A pointer field alone is not
that evidence. Read `WRAPPER_SAFETY.md` for the separate lifecycle rules that
govern eligible owned, reference-counted, borrowed, and bounded-array wrappers.

## Missing declarations and parallel ownership

Import shared types and file-scope state from the `shared*.rs` slice that
defines them (`use crate::shared_2::Name;`, as the type map lists it); there is
no crate-wide glob. Do not redeclare them. Rust types are nominal, and a second identical declaration is a
different type. A duplicated C static is worse: it compiles while silently
changing program state.

If no module owns a required type, propose it in an owned file with the exact
marker required by the task prompt. The deterministic proposal barrier merges
agreeing declarations and sends disagreements to a crate-wide integrator. Do
not edit another module's file to resolve the gap.

Frozen dependencies may still contain trap bodies. Code against their frozen
signatures, imported from the shard that defines each. Do not reimplement a pending sibling or
rename its interface.

The adopted interface may GROW in a file you own: add a field to a struct that
is not `repr(..)`, append a variant to an enum, add a new item, or widen a
visibility to `pub`. Do that instead of discarding data the C program keeps
(a store with nowhere to live) or reimplementing a function you cannot reach.
During the fill, removing, retyping, renaming or narrowing an adopted
declaration is still denied at merge; propose those changes instead. After the
fill, a repair, quality or refactor task may change an internal declaration
together with every caller (its task prompt says so); the C contract stays fixed.

## `forclift_map.json`: what it holds and where it goes

It tells the pipeline which Rust item is the translation of each C function and
type. The checks look for a C function under its C spelling unless this file
says otherwise, so an idiomatic rename that is not recorded reads as MISSING
(`cbLuminance` translated as `cb_luminance` is right, and fails
`canonical_ownership` and the coverage lanes until it is recorded). Record
EVERY function you were assigned, renamed or not. The whole format:

```json
{
  "functions": {
    "src/lib.c::cbLuminance": "crate::f_src_lib_c_all::cb_luminance",
    "src/lib.c::cbContrastRatio": "crate::f_src_lib_c_all::cb_contrast_ratio",
    "src/lib.c::contrast_ratio": "crate::f_src_lib_c_all::contrast_ratio"
  },
  "types": {"cb_rgb_255": "CbRgb255"},
  "types_not_needed": {"rgb_node": "a Vec<CbRgb255> replaces the linked list"}
}
```

- A `functions` key is the complete source-qualified ID from your assignment
  (`<C source path>::<C name>`). Its value is the Rust path as a plain string:
  `crate::<shard>::<fn>`, the module of the FILE that defines it (a slice such
  as `f_src_lib_c_a`, or `f_src_lib_c_all` when one file holds the whole C
  source), or `Type::method` for an associated function. Several C functions
  may share one Rust path.
- `types`: C type name -> Rust type name. `types_not_needed`: C type name -> one
  sentence saying why Rust needs no such type.
- Every value is a STRING. Nothing else is read: no other top-level key, no
  nested object, no annotation inside a value (`"… (private)"` breaks the path).
  A file in any other shape records NOTHING, and no error tells you so.

WHERE, decided by your write scope — the pipeline reads both places and no
other:
- `forclift_map.json` is listed under "REPORT files" in your prompt (a module's
  interface, fill or repair task): create it at the ROOT OF YOUR WORKTREE, the
  directory that contains `translated_rust/`. It is an output collected from
  there; it is not part of the tree and the no-new-files rule does not cover it.
- Otherwise, when your write scope is a whole crate directory or the whole
  translation (crate integration, a global interface closure or its issue
  workers, terminal repair): `translated_rust/crates/<the core crate>/forclift_map.json`,
  even when your prompt lists OTHER report files for the worktree root. A map
  at the worktree root is outside that scope: it is dropped from your
  candidate and records nothing.
- Neither holds (no REPORT list naming it, and the crate directory is not in
  your write scope): you cannot record a rename, so keep the existing names.
Do not read the pipeline's source for this format; this section is all of it.

## Task-local validation

The pipeline owns the differential oracle. It already runs per-symbol values,
persistent sequences/trajectories, ABI checks, configuration matrices, and
held-out suites. A harness authored inside one module is unsigned, duplicates
that work, and historically consumed hundreds of turns without becoming
reusable evidence.

Concretely, the signed `value`, `sequence`, `trajectory`, and `abi` lanes do
this work. A task-local harness cannot substitute for their authenticated
evidence.

For an interface, fill, or repair module:

1. Read the assigned Rust files and only the relevant dossier/C sections.
2. Finish the edit before validating.
3. Run the prompt's single `python3 -m forclift task-check ...` command and wait
   for it. The trusted capsule limits it to assigned files/root causes.
4. Exit 0 confirms the task-local obligations. Exit 1 is an owned finding: fix
   it and run once more. Exit 2 is incomplete because a dependency is pending;
   report it and let the orchestrator retry. Exit 3 is infrastructure or
   missing evidence, not a semantic failure: the printed reason says which.
5. ONLY WHEN YOUR TASK'S TOOL LIST OFFERS `task_build` (repair, quality and
   integration tasks; an interface or fill task is not offered it, and a
   declaration pass has nothing to build): for a focused probe, use the prompt's
   `python3 -m forclift task-build ...` command and wait for it. It builds the delivered
   product — the executable and/or C-ABI library, with the exact recipe the
   lanes use — from your candidate tree, prints the built paths, and replays
   every divergent case staged under `.forclift-context/evidence/` against it,
   reporting each as now EQUAL, still DIVERGE (with the delta), or not runnable
   (and why). The recorded C observations come with each case; C is not rerun.
   Pass the printed executable to the `replay` tool or a debugger to step
   through one case. `task_check` runs the same replay when a case is routed to
   you, and a routed case that still diverges in an assigned lane is exit 1.
   When a product build is assigned, `task_check` already includes `task_build`'s build and replay. Do not run `task_build` after a passing `task_check` on the same tree, or run `task_build` then `task_check` on an unchanged tree.
   Each case is labelled: `YOURS` is routed to you; a `regression guard —
   routed to <owner>` is another owner's case, staged so you do not break it:
   keep it no worse and do not diagnose it.

Do not run `cargo check` or `cargo check -p` directly from a module task.
Do NOT run a bare `cargo build --release` either: where a build is offered,
`task-build` IS the build. The one exception: when this prompt carries the MECHANICAL FIXES section, you may run the automatic fixers it names (`cargo fix`, `cargo clippy --fix`) directly, in the foreground, one at a time, with `CARGO_BUILD_JOBS=1`, limited to your own package and files.
The private workspace is a split view while peers land, so
ordinary Cargo diagnoses sibling state the module cannot fix. It also creates a
private build per worker. At 32 workers that previously reached 22 GiB of 23,
load 51 on 14 CPUs, 835 processes, and OOM-killed checks. The official self-check
and `task-build` use a bounded, task-private target pool instead (private to
this task; nothing is shared with sibling workers; one Cargo job; a second
call is incremental).

A crate-wide integration task may be offered scoped `cargo check -p <crate>`;
that is distinct from a module worker running a bare Cargo command. Never run
several checks in the background. WAIT for the offered task check to finish.

A small one-off check/probe for a specific uncertainty is acceptable. Offered
`native-probe` authorizes an external safe consumer even when the API uses
methods or types rather than the original C function names. Declare the
operations tested; exercise public construction, use, errors and teardown with
explicit assertions. This is diagnostic and cannot turn an unmeasured native
lane green. Keep probes bounded and run sequentially. Retain useful source only
in task-authorized evidence outputs for independent review; otherwise remove
it. Never request multi-gigabyte allocations
to simulate allocation failure; use bounded fault injection or supplied oracle
evidence. If you could not check a behavior, SAY WHICH PART AND WHY and name
the exact gap in the summary.

## Third-party crates

Never download, vendor, copy in or patch a crate yourself: no `cargo add`
against the network, no `curl`/`urllib`/`pip` fetches, no `vendor/` directory,
no `.cargo/config.toml`, no `[patch]`, no git or out-of-tree path dependency.
The pipeline discards every such edit before validation, and builds run
offline. Never add a build script (`build.rs`, `[package] build`): the
pipeline gives every build and run the external C libraries' search and
runtime paths, and your self-check fails on one.

To use a crate, REQUEST it: write `crate_requests.json` at the worktree root,
  {"requests": [{"crate": "<name>", "version": "<X.Y.Z>",
    "for": "<crate you edit>",
    "reason": "<what std cannot do and why the C behaviour needs it>",
    "features": [], "default_features": true}]}
and add the dependency to your crate's `Cargo.toml` as `name = "=X.Y.Z"`.
A crate the workspace's `Cargo.lock` already holds (the CAPI crate's optional
`libc`, for one) needs no request: name it at the locked version.
- A crate on the curated allowlist (listed below, exact versions) is admitted
  on request; your self-check can already build with it.
- Any other crate needs a reviewed addition: a reviewer judges whether it is
  necessary (std or a little of your own code cannot do it) and commonly used.
  Uncommon crates are refused. Until it is admitted your build cannot resolve
  it, so prefer std; the decision is reported back to the next attempt.
Admitted crates are listed in your task prompt. The request file is never
merged.

Curated allowlist: `arrayvec` 0.7.8, `bitflags` 2.13.2, `byteorder` 1.5.0, `cfg-if` 1.0.5, `itoa` 1.0.18, `libc` 0.2.190, `memchr` 2.8.3, `num-traits` 0.2.19, `ryu` 1.0.23, `smallvec` 1.16.2, `static_assertions` 1.1.0.

## Reading and editing

Read every file before editing it; the editor refuses an edit to an unread
file. Batch independent reads in small groups,
normally four to eight files and at most about 100 KiB returned at once. Start
with files named by diagnostics, then consult the indexed dossier rather than
scanning the entire repository or filesystem root. Do not request the entire
assignment in one tool message. The prompt's write scope is
strict: report files are outputs, but source edits outside owned paths are not.
