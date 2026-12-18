use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    unsafe {
        const H: i32 = 44100;
        const P: usize = 13;
        
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32;
        libc::srand(seed);

        let args: Vec<String> = std::env::args().collect();
        let mut X: i32 = 0;

        let cstring_args: Vec<std::ffi::CString> = args.iter().skip(1)
            .map(|s| std::ffi::CString::new(s.clone()).unwrap())
            .collect();

        for arg_cstring in &cstring_args {
            let arg_ptr = arg_cstring.as_ptr() as *const i8;
            let mut end_ptr: *mut i8 = std::ptr::null_mut();
            let a = libc::strtol(arg_ptr, &mut end_ptr, 0) as i32;
            let b = end_ptr as *const i8;

            if a != 0 && unsafe { *b == 0 } {
                if X != 0 {
                    libc::srand(a as u32);
                } else {
                    X = a * H;
                }
            }
        }

        if X == 0 {
            X = H * 300;
        }

        println!("X = {}", X);
        println!("X in hex = 0x{:x}", X);
        println!("Expected samples = {}", X);
        println!("Expected file size = {}", X * 4 + 44);
    }
}
