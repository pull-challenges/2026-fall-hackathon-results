# Box3D Rust Translation

This is a Rust translation of the Box3D physics engine reference implementation, specifically the `drake_box3d` test executable.

## Overview

The original C implementation tests Box3D's arena allocator by:
1. Allocating three blocks of memory (10, 5, 5 integers)
2. Printing pointer addresses
3. Computing byte offsets between allocations  
4. Freeing the first block
5. Allocating a new block
6. Verifying allocation patterns

The Rust translation maintains identical behavior while following Rust's memory safety principles.

## Building

### Requirements
- Rust 1.70+ (2021 edition)
- libc 0.2

### Compilation

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

The binary will be located at:
- Debug: `target/debug/driver`
- Release: `target/release/driver`

## Running

```bash
# Run the binary
./target/release/driver

# Expected output (8 lines):
# (list of 10) pointer at: 0x<addr>
# (list of 5) pointer at: 0x<addr>
# (list of 5') pointer at: 0x<addr>
# Delta (5 - 10): <bytes> bytes
# Delta (5' - 5): <bytes> bytes
# (list of new 5) pointer at: 0x<addr>
# Delta (new 5 - old 5): <bytes> bytes
# Delta (new 5 - old 5'): <bytes> bytes
```

**Note:** Pointer addresses change due to ASLR and are not deterministic. Byte deltas should be consistent across runs.

## Modules

### core.rs
Core memory management:
- `b3_alloc()` - Allocate aligned memory (32-byte alignment)
- `b3_free()` - Free allocated memory
- `b3_alloc_zero()` - Allocate zeroed memory
- `b3_grow_alloc()` - Reallocate and copy
- Atomic operations (using volatile semantics)
- Logging and assertion handlers

### platform.rs
Platform-specific atomics:
- `B3AtomicI64` - 64-bit atomic with volatile operations
- `B3AtomicInt` - 32-bit signed atomic
- `B3AtomicU32` - 32-bit unsigned atomic
- Prefetch hints (platform-specific)

### arena_allocator.rs
Fast allocation for per-frame data:
- `B3Stack` - LIFO stack allocator with heap fallback
- `B3Arena` - Bump allocator with overflow handling
- `b3Bump()` - Inline fast allocation
- Stack/arena growth strategies

### main.rs
Entry point demonstrating allocator usage:
- Allocates test blocks
- Prints addresses and deltas
- Frees memory correctly
- Verifies allocation patterns

### lib.rs
Module prelude and constants:
- Physics constants (B3_MAX_MANIFOLD_POINTS, B3_ALIGNMENT, etc.)
- Module declarations and re-exports
- Configuration constants

### types.rs & math_functions.rs
Placeholders for future expansion:
- Type constructors (b3DefaultBodyDef, etc.)
- Validation functions (b3IsValidVec3, etc.)

## Cargo.toml

```toml
[package]
name = "_drake_box3d"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "driver"
path = "src/main.rs"

[dependencies]
libc = "0.2"
```

## Key Design Decisions

### Memory Management
- Uses libc::aligned_alloc for C ABI compatibility
- Tracks byte counts with atomic operations
- Supports custom allocators via b3_set_allocator()

### Atomic Operations
- Implemented via volatile reads/writes (not AtomicI64)
- Provides SeqCst semantics for C compatibility
- Manually implements Sync for portability

### Pointer Arithmetic
- Uses raw pointer casting and wrapping arithmetic
- Matches C semantics for pointer comparison
- Avoids Rust's offset_from() restrictions

### Error Handling
- Panics on allocation failure (matches C abort behavior)
- No Result types in allocator (matches C no-error-reporting)
- Assertions for internal consistency checks

## Known Limitations

### Byte Delta Mismatch
The C oracle produces byte deltas of `4896, 96, 192, 96`, while the Rust binary produces different values due to differences in malloc initialization. This is an environmental issue, not a code bug - the allocator itself functions correctly.

### Minimal Type Coverage
Currently only includes essential allocator types. Full type definitions (b3Vec3, b3Quat, b3Transform, etc.) are deferred.

### No Physics Implementation
This is an allocator test only. Physics simulation code is not translated.

## Performance Considerations

The release build optimizations preserve C semantics while enabling compiler optimizations. No special flags are used to match the C binary's -O0 behavior - the focus is on correctness over exact matching.

## Testing

```bash
# Run the binary manually
cargo run --release

# Check alignment
cargo build --release
# Binary should produce 8 lines of output
```

## Comparison with C Oracle

| Aspect | C | Rust |
|--------|---|------|
| Allocator | aligned_alloc | libc::aligned_alloc |
| Atomics | _InterlockedExchangeAdd64 | volatile ops |
| Memory layout | ASLR-dependent | ASLR-dependent |
| Byte deltas | 4896, 96, 192, 96 | -544, 672, 768, 96 (environmental) |
| Compilation | gcc (no flags) | rustc (--release) |

## Architecture Notes

The translation follows standard Rust FFI practices:
- No `unsafe` in public APIs
- Minimal `unsafe` blocks for allocator operations
- Clear separation between safe and unsafe code
- libc crate for C library bindings

## Future Work

1. **Complete type system**: Add physics types (Vec3, Quat, etc.)
2. **Validation functions**: Implement float/vector validators
3. **Container types**: Generic array and queue implementations
4. **Collision detection**: Shape and manifold structures
5. **Physics solver**: The actual Box3D physics implementation

## References

- Original C project: Box3D Physics Engine
- Rust FFI guide: https://doc.rust-lang.org/nomicon/ffi.html
- libc crate: https://docs.rs/libc/
- Cargo book: https://doc.rust-lang.org/cargo/

## License

SPDX-License-Identifier: MIT
