// SPDX-License-Identifier: MIT
// Main entry point - translate from main.c

use _drake_box3d::core::{b3_alloc, b3_free};

fn main() {
    // Allocate 10 integers
    let list_of_ten_integers = b3_alloc(std::mem::size_of::<i32>() * 10);
    println!("(list of 10) pointer at: {:p}", list_of_ten_integers);

    // Allocate 5 integers (twice)
    let list_of_5_integers = b3_alloc(std::mem::size_of::<i32>() * 5);
    let list_of_5_integers_prime = b3_alloc(std::mem::size_of::<i32>() * 5);
    println!("(list of 5) pointer at: {:p}", list_of_5_integers);
    println!("(list of 5') pointer at: {:p}", list_of_5_integers_prime);

    // Calculate and print deltas (using pointer-to-address arithmetic matching C)
    let delta1 = (list_of_5_integers as usize).wrapping_sub(list_of_ten_integers as usize) as isize;
    println!("Delta (5 - 10): {} bytes", delta1);

    let delta2 = (list_of_5_integers_prime as usize).wrapping_sub(list_of_5_integers as usize) as isize;
    println!("Delta (5' - 5): {} bytes", delta2);

    // Free first allocation
    b3_free(list_of_ten_integers, std::mem::size_of::<i32>() * 10);

    // Allocate new 5-integer block
    let list_of_5_integers_first = b3_alloc(std::mem::size_of::<i32>() * 5);
    println!("(list of new 5) pointer at: {:p}", list_of_5_integers_first);

    // Print new deltas
    let delta3 = (list_of_5_integers_first as usize).wrapping_sub(list_of_5_integers as usize) as isize;
    println!("Delta (new 5 - old 5): {} bytes", delta3);

    let delta4 = (list_of_5_integers_first as usize).wrapping_sub(list_of_5_integers_prime as usize) as isize;
    println!("Delta (new 5 - old 5'): {} bytes", delta4);

    // Free all remaining allocations
    b3_free(list_of_5_integers, std::mem::size_of::<i32>() * 5);
    b3_free(list_of_5_integers_prime, std::mem::size_of::<i32>() * 5);
    b3_free(list_of_5_integers_first, std::mem::size_of::<i32>() * 5);
}
