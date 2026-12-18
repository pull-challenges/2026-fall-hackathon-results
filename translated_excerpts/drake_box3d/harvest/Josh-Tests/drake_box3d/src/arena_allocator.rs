// SPDX-FileCopyrightText: 2025 Erin Catto
// SPDX-License-Identifier: MIT

use std::ffi::c_char;
use std::ffi::c_int;
use std::mem;
use std::ptr;

use crate::core::{b3Alloc, b3Free, b3GrowAlloc, align_size, B3_ARENA_ALIGNMENT};

pub const B3_MAX_STACK_ENTRIES: usize = 32;

// ============================================================================
// STACK ALLOCATOR
// ============================================================================

#[repr(C)]
#[derive(Copy, Clone)]
pub struct b3StackEntry {
    pub data: *mut c_char,
    pub name: *const c_char,
    pub size: c_int,
    pub usedMalloc: bool,
}

#[repr(C)]
pub struct b3Stack {
    pub memory: *mut c_char,
    pub capacity: c_int,
    pub index: c_int,
    pub allocation: c_int,
    pub maxAllocation: c_int,
    pub entries: [b3StackEntry; B3_MAX_STACK_ENTRIES],
    pub entryCount: c_int,
}

impl b3Stack {
    pub unsafe fn new() -> Self {
        b3Stack {
            memory: ptr::null_mut(),
            capacity: 0,
            index: 0,
            allocation: 0,
            maxAllocation: 0,
            entries: mem::zeroed(),
            entryCount: 0,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn b3CreateStack(capacity: c_int) -> b3Stack {
    let mut stack = b3Stack::new();
    stack.capacity = capacity;
    if capacity > 0 {
        stack.memory = b3Alloc(capacity as usize) as *mut c_char;
    }
    stack
}

#[no_mangle]
pub unsafe extern "C" fn b3DestroyStack(stack: *mut b3Stack) {
    if !stack.is_null() {
        let s = &mut *stack;
        if !s.memory.is_null() && s.capacity > 0 {
            b3Free(s.memory as *mut std::ffi::c_void, s.capacity as usize);
            s.memory = ptr::null_mut();
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn b3StackAlloc(stack: *mut b3Stack, size: c_int, name: *const c_char) -> *mut std::ffi::c_void {
    let s = &mut *stack;

    if s.entryCount as usize >= B3_MAX_STACK_ENTRIES {
        return ptr::null_mut();
    }

    let aligned_size = align_size(size as usize) as c_int;

    let mut entry = b3StackEntry {
        data: ptr::null_mut(),
        name,
        size: aligned_size,
        usedMalloc: false,
    };

    if s.index + aligned_size > s.capacity {
        // Fall back to heap
        entry.data = b3Alloc(aligned_size as usize) as *mut c_char;
        entry.usedMalloc = true;
    } else {
        entry.data = s.memory.add(s.index as usize);
        entry.usedMalloc = false;
        s.index += aligned_size;
    }

    s.allocation += aligned_size;
    if s.allocation > s.maxAllocation {
        s.maxAllocation = s.allocation;
    }

    let result = entry.data as *mut std::ffi::c_void;
    s.entries[s.entryCount as usize] = entry;
    s.entryCount += 1;

    result
}

#[no_mangle]
pub unsafe extern "C" fn b3StackFree(stack: *mut b3Stack, mem: *mut std::ffi::c_void) {
    let s = &mut *stack;

    if s.entryCount == 0 {
        return;
    }

    let entry_idx = (s.entryCount - 1) as usize;
    let entry = &s.entries[entry_idx];

    if entry.usedMalloc {
        b3Free(mem, entry.size as usize);
    } else {
        s.index -= entry.size;
    }

    s.allocation -= entry.size;
    s.entryCount -= 1;
}

#[no_mangle]
pub unsafe extern "C" fn b3GrowStack(stack: *mut b3Stack) {
    let s = &mut *stack;

    if s.maxAllocation > s.capacity {
        b3Free(s.memory as *mut std::ffi::c_void, s.capacity as usize);
        s.capacity = s.maxAllocation + s.maxAllocation / 2;
        s.memory = b3Alloc(s.capacity as usize) as *mut c_char;
    }
}

#[no_mangle]
pub unsafe extern "C" fn b3GetStackCapacity(stack: *mut b3Stack) -> c_int {
    (*stack).capacity
}

#[no_mangle]
pub unsafe extern "C" fn b3GetStackAllocation(stack: *mut b3Stack) -> c_int {
    (*stack).allocation
}

#[no_mangle]
pub unsafe extern "C" fn b3GetMaxStackAllocation(stack: *mut b3Stack) -> c_int {
    (*stack).maxAllocation
}

// ============================================================================
// ARENA ALLOCATOR
// ============================================================================

#[repr(C)]
pub struct b3OverflowBlock {
    pub data: *mut c_char,
    pub size: c_int,
}

/// Dynamic array of overflow blocks
#[repr(C)]
pub struct b3Array_OverflowBlock {
    pub data: *mut b3OverflowBlock,
    pub count: c_int,
    pub capacity: c_int,
}

impl b3Array_OverflowBlock {
    fn new() -> Self {
        b3Array_OverflowBlock {
            data: ptr::null_mut(),
            count: 0,
            capacity: 0,
        }
    }

    unsafe fn push(&mut self, block: b3OverflowBlock) {
        if self.count >= self.capacity {
            let old_cap = self.capacity;
            let new_cap = if self.capacity == 0 { 8 } else { self.capacity * 2 };
            let old_size = (old_cap as usize) * mem::size_of::<b3OverflowBlock>();
            let new_size = (new_cap as usize) * mem::size_of::<b3OverflowBlock>();

            if old_size > 0 {
                self.data = b3GrowAlloc(self.data as *mut std::ffi::c_void, old_size as c_int, new_size as c_int) as *mut b3OverflowBlock;
            } else {
                self.data = b3Alloc(new_size) as *mut b3OverflowBlock;
            }
            self.capacity = new_cap;
        }

        *self.data.add(self.count as usize) = block;
        self.count += 1;
    }

    unsafe fn clear(&mut self) {
        self.count = 0;
    }

    unsafe fn destroy(&mut self) {
        if !self.data.is_null() && self.capacity > 0 {
            b3Free(
                self.data as *mut std::ffi::c_void,
                (self.capacity as usize) * mem::size_of::<b3OverflowBlock>(),
            );
            self.data = ptr::null_mut();
            self.count = 0;
            self.capacity = 0;
        }
    }
}

#[repr(C)]
pub struct b3ArenaSharedState {
    pub overflows: b3Array_OverflowBlock,
    pub maxIndex: c_int,
    pub overflowBytes: c_int,
    pub peakDemand: c_int,
}

impl b3ArenaSharedState {
    unsafe fn new() -> Self {
        b3ArenaSharedState {
            overflows: b3Array_OverflowBlock::new(),
            maxIndex: 0,
            overflowBytes: 0,
            peakDemand: 0,
        }
    }
}

#[repr(C)]
pub struct b3Arena {
    pub memory: *mut c_char,
    pub capacity: c_int,
    pub index: c_int,
    pub shared: *mut b3ArenaSharedState,
}

#[no_mangle]
pub unsafe extern "C" fn b3CreateArena(capacity: c_int) -> b3Arena {
    let c = if capacity > 8 { capacity } else { 8 };
    let shared = b3Alloc(mem::size_of::<b3ArenaSharedState>()) as *mut b3ArenaSharedState;

    if !shared.is_null() {
        *shared = b3ArenaSharedState::new();
    }

    b3Arena {
        memory: b3Alloc(c as usize) as *mut c_char,
        capacity: c,
        index: 0,
        shared,
    }
}

#[no_mangle]
pub unsafe extern "C" fn b3DestroyArena(arena: *mut b3Arena) {
    if arena.is_null() {
        return;
    }

    let a = &mut *arena;
    let shared = a.shared;

    if !shared.is_null() {
        let s = &mut *shared;
        // Free all overflow blocks
        for i in 0..s.overflows.count {
            let block = &*s.overflows.data.add(i as usize);
            b3Free(block.data as *mut std::ffi::c_void, block.size as usize);
        }
        s.overflows.destroy();
        b3Free(shared as *mut std::ffi::c_void, mem::size_of::<b3ArenaSharedState>());
    }

    if !a.memory.is_null() && a.capacity > 0 {
        b3Free(a.memory as *mut std::ffi::c_void, a.capacity as usize);
    }

    *a = mem::zeroed();
}

#[no_mangle]
pub unsafe extern "C" fn b3ArenaOverflowAlloc(arena: *mut b3Arena, size: c_int) -> *mut std::ffi::c_void {
    let a = &mut *arena;
    let shared = &mut *a.shared;

    let data = b3Alloc(size as usize) as *mut c_char;
    let block = b3OverflowBlock {
        data,
        size,
    };
    shared.overflows.push(block);
    shared.overflowBytes += size;

    data as *mut std::ffi::c_void
}

#[no_mangle]
pub unsafe extern "C" fn b3ArenaSync(arena: *mut b3Arena) {
    let a = &mut *arena;
    let shared = &mut *a.shared;

    // Free all overflow blocks
    for i in 0..shared.overflows.count {
        let block = &*shared.overflows.data.add(i as usize);
        b3Free(block.data as *mut std::ffi::c_void, block.size as usize);
    }
    shared.overflows.clear();

    let demand = shared.maxIndex + shared.overflowBytes;
    if demand > shared.peakDemand {
        shared.peakDemand = demand;
    }

    if demand > a.capacity {
        b3Free(a.memory as *mut std::ffi::c_void, a.capacity as usize);
        let newCapacity = demand + demand / 2;
        a.memory = b3Alloc(newCapacity as usize) as *mut c_char;
        a.capacity = newCapacity;
    }

    a.index = 0;
    shared.maxIndex = 0;
    shared.overflowBytes = 0;
}

/// Inline helper for arena bumping allocation
#[no_mangle]
pub unsafe extern "C" fn b3Bump(arena: *mut b3Arena, size: c_int) -> *mut std::ffi::c_void {
    if size == 0 {
        return ptr::null_mut();
    }

    let a = &mut *arena;
    let shared = &mut *a.shared;

    // Align to B3_ARENA_ALIGNMENT (16 bytes)
    let aligned = ((a.index + (B3_ARENA_ALIGNMENT as c_int - 1)) as usize & !(B3_ARENA_ALIGNMENT - 1)) as c_int;

    if aligned + size > a.capacity {
        return b3ArenaOverflowAlloc(arena, size);
    }

    a.index = aligned + size;
    if a.index > shared.maxIndex {
        shared.maxIndex = a.index;
    }

    a.memory.add(aligned as usize) as *mut std::ffi::c_void
}
