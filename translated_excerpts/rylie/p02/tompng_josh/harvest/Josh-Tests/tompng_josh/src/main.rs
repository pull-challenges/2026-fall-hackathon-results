use std::fs::File;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

// Use libc for rand() to match C behavior exactly
use libc;

// Global constants
const H: i32 = 44100; // Sample rate
const P: usize = 13;    // Constant
const L: usize = 8;     // sizeof(f64)

// Global variables (translated from C)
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

// Rust version of rand() - returns random i32
#[inline]
fn rand() -> i32 {
    unsafe { libc::rand() }
}

// Generate random double in [0, 1)
#[inline]
fn random_normalized() -> f64 {
    (rand() as f64) / (libc::RAND_MAX as f64)
}

// Function F from C
// D F(D*s,D e,D x,D y,D v){D f[]={e, e*e,e*e*e},t ; E(0)E(2)E(4) return sqrt(1-e)*20*(s[0]-2*s[2 ]+s[4]);}
fn f_func(s: &mut [f64; 6], e: f64, x: f64, y: f64, v: f64) -> f64 {
    let f = [e, e * e, e * e * e];
    let mut t: f64;

    // E(0)
    t = s[0];
    s[0] = (s[0] * x - s[1] * y) * f[0] + v;
    s[1] = (t * y + s[1] * x) * f[0];

    // E(2)
    t = s[2];
    s[2] = (s[2] * x - s[3] * y) * f[1] + v;
    s[3] = (t * y + s[3] * x) * f[1];

    // E(4)
    t = s[4];
    s[4] = (s[4] * x - s[5] * y) * f[2] + v;
    s[5] = (t * y + s[5] * x) * f[2];

    (1.0 - e).sqrt() * 20.0 * (s[0] - 2.0 * s[2] + s[4])
}

