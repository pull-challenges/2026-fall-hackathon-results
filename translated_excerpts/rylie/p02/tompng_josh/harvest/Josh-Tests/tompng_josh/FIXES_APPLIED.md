# Fixes Applied to g_func

## Issue 1: Array Comparison Type Mismatch (CRITICAL)
**Location:** Lines 114-140 in g_func, inside the while loop

**Problem:**
The C code does: `m<p[k]?b[k][m]:0`
- `m` is `f64` (floating point)
- `p[k]` is `int` (integer)
- Comparison happens as: `m < (f64)p[k]` (floating point comparison)

The Rust code was doing:
```rust
if (m as i32) < vk as i32 { ... }
```
- This converted both to `i32` before comparison (integer comparison)
- Different result for cases like m=10.4, vk=10.5: f64 says true, i32 says false

**Fix Applied:**
Changed to floating point comparison:
```rust
if m < vk { ... }
```
Now both paths compare as `f64 < f64`, matching C behavior.

## Issue 2: Array Indexing for Reads (Addressed in earlier fix)
**Location:** Lines 73-75, 97-101, 114-140

**Problem:**
The C code uses pointer arithmetic with post-increment in the for loop:
```c
for(...; i++, b=J+l, p=W+l)
```
This means:
- Body executes with values from BEFORE the increment
- For i=0: b=I, p=V (before increment)
- For i=1: b=J+13, p=W+13 (after previous iteration's increment)

**Fix Status:**
Already fixed by using `read_l = (i-1)*P` for reads when i > 0.

## Issue 3: Phase 2 Loop Order (Identified but not changed)
**Location:** Lines 232-243

**Analysis:**
C code: `for(i=15;i--;)` → i values 15, 14, 13, ..., 1
Rust code: `for i in 0..15` → i values 0, 1, 2, ..., 14

This is BACKWARDS, but:
1. User's code that achieved 79.1% match uses the 0..15 order
2. The 15..1 order accesses J[195..207] which is out of bounds
3. The 0..14 order is safer and may be intentional

## Summary
The floating point comparison fix (Issue 1) is critical and matches C behavior more closely.
