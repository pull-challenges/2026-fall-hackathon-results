// Rust translation of c_src/src/test_args.c
// This program traces the argument parsing logic for the main synthesizer

use libc;
use std::ffi::CStr;

fn main() {
    unsafe {
        let args: Vec<String> = std::env::args().collect();
        let mut a: i32 = 0;
        let mut x: i32 = 0;
        let h: i32 = 44100;
        let mut v = "sound.wav".to_string();

        println!("Initial: a={}, X={}, v={}", a, x, v);

        let cstring_args: Vec<std::ffi::CString> = args.iter().skip(1)
            .map(|s| std::ffi::CString::new(s.clone()).unwrap())
            .collect();

        for arg_cstring in &cstring_args {
            let arg_ptr = arg_cstring.as_ptr() as *const i8;

            println!("Before strtol: a={}", a);

            let mut end_ptr: *mut i8 = std::ptr::null_mut();
            a = libc::strtol(arg_ptr, &mut end_ptr, 0) as i32;
            let b = end_ptr as *const i8;

            let b_char = if *b == 0 { 'N' } else { *b as u8 as char };
            let is_null = (*b == 0) as i32;

            println!(
                "After strtol: *A={}, a={}, *B='{}' (is_null={})",
                CStr::from_ptr(arg_ptr).to_string_lossy(),
                a,
                b_char,
                is_null
            );

            // Simulate the ternary increment: a=a&&!*B?X?(srand(a),0):(X=a*H):(v=*A,0)
            if a != 0 && *b == 0 {
                if x != 0 {
                    libc::srand(a as u32);
                    a = 0;
                } else {
                    x = a * h;
                    a = a * h;
                }
            } else {
                v = CStr::from_ptr(arg_ptr).to_string_lossy().to_string();
                a = 0;
            }
        }

        println!("Final: a={}, X={}, v={}", a, x, v);
    }
}
