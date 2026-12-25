// SPDX-FileCopyrightText: 2025 Erin Catto
// SPDX-License-Identifier: MIT

use std::ffi::{c_char, c_int, c_void, CStr};
use std::ptr;
use std::sync::atomic::{AtomicI32, AtomicI64, AtomicU32, Ordering};

pub const B3_ALIGNMENT: usize = 32;
pub const B3_ARENA_ALIGNMENT: usize = 16;

// ============================================================================
// ATOMIC PRIMITIVES
// ============================================================================

/// Atomic 32-bit signed integer wrapper for C ABI compatibility
#[repr(C)]
pub struct b3AtomicInt {
    pub value: AtomicI32,
}

impl b3AtomicInt {
    pub fn new(val: i32) -> Self {
        b3AtomicInt {
            value: AtomicI32::new(val),
        }
    }
}

/// Atomic 32-bit unsigned integer wrapper
#[repr(C)]
pub struct b3AtomicU32 {
    pub value: AtomicU32,
}

impl b3AtomicU32 {
    pub fn new(val: u32) -> Self {
        b3AtomicU32 {
            value: AtomicU32::new(val),
        }
    }
}

/// Atomic 64-bit signed integer wrapper (8-byte aligned)
#[repr(C, align(8))]
pub struct b3AtomicI64 {
    pub value: AtomicI64,
}

impl b3AtomicI64 {
    pub fn new(val: i64) -> Self {
        b3AtomicI64 {
            value: AtomicI64::new(val),
        }
    }
}

// ============================================================================
// FUNCTION POINTER TYPES (C ABI)
// ============================================================================

pub type b3AllocFcn = unsafe extern "C" fn(size_t: usize, alignment: i32) -> *mut c_void;
pub type b3FreeFcn = unsafe extern "C" fn(mem: *mut c_void, size_t: usize);
pub type b3AssertFcn = unsafe extern "C" fn(condition: *const c_char, fileName: *const c_char, lineNumber: c_int) -> c_int;
pub type b3LogFcn = unsafe extern "C" fn(message: *const c_char);

// ============================================================================
// GLOBAL STATE
// ============================================================================

static mut B3_LENGTH_UNITS_PER_METER: f32 = 1.0;
static mut B3_ALLOC_FCN: Option<b3AllocFcn> = None;
static mut B3_FREE_FCN: Option<b3FreeFcn> = None;
static B3_BYTE_COUNT: b3AtomicI64 = b3AtomicI64 { value: AtomicI64::new(0) };

// Default assert handler
unsafe extern "C" fn b3DefaultAssertFcn(
    condition: *const c_char,
    fileName: *const c_char,
    lineNumber: c_int,
) -> c_int {
    let cond_str = std::ffi::CStr::from_ptr(condition)
        .to_string_lossy();
    let file_str = std::ffi::CStr::from_ptr(fileName)
        .to_string_lossy();
    println!("BOX3D ASSERTION: {}, {}, line {}", cond_str, file_str, lineNumber);
    1  // Return 1 to trigger debugger break
}

static mut B3_ASSERT_HANDLER: b3AssertFcn = b3DefaultAssertFcn;

// Default log handler
unsafe extern "C" fn b3DefaultLogFcn(message: *const c_char) {
    let msg = std::ffi::CStr::from_ptr(message).to_string_lossy();
    println!("Box3D: {}", msg);
}

static mut B3_LOG_HANDLER: b3LogFcn = b3DefaultLogFcn;

// ============================================================================
// LENGTH UNITS
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn b3SetLengthUnitsPerMeter(lengthUnits: f32) {
    B3_LENGTH_UNITS_PER_METER = lengthUnits;
}

#[no_mangle]
pub unsafe extern "C" fn b3GetLengthUnitsPerMeter() -> f32 {
    B3_LENGTH_UNITS_PER_METER
}

// ============================================================================
// ASSERT HANDLER
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn b3SetAssertFcn(assertFcn: Option<b3AssertFcn>) {
    if let Some(fcn) = assertFcn {
        B3_ASSERT_HANDLER = fcn;
    }
}

#[no_mangle]
pub unsafe extern "C" fn b3InternalAssert(
    condition: *const c_char,
    fileName: *const c_char,
    lineNumber: c_int,
) -> c_int {
    let result = B3_ASSERT_HANDLER(condition, fileName, lineNumber);
    if result != 0 {
        // Trigger breakpoint in release mode
        #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
        {
            core::arch::x86_64::_mm_pause();
        }
        #[cfg(target_arch = "aarch64")]
        {
            core::arch::aarch64::__asm!("brk #1");
        }
    }
    result
}

// ============================================================================
// LOG HANDLER
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn b3SetLogFcn(logFcn: Option<b3LogFcn>) {
    if let Some(fcn) = logFcn {
        B3_LOG_HANDLER = fcn;
    }
}

/// Internal logging function that takes a preformatted message
#[inline]
unsafe fn b3LogStr(message: &str) {
    let msg_cstring = std::ffi::CString::new(message).unwrap_or_default();
    B3_LOG_HANDLER(msg_cstring.as_ptr());
}

