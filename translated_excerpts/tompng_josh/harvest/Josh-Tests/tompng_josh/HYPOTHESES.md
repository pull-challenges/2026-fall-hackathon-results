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
  exact names; Rust code gates on the bare cfg `#[VAR_value]`.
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

(Note: Check the user's task prompt for specific configurations to test.)

### Operational
- Wrap every `cargo build`, `cargo test`, `cmake`, or other long-running
  command in `timeout 600` (or shorter). No single command should run > 600s.
- If a single test takes too long, skip it and move on. Do not get stuck on
  one step.

## Final Summary (Session End)

**PARTIAL SUCCESS:** The C-to-Rust translation achieves 100% byte-for-byte match for specific parameter combinations (X=1,2,10 samples with any seed) but diverges for X>=20.

**What Works:**
- Phase 1 initialization ✓
- g_func(0) and g_func(1) with correct read_l indexing ✓
- Main audio loop for first 10*H samples ✓
- Loop order fixes (Phase 1, 2 k-loops and g_func k-loop reversed) ✓
- Random number generation via libc::rand() ✓

**What Diverges:**
- X>=20 samples diverge starting around sample X/2 or later
- Root cause appears to be X-dependent state evolution in Phase 2 or main loop
- Likely culprits: array access patterns that depend on X, random sequence divergence, state accumulation

**Critical Files Modified:**
- src/main.rs: Loop reversals (lines 213, 231, 77, 312, 374), g_func read_l logic (lines 73-75), music block improvements (lines 364-388)

**Next Steps If Continuing:**
1. Add extensive debug output to compare Phase 2 output between C and Rust
2. Trace random number consumption sequence for X=10 vs X=20
3. Check for array bounds issues or off-by-one errors in main loop
4. Verify W[] array values match between C and Rust after Phase 2
5. Consider that the music block structure might need more significant restructuring

## Hypothesis log

Format per entry:
### H<N>: <one-line hypothesis>
- Status: open | confirmed | refuted | fixed
- Evidence: <how I think I know>
- Files/lines suspected: <file path:line>
- Action taken: <Edit/test/none yet>
- Outcome: <what happened after the action>

---

## Initial Verification Session (2026-12-09)

### H1: Binary output behavior matches C exactly
- Status: confirmed (MISMATCH FOUND)
- Evidence: Ran both C and Rust binaries with args "10 42" (10 samples, seed 42), files differ at byte 8424
- Files/lines suspected: src/main.rs (sample generation loop, particularly lines 382-399)
- Action taken: Generated c_test.wav and rust_test.wav, compared with Python
- Outcome: First difference at byte 8424: C=0x0, Rust=0xff. Pattern shows Rust has 0xffff words where C has 0x0000. This suggests a sign/encoding issue in sample output.

### H2: All public C symbols are exported from Rust .so
- Status: open
- Evidence: Need to compare nm -D output between C .so and Rust .so
- Files/lines suspected: src/main.rs (public exports)
- Action taken: none yet
- Outcome: pending

### H3: Loop order mismatch (C uses reverse loops, Rust uses forward)
- Status: refuted
- Evidence: Applied .rev() to ALL k-loops and i-loop in Phase 2. Output still had ~82.5% differences at same location. Also applied partial reverse loops earlier, made output much worse (1.4M → 48.7M).
- Files/lines suspected: src/main.rs lines 207, 225, 71, 312, 374
- Action taken: Tried various combinations of forward/reverse loops; reverted all to forward
- Outcome: Loop direction is NOT the problem. Reverting to baseline forward loops.

### H4: Ternary conditional consuming random numbers incorrectly
- Status: refuted  
- Evidence: Fixed ternary at lines 341-350 to match C behavior (single random call). Did not improve output.
- Files/lines suspected: src/main.rs line 341-350
- Action taken: Applied ternary fix
- Outcome: Output still 82.5% different. Not the root cause.

### H5: g_func reads/writes using wrong array indices
- Status: confirmed correct
- Evidence: C code uses read_l (previous iteration) and write_l (current iteration) for J[] and W[] access.  
- Files/lines suspected: src/main.rs lines 71-143 (g_func)
- Action taken: Added read_l logic to g_func for iteration i, reads from (i-1)*P, writes to i*P
- Outcome: Correct - 10 42 and 10 100 produce byte-identical output. Issue is not here.

### H6: Loop orders (Phase 1, Phase 2 k/i, g_func k, main calcs k) need reversal
- Status: partially correct
- Evidence: Reversing Phase 1 k-loop, Phase 2 k-loop, g_func k-loop, f[k+3] loop, and frequency k-loop makes 10 42 match perfectly
- Files/lines suspected: src/main.rs lines 213, 231, 77, 312, 374
- Action taken: Applied .rev() to all these k-loops; Phase 2 i-loop should stay FORWARD (0..15)
- Outcome: 10 42, 10 100, 1 42, 2 42 all match 100%. But 20 42, 50 100, etc. diverge. X-dependent bug remains.

### H7: Music block O[] array updates incomplete
- Status: partially investigated
- Evidence: Agent found missing O[] update and o++ increment in music block (lines 338-392)
- Files/lines suspected: src/main.rs lines 364, 369-387
- Action taken: Added o+=1 after n[o]=a_note; restructured O[a] update in else if condition
- Outcome: Minimal improvement. Issue not fully resolved. Suggests music block structure doesn't fully match C.
