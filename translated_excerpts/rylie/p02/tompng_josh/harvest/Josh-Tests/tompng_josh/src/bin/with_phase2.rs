use std::fs::File;
use std::io::Write;
use libc;

const H: i32 = 44100;
const P: usize = 13;
const L: usize = 8;

static mut I: [*mut f64; 13] = [std::ptr::null_mut(); 13];
static mut J: [*mut f64; 195] = [std::ptr::null_mut(); 195];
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

fn g_func(a: i32) {
    unsafe {
        let iterations = (15 - 5 * a) as usize;

        for i in 0..iterations {
            let l = i * P;
            let read_l = if i == 0 { 0 } else { (i - 1) * P };

            for k in 0..P {
                let h = (rand() % P as i32) as usize;

                let (d, e, f, c_base) = if a != 0 {
                    let d = random_normalized() * (H as f64) / 2.0;
                    let e = 1.0;
                    let f = 1.0 + random_normalized() / 5.0;
                    (d, e, f, 0.3)
                } else {
                    let d = (0.2 + random_normalized()) * (H as f64) / 3.0 * (1.1_f64).powf(i as f64);
                    let e = 1.2 + random_normalized() / 10.0;
                    let f = 1.3 + random_normalized() / 5.0;
                    (d, e, f, 0.5)
                };

                let (e, f) = if rand() % 2 != 0 { (f, e) } else { (e, f) };

                let g = c_base + random_normalized();
                let c_coeff = c_base + random_normalized();

                let (vk, vh) = if i == 0 {
                    (V[k] as f64, V[h] as f64)
                } else {
                    (W[read_l + k] as f64, W[read_l + h] as f64)
                };

                let j_val = ((vk / e).max(vh / f + d) + 1.0).floor() as usize;

                W[l + k] = j_val as i32;

                let o = libc::calloc(j_val, L) as *mut f64;
                J[l + k] = o;

                for j in (0..j_val).rev() {
                    let m = (j as f64) * e;
                    let n = ((j as f64) - d).max(0.0) * f;

                    let val1 = if i == 0 {
                        if m < vk {
                            *I[k].offset(m as isize)
                        } else {
                            0.0
                        }
                    } else {
                        if m < vk {
                            *J[read_l + k].offset(m as isize)
                        } else {
                            0.0
                        }
                    };

                    let val2 = if i == 0 {
                        if n < vh {
                            *I[h].offset(n as isize)
                        } else {
                            0.0
                        }
                    } else {
                        if n < vh {
                            *J[read_l + h].offset(n as isize)
                        } else {
                            0.0
                        }
                    };

                    *o.offset(j as isize) = g * val1 + c_coeff * val2;
                }
            }
        }
    }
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

        eprintln!("Phase 1");
        for k in 0..P {
            V[k] = 28098;
            I[k] = libc::calloc(28098, L) as *mut f64;

            let mut s = [0.0; 6];
            for i in 0..28098 {
                let val = f_func(&mut s, 0.998, 0.9995, 0.0316, random_normalized() - 0.5);
                *I[k].offset(i as isize) = val * (0.1_f64).powf((i as f64) * 8.0 / (H as f64)) - 8e-6;
            }
        }
        eprintln!("Phase 1 done");

        eprintln!("g_func(0)");
        g_func(0);
        eprintln!("g_func(0) done");

        eprintln!("Phase 2");
        for k in 0..P {
            eprintln!("Phase 2: k={}", k);
            let ptr = libc::calloc(300000, L as usize) as *mut f64;
            I[k] = ptr;

            for i in 0..15 {
                let a = i * P + (k + i) % P;
                let b_offset = (rand() % 3000) as i32;

                let w_a = W[a] as usize;
                for j in 0..w_a {
                    V[k] = V[k].max(j as i32 + b_offset + 1);
                    *ptr.offset((j as i32 + b_offset) as isize) +=
                        *J[a].offset(j as isize) * (0.63_f64).powf(i as f64);
                }
            }
        }
        eprintln!("Phase 2 done");

        let mut file = File::create(&output_file).unwrap();
        
        let c = [1179011410u32, (X as u32) * 4 + 36, 1163280727u32, 544501094u32, 16u32, 131073u32, H as u32, (H as u32) * 4, (1u32 << 20) | 4, 1635017060u32, (X as u32) * 4];
        for i in 0..44 {
            let byte = ((c[i / 4] >> ((i % 4) * 8)) & 0xff) as u8;
            file.write_all(&[byte]).unwrap();
        }

        eprintln!("Main loop");
        for i in 0..(X as usize) {
            if i % (H as usize * 60) == 0 && i > 0 {
                eprintln!("  i={}", i);
            }
            file.write_all(&[0, 0, 0, 0]).unwrap();
        }
        
        eprintln!("Done");
    }
}