/// Note: b3Log is defined with printf-style varargs in C, but Rust's stable version
/// doesn't support C-variadic functions. For the pure Rust implementation, callers
/// must format strings before passing them to logging.
#[no_mangle]
pub unsafe extern "C" fn b3Log(format: *const c_char) {
    let msg = CStr::from_ptr(format).to_string_lossy();
    b3LogStr(&msg);
}

#[no_mangle]
pub unsafe extern "C" fn b3LogStr_exported(message: &str) {
    b3LogStr(message);
}

// ============================================================================
// VERSION & BUILD INFO
// ============================================================================

#[repr(C)]
pub struct b3Version {
    pub major: c_int,
    pub minor: c_int,
    pub revision: c_int,
}

#[no_mangle]
pub extern "C" fn b3GetVersion() -> b3Version {
    b3Version {
        major: 0,
        minor: 2,
        revision: 0,
    }
}

#[no_mangle]
pub extern "C" fn b3IsDoublePrecision() -> bool {
    // Check if compiled with BOX3D_DOUBLE_PRECISION
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        true
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        false
    }
}

#[no_mangle]
pub extern "C" fn b3GetMaxManifoldPoints() -> c_int {
    // B3_MAX_MANIFOLD_POINTS defaults to 4
    4
}

// ============================================================================
// MEMORY ALLOCATION
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn b3SetAllocator(allocFcn: Option<b3AllocFcn>, freeFcn: Option<b3FreeFcn>) {
    B3_ALLOC_FCN = allocFcn;
    B3_FREE_FCN = freeFcn;
}

/// Align size up to the next B3_ALIGNMENT boundary
#[inline]
pub fn align_size(size: usize) -> usize {
    if size == 0 {
        return 0;
    }
    ((size - 1) | (B3_ALIGNMENT - 1)) + 1
}

#[no_mangle]
pub unsafe extern "C" fn b3Alloc(size: usize) -> *mut c_void {
    if size == 0 {
        return ptr::null_mut();
    }

    // Track bytes allocated
    B3_BYTE_COUNT.value.fetch_add(size as i64, Ordering::SeqCst);

    // Align the size
    let aligned_size = align_size(size);

    // Use custom allocator if provided
    if let Some(alloc_fcn) = B3_ALLOC_FCN {
        let ptr = alloc_fcn(aligned_size, B3_ALIGNMENT as i32);
        if ptr.is_null() {
            return ptr::null_mut();
        }
        return ptr;
    }

    // Default allocation with platform-specific alignment
    #[cfg(target_os = "windows")]
    {
        // Use _aligned_malloc on Windows
        // For now, use standard malloc (this would need winapi crate for proper alignment)
        libc::malloc(aligned_size) as *mut c_void
    }

    #[cfg(target_os = "android")]
    {
        // Use posix_memalign on Android
        let mut ptr: *mut c_void = ptr::null_mut();
        let result = libc::posix_memalign(&mut ptr, B3_ALIGNMENT, aligned_size);
        if result != 0 {
            std::process::exit(1);
        }
        ptr
    }

    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        // Use aligned_alloc on Unix-like systems
        libc::aligned_alloc(B3_ALIGNMENT, aligned_size) as *mut c_void
    }
}

#[no_mangle]
pub unsafe extern "C" fn b3Free(mem: *mut c_void, size: usize) {
    if mem.is_null() {
        return;
    }

    if let Some(free_fcn) = B3_FREE_FCN {
        let aligned_size = if size > 0 { align_size(size) } else { 0 };
        free_fcn(mem, aligned_size);
    } else {
        #[cfg(target_os = "windows")]
        {
            // Would use _aligned_free on Windows (needs winapi)
            libc::free(mem);
        }
        #[cfg(not(target_os = "windows"))]
        {
            libc::free(mem);
        }
    }

    // Track bytes freed
    B3_BYTE_COUNT.value.fetch_add(-(size as i64), Ordering::SeqCst);
}

#[no_mangle]
pub unsafe extern "C" fn b3GrowAlloc(oldMem: *mut c_void, oldSize: c_int, newSize: c_int) -> *mut c_void {
    let old_size = oldSize as usize;
    let new_size = newSize as usize;

    let newMem = b3Alloc(new_size);
    if newMem.is_null() {
        return newMem;
    }

    if old_size > 0 && !oldMem.is_null() {
        ptr::copy_nonoverlapping(oldMem, newMem, old_size);
        b3Free(oldMem, old_size);
    }

    newMem
}

#[no_mangle]
pub unsafe extern "C" fn b3GrowAllocZeroed(oldMem: *mut c_void, oldSize: c_int, newSize: c_int) -> *mut c_void {
    let new_size = newSize as usize;
    let old_size = oldSize as usize;

    let newMem = b3GrowAlloc(oldMem, oldSize, newSize);
    if newMem.is_null() {
        return newMem;
    }

    if new_size > old_size {
        ptr::write_bytes(
            (newMem as *mut u8).add(old_size),
            0,
            new_size - old_size,
        );
    }

    newMem
}

