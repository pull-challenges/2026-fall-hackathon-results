#[allow(non_snake_case)]
pub fn F(s: &mut [f64], e: f64, x: f64, y: f64, v: f64) -> f64 {
    let f = [e, e * e, e * e * e];

    let mut t = s[0];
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

use std::sync::Mutex;

pub static I: Mutex<[Vec<f64>; 13]> = Mutex::new([
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
    Vec::new(),
]);

pub static V: Mutex<[i32; 13]> = Mutex::new([0; 13]);

const EMPTY_VEC: Vec<f64> = Vec::new();
pub static J: Mutex<[Vec<f64>; 195]> = Mutex::new([EMPTY_VEC; 195]);

pub static W: Mutex<[i32; 195]> = Mutex::new([0; 195]);

pub const P: i32 = 13;

pub const H: i32 = 44100;

pub const L: i32 = std::mem::size_of::<f64>() as i32;

pub static X: Mutex<i32> = Mutex::new(0);

pub static U: Mutex<[i32; 6]> = Mutex::new([0; 6]);

pub static N: Mutex<[f64; 3]> = Mutex::new([0.0; 3]);

pub static Q: Mutex<f64> = Mutex::new(0.0);

pub static S: Mutex<f64> = Mutex::new(0.0);

pub static T: Mutex<f64> = Mutex::new(0.0);

pub static M: Mutex<[f64; 6]> = Mutex::new([0.0; 6]);

pub static K: Mutex<[[f64; 6]; 18]> = Mutex::new([[0.0; 6]; 18]);

pub static O: Mutex<[f64; 10]> = Mutex::new([0.0; 10]);

fn rand() -> i32 {
    static STATE: Mutex<u64> = Mutex::new(1);
    let mut state = STATE.lock().unwrap();
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    ((*state >> 33) & 0x7fff_ffff) as i32
}

#[allow(non_snake_case)]
pub fn G(a: i32) {
    let i_guard = I.lock().unwrap();
    let v_guard = V.lock().unwrap();
    let mut j_guard = J.lock().unwrap();
    let mut w_guard = W.lock().unwrap();

    let num_levels = 15_i32.wrapping_sub(5_i32.wrapping_mul(a));
    for i in 0..num_levels {
        for k in (0..P).rev() {
            let l = i.wrapping_mul(P);
            let h = (rand().wrapping_rem(P)).abs();

            let d: f64;
            let mut e: f64;
            let mut f: f64;
            let mut c: f64;

            if a != 0 {
                d = (rand() as f64) / 2147483647.0 * (H as f64) / 2.0;
                e = 1.0;
                f = 1.0 + (rand() as f64) / 2147483647.0 / 5.0;
                c = 0.29999999999999999;
            } else {
                d = (0.20000000000000001 + (rand() as f64) / 2147483647.0)
                    * (H as f64)
                    / 3.0
                    * (1.1000000000000001f64).powf(i as f64);
                e = 1.2 + (rand() as f64) / 2147483647.0 / 10.0;
                f = 1.3 + (rand() as f64) / 2147483647.0 / 5.0;
                c = 0.5;
            }

            if rand().wrapping_rem(2) != 0 {
                let g_tmp = e;
                e = f;
                f = g_tmp;
            }

            let g = c + (rand() as f64) / 2147483647.0;
            c += (rand() as f64) / 2147483647.0;

            let pk = if i == 0 {
                v_guard[k as usize]
            } else {
                w_guard[(i.wrapping_sub(1).wrapping_mul(P).wrapping_add(k)) as usize]
            };

            let ph = if i == 0 {
                v_guard[h as usize]
            } else {
                w_guard[(i.wrapping_sub(1).wrapping_mul(P).wrapping_add(h)) as usize]
            };

            let j_val = ((pk as f64) / e).max((ph as f64) / f + d) + 1.0;
            let initial_j = j_val as i32;

            let mut o = vec![0.0f64; initial_j.max(0) as usize];

            let mut j = initial_j;
            while j > 0 {
                j = j.wrapping_sub(1);
                let m = (j as f64 * e) as i32;
                let n = (((j as f64 - d).max(0.0)) * f) as i32;

                let bk_val = if m >= 0 && m < pk {
                    if i == 0 {
                        i_guard[k as usize].get(m as usize).copied().unwrap_or(0.0)
                    } else {
                        let prev_idx = (i.wrapping_sub(1).wrapping_mul(P).wrapping_add(k)) as usize;
                        j_guard[prev_idx].get(m as usize).copied().unwrap_or(0.0)
                    }
                } else {
                    0.0
                };

                let bh_val = if n >= 0 && n < ph {
                    if i == 0 {
                        i_guard[h as usize].get(n as usize).copied().unwrap_or(0.0)
                    } else {
                        let prev_idx = (i.wrapping_sub(1).wrapping_mul(P).wrapping_add(h)) as usize;
                        j_guard[prev_idx].get(n as usize).copied().unwrap_or(0.0)
                    }
                } else {
                    0.0
                };

                o[j as usize] = g * bk_val + c * bh_val;
            }

            let target_idx = (l.wrapping_add(k)) as usize;
            w_guard[target_idx] = initial_j;
            j_guard[target_idx] = o;
        }
    }
}

use std::io::Write;

fn strtol_c(s: &str) -> (i64, bool) {
    let s_trimmed = s.trim_start();
    if s_trimmed.is_empty() {
        return (0, false);
    }
    let (sign, digits_part) = if let Some(rest) = s_trimmed.strip_prefix('+') {
        (1i64, rest)
    } else if let Some(rest) = s_trimmed.strip_prefix('-') {
        (-1i64, rest)
    } else {
        (1i64, s_trimmed)
    };
    if digits_part.is_empty() {
        return (0, false);
    }
    let (radix, digits) = if let Some(rest) = digits_part.strip_prefix("0x").or_else(|| digits_part.strip_prefix("0X")) {
        (16, rest)
    } else if digits_part.starts_with('0') && digits_part.len() > 1 {
        (8, digits_part)
    } else {
        (10, digits_part)
    };
    if digits.is_empty() {
        return (0, false);
    }
    match i64::from_str_radix(digits, radix) {
        Ok(val) => (val.wrapping_mul(sign), true),
        Err(_) => (0, false),
    }
}

#[allow(non_snake_case)]
pub fn main() {
    let mut v = "sound.wav".to_string();
    let args: Vec<String> = std::env::args().skip(1).collect();

    for arg in args {
        let (val, consumed) = strtol_c(&arg);
        let mut x_guard = X.lock().unwrap();
        if consumed && val != 0 {
            if *x_guard == 0 {
                *x_guard = (val as i32).wrapping_mul(H);
            }
        } else {
            v = arg;
        }
    }

    {
        let mut x_guard = X.lock().unwrap();
        if *x_guard == 0 {
            *x_guard = H.wrapping_mul(300);
        }
    }

    {
        let mut i_guard = I.lock().unwrap();
        let mut v_guard = V.lock().unwrap();
        for k in (0..P).rev() {
            let mut s = [0.0f64; 6];
            let j = 28098_i32;
            v_guard[k as usize] = j;
            let mut ik = vec![0.0f64; j as usize];
            for i in 0..j {
                let rand_val = (rand() as f64) / 2147483647.0 - 0.5;
                let f_val = F(
                    &mut s,
                    0.998,
                    0.99950000000000006,
                    0.031600000000000003,
                    rand_val,
                );
                ik[i as usize] = f_val
                    * (0.10000000000000001f64).powf((i as f64) * 8.0 / (H as f64))
                    - 7.9999999999999996e-6;
            }
            i_guard[k as usize] = ik;
        }
    }

    G(0);

    {
        let mut i_guard = I.lock().unwrap();
        let mut v_guard = V.lock().unwrap();
        let j_guard = J.lock().unwrap();
        let w_guard = W.lock().unwrap();
        for k in (0..P).rev() {
            i_guard[k as usize] = vec![0.0f64; 300000];
            for i in (0..15_i32).rev() {
                let a = i.wrapping_mul(P).wrapping_add((k.wrapping_add(i)).wrapping_rem(P));
                let b = rand().wrapping_rem(3000);
                let mut j = w_guard[a as usize];
                while j > 0 {
                    j = j.wrapping_sub(1);
                    let idx = (j.wrapping_add(b)) as usize;
                    if idx >= i_guard[k as usize].len() {
                        i_guard[k as usize].resize(idx + 1, 0.0);
                    }
                    i_guard[k as usize][idx] +=
                        j_guard[a as usize][j as usize] * (0.63f64).powf(i as f64);
                    let new_v = v_guard[k as usize].max(j.wrapping_add(b).wrapping_add(1));
                    v_guard[k as usize] = new_v;
                }
            }
        }
    }

    G(1);

    let x_val = *X.lock().unwrap();
    let mut w: Box<dyn Write> = if v.as_bytes().first() == Some(&b'-') {
        Box::new(std::io::BufWriter::new(std::io::stdout()))
    } else {
        Box::new(std::io::BufWriter::new(std::fs::File::create(&v).unwrap()))
    };

    let c_header = [
        1179011410_i32,
        x_val.wrapping_mul(4).wrapping_add(36),
        1163280727,
        544501094,
        16,
        131073,
        H,
        H.wrapping_mul(4),
        (1 << 20) | 4,
        1635017060,
        x_val.wrapping_mul(4),
    ];
    let mut header_bytes = [0u8; 44];
    for i in 0..44 {
        header_bytes[i] = ((c_header[i / 4] >> ((i % 4) * 8)) & 0xff) as u8;
    }
    w.write_all(&header_bytes).unwrap();

    let mut u_guard = U.lock().unwrap();
    let mut n_guard = N.lock().unwrap();
    let j_guard = J.lock().unwrap();
    let w_guard = W.lock().unwrap();
    let mut q_guard = Q.lock().unwrap();
    let mut s_guard = S.lock().unwrap();
    let mut t_guard = T.lock().unwrap();
    let mut m_guard = M.lock().unwrap();
    let mut k_guard = K.lock().unwrap();
    let mut o_guard = O.lock().unwrap();

    let mut x: f64;
    let mut y: f64;
    let mut z: f64;
    let mut e: f64;
    let mut f = [0.0f64; 7];
    let mut g: f64;
    let mut a: i32;
    let mut b: i32;
    let mut c: i32;
    let mut d: i32;
    let mut j: i32;
    let h = [750912_i32, 619552, 553760, 685360];
    let mut n = [0_i32; 256];
    let mut o: i32 = 0;
    let mut l: i32 = 0;
    let mut m: i32 = 0;
    let mut t: i32 = 0;
    let mut u: i32 = 0;

    for i in 0..x_val {
        for k in (0..3_i32).rev() {
            let mut j_val = u_guard[(k + 3) as usize];
            if j_val == 0 || u_guard[k as usize] > w_guard[j_val as usize] {
                j_val = 4 * P + rand().wrapping_rem(6 * P);
                u_guard[(k + 3) as usize] = j_val;
                n_guard[k as usize] = 1.0 + (rand() as f64) / 2147483647.0 / 3.0;
                u_guard[k as usize] = 0;
            }
            let a_val = (u_guard[k as usize] as f64 * n_guard[k as usize]) as i32;
            f[k as usize] = if a_val < w_guard[j_val as usize] {
                j_guard[j_val as usize][a_val as usize]
            } else {
                0.0
            };
            u_guard[k as usize] = u_guard[k as usize].wrapping_add(1);
        }

        *q_guard = *q_guard * 0.95999999999999996 + (rand() as f64) / 2147483647.0 - 0.5;
        x = (rand() as f64) / 2147483647.0 - 0.5;
        *s_guard = *s_guard * 0.98999999999999999 + x;
        *t_guard = *t_guard * 0.80000000000000004 + x;

        let rand_val = (rand() as f64) / 2147483647.0 - 0.5;
        e = F(
            &mut m_guard[..],
            0.69999999999999996,
            0.70999999999999996,
            0.70999999999999996,
            rand_val,
        ) * 0.59999999999999998
            + 11.0 * (m_guard[1] - 2.0 * m_guard[3] + m_guard[5]);

        for k in (0..4_i32).rev() {
            let rv = (rand() as f64) / 2147483647.0 - 0.5;
            f[(k + 3) as usize] = F(
                &mut k_guard[k as usize],
                1.0 - 1.0000000000000001e-5,
                1.0,
                0.0,
                rv,
            );
        }

        let period = H.wrapping_mul(60);
        if i.wrapping_rem(period) < 1 {
            l = rand().wrapping_rem(4);
            m = 8_i32.wrapping_add(rand().wrapping_rem(4));
            m = m.wrapping_add((m > 10) as i32);
            t = 2_i32.wrapping_add(rand().wrapping_rem(10));
            u = 2_i32.wrapping_add(rand().wrapping_rem(10));
            o = 0;
        }

        g = 0.0;
        c = (i.wrapping_sub(H.wrapping_mul(10))).wrapping_rem(period);
        a = H / 4;
        j = c / a;

        if !(c < 0 || c.wrapping_rem(a) != 0 || c > H.wrapping_mul(40)) {
            x = (1.0f64).min(
                ((H.wrapping_mul(45).wrapping_sub(c)) as f64) * 0.10000000000000001
                    / (H as f64),
            );
            a = if o < m {
                -1
            } else {
                n[(o.wrapping_sub(m)) as usize]
            };
            d = m.wrapping_mul(8);
            b = ((j.wrapping_rem(d)) < m) as i32;
            a = if b != 0 {
                if o < d {
                    -1
                } else {
                    n[(o.wrapping_sub(d)) as usize]
                }
            } else {
                a
            };
            a = if a < 0
                || (if j.wrapping_rem(m.wrapping_mul(4)) < m && b == 0 {
                    (rand() as f64) / 2147483647.0 < 0.5
                } else {
                    (rand() as f64) / 2147483647.0 < 0.20000000000000001
                }) {
                rand().wrapping_rem(5)
            } else {
                a
            };
            a = if (rand() as f64) / 2147483647.0 < 0.10000000000000001 {
                (a.wrapping_rem(5)).wrapping_add(5)
            } else {
                a
            };
            n[(o as usize) & 0xff] = a;
            o = o.wrapping_add(1);

            b = if ((H.wrapping_mul(40).wrapping_sub(c)) as f64)
                < 8.0 * (H as f64) * (rand() as f64) / 2147483647.0
            {
                1
            } else {
                0
            };
            d = j.wrapping_rem(m);
            c = d.wrapping_mul(t).wrapping_rem(P);

            let cond1 = c < 3_i32.wrapping_add(((j / m / 2) ^ u).wrapping_rem(4));
            let cond2 = (((j.wrapping_add(u)) / m).wrapping_rem(2) != 0) && (c > 11);

            if cond1 || cond2 {
                if b != 0 {
                    o_guard[0] += x * (rand() as f64) / 2147483647.0;
                } else {
                    o_guard[a as usize] += x * (rand() as f64) / 2147483647.0;
                    c = d.wrapping_rem(3);
                    if c != 0 {
                        c = o
                            .wrapping_sub(7)
                            .wrapping_sub(6_i32.wrapping_mul(c));
                        if c >= 0 {
                            let idx = n[(c as usize) & 0xff] as usize;
                            o_guard[idx] += x * (rand() as f64) / 2147483647.0;
                        }
                    }
                }
            }
            o_guard[0] += 0.40000000000000002 * x * (if d == 0 { 1.0 } else { 0.0 });
        }

        for k in (0..10_i32).rev() {
            let exponent = (k / 5) as f64
                + (((h[l as usize] >> ((k % 5) * 4)).wrapping_rem(16)) as f64) / 12.0;
            let angle = (2.0f64).powf(exponent) / 48.0 * (i as f64);
            o_guard[k as usize] *= 1.0 - 4.0000000000000003e-5;
            let f_val = F(
                &mut k_guard[(k + 8) as usize],
                0.98999999999999999,
                1.0,
                0.0,
                o_guard[k as usize],
            );
            g += angle.sin() * f_val;
        }

        let mut out_buf = [0u8; 4];
        for k in (0..2_i32).rev() {
            j = 2 * k - 1;
            x = f[0] + (f[1] + f[2]) / 2.0 + (f[1] - f[2]) * (j as f64) / 5.0;
            y = F(&mut k_guard[(k + 4) as usize], 1.0 - 1.0e-4, 1.0, 0.0, x.abs());
            x += y * *t_guard / 1.0e4
                + F(&mut k_guard[(k + 6) as usize], 1.0 - 5.0000000000000002e-5, 1.0, 0.0, y)
                    * e
                    / 1.0e7
                + (*q_guard * (1.5f64).powf(f[3] + (j as f64) * f[5] / 9.0)
                    + *s_guard * (1.5f64).powf(f[4] + (j as f64) * f[6] / 9.0))
                    / 32.0;
            x = x / 9.0 + g / 400.0;
            z = ((i as f64) / 1.0e5).min((((x_val - i) as f64) / 2.0e5).min(1.0));

            j = (z * z * (3.0 - 2.0 * z) * x / (1.0 + x * x).sqrt() * 32768.0) as i32;

            let out_idx = (1 - k) as usize * 2;
            out_buf[out_idx] = (j & 0xff) as u8;
            out_buf[out_idx + 1] = ((j >> 8) & 0xff) as u8;
        }
        w.write_all(&out_buf).unwrap();
    }

    w.flush().unwrap();
}