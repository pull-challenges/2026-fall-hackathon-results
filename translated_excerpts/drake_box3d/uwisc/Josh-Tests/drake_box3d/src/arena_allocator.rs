// SPDX-License-Identifier: MIT
// Stack and arena allocator implementations

use crate::core::{b3_alloc, b3_free};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct B3StackEntry {
    pub data: *mut u8,
    pub name: *const u8,
    pub size: i32,
    pub used_malloc: bool,
}

#[repr(C)]
pub struct B3Stack {
    pub memory: *mut u8,
    pub capacity: i32,
    pub index: i32,
    pub allocation: i32,
    pub max_allocation: i32,
    pub entries: [B3StackEntry; crate::B3_MAX_STACK_ENTRIES as usize],
    pub entry_count: i32,
}

#[repr(C)]
pub struct B3OverflowBlock {
    pub data: *mut u8,
    pub size: i32,
}

#[repr(C)]
pub struct B3ArenaSharedState {
    pub overflows: Vec<B3OverflowBlock>,
    pub max_index: i32,
    pub overflow_bytes: i32,
    pub peak_demand: i32,
}

#[repr(C)]
pub struct B3Arena {
    pub memory: *mut u8,
    pub capacity: i32,
    pub index: i32,
    pub shared: *mut B3ArenaSharedState,
}

/// Create a stack allocator with given capacity
pub fn b3_create_stack(capacity: i32) -> B3Stack {
    assert!(capacity >= 0, "capacity must be >= 0");

    let memory = if capacity > 0 {
        b3_alloc(capacity as usize)
    } else {
        std::ptr::null_mut()
    };

    let entries = [B3StackEntry {
        data: std::ptr::null_mut(),
        name: std::ptr::null(),
        size: 0,
        used_malloc: false,
    }; crate::B3_MAX_STACK_ENTRIES as usize];

    B3Stack {
        memory,
        capacity,
        index: 0,
        allocation: 0,
        max_allocation: 0,
        entries,
        entry_count: 0,
    }
}

/// Destroy a stack allocator
pub fn b3_destroy_stack(stack: &mut B3Stack) {
    if !stack.memory.is_null() {
        b3_free(stack.memory, stack.capacity as usize);
        stack.memory = std::ptr::null_mut();
    }
}

/// Allocate from stack
pub fn b3_stack_alloc(stack: &mut B3Stack, size: i32, name: *const u8) -> *mut u8 {
    if stack.entry_count >= crate::B3_MAX_STACK_ENTRIES {
        assert!(false, "Stack entry count exceeded");
        return std::ptr::null_mut();
    }

    // Align size to B3_ALIGNMENT
    let aligned_size = (((size - 1) | (crate::B3_ALIGNMENT as i32 - 1)) + 1) as i32;

    let (data, used_malloc) = if stack.index + aligned_size > stack.capacity {
        // Fallback to heap
        (b3_alloc(aligned_size as usize), true)
    } else {
        // Use stack memory
        unsafe {
            (stack.memory.add(stack.index as usize), false)
        }
    };

    if used_malloc {
        assert!(data as usize % crate::B3_ALIGNMENT == 0, "Heap allocation not aligned");
    } else {
        // Update stack index
        stack.index += aligned_size;
        assert!(data as usize % crate::B3_ALIGNMENT == 0, "Stack allocation not aligned");
    }

    let entry = B3StackEntry {
        data,
        name,
        size: aligned_size,
        used_malloc,
    };

    stack.entries[stack.entry_count as usize] = entry;
    stack.entry_count += 1;

    // Update allocation trackers
    stack.allocation += aligned_size;
    if stack.allocation > stack.max_allocation {
        stack.max_allocation = stack.allocation;
    }

    data
}

/// Free from stack (must be LIFO order)
pub fn b3_stack_free(stack: &mut B3Stack, mem: *mut u8) {
    assert!(stack.entry_count > 0, "Stack is empty");

    let entry_idx = (stack.entry_count - 1) as usize;
    let entry = &stack.entries[entry_idx];

    assert!(mem == entry.data, "Stack free not in LIFO order");

    if entry.used_malloc {
        b3_free(mem, entry.size as usize);
    } else {
        stack.index -= entry.size;
    }

    stack.allocation -= entry.size;
    stack.entry_count -= 1;
}