#[no_mangle]
pub unsafe extern "C" fn b3AllocZero(size: usize) -> *mut c_void {
    let mem = b3Alloc(size);
    if !mem.is_null() && size > 0 {
        ptr::write_bytes(mem as *mut u8, 0, size);
    }
    mem
}

#[no_mangle]
pub unsafe extern "C" fn b3GetByteCount() -> i64 {
    B3_BYTE_COUNT.value.load(Ordering::SeqCst)
}

// ============================================================================
// UTILITY FUNCTIONS
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn b3StrCpy(dst: *mut c_char, size: c_int, src: *const c_char) {
    let size = size as usize;
    if size == 0 {
        return;
    }

    if src.is_null() {
        ptr::write_bytes(dst as *mut u8, 0, size);
        return;
    }

    let src_str = std::ffi::CStr::from_ptr(src);
    let src_bytes = src_str.to_bytes();
    let copy_len = std::cmp::min(src_bytes.len(), size - 1);

    ptr::copy_nonoverlapping(src as *const u8, dst as *mut u8, copy_len);
    *dst.add(copy_len) = 0;
}

// ============================================================================
// RAPIDHASH IMPLEMENTATION (simplified from rapidhash.h)
// ============================================================================

// Basic rapidhash implementation
// This is a simplified pure-Rust port of the rapidhash algorithm
#[inline(always)]
fn mum(mut a: u64, b: u64) -> u64 {
    let (lo, hi) = {
        let m = (a as u128) * (b as u128);
        ((m & 0xFFFFFFFFFFFFFFFF) as u64, (m >> 64) as u64)
    };
    a ^= lo;
    a.wrapping_mul(0x9e3779b97f4a7c15) ^ hi
}

#[inline(always)]
fn read64(buf: &[u8], offset: usize) -> u64 {
    if offset + 8 <= buf.len() {
        u64::from_le_bytes([
            buf[offset],
            buf[offset + 1],
            buf[offset + 2],
            buf[offset + 3],
            buf[offset + 4],
            buf[offset + 5],
            buf[offset + 6],
            buf[offset + 7],
        ])
    } else {
        let mut bytes = [0u8; 8];
        let remaining = buf.len() - offset;
        if remaining > 0 {
            bytes[..remaining].copy_from_slice(&buf[offset..]);
        }
        u64::from_le_bytes(bytes)
    }
}

#[inline(always)]
fn read32(buf: &[u8], offset: usize) -> u32 {
    if offset + 4 <= buf.len() {
        u32::from_le_bytes([
            buf[offset],
            buf[offset + 1],
            buf[offset + 2],
            buf[offset + 3],
        ])
    } else {
        let mut bytes = [0u8; 4];
        let remaining = buf.len() - offset;
        if remaining > 0 {
            bytes[..remaining].copy_from_slice(&buf[offset..]);
        }
        u32::from_le_bytes(bytes)
    }
}

fn rapidhash_internal(bytes: &[u8], seed: u64) -> u64 {
    const SECRET: &[u64] = &[
        0xa0761d6478bd642fu64,
        0xe7037ed1a0b428dbu64,
        0x8ebc6af09c88c6e3u64,
        0x589965cc75374cc3u64,
    ];

    let len = bytes.len();
    let mut v = [seed, SECRET[1], SECRET[2], SECRET[3]];

    if len >= 32 {
        let mut i = 0;
        let e = len - 32;
        loop {
            v[0] = mum(read64(&bytes, i) ^ SECRET[0], read64(&bytes, i + 8) ^ v[1]);
            v[1] = mum(read64(&bytes, i + 16) ^ SECRET[1], read64(&bytes, i + 24) ^ v[2]);
            if i >= e {
                break;
            }
            i += 32;
            v[2] ^= v[0];
            v[0] ^= v[1];
            v[3] ^= v[1];
            v[1] ^= v[2];
        }
        v[2] ^= v[0];
        v[0] ^= v[1];
        v[3] ^= v[1];
        v[1] ^= v[2];
    }

    let (a, b): (u64, u64);

    if (len & 16) != 0 {
        a = read64(&bytes, len - 16);
        b = read64(&bytes, len - 8);
    } else if (len & 8) != 0 {
        a = read64(&bytes, len - 8);
        b = 0;
    } else if (len & 4) != 0 {
        a = read32(&bytes, len - 4) as u64;
        b = 0;
    } else if (len & 2) != 0 {
        a = bytes[len - 2] as u64 | ((bytes[len - 1] as u64) << 8);
        b = 0;
    } else if (len & 1) != 0 {
        a = bytes[len - 1] as u64;
        b = 0;
    } else {
        a = 0;
        b = 0;
    }

    mum(v[0] ^ SECRET[1] ^ a, v[3] ^ b)
}

#[no_mangle]
pub unsafe extern "C" fn b3Hash64NonZero(bytes: *const u8, n: c_int) -> u64 {
    if n <= 0 {
        return 1;
    }

    let slice = std::slice::from_raw_parts(bytes, n as usize);
    let h = rapidhash_internal(slice, 0);
    if h == 0 { 1 } else { h }
}
