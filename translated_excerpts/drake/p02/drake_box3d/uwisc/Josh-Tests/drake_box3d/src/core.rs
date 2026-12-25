// SPDX-License-Identifier: MIT
// Core memory management and allocation functions

use crate::platform::B3AtomicI64;
use std::ffi::CStr;

// Static globals for allocator functions - using unsafe statics
static mut B3_ALLOC_FCN: Option<extern "C" fn(usize, i32) -> *mut u8> = None;
static mut B3_FREE_FCN: Option<extern "C" fn(*mut u8, usize)> = None;

// Static global for byte count - using atomic
static B3_BYTE_COUNT: B3AtomicI64 = B3AtomicI64::new(0);

// Static global for length units per meter
static mut B3_LENGTH_UNITS_PER_METER: f32 = 1.0f32;

// Assert and log handlers
#[allow(dead_code)]
type B3AssertFcn = extern "C" fn(*const u8, *const u8, i32) -> i32;
#[allow(dead_code)]
type B3LogFcn = extern "C" fn(*const u8);

#[allow(dead_code)]
static mut B3_ASSERT_HANDLER: Option<B3AssertFcn> = None;
#[allow(dead_code)]
static mut B3_LOG_HANDLER: Option<B3LogFcn> = None;

#[allow(dead_code)]
extern "C" fn b3_default_assert_fcn(condition: *const u8, file_name: *const u8, line_number: i32) -> i32 {
    unsafe {
        let cond_str = CStr::from_ptr(condition as *const i8).to_string_lossy();
        let file_str = CStr::from_ptr(file_name as *const i8).to_string_lossy();
        println!("BOX3D ASSERTION: {}, {}, line {}", cond_str, file_str, line_number);
    }
    1
}

#[allow(dead_code)]
extern "C" fn b3_default_log_fcn(message: *const u8) {
    unsafe {
        let msg_str = CStr::from_ptr(message as *const i8).to_string_lossy();
        println!("Box3D: {}", msg_str);
    }
}

/// Set custom allocator and free functions
pub fn b3_set_allocator(alloc_fcn: Option<extern "C" fn(usize, i32) -> *mut u8>,
                        free_fcn: Option<extern "C" fn(*mut u8, usize)>) {
    unsafe {
        B3_ALLOC_FCN = alloc_fcn;
        B3_FREE_FCN = free_fcn;
    }
}

/// Allocate aligned memory
pub fn b3_alloc(size: usize) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }

    // Update byte count atomically
    B3_BYTE_COUNT.fetch_add(size as i64);

    // Alignment must be a multiple of B3_ALIGNMENT (32 bytes)
    let aligned_size = ((size - 1) | (crate::B3_ALIGNMENT - 1)) + 1;

    // Check if custom allocator is set
    unsafe {
        if let Some(alloc_fn) = B3_ALLOC_FCN {
            let ptr = alloc_fn(aligned_size, crate::B3_ALIGNMENT as i32);
            // Assert not null and aligned (in debug build)
            assert!(!ptr.is_null(), "b3Alloc failed");
            assert!(ptr as usize % crate::B3_ALIGNMENT == 0, "Allocation not aligned");
            return ptr;
        }
    }

    // Use aligned_alloc to match C behavior
    let ptr = unsafe {
        libc::aligned_alloc(crate::B3_ALIGNMENT, aligned_size) as *mut u8
    };

    assert!(!ptr.is_null(), "allocation failed");
    assert!(ptr as usize % crate::B3_ALIGNMENT == 0, "Allocation not aligned");

    ptr
}

/// Free allocated memory
pub fn b3_free(mem: *mut u8, size: usize) {
    if mem.is_null() {
        return;
    }

    // Update byte count atomically
    B3_BYTE_COUNT.fetch_add(-(size as i64));

    // Check if custom free function is set
    unsafe {
        if let Some(free_fn) = B3_FREE_FCN {
            let aligned_size = if size > 0 {
                ((size - 1) | (crate::B3_ALIGNMENT - 1)) + 1
            } else {
                0
            };
            free_fn(mem, aligned_size);
        } else {
            libc::free(mem as *mut libc::c_void);
        }
    }
}

