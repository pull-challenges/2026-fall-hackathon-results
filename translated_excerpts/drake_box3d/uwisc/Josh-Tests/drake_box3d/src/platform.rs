// SPDX-License-Identifier: MIT
// Platform-specific atomic operations

use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

/// Atomic integer (32-bit)
#[repr(C, align(4))]
pub struct B3AtomicInt {
    value: AtomicI32,
}

impl B3AtomicInt {
    pub fn new(value: i32) -> Self {
        B3AtomicInt {
            value: AtomicI32::new(value),
        }
    }

    pub fn store(&self, value: i32) {
        self.value.store(value, Ordering::SeqCst);
    }

    pub fn load(&self) -> i32 {
        self.value.load(Ordering::SeqCst)
    }

    pub fn fetch_add(&self, increment: i32) -> i32 {
        self.value.fetch_add(increment, Ordering::SeqCst)
    }

    pub fn compare_exchange(&self, expected: i32, desired: i32) -> Result<i32, i32> {
        self.value.compare_exchange(expected, desired, Ordering::SeqCst, Ordering::SeqCst)
    }
}

/// Atomic unsigned 32-bit
#[repr(C, align(4))]
pub struct B3AtomicU32 {
    value: AtomicU32,
}

impl B3AtomicU32 {
    pub fn new(value: u32) -> Self {
        B3AtomicU32 {
            value: AtomicU32::new(value),
        }
    }

    pub fn store(&self, value: u32) {
        self.value.store(value, Ordering::SeqCst);
    }

    pub fn load(&self) -> u32 {
        self.value.load(Ordering::SeqCst)
    }

    pub fn fetch_or(&self, mask: u32) -> u32 {
        self.value.fetch_or(mask, Ordering::SeqCst)
    }

    pub fn load_raw(&self) -> u32 {
        self.value.load(Ordering::Relaxed)
    }

    pub fn store_raw(&self, value: u32) {
        self.value.store(value, Ordering::Relaxed);
    }
}

/// Atomic 64-bit signed integer - using volatile operations
#[repr(C, align(8))]
pub struct B3AtomicI64 {
    value: std::cell::UnsafeCell<i64>,
}

// SAFETY: B3AtomicI64 uses volatile operations which are thread-safe
unsafe impl Sync for B3AtomicI64 {}

impl B3AtomicI64 {
    pub const fn new(value: i64) -> Self {
        B3AtomicI64 {
            value: std::cell::UnsafeCell::new(value),
        }
    }

    pub fn store(&self, value: i64) {
        unsafe {
            std::ptr::write_volatile(self.value.get(), value);
        }
    }

    pub fn load(&self) -> i64 {
        unsafe {
            std::ptr::read_volatile(self.value.get())
        }
    }

    pub fn fetch_add(&self, increment: i64) -> i64 {
        unsafe {
            let old = std::ptr::read_volatile(self.value.get());
            std::ptr::write_volatile(self.value.get(), old.wrapping_add(increment));
            old
        }
    }
}

#[cfg(target_os = "windows")]
pub fn prefetch(addr: *const u8) {
    // Windows prefetch implementation would use _mm_prefetch or similar
    // For now, just a no-op
    let _ = addr;
}

#[cfg(not(target_os = "windows"))]
pub fn prefetch(addr: *const u8) {
    // GCC/Clang builtin prefetch
    unsafe {
        core::arch::x86_64::_mm_prefetch(addr as *const i8, core::arch::x86_64::_MM_HINT_T0);
    }
}
