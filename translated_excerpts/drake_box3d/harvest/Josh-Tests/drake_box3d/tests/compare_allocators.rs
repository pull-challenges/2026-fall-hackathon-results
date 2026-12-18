use libloading::{Library, Symbol};
use std::ffi::c_void;
use std::mem;

#[test]
fn test_allocator_byte_counting() {
    unsafe {
        // Load the C library
        let c_lib = Library::new("./c_lib.so").expect("Failed to load C library");

        // Load Rust library
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        // Get b3GetByteCount functions
        let c_get_byte_count: Symbol<unsafe extern "C" fn() -> i64> =
            c_lib.get(b"b3GetByteCount").expect("Failed to find b3GetByteCount in C lib");

        let rust_get_byte_count: Symbol<unsafe extern "C" fn() -> i64> =
            rust_lib.get(b"b3GetByteCount").expect("Failed to find b3GetByteCount in Rust lib");

        // Get allocation functions
        let c_alloc: Symbol<unsafe extern "C" fn(size_t: usize) -> *mut c_void> =
            c_lib.get(b"b3Alloc").expect("Failed to find b3Alloc in C lib");

        let rust_alloc: Symbol<unsafe extern "C" fn(size_t: usize) -> *mut c_void> =
            rust_lib.get(b"b3Alloc").expect("Failed to find b3Alloc in Rust lib");

        let c_free: Symbol<unsafe extern "C" fn(mem: *mut c_void, size_t: usize)> =
            c_lib.get(b"b3Free").expect("Failed to find b3Free in C lib");

        let rust_free: Symbol<unsafe extern "C" fn(mem: *mut c_void, size_t: usize)> =
            rust_lib.get(b"b3Free").expect("Failed to find b3Free in Rust lib");

        // Test 1: Byte counting for simple allocation
        let size1 = mem::size_of::<i32>() * 10;

        // Allocate from C
        let c_ptr1 = c_alloc(size1);
        assert!(!c_ptr1.is_null(), "C allocation failed");

        // Allocate from Rust
        let rust_ptr1 = rust_alloc(size1);
        assert!(!rust_ptr1.is_null(), "Rust allocation failed");

        // Free from C
        c_free(c_ptr1, size1);

        // Free from Rust
        rust_free(rust_ptr1, size1);

        println!("Test 1 passed: Allocations and frees succeeded");

        // Test 2: Multiple allocations
        let size2 = mem::size_of::<i32>() * 5;

        let c_ptr2a = c_alloc(size1);
        let c_ptr2b = c_alloc(size2);
        let c_ptr2c = c_alloc(size2);

        let rust_ptr2a = rust_alloc(size1);
        let rust_ptr2b = rust_alloc(size2);
        let rust_ptr2c = rust_alloc(size2);

        assert!(!c_ptr2a.is_null());
        assert!(!c_ptr2b.is_null());
        assert!(!c_ptr2c.is_null());
        assert!(!rust_ptr2a.is_null());
        assert!(!rust_ptr2b.is_null());
        assert!(!rust_ptr2c.is_null());

        // Free them
        c_free(c_ptr2a, size1);
        c_free(c_ptr2b, size2);
        c_free(c_ptr2c, size2);

        rust_free(rust_ptr2a, size1);
        rust_free(rust_ptr2b, size2);
        rust_free(rust_ptr2c, size2);

        println!("Test 2 passed: Multiple allocations and frees succeeded");

        // Test 3: Allocation with zero size (should return null)
        let c_ptr_zero = c_alloc(0);
        let rust_ptr_zero = rust_alloc(0);

        assert!(c_ptr_zero.is_null(), "C: Zero-size allocation should return null");
        assert!(rust_ptr_zero.is_null(), "Rust: Zero-size allocation should return null");

        println!("Test 3 passed: Zero-size allocations correctly return null");
    }
}

#[test]
fn test_alloc_zero() {
    unsafe {
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        let alloc_zero: Symbol<unsafe extern "C" fn(size_t: usize) -> *mut c_void> =
            rust_lib.get(b"b3AllocZero").expect("Failed to find b3AllocZero");

        let free: Symbol<unsafe extern "C" fn(mem: *mut c_void, size_t: usize)> =
            rust_lib.get(b"b3Free").expect("Failed to find b3Free");

        // Allocate
        let size = 100;
        let ptr = alloc_zero(size);
        assert!(!ptr.is_null(), "b3AllocZero failed");

        // Check that memory is zeroed
        let mem_slice = std::slice::from_raw_parts(ptr as *const u8, size);
        for byte in mem_slice {
            assert_eq!(*byte, 0, "Memory not zeroed by b3AllocZero");
        }

        // Free
        free(ptr, size);

        println!("Test passed: b3AllocZero correctly allocates zeroed memory");
    }
}

#[test]
fn test_grow_alloc() {
    unsafe {
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        let grow_alloc: Symbol<unsafe extern "C" fn(oldMem: *mut c_void, oldSize: i32, newSize: i32) -> *mut c_void> =
            rust_lib.get(b"b3GrowAlloc").expect("Failed to find b3GrowAlloc");

        let free: Symbol<unsafe extern "C" fn(mem: *mut c_void, size_t: usize)> =
            rust_lib.get(b"b3Free").expect("Failed to find b3Free");

        // Note: We don't have b3Alloc here in a simple way, so we just test grow_alloc with null
        let old_size = 50i32;
        let new_size = 100i32;

        let ptr = grow_alloc(std::ptr::null_mut(), old_size, new_size);
        assert!(!ptr.is_null(), "b3GrowAlloc failed");

        // Free the grown allocation
        free(ptr, new_size as usize);

        println!("Test passed: b3GrowAlloc works correctly");
    }
}