/// Allocate and copy (grow allocation)
pub fn b3_grow_alloc(old_mem: *mut u8, old_size: usize, new_size: usize) -> *mut u8 {
    assert!(new_size > old_size, "newSize must be > oldSize");
    let new_mem = b3_alloc(new_size);

    if old_size > 0 {
        unsafe {
            libc::memcpy(new_mem as *mut libc::c_void,
                        old_mem as *const libc::c_void,
                        old_size);
        }
        b3_free(old_mem, old_size);
    }

    new_mem
}

/// Allocate and copy, then zero the new portion
pub fn b3_grow_alloc_zeroed(old_mem: *mut u8, old_size: usize, new_size: usize) -> *mut u8 {
    let new_mem = b3_grow_alloc(old_mem, old_size, new_size);
    unsafe {
        libc::memset((new_mem as usize + old_size) as *mut libc::c_void,
                     0,
                     new_size - old_size);
    }
    new_mem
}

/// Allocate zeroed memory
pub fn b3_alloc_zero(size: usize) -> *mut u8 {
    let mem = b3_alloc(size);
    if !mem.is_null() {
        unsafe {
            libc::memset(mem as *mut libc::c_void, 0, size);
        }
    }
    mem
}

/// Get total allocated byte count
pub fn b3_get_byte_count() -> i64 {
    B3_BYTE_COUNT.load()
}

/// Set length units per meter
pub fn b3_set_length_units_per_meter(length_units: f32) {
    // Validate input
    assert!(b3_is_valid_float(length_units) && length_units > 0.0,
            "Invalid length units");
    unsafe {
        B3_LENGTH_UNITS_PER_METER = length_units;
    }
}

/// Get length units per meter
pub fn b3_get_length_units_per_meter() -> f32 {
    unsafe {
        B3_LENGTH_UNITS_PER_METER
    }
}

/// Get version information
#[repr(C)]
pub struct B3Version {
    pub major: i32,
    pub minor: i32,
    pub revision: i32,
}

pub fn b3_get_version() -> B3Version {
    B3Version {
        major: 0,
        minor: 2,
        revision: 0,
    }
}

/// Check if compiled with double precision
pub fn b3_is_double_precision() -> bool {
    false  // Single precision by default
}

/// Get max manifold points
pub fn b3_get_max_manifold_points() -> i32 {
    crate::B3_MAX_MANIFOLD_POINTS
}

/// String copy with size limit
pub fn b3_str_cpy(dst: *mut u8, size: usize, src: *const u8) {
    assert!(size > 0, "dst size must be > 0");

    if src.is_null() {
        unsafe {
            *dst = 0;
        }
        return;
    }

    unsafe {
        libc::strncpy(dst as *mut i8, src as *const i8, size - 1);
        *dst.add(size - 1) = 0;
    }
}

/// Hash function (simplified RapidHash)
pub fn b3_hash64_non_zero(bytes: &[u8]) -> u64 {
    // Simple hash function - can be replaced with RapidHash
    let mut hash = 5381u64;
    for &b in bytes {
        hash = ((hash << 5).wrapping_add(hash)).wrapping_add(b as u64);
    }
    if hash == 0 { 1 } else { hash }
}

/// Validate float
pub fn b3_is_valid_float(x: f32) -> bool {
    !x.is_nan() && !x.is_infinite()
}

/// Validate vector
pub fn b3_is_valid_vec3(x: f32, y: f32, z: f32) -> bool {
    b3_is_valid_float(x) && b3_is_valid_float(y) && b3_is_valid_float(z)
}

/// Validate quaternion
pub fn b3_is_valid_quat(x: f32, y: f32, z: f32, w: f32) -> bool {
    b3_is_valid_float(x) && b3_is_valid_float(y) && b3_is_valid_float(z) && b3_is_valid_float(w)
}
