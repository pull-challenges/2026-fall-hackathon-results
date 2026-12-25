use std::fs::File;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use libc;

const H: i32 = 44100;
const P: usize = 13;

static mut X: i32 = 0;

fn main() {
    unsafe {
        libc::srand(1234);

        let args: Vec<String> = std::env::args().collect();
        let mut output_file = "sound.wav".to_string();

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
            } else {
                output_file = unsafe { std::ffi::CStr::from_ptr(arg_ptr).to_string_lossy().to_string() };
            }
        }

        if X == 0 {
            X = H * 300;
        }

        eprintln!("X = {}", X);

        let mut file = File::create(&output_file).unwrap();
        
        // Write header
        let c = [1179011410u32, (X as u32) * 4 + 36, 1163280727u32, 544501094u32, 16u32, 131073u32, H as u32, (H as u32) * 4, (1u32 << 20) | 4, 1635017060u32, (X as u32) * 4];
        for i in 0..44 {
            let byte = ((c[i / 4] >> ((i % 4) * 8)) & 0xff) as u8;
            file.write_all(&[byte]).unwrap();
        }

        eprintln!("Starting main loop");
        let mut written: i64 = 0;
        for i in 0..(X as usize) {
            if i % (H as usize * 60) == 0 && i > 0 {
                eprintln!("  i={}", i);
            }
            
            if file.write_all(&[0, 0, 0, 0]).is_err() {
                eprintln!("Write error at i={}", i);
                break;
            }
            written += 4;
        }
        
        eprintln!("Wrote {} bytes, expected {}", written + 44, X as i64 * 4 + 44);
        drop(file);
        eprintln!("Done");
    }
}
