use std::cmp;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::time::{SystemTime, UNIX_EPOCH};

// Global state variables (C: D*I[13],*J[195],K[18][6],M[6],N[3],O[10],Q,S,T;
//                           int U[6],V[13],W[195],H=44100,X,SEED,P=13,L=sizeof(D);)
struct State {
    // Pointers to allocated arrays (C: I[13], J[195])
    i: Vec<Vec<f64>>,  // 13 arrays of variable size
    j: Vec<Vec<f64>>,  // 195 arrays of variable size

    // Fixed 2D and 1D arrays
    k: Vec<[f64; 6]>,  // 18 × 6
    m: [f64; 6],       // 6 elements - filter state M in C
    n: Vec<i32>,       // 256 elements (note array)
    o: Vec<f64>,       // 10 elements (oscillator values)

    // Scalar values
    q: f64,
    s: f64,
    t: f64,

    // Integer arrays and variables
    u: Vec<i32>,       // 6 elements (indices for U array)
    v: Vec<i32>,       // 13 elements
    w: Vec<i32>,       // 195 elements

    h: i32,            // Sample rate (44100)
    x: i32,            // Sample count (number of samples to generate)
    p: i32,            // P = 13 (constant)
}

impl State {
    fn new() -> Self {
        State {
            i: vec![vec![]; 13],
            j: vec![vec![]; 195],
            k: vec![[0.0; 6]; 18],
            m: [0.0; 6],
            n: vec![0; 256],
            o: vec![0.0; 10],
            q: 0.0,
            s: 0.0,
            t: 0.0,
            u: vec![0; 6],
            v: vec![0; 13],
            w: vec![0; 195],
            h: 44100,
            x: 0,
            p: 13,
        }
    }
}

extern "C" {
    fn rand() -> i32;
    fn srand(seed: u32);
}

// Helper function: normalized random [0, 1)
fn random_unit() -> f64 {
    unsafe { (rand() as f64) / (1i32 << 31) as f64 }
}

// F function from C: implements a filter with state transformation
fn f_filter(s: &mut [f64; 6], e: f64, x: f64, y: f64, v: f64) -> f64 {
    let filter_vals = [e, e * e, e * e * e];

    // E(0) macro expansion: s[0] and s[1] update
    let t = s[0];
    s[0] = (s[0] * x - s[1] * y) * filter_vals[0] + v;
    s[1] = (t * y + s[1] * x) * filter_vals[0];

    // E(2) macro expansion: s[2] and s[3] update
    let t = s[2];
    s[2] = (s[2] * x - s[3] * y) * filter_vals[1] + v;
    s[3] = (t * y + s[3] * x) * filter_vals[1];

    // E(4) macro expansion: s[4] and s[5] update
    let t = s[4];
    s[4] = (s[4] * x - s[5] * y) * filter_vals[2] + v;
    s[5] = (t * y + s[5] * x) * filter_vals[2];

    // Return value
    (1.0 - e).sqrt() * 20.0 * (s[0] - 2.0 * s[2] + s[4])
}

// G function: processes and synthesizes audio data
fn g_function(state: &mut State, a: i32) {
    let p = state.p as usize;

    for i in 0..(15 - 5 * a) as usize {
        let l = i * p;

        for k_inner in 0..p {
            let h = unsafe { (rand() as usize) % p };

            let (d, e, f, g_val) = if a != 0 {
                (
                    random_unit() * state.h as f64 / 2.0,
                    1.0,
                    1.0 + random_unit() / 5.0,
                    0.3,
                )
            } else {
                (
                    (0.2 + random_unit()) * state.h as f64 / 3.0 * (1.1f64).powf(i as f64),
                    1.2 + random_unit() / 10.0,
                    1.3 + random_unit() / 5.0,
                    0.5,
                )
            };

            let (e, f) = if unsafe { (rand() % 2) != 0 } {
                (f, e)
            } else {
                (e, f)
            };

            let g_val = g_val + random_unit();
            let c = g_val + random_unit();

            let j_idx = l + k_inner;
            let p_k = {
                let val1 = (state.v[k_inner] as f64 / e) as i32;
                let val2 = (state.v[h] as f64 / f + d) as i32 + 1;
                cmp::max(val1, val2) as usize
            };

            if j_idx < state.w.len() {
                state.w[j_idx] = p_k as i32;
            }

            if k_inner < state.i.len() && h < state.i.len() && j_idx < state.j.len() {
                state.j[j_idx] = vec![0.0; p_k];
                for j in (0..p_k).rev() {
                    let _m = j as f64 * e;
                    let n_val = (j as f64 - d).max(0.0) * f;

                    if j < state.i[k_inner].len() {
                        state.j[j_idx][j] += g_val * state.i[k_inner][j];
                    }
                    if (n_val as usize) < state.i[h].len() {
                        state.j[j_idx][j] += c * state.i[h][n_val as usize];
                    }
                }
            }
        }
    }
}