// Function G from C
fn g_func(a: i32) {
    unsafe {
        let iterations = (15 - 5 * a) as usize;

        for i in 0..iterations {
            let l = i * P;
            // For reads, we need to access the PREVIOUS iteration's data
            // which was written to arrays at indices (i-1)*P
            let read_l = if i == 0 { 0 } else { (i - 1) * P };

            for k in (0..P).rev() {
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

                    // C code compares as floating point: m < p[k]?
                    // where p[k] is an int that gets implicitly cast to f64
                    // So we compare f64 to f64, then index as integer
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
        // Initialize random seed
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as u32;
        libc::srand(seed);

        // Parse command line arguments (C-style parsing)
        // C loop: for(srand(time(0));*++A;a=a&&!*B?X?(srand(a),0):(X=a*H):(v=*A,0))a=strtol(*A,&B,0);
        // Structure: for (init; cond; increment) body
        // init: srand(time(0))
        // cond: *++A
        // increment: a=a&&!*B?X?(srand(a),0):(X=a*H):(v=*A,0)
        // body: a=strtol(*A,&B,0)

        let args: Vec<String> = std::env::args().collect();
        let mut output_file = "sound.wav".to_string();

        let mut a: i32 = 0;
        let mut b: *const i8 = std::ptr::null(); // Pointer to first unconsumed char after strtol

        // Keep CString objects alive for the entire loop
        let cstring_args: Vec<std::ffi::CString> = args.iter().skip(1)
            .map(|s| std::ffi::CString::new(s.clone()).unwrap())
            .collect();

        for arg_cstring in &cstring_args {
            let arg_ptr = arg_cstring.as_ptr() as *const i8;

            // Body: a=strtol(*A,&B,0)
            let mut end_ptr: *mut i8 = std::ptr::null_mut();
            a = libc::strtol(arg_ptr, &mut end_ptr, 0) as i32;
            b = end_ptr as *const i8;

            // Increment (the ternary): a=a&&!*B?X?(srand(a),0):(X=a*H):(v=*A,0)
            if a != 0 && unsafe { *b == 0 } {
                // a is non-zero and B points to null terminator (entire string consumed)
                if X != 0 {
                    // X is already set, so a is the seed
                    libc::srand(a as u32);
                    a = 0;  // Result of (srand(a), 0) is 0
                } else {
                    // X is not set, so a is the duration
                    X = a * H;
                    // Result of (X=a*H) is a*H
                    a = a * H;
                }
            } else {
                // Either a is 0 or the entire string wasn't consumed, so treat as filename
                output_file = unsafe { std::ffi::CStr::from_ptr(arg_ptr).to_string_lossy().to_string() };
                a = 0;  // Result of (v=*A, 0) is 0
            }
        }

        if X == 0 {
            X = H * 300;
        }

        // Phase 1: Initialize I arrays
        for k in (0..P).rev() {
            let len = 28098;
            V[k] = len;

            let ptr = libc::calloc(len as usize, L as usize) as *mut f64;
            I[k] = ptr;

            let mut s = [0.0; 6];
            for i in 0..len {
                let val = f_func(&mut s, 0.998, 0.9995, 0.0316, random_normalized() - 0.5);
                *ptr.offset(i as isize) = val * (0.1_f64).powf((i as f64) * 8.0 / (H as f64)) - 8e-6;
            }
        }

        // Call G(0)
        g_func(0);

        // Phase 2: Process through G
        for k in (0..P).rev() {
            let ptr = libc::calloc(300000, L as usize) as *mut f64;
            I[k] = ptr;

            for i in (0..15).rev() {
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

        // Call G(1)
        g_func(1);

        // Write WAV file
        let file_char = output_file.chars().next().unwrap_or(' ') as u8 as i32;
        let mut w: Box<dyn Write> = if file_char != b'-' as i32 {
            Box::new(File::create(&output_file).unwrap())
        } else {
            Box::new(io::stdout())
        };

        let c = [
            1179011410u32,
            (X as u32) * 4 + 36,
            1163280727u32,
            544501094u32,
            16u32,
            131073u32,
            H as u32,
            (H as u32) * 4,
            (1u32 << 20) | 4,
            1635017060u32,
            (X as u32) * 4,
        ];

        for i in 0..44 {
            let byte = ((c[i / 4] >> ((i % 4) * 8)) & 0xff) as u8;
            w.write_all(&[byte]).unwrap();
        }

        // Main audio generation loop
        let h = [750912u32, 619552u32, 553760u32, 685360u32];
        let mut n = [0i32; 256];
        let mut o = 0;
        let mut f = [0.0; 7];
        let mut g = 0.0;
        let mut l = 0;
        let mut m = 0;
        let mut t = 0;
        let mut u = 0;

        for i in 0..(X as usize) {
            for k in (0..3).rev() {
                let j = if U[k + 3] == 0 || U[k] > W[U[k + 3] as usize] {
                    let new_j = (4 * P as i32 + (rand() % (6 * P as i32))) as i32;
                    U[k + 3] = new_j;
                    N[k] = 1.0 + random_normalized() / 3.0;
                    U[k] = 0;
                    new_j
                } else {
                    U[k + 3]
                };

                let a_idx = ((U[k] as f64) * N[k]) as usize;
                f[k] = if a_idx < W[j as usize] as usize {
                    *J[j as usize].offset(a_idx as isize)
                } else {
                    0.0
                };

                U[k] += 1;
            }

            Q = Q * 0.96 + random_normalized() - 0.5;
            let x_rand = random_normalized() - 0.5;
            S = S * 0.99 + x_rand;
            T = T * 0.8 + x_rand;

            let e = f_func(&mut M, 0.7, 0.71, 0.71, random_normalized() - 0.5) * 0.6 +
                   11.0 * (M[1] - 2.0 * M[3] + M[5]);

            for k in (0..4).rev() {
                f[k + 3] = f_func(&mut K[k], 1.0 - 1e-5, 1.0, 0.0, random_normalized() - 0.5);
            }

            if (i % (H as usize * 60)) == 0 {
                l = (rand() % 4) as i32;
                m = 8 + (rand() % 4) as i32;
                if m > 10 { m += m; }
                t = 2 + (rand() % 10) as i32;
                u = 2 + (rand() % 10) as i32;
                o = 0;
            }

            g = 0.0;
            let a_period = H * 60;
            let c = (i as i32 - H * 10) % a_period;
            let a = H / 4;
            let j_idx = c / a;

            if c >= 0 && (c % a) == 0 && c <= (H * 40) {
                let x_fade = ((H * 45 - c) as f64 * 0.1 / (H as f64)).min(1.0);
                let mut a_note = if o < m { -1 } else { n[(o - m) as usize] };
                let b_flag = (j_idx as i32 % (m * 8)) < m;
                a_note = if b_flag {
                    if o < m * (m * 4) { -1 } else { n[(o - (m * (m * 4))) as usize] }
                } else {
                    a_note
                };
                // C code: a=a<0||(j%(m*4)<m&&!b?R<.5:R<.2)?r%5:a;
                // This evaluates R exactly once in the ternary: either R<.5 or R<.2, not both
                let cond_rand = if (j_idx as i32 % (m * 4)) < m && !b_flag {
                    random_normalized() < 0.5
                } else {
                    random_normalized() < 0.2
                };
                a_note = if a_note < 0 || cond_rand {
                    (rand() % 5) as i32
                } else {
                    a_note
                };
                a_note = if random_normalized() < 0.1 {
                    (a_note % 5) + 5
                } else {
                    a_note
                };
                n[o as usize] = a_note as i32;
                o += 1;
                let b_check = ((H * 40 - c) as f64) < (8.0 * (H as f64) * random_normalized());
                let d = (j_idx as i32) % m;
                let c_idx = (d * t) % (P as i32);
                let condition = c_idx < (3 + (((j_idx as i32 / m / 2) ^ u) % 4));
                if condition || (((j_idx as i32 + u) / m) % 2 != 0 && c_idx > 11) {
                    if b_check {
                        O[0] += x_fade * random_normalized();
                    } else if d % 3 != 0 {
                        // C code: else if((O[a]+=x*R,c=d%3)&&(c=o-7-6*c)>=0)
                        let a_idx = a_note as usize;
                        if a_idx < 10 {
                            O[a_idx] += x_fade * random_normalized();
                        }
                        let idx_calc = o - 7 - 6 * (d % 3);
                        if idx_calc >= 0 && (idx_calc as usize) < 256 {
                            let idx = n[idx_calc as usize] as usize;
                            if idx < 10 {
                                O[idx] += x_fade * random_normalized();
                            }
                        }
                    }
                }
                O[0] += 0.4 * x_fade * if d == 0 { 1.0 } else { 0.0 };
            }

            for k in (0..10).rev() {
                let freq_exponent = (k as f64) / 5.0 + (((h[l as usize] >> ((k % 5) * 4)) % 16) as f64 / 12.0);
                let freq_arg = (2.0_f64).powf(freq_exponent) / 48.0 * (i as f64);
                O[k] *= 1.0 - 4e-5;
                g += freq_arg.sin() * f_func(&mut K[k + 8], 0.99, 1.0, 0.0, O[k]);
            }

            // Write audio samples
            for k in (0..=1).rev() {
                let j_samp = 2 * (k as i32) - 1;
                let x_samp = f[0] + (f[1] + f[2]) / 2.0 + (f[1] - f[2]) * j_samp as f64 / 5.0;
                let y = f_func(&mut K[k + 4], 1.0 - 1e-4, 1.0, 0.0, x_samp.abs());
                let x_out = x_samp + y * T / 1e4 + f_func(&mut K[k + 6], 1.0 - 5e-5, 1.0, 0.0, y) * e / 1e7 +
                           (Q * (1.5_f64).powf(f[3] + j_samp as f64 * f[5] / 9.0) +
                            S * (1.5_f64).powf(f[4] + j_samp as f64 * f[6] / 9.0)) / 32.0;

                let x_norm = x_out / 9.0 + g / 400.0;
                let z = (i as f64 / 1e5).min(((X as f64 - i as f64) / 2e5).min(1.0));
                let sample = z * z * (3.0 - 2.0 * z) * x_norm / (1.0 + x_norm * x_norm).sqrt() * 32768.0;

                let j_samp_int = sample as i32;
                let byte1 = (j_samp_int & 0xff) as u8;
                let byte2 = ((j_samp_int >> 8) & 0xff) as u8;
                w.write_all(&[byte1]).unwrap();
                w.write_all(&[byte2]).unwrap();
            }
        }

        // Cleanup
        for k in 0..P {
            if !I[k].is_null() {
                libc::free(I[k] as *mut libc::c_void);
            }
        }
        for k in 0..195 {
            if !J[k].is_null() {
                libc::free(J[k] as *mut libc::c_void);
            }
        }
    }
}
