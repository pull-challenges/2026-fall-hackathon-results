// SPDX-FileCopyrightText: 2026 Erin Catto
// SPDX-License-Identifier: MIT

#![allow(non_snake_case)]

use std::ffi::c_int;
use std::mem;

// Import the library
use tmpsnimecvv::*;

fn main() {
    // Allocate 10 integers
    let list_of_ten_integers = unsafe {
        b3Alloc((mem::size_of::<c_int>() * 10) as usize) as *mut c_int
    };
    println!(
        "(list of 10) pointer at: {:p}",
        list_of_ten_integers
    );

    // Allocate 5 integers (first batch)
    let list_of_5_integers = unsafe {
        b3Alloc((mem::size_of::<c_int>() * 5) as usize) as *mut c_int
    };
    println!(
        "(list of 5) pointer at: {:p}",
        list_of_5_integers
    );

    // Allocate 5 integers (second batch)
    let list_of_5_integers_prime = unsafe {
        b3Alloc((mem::size_of::<c_int>() * 5) as usize) as *mut c_int
    };
    println!(
        "(list of 5') pointer at: {:p}",
        list_of_5_integers_prime
    );

    // Print delta between first two allocations
    let delta1 = (list_of_5_integers as *mut u8 as usize) as isize
        - (list_of_ten_integers as *mut u8 as usize) as isize;
    println!("Delta (5 - 10): {} bytes", delta1);

    // Print delta between second and first 5-int allocation
    let delta2 = (list_of_5_integers_prime as *mut u8 as usize) as isize
        - (list_of_5_integers as *mut u8 as usize) as isize;
    println!("Delta (5' - 5): {} bytes", delta2);

    // Free the first allocation
    unsafe {
        b3Free(
            list_of_ten_integers as *mut std::ffi::c_void,
            (mem::size_of::<c_int>() * 10) as usize,
        );
    }

    // Allocate 5 integers again (should reuse freed space)
    let list_of_5_integers_first = unsafe {
        b3Alloc((mem::size_of::<c_int>() * 5) as usize) as *mut c_int
    };
    println!(
        "(list of new 5) pointer at: {:p}",
        list_of_5_integers_first
    );

    // Print delta between new allocation and old 5-int allocation
    let delta3 = (list_of_5_integers_first as *mut u8 as usize)
        as isize - (list_of_5_integers as *mut u8 as usize) as isize;
    println!("Delta (new 5 - old 5): {} bytes", delta3);

    // Print delta between new allocation and old prime allocation
    let delta4 = (list_of_5_integers_first as *mut u8 as usize)
        as isize - (list_of_5_integers_prime as *mut u8 as usize) as isize;
    println!("Delta (new 5 - old 5'): {} bytes", delta4);

    // Free all remaining allocations
    unsafe {
        b3Free(
            list_of_5_integers as *mut std::ffi::c_void,
            (mem::size_of::<c_int>() * 5) as usize,
        );
        b3Free(
            list_of_5_integers_prime as *mut std::ffi::c_void,
            (mem::size_of::<c_int>() * 5) as usize,
        );
        b3Free(
            list_of_5_integers_first as *mut std::ffi::c_void,
            (mem::size_of::<c_int>() * 5) as usize,
        );
    }
}