/// Grow stack if needed
pub fn b3_grow_stack(stack: &mut B3Stack) {
    assert!(stack.allocation == 0, "Stack is not idle");

    if stack.max_allocation > stack.capacity {
        b3_free(stack.memory, stack.capacity as usize);

        let new_capacity = stack.max_allocation + stack.max_allocation / 2;
        stack.memory = b3_alloc(new_capacity as usize);
        stack.capacity = new_capacity;
    }
}

/// Get stack capacity
pub fn b3_get_stack_capacity(stack: &B3Stack) -> i32 {
    stack.capacity
}

/// Get current stack allocation
pub fn b3_get_stack_allocation(stack: &B3Stack) -> i32 {
    stack.allocation
}

/// Get max stack allocation (high water mark)
pub fn b3_get_max_stack_allocation(stack: &B3Stack) -> i32 {
    stack.max_allocation
}

/// Create an arena allocator
pub fn b3_create_arena(capacity: i32) -> B3Arena {
    let c = if capacity > 8 { capacity } else { 8 };

    let shared = Box::into_raw(Box::new(B3ArenaSharedState {
        overflows: Vec::new(),
        max_index: 0,
        overflow_bytes: 0,
        peak_demand: 0,
    }));

    let memory = b3_alloc(c as usize);

    B3Arena {
        memory,
        capacity: c,
        index: 0,
        shared,
    }
}

/// Destroy arena allocator
pub fn b3_destroy_arena(arena: &mut B3Arena) {
    if !arena.shared.is_null() {
        let shared = unsafe { Box::from_raw(arena.shared) };

        for block in &shared.overflows {
            b3_free(block.data, block.size as usize);
        }
    }

    if !arena.memory.is_null() {
        b3_free(arena.memory, arena.capacity as usize);
    }

    *arena = B3Arena {
        memory: std::ptr::null_mut(),
        capacity: 0,
        index: 0,
        shared: std::ptr::null_mut(),
    };
}

/// Allocate from arena overflow
pub fn b3_arena_overflow_alloc(arena: &mut B3Arena, size: i32) -> *mut u8 {
    let data = b3_alloc(size as usize);

    unsafe {
        if !arena.shared.is_null() {
            (*arena.shared).overflows.push(B3OverflowBlock { data, size });
            (*arena.shared).overflow_bytes += size;
        }
    }

    data
}

/// Synchronize arena (reset for next step)
pub fn b3_arena_sync(arena: &mut B3Arena) {
    unsafe {
        if !arena.shared.is_null() {
            let shared = &mut *arena.shared;

            // Free all overflow blocks
            for block in &shared.overflows {
                b3_free(block.data, block.size as usize);
            }
            shared.overflows.clear();

            // Calculate peak demand
            let demand = shared.max_index + shared.overflow_bytes;
            if demand > shared.peak_demand {
                shared.peak_demand = demand;
            }

            // Grow if needed
            if demand > arena.capacity {
                b3_free(arena.memory, arena.capacity as usize);
                arena.capacity = demand + demand / 2;
                arena.memory = b3_alloc(arena.capacity as usize);
            }

            // Reset for next step
            arena.index = 0;
            shared.max_index = 0;
            shared.overflow_bytes = 0;
        }
    }
}

/// Bump allocate from arena (inline function)
pub fn b3_bump(arena: &mut B3Arena, size: i32) -> *mut u8 {
    if size == 0 {
        return std::ptr::null_mut();
    }

    // Align index to B3_ARENA_ALIGNMENT
    let aligned = (arena.index + (crate::B3_ARENA_ALIGNMENT - 1)) & !(crate::B3_ARENA_ALIGNMENT - 1);

    if aligned + size > arena.capacity {
        return b3_arena_overflow_alloc(arena, size);
    }

    unsafe {
        arena.index = aligned + size;
        if !arena.shared.is_null() && arena.index > (*arena.shared).max_index {
            (*arena.shared).max_index = arena.index;
        }
        arena.memory.add(aligned as usize)
    }
}
