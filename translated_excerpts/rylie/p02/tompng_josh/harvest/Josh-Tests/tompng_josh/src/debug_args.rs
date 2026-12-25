// Rust translation of c_src/src/debug_args.c
// This program traces the argument parsing logic with detailed debug output

use libc;
use std::ffi::CStr;

fn main() {
    unsafe {
        let args: Vec<String> = std::env::args().collect();
        let mut a: i32 = 0;
        let mut x: i32 = 0;
        let h: i32 = 44100;
        let mut v = "sound.wav".to_string();

        // Print first 4 arguments
        print!("Args: ");
        for i in 0..4 {
            if i < args.len() {
                print!("{} ", args[i]);
            }
        }
        println!();

        libc::srand(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32);

        let cstring_args: Vec<std::ffi::CString> = args.iter().skip(1)
            .map(|s| std::ffi::CString::new(s.clone()).unwrap())
            .collect();

        for arg_cstring in &cstring_args {
            let arg_ptr = arg_cstring.as_ptr() as *const i8;

            // Body: a=strtol(*A,&B,0)
            println!("Body: strtol({}) = ", CStr::from_ptr(arg_ptr).to_string_lossy());

            let mut end_ptr: *mut i8 = std::ptr::null_mut();
            a = libc::strtol(arg_ptr, &mut end_ptr, 0) as i32;
            let b = end_ptr as *const i8;

            let b_char = if *b == 0 { 'N' } else { *b as u8 as char };
            println!("{}, B->'{}'", a, b_char);

            println!("Increment: a={}, *B='{}', X={}", a, b_char, x);

            // Increment: a=a&&!*B?X?(srand(a),0):(X=a*H):(v=*A,0)
            if a != 0 && *b == 0 {
                if x != 0 {
                    println!("  -> srand({}), a=0", a);
                    libc::srand(a as u32);
                    a = 0;
                } else {
                    let new_x = a * h;
                    println!("  -> X={}*{}={}, a={}", a, h, new_x, new_x);
                    x = new_x;
                    a = new_x;
                }
            } else {
                let arg_str = CStr::from_ptr(arg_ptr).to_string_lossy();
                println!("  -> v={}, a=0", arg_str);
                v = arg_str.to_string();
                a = 0;
            }

            println!("After increment: a={}\n", a);
        }

        println!("Final: a={}, X={}, v={}", a, x, v);
    }
}
