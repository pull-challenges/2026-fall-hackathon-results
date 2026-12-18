use std::io::Write;

extern "C" {
    fn rand() -> std::os::raw::c_int;
    fn srand(seed: std::os::raw::c_uint);
}

#[cfg(windows)]
const RAND_MAX: f64 = 32767.0;
#[cfg(not(windows))]
const RAND_MAX: f64 = 2147483647.0;

const P: usize = 13;
const H: i32 = 44100;

#[inline]
fn r() -> i32 {
    unsafe { rand() as i32 }
}

#[inline]
fn rand_f64() -> f64 {
    r() as f64 / RAND_MAX
}

fn filter(s: &mut [f64], e: f64, x: f64, y: f64, v: f64) -> f64 {
    let f = [e, e * e, e * e * e];

    let t0 = s[0];
    s[0] = (s[0] * x - s[1] * y) * f[0] + v;
    s[1] = (t0 * y + s[1] * x) * f[0];

    let t2 = s[2];
    s[2] = (s[2] * x - s[3] * y) * f[1] + v;
    s[3] = (t2 * y + s[3] * x) * f[1];

    let t4 = s[4];
    s[4] = (s[4] * x - s[5] * y) * f[2] + v;
    s[5] = (t4 * y + s[5] * x) * f[2];

    (1.0 - e).max(0.0).sqrt() * 20.0 * (s[0] - 2.0 * s[2] + s[4])
}

fn g_func(a: i32, i_bufs: &[Vec<f64>], j_bufs: &mut [Vec<f64>], v_lens: &[i32], w_lens: &mut [i32]) {
    for i in 0..(15 - 5 * a) as usize {
        for k in (0..P).rev() {
            let h = (r() % P as i32) as usize;
            let (d, mut e, mut f, mut c) = if a != 0 {
                let d = rand_f64() * H as f64 / 2.0;
                let e = 1.0;
                let f = 1.0 + rand_f64() / 5.0;
                (d, e, f, 0.3)
            } else {
                let d = (0.2 + rand_f64()) * H as f64 / 3.0 * 1.1_f64.powi(i as i32);
                let e = 1.2 + rand_f64() / 10.0;
                let f = 1.3 + rand_f64() / 5.0;
                (d, e, f, 0.5)
            };

            if r() % 2 != 0 {
                std::mem::swap(&mut e, &mut f);
            }
            let g = c + rand_f64();
            c += rand_f64();

            let (p_k, p_h, b_k, b_h) = if i == 0 {
                (v_lens[k] as usize, v_lens[h] as usize, &i_bufs[k], &i_bufs[h])
            } else {
                let prev_l = (i - 1) * P;
                (
                    w_lens[prev_l + k] as usize,
                    w_lens[prev_l + h] as usize,
                    &j_bufs[prev_l + k],
                    &j_bufs[prev_l + h],
                )
            };

            let j = ((p_k as f64 / e).max(p_h as f64 / f + d) as usize) + 1;
            let l = i * P;
            w_lens[l + k] = j as i32;
            let mut o = vec![0.0f64; j];

            for idx in (0..j).rev() {
                let m = (idx as f64 * e) as usize;
                let n = ((idx as f64 - d).max(0.0) * f) as usize;
                let val_k = if m < p_k { b_k[m] } else { 0.0 };
                let val_h = if n < p_h { b_h[n] } else { 0.0 };
                o[idx] = g * val_k + c * val_h;
            }
            j_bufs[l + k] = o;
        }
    }
}

fn parse_strtol(s: &str) -> Option<i32> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i32::from_str_radix(hex, 16).ok()
    } else if s.starts_with('0') && s.len() > 1 && s.chars().all(|c| ('0'..='7').contains(&c)) {
        i32::from_str_radix(s, 8).ok()
    } else {
        s.parse::<i32>().ok()
    }
}

