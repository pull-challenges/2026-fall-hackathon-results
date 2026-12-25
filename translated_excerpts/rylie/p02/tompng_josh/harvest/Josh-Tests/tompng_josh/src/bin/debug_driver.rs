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

#[inline]
fn random_normalized() -> f64 {
    (rand() as f64) / (libc::RAND_MAX as f64)
}

fn main() {
    eprintln!("Starting debug_driver");
    
    unsafe {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32;
        libc::srand(seed);
        eprintln!("Seed: {}", seed);

        let args: Vec<String> = std::env::args().collect();
        eprintln!("Args: {:?}", args);
        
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
                    a = 0;
                } else {
                    X = a * H;
                    a = a * H;
                }
            } else {
                output_file = unsafe { std::ffi::CStr::from_ptr(arg_ptr).to_string_lossy().to_string() };
                a = 0;
            }
        }

        if X == 0 {
            X = H * 300;
        }
        
        eprintln!("X = {}", X);
        eprintln!("Output file: {}", output_file);

        // Phase 1
        eprintln!("Phase 1: Initializing I arrays");
        for k in 0..P {
            V[k] = 28098;
            let ptr = libc::calloc(28098, L) as *mut f64;
            I[k] = ptr;
        }
        eprintln!("Phase 1 complete");

        // Phase 2
        eprintln!("Phase 2: Processing through G");
        // This is the potentially problematic part
        for k in 0..P {
            eprintln!("  Phase 2: k={}", k);
            let ptr = libc::calloc(300000, L) as *mut f64;
            I[k] = ptr;

            for i in 0..15 {
                let a = i * P + (k + i) % P;
                // This is where we might be reading from uninitialized J array
                if a >= 195 {
                    eprintln!("ERROR: a={} >= 195 at i={}, k={}", a, i, k);
                    return;
                }
            }
        }
        eprintln!("Phase 2 complete");
        eprintln!("All phases complete, file should be ready");
    }
}
