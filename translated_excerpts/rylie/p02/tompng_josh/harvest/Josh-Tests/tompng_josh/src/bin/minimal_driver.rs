use std::fs::File;
use std::io::Write;
use libc;

const H: i32 = 44100;
const P: usize = 13;
const L: usize = 8;

static mut I: [*mut f64; 13] = [std::ptr::null_mut(); 13];
static mut V: [i32; 13] = [0; 13];
static mut X: i32 = 0;

#[inline]
fn rand() -> i32 {
    unsafe { libc::rand() }
}

#[inline]
fn random_normalized() -> f64 {
    (rand() as f64) / (libc::RAND_MAX as f64)
}

fn f_func(s: &mut [f64; 6], e: f64, x: f64, y: f64, v: f64) -> f64 {
    let f = [e, e * e, e * e * e];
    let mut t: f64;

    t = s[0];
    s[0] = (s[0] * x - s[1] * y) * f[0] + v;
    s[1] = (t * y + s[1] * x) * f[0];

    t = s[2];
    s[2] = (s[2] * x - s[3] * y) * f[1] + v;
    s[3] = (t * y + s[3] * x) * f[1];

    t = s[4];
    s[4] = (s[4] * x - s[5] * y) * f[2] + v;
    s[5] = (t * y + s[5] * x) * f[2];

    (1.0 - e).sqrt() * 20.0 * (s[0] - 2.0 * s[2] + s[4])
}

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

        eprintln!("Phase 1: Initializing I arrays");
        for k in 0..P {
            V[k] = 28098;
            let ptr = libc::calloc(28098, L) as *mut f64;
            I[k] = ptr;

            let mut s = [0.0; 6];
            for i in 0..28098 {
                let val = f_func(&mut s, 0.998, 0.9995, 0.0316, random_normalized() - 0.5);
                *ptr.offset(i as isize) = val * (0.1_f64).powf((i as f64) * 8.0 / (H as f64)) - 8e-6;
            }
        }
        eprintln!("Phase 1 complete");

        let mut file = File::create(&output_file).unwrap();
        
        let c = [1179011410u32, (X as u32) * 4 + 36, 1163280727u32, 544501094u32, 16u32, 131073u32, H as u32, (H as u32) * 4, (1u32 << 20) | 4, 1635017060u32, (X as u32) * 4];
        for i in 0..44 {
            let byte = ((c[i / 4] >> ((i % 4) * 8)) & 0xff) as u8;
            file.write_all(&[byte]).unwrap();
        }

        eprintln!("Phase 2: Main loop");
        for i in 0..(X as usize) {
            if i % (H as usize * 60) == 0 && i > 0 {
                eprintln!("  i={}", i);
            }
            file.write_all(&[0, 0, 0, 0]).unwrap();
        }
        
        eprintln!("Done");
    }
}