// Parse command-line argument as integer with C's strtol semantics
fn parse_int(s: &str) -> (i32, bool) {
    let s = s.trim_start();
    if s.is_empty() {
        return (0, false);
    }

    let mut chars = s.chars().peekable();
    let mut negative = false;

    // Check for sign
    if chars.peek() == Some(&'-') {
        negative = true;
        chars.next();
    } else if chars.peek() == Some(&'+') {
        chars.next();
    }

    let mut value = 0i64;
    let mut found_digit = false;

    // Parse digits
    while let Some(&ch) = chars.peek() {
        if ch.is_ascii_digit() {
            let digit = (ch as i64) - ('0' as i64);
            value = value.saturating_mul(10).saturating_add(digit);
            found_digit = true;
            chars.next();
        } else {
            break;
        }
    }

    if !found_digit {
        return (0, false);
    }

    let result = if negative {
        -(value as i32)
    } else {
        value as i32
    };

    (result, true)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Initialize with current time seed (like C: srand(time(0)))
    unsafe {
        srand(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32)
            .unwrap_or(0));
    }

    let mut state = State::new();
    state.x = state.h * 300; // Default: 300 seconds
    let mut filename = String::from("sound.wav");

    // Simple 2-argument case: driver <duration> <seed>
    if args.len() == 3 {
        let (arg1, _) = parse_int(&args[1]);
        state.x = arg1 * state.h;

        let (arg2, _) = parse_int(&args[2]);
        unsafe { srand(arg2 as u32); }
    }
    // 3-argument case: driver <duration> <seed> <filename>
    else if args.len() == 4 {
        let (arg1, _) = parse_int(&args[1]);
        state.x = arg1 * state.h;

        let (arg2, _) = parse_int(&args[2]);
        unsafe { srand(arg2 as u32); }

        filename = args[3].clone();
    }
    // Single argument case: driver <duration>
    else if args.len() == 2 {
        let (arg1, _) = parse_int(&args[1]);
        state.x = arg1 * state.h;
    }

    // Handle zero samples special case
    if state.x == 0 {
        return;
    }

    // Initialize I arrays - generate base samples
    for k in 0..13 {
        state.v[k] = 28098;
        state.i[k] = vec![0.0; 28098];

        for i in 0..28098 {
            let mut s = [0.0; 6];
            let val = f_filter(&mut s, 0.998, 0.9995, 0.0316, random_unit() - 0.5);
            state.i[k][i] = val * (0.1f64).powf((i as f64) * 8.0 / (state.h as f64)) - 8e-6;
        }
    }

    // Call G(0) - phase 1 processing
    g_function(&mut state, 0);

    // Phase 2: mix and process
    for k in 0..13 {
        state.i[k] = vec![0.0; 300000];

        for i in (0..15).rev() {
            let a = (i * 13 + (k + i) % 13) as usize;
            let b = unsafe { (rand() % 3000) as usize };

            for j in (0..state.w[a] as usize).rev() {
                if j + b < state.i[k].len() && j < state.j[a].len() {
                    state.i[k][j + b] += state.j[a][j] * (0.63f64).powf(i as f64);
                }
                state.v[k] = cmp::max(state.v[k], (j + b + 1) as i32);
            }
        }
    }

    // Call G(1) - phase 2 processing
    g_function(&mut state, 1);

    // Open output file or stdout
    let writer: Box<dyn Write> = if filename.starts_with('-') {
        Box::new(io::stdout())
    } else {
        match File::create(&filename) {
            Ok(f) => Box::new(f),
            Err(_) => return,
        }
    };

    let mut writer = BufWriter::new(writer);

    // Generate and write WAV header
    let sample_count = state.x as u32;
    let file_size = sample_count * 4 + 36;
    let byte_rate = 44100u32 * 4;

    let header_values = [
        1179011410u32,  // "RIFF"
        file_size,      // file size - 8
        1163280727u32,  // "WAVE"
        544501094u32,   // "fmt "
        16u32,          // subchunk1 size
        0x00020001u32,  // 1 | (2 << 16) - audio format and channels
        44100u32,       // sample rate
        byte_rate,      // byte rate
        0x00100004u32,  // (1 << 20) | 4 - block align (4) and bits per sample (16)
        1635017060u32,  // "data"
        sample_count * 4, // subchunk2 size
    ];

    // Write WAV header byte by byte (little-endian)
    for i in 0..44 {
        let val_idx = i / 4;
        let shift = (i % 4) * 8;
        let byte = ((header_values[val_idx] >> shift) & 0xFF) as u8;
        let _ = writer.write_all(&[byte]);
    }

    // Audio synthesis and output - main loop from C code
    let mut u = vec![0; 6];
    let mut n_array = vec![0i32; 256];
    let mut o = 0usize; // Note accumulator - persists and resets every 60s
    let mut l = 0i32;   // Random oscillator selector
    let mut m = 0i32;   // M parameter
    let mut t = 0i32;   // T parameter
    let mut u_param = 0i32; // U parameter
    let h_lut = [750912, 619552, 553760, 685360];

    for i in 0..state.x {
        // Complex synthesis loop - translated from C lines 23-36
        let mut f = [0.0; 7];

        // Process filters - for(k=3;k--;U[k]++)
        for k_loop in 0..3 {
            let k = 2 - k_loop; // Count down from 2 to 0
            u[k] += 1;

            // if(!(j=U[k+3])||U[k]>W[j])j=U[k+3]=4*P+r%(6*P),N[k]=1+R/3,U[k]=0;
            let j_val = u[k + 3];
            if j_val == 0 || u[k] > state.w[j_val as usize] {
                u[k + 3] = 4 * state.p + unsafe { rand() % (6 * state.p) };
                state.n[k] = (1.0 + random_unit() / 3.0) as i32;
                u[k] = 0;
            }

            // a=U[k]*N[k];f[k]=a<W[j]?J[j][a]:0;
            let a_idx = (u[k] as f64 * state.n[k] as f64) as usize;
            let j_idx = u[k + 3] as usize;
            if j_idx < state.j.len() && a_idx < state.j[j_idx].len() {
                f[k] = state.j[j_idx][a_idx];
            } else {
                f[k] = 0.0;
            }
        }

        // Q=Q*.96+R-.5;S=S*.99+(x=R-.5);T=T*.8+x;
        state.q = state.q * 0.96 + random_unit() - 0.5;
        let x_rand = random_unit() - 0.5;
        state.s = state.s * 0.99 + x_rand;
        state.t = state.t * 0.8 + x_rand;

        // e=F(M,.7,.71,.71,R-.5)*.6+11*(M[1]-2*M[3]+M[5]);
        let e_val = f_filter(&mut state.m, 0.7, 0.71, 0.71, random_unit() - 0.5) * 0.6
            + 11.0 * (state.m[1] - 2.0 * state.m[3] + state.m[5]);

        // for(k=4;k--;)f[k+3]=F(K[k],1-1e-5,1,0,R-.5);
        for k in 0..4 {
            f[k + 3] = f_filter(&mut state.k[k], 1.0 - 1e-5, 1.0, 0.0, random_unit() - 0.5);
        }

        // if(i%(a=H*60)<1)l=r%4,m=8+r%4,m+=m>10,t=2+r%10,u=2+r%10,o=0;
        let mut a_period = state.h * 60;
        if i % a_period == 0 {
            l = unsafe { rand() % 4 };
            m = 8 + unsafe { rand() % 4 };
            if m > 10 {
                m += m;
            }
            t = 2 + unsafe { rand() % 10 };
            u_param = 2 + unsafe { rand() % 10 };
            o = 0;
        }

        // g=0;c=(i-H*10)%a;a=H/4;j=c/a;
        let c = ((i - state.h * 10) % a_period) as i32;
        a_period = state.h / 4;
        let j = c / a_period;

        // Note sequencing: if(!(c<0||c%a||c>H*40)){...}
        if !(c < 0 || c % a_period != 0 || c > state.h * 40) {
            // x=fmin(1,(H*45-c)*.1/H);
            let x_fade = ((state.h * 45 - c) as f64 * 0.1 / state.h as f64).min(1.0);

            // a=o<m?-1:n[o-m];
            let mut a_note = if (o as i32) < m { -1 } else { n_array[o - (m as usize)] };

            // b=j%(d=m*8)<m;
            let d = m * 8;
            let b_note = j % d < m;

            // a=b?o<d?-1:n[o-d]:a;
            a_note = if b_note {
                if (o as i32) < d { -1 } else { n_array[o - (d as usize)] }
            } else {
                a_note
            };

            // a=a<0||(j%(m*4)<m&&!b?R<.5:R<.2)?r%5:a;
            let rand_check = random_unit();
            if a_note < 0
                || (j % (m * 4) < m && !b_note && rand_check < 0.5)
                || (b_note && rand_check < 0.2)
            {
                a_note = unsafe { rand() % 5 };
            }

            // a=R<.1?a%5+5:a;
            let rand_check2 = random_unit();
            a_note = if rand_check2 < 0.1 { a_note % 5 + 5 } else { a_note };

            // n[o++]=a;
            if o < 256 {
                n_array[o] = a_note;
                o += 1;
            }

            // b=(H*40-c)<8.*H*R;
            let b_loud = ((state.h * 40 - c) as f64) < (8.0 * state.h as f64 * random_unit());

            // d=j%m;c=d*t%P;
            let d_note = j % m;
            let c_cond = d_note * t % state.p;

            // Complex conditional: if(c<3+((j/m/2^u)%4)||((j+u)/m%2&&c>11))
            let xor_val = (j / m / 2) ^ u_param;
            let cond = c_cond < 3 + (xor_val % 4)
                || (((j + u_param) / m) % 2 != 0 && c_cond > 11);

            if cond {
                if b_loud {
                    state.o[0] += x_fade * random_unit();
                } else if a_note >= 0 && a_note < 10 {
                    // else if((O[a]+=x*R,c=d%3)&&(c=o-7-6*c)>=0)O[n[c]]+=x*R;
                    state.o[a_note as usize] += x_fade * random_unit();
                    let c_div3 = d_note % 3;
                    if c_div3 != 0 {
                        let idx_calc = (o as i32) - 7 - 6 * c_div3;
                        if idx_calc >= 0 && (idx_calc as usize) < o && (idx_calc as usize) < 256 {
                            let n_val = n_array[idx_calc as usize];
                            if n_val >= 0 && n_val < 10 {
                                state.o[n_val as usize] += x_fade * random_unit();
                            }
                        }
                    }
                }
            }

            // O[0]+=.4*x*!d;
            if d_note == 0 {
                state.o[0] += 0.4 * x_fade;
            }
        }

        // Oscillator processing: for(k=10;k--;)g+=sin(pow(2,k/5+(h[l]>>k%5*4)%16/12.)/48*i)*F(K[k+8],.99,1,0,O[k]*=1-4e-5);
        let mut g = 0.0;
        for k_countdown in (1..=10).rev() {
            let k_idx = k_countdown as usize;
            if k_idx <= 10 {
                let freq_base = k_countdown as f64 / 5.0;
                let note_lookup = ((h_lut[l as usize] >> (k_countdown as i32 % 5 * 4)) & 0xF) as f64;
                let freq_shift = note_lookup / 12.0;
                let angle = (2.0f64).powf(freq_base + freq_shift) / 48.0 * i as f64;

                // Update O[k] *= 1-4e-5
                if k_countdown < state.o.len() as i32 {
                    state.o[k_countdown as usize] *= 1.0 - 4e-5;
                }

                // F(K[k+8], .99, 1, 0, O[k])
                if ((k_countdown + 8) as usize) < state.k.len() && k_countdown < (state.o.len() as i32) {
                    let o_k = state.o[k_countdown as usize];
                    let filter_osc = f_filter(&mut state.k[(k_countdown + 8) as usize], 0.99, 1.0, 0.0, o_k);
                    g += angle.sin() * filter_osc;
                }
            }
        }

        // Final audio output: for(k=2;k--;...)
        for k in 0..2 {
            let j = 2 * k - 1;
            let x = f[0] + (f[1] + f[2]) / 2.0 + (f[1] - f[2]) * j as f64 / 5.0;

            let mut s_y = [0.0; 6];
            let y = f_filter(&mut s_y, 1.0 - 1e-4, 1.0, 0.0, x.abs());

            let x2 = x + y * state.t / 1e4 + f_filter(&mut state.k[k + 4], 1.0 - 5e-5, 1.0, 0.0, y) * e_val / 1e7
                + (state.q * (1.5f64).powf(f[3] + j as f64 * f[5] / 9.0)
                    + state.s * (1.5f64).powf(f[4] + j as f64 * f[6] / 9.0))
                    / 32.0;

            let x2_norm = x2 / 9.0 + g / 400.0;
            let fade = ((i as f64) / 1e5).min(((state.x as f64 - i as f64) / 2e5).min(1.0));
            let z = fade * x2_norm / (1.0 + x2_norm * x2_norm).sqrt();

            let sample = (z * z * (3.0 - 2.0 * z) * fade / (1.0 + fade * fade).sqrt() * 32768.0) as i32;
            let _ = writer.write_all(&[(sample & 0xFF) as u8]);
            let _ = writer.write_all(&[((sample >> 8) & 0xFF) as u8]);

            // Update state.o for next iteration (multiply by decay)
            if k < state.o.len() {
                state.o[k] *= 1.0 - 4e-5;
            }
        }
    }
}
