// Rust translation of c_src/src/test_rand.c
// This program generates 20 random numbers with seed 100

use libc;

fn main() {
    unsafe {
        libc::srand(100);
        for _i in 0..20 {
            println!("{}", libc::rand());
        }
    }
}
