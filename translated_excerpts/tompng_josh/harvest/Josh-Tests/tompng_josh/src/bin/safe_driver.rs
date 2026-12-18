use std::fs::File;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};
use libc;

const H: i32 = 44100;
const P: usize = 13;
const L: usize = 8;

static mut I: [*mut f64; 13] = [std::ptr::null_mut(); 13];
static mut J: [*mut f64; 195] = [std::ptr::null_mut(); 195];
static mut K: [[f64; 6]; 18] = [[0.0; 6]; 18];
static mut M: [f64; 6] = [0.0; 6];
static mut N: [f64; 3] = [0.0; 3];
static mut O: [f64; 10] = [0.0; 10];
static mut Q: f64 = 0.0;
static mut S: f64 = 0.0;
static mut T: f64 = 0.0;
static mut U: [i32; 6] = [0; 6];
static mut V: [i32; 13] = [0; 13];
static mut W: [i32; 195] = [0; 195];
static mut X: i32 = 0;

#[inline]
fn rand() -> i32 {
    unsafe { libc::rand() }
}

fn main() {
    let result = std::panic::catch_unwind(|| {
        unsafe {
            eprintln!("Starting safe_driver");
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs() as u32;
            libc::srand(seed);

            let args: Vec<String> = std::env::args().collect();
            let mut output_file = "sound.wav".to_string();
            let mut a: i32 = 0;

            let cstring_args: Vec<std::ffi::CString> = args.iter().skip(1)
                .map(|s| std::ffi::CString::new(s.clone()).unwrap())
                .collect();

            for arg_cstring in &cstring_args {
                let arg_ptr = arg_cstring.as_ptr() as *const i8;
                let mut end_ptr: *mut i8 = std::ptr::null_mut();
                a = libc::strtol(arg_ptr, &mut end_ptr, 0) as i32;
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
            
            eprintln!("Target X: {}", X);

            // Phase 1
            eprintln!("Phase 1");
            for k in 0..P {
                V[k] = 28098;
                I[k] = libc::calloc(28098, L) as *mut f64;
            }

            // Phase 2
            eprintln!("Phase 2");
            for k in 0..P {
                I[k] = libc::calloc(300000, L) as *mut f64;
            }

            eprintln!("Creating file: {}", output_file);
            let file_char = output_file.chars().next().unwrap_or(' ') as u8 as i32;
            let mut w: Box<dyn Write> = if file_char != b'-' as i32 {
                File::create(&output_file).expect("Cannot create file")
            } else {
                Box::new(io::stdout())
            };

            // Write header
            let c = [1179011410u32, (X as u32) * 4 + 36, 1163280727u32, 544501094u32, 16u32, 131073u32, H as u32, (H as u32) * 4, (1u32 << 20) | 4, 1635017060u32, (X as u32) * 4];
            for i in 0..44 {
                let byte = ((c[i / 4] >> ((i % 4) * 8)) & 0xff) as u8;
                w.write_all(&[byte]).expect("Write header failed");
            }

            eprintln!("Starting main loop");
            for i in 0..(X as usize) {
                if i % (H as usize * 60) == 0 {
                    eprintln!("  i={}", i);
                }
                
                // Write dummy data
                w.write_all(&[0, 0, 0, 0]).expect("Write failed");
                
                // Check for write errors
                if i > 0 && i % 10000000 == 0 {
                    if let Err(e) = w.flush() {
                        eprintln!("Flush error at i={}: {}", i, e);
                        break;
                    }
                }
            }
            eprintln!("Main loop complete");
        }
    });

    match result {
        Ok(_) => eprintln!("Program completed successfully"),
        Err(_) => eprintln!("Program panicked!"),
    }
}