fn main() -> std::io::Result<()> {
    unsafe {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as u32)
            .unwrap_or(0);
        srand(t);
    }

    let mut filename = "sound.wav".to_string();
    let mut x_len: i32 = 0;

    for arg in std::env::args().skip(1) {
        if let Some(val) = parse_strtol(&arg) {
            if val != 0 {
                if x_len != 0 {
                    unsafe { srand(val as u32) };
                } else {
                    x_len = val * H;
                }
                continue;
            }
        }
        filename = arg;
    }

    if x_len == 0 {
        x_len = H * 300;
    }

    let mut i_bufs: Vec<Vec<f64>> = vec![Vec::new(); 13];
    let mut j_bufs: Vec<Vec<f64>> = vec![Vec::new(); 195];
    let mut v_lens = [0i32; 13];
    let mut w_lens = [0i32; 195];

    for k in (0..P).rev() {
        let mut s = [0.0f64; 6];
        let j = 28098;
        v_lens[k] = j as i32;
        let mut ik = vec![0.0f64; j];
        for i in 0..j {
            ik[i] = filter(&mut s, 0.998, 0.9995, 0.0316, rand_f64() - 0.5)
                * 0.1_f64.powf(i as f64 * 8.0 / H as f64)
                - 8e-6;
        }
        i_bufs[k] = ik;
    }

    g_func(0, &i_bufs, &mut j_bufs, &v_lens, &mut w_lens);

    for k in (0..P).rev() {
        let mut ik = vec![0.0f64; 300_000];
        for i in (0..15).rev() {
            let a = i * P + (k + i) % P;
            let b = (r() % 3000) as usize;
            let wa = w_lens[a] as usize;
            for j in (0..wa).rev() {
                let idx = j + b;
                v_lens[k] = v_lens[k].max((idx + 1) as i32);
                if idx >= ik.len() {
                    ik.resize(idx + 1, 0.0);
                }
                ik[idx] += j_bufs[a][j] * 0.63_f64.powi(i as i32);
            }
        }
        i_bufs[k] = ik;
    }

    g_func(1, &i_bufs, &mut j_bufs, &v_lens, &mut w_lens);

    let mut w: Box<dyn Write> = if filename.starts_with('-') {
        Box::new(std::io::BufWriter::new(std::io::stdout()))
    } else {
        Box::new(std::io::BufWriter::new(std::fs::File::create(&filename)?))
    };

    let header: [u32; 11] = [
        1179011410,
        (x_len * 4 + 36) as u32,
        1163280727,
        544501094,
        16,
        131073,
        H as u32,
        (H * 4) as u32,
        ((1 << 20) | 4) as u32,
        1635017060,
        (x_len * 4) as u32,
    ];
    for val in &header {
        w.write_all(&val.to_le_bytes())?;
    }

    let mut k_state = [[0.0f64; 6]; 18];
    let mut m_state = [0.0f64; 6];
    let mut n_factors = [0.0f64; 3];
    let mut o_notes = [0.0f64; 10];
    let mut q = 0.0f64;
    let mut s = 0.0f64;
    let mut t_state = 0.0f64;
    let mut u_indices = [0i32; 6];
    let mut f_outs = [0.0f64; 7];

    let h_scales = [750912i32, 619552, 553760, 685360];
    let mut n_history = [0i32; 256];
    let mut o_ptr = 0i32;
    let mut l_scale = 0i32;
    let mut m_mod = 0i32;
    let mut t_param = 0i32;
    let mut u_param = 0i32;

    for i in 0..x_len {
        for k in (0..3).rev() {
            let mut j = u_indices[k + 3];
            if j == 0 || u_indices[k] > w_lens[j as usize] {
                j = 4 * P as i32 + r() % (6 * P as i32);
                u_indices[k + 3] = j;
                n_factors[k] = 1.0 + rand_f64() / 3.0;
                u_indices[k] = 0;
            }
            let a = (u_indices[k] as f64 * n_factors[k]) as usize;
            f_outs[k] = if a < w_lens[j as usize] as usize {
                j_bufs[j as usize][a]
            } else {
                0.0
            };
            u_indices[k] += 1;
        }

        q = q * 0.96 + rand_f64() - 0.5;
        let x_noise = rand_f64() - 0.5;
        s = s * 0.99 + x_noise;
        t_state = t_state * 0.8 + x_noise;

        let e_filt = filter(&mut m_state, 0.7, 0.71, 0.71, rand_f64() - 0.5) * 0.6
            + 11.0 * (m_state[1] - 2.0 * m_state[3] + m_state[5]);

        for k in (0..4).rev() {
            f_outs[k + 3] = filter(&mut k_state[k], 1.0 - 1e-5, 1.0, 0.0, rand_f64() - 0.5);
        }

        let a_block = H * 60;
        if i % a_block < 1 {
            l_scale = r() % 4;
            m_mod = 8 + r() % 4;
            m_mod += (m_mod > 10) as i32;
            t_param = 2 + r() % 10;
            u_param = 2 + r() % 10;
            o_ptr = 0;
        }

        let mut g = 0.0f64;
        let c_offset = (i - H * 10) % a_block;
        let a_quarter = H / 4;
        let j_quarter = c_offset / a_quarter;

        if !(c_offset < 0 || c_offset % a_quarter != 0 || c_offset > H * 40) {
            let x_env = (1.0_f64).min((H * 45 - c_offset) as f64 * 0.1 / H as f64);
            let mut a_note = if o_ptr < m_mod {
                -1
            } else {
                n_history[(o_ptr - m_mod) as usize]
            };
            let d_span = m_mod * 8;
            let b_flag = j_quarter % d_span < m_mod;
            a_note = if b_flag {
                if o_ptr < d_span {
                    -1
                } else {
                    n_history[(o_ptr - d_span) as usize]
                }
            } else {
                a_note
            };
            let choose_rand = if a_note < 0 {
                true
            } else if j_quarter % (m_mod * 4) < m_mod && !b_flag {
                rand_f64() < 0.5
            } else {
                rand_f64() < 0.2
            };
            a_note = if choose_rand { r() % 5 } else { a_note };
            a_note = if rand_f64() < 0.1 { a_note % 5 + 5 } else { a_note };
            n_history[o_ptr as usize] = a_note;
            o_ptr += 1;

            let b_flag2 = (H * 40 - c_offset) as f64 < 8.0 * H as f64 * rand_f64();
            let d_mod = j_quarter % m_mod;
            let c_mod = d_mod * t_param % P as i32;

            if c_mod < 3 + (((j_quarter / m_mod / 2) ^ u_param) % 4)
                || (((j_quarter + u_param) / m_mod % 2 != 0) && c_mod > 11)
            {
                if b_flag2 {
                    o_notes[0] += x_env * rand_f64();
                } else {
                    o_notes[a_note as usize] += x_env * rand_f64();
                    let rem = d_mod % 3;
                    if rem != 0 {
                        let prev_idx = o_ptr - 7 - 6 * rem;
                        if prev_idx >= 0 {
                            o_notes[n_history[prev_idx as usize] as usize] += x_env * rand_f64();
                        }
                    }
                }
            }
            if d_mod == 0 {
                o_notes[0] += 0.4 * x_env;
            }
        }

        for k in (0..10).rev() {
            let shift = (k % 5) * 4;
            let nibble = ((h_scales[l_scale as usize] >> shift) % 16) as f64;
            let exp = (k / 5) as f64 + nibble / 12.0;
            let freq = 2.0_f64.powf(exp) / 48.0 * (i as f64);
            o_notes[k] *= 1.0 - 4e-5;
            g += freq.sin() * filter(&mut k_state[k + 8], 0.99, 1.0, 0.0, o_notes[k]);
        }

        for k in (0..2).rev() {
            let j_ch = (2 * k - 1) as f64;
            let mut x_out = f_outs[0] + (f_outs[1] + f_outs[2]) / 2.0 + (f_outs[1] - f_outs[2]) * j_ch / 5.0;
            let y_filt = filter(&mut k_state[k + 4], 1.0 - 1e-4, 1.0, 0.0, x_out.abs());
            x_out += y_filt * t_state / 1e4
                + filter(&mut k_state[k + 6], 1.0 - 5e-5, 1.0, 0.0, y_filt) * e_filt / 1e7
                + (q * 1.5_f64.powf(f_outs[3] + j_ch * f_outs[5] / 9.0)
                    + s * 1.5_f64.powf(f_outs[4] + j_ch * f_outs[6] / 9.0))
                    / 32.0;
            x_out = x_out / 9.0 + g / 400.0;
            let z_fade = (i as f64 / 1e5).min(((x_len - i) as f64 / 2e5).min(1.0));
            let sample = (z_fade * z_fade * (3.0 - 2.0 * z_fade) * x_out / (1.0 + x_out * x_out).sqrt() * 32768.0) as i32;

            w.write_all(&[sample as u8, (sample >> 8) as u8])?;
        }
    }

    w.flush()?;
    Ok(())
}