pub static Y: i32 = 48;

pub const E: i32 = 10;

use std::sync::atomic::AtomicI8;

pub static q: AtomicI8 = AtomicI8::new(0);

use std::sync::atomic::AtomicPtr;

pub static l: AtomicPtr<i8> = AtomicPtr::new(std::ptr::null_mut());

use std::sync::atomic::AtomicI32;

pub static S: AtomicI32 = AtomicI32::new(0);

use std::sync::Mutex;

pub static Z: Mutex<[i8; 8388608]> = Mutex::new([0; 8388608]);

pub static h: &[u8] = b"0123456789\x8c='  \n+ABCDEFGHI\x96.)   -JKLMNOPQR\xe2$*    /STUVWXYZ|,(\x00P%d %d %d %d \x00 \x0c   \t\x0c \x0c\t \x0c\t\x0c\x0c    \x0c\t\t\t\x0c \t \x0c  \x0c\t\t  \x0c\t\t\t\x0c\t \0";

pub static W: Mutex<f32> = Mutex::new(0.0);

pub static Q: AtomicI32 = AtomicI32::new(0);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct p {
    pub re: f32,
    pub im: f32,
}

pub static j: AtomicPtr<i32> = AtomicPtr::new(std::ptr::null_mut());

pub static A: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

pub static P: AtomicI32 = AtomicI32::new(0);

pub static u: AtomicI32 = AtomicI32::new(0);

pub static m: AtomicI32 = AtomicI32::new(0);

pub static F: AtomicI32 = AtomicI32::new(0);

pub static H: AtomicI32 = AtomicI32::new(0);

pub static R: AtomicI32 = AtomicI32::new(0);

pub static L: AtomicI32 = AtomicI32::new(0);

pub static X: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

pub static V: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

pub static k: [AtomicPtr<i8>; 8388608] = {
    const INIT: AtomicPtr<i8> = AtomicPtr::new(std::ptr::null_mut());
    [INIT; 8388608]
};

pub static O: AtomicI32 = AtomicI32::new(0);

pub static C: AtomicI32 = AtomicI32::new(0);

pub static B: Mutex<[i8; 8388608]> = Mutex::new([0; 8388608]);

pub static M: AtomicI32 = AtomicI32::new(0);

pub static z: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

pub static x: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

pub static y: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

pub static w: Mutex<[i32; 8388608]> = Mutex::new([0; 8388608]);

#[allow(non_snake_case)]
pub fn c(z_val: i32) -> i32 {
    if z_val.wrapping_sub(Y) != 0 {
        let term1 = z_val
            .wrapping_div(16)
            .wrapping_add(z_val.wrapping_div(Y))
            .wrapping_add((z_val == 0) as i32 * 4);
        let term2 = if z_val.wrapping_rem(16).wrapping_sub(9) != 0 {
            let left_shift = z_val.wrapping_div(8).wrapping_rem(2).wrapping_shl(E as u32);
            let right_shift = if (z_val & 7) != 0 {
                4i32.wrapping_shl((z_val & 7) as u32)
            } else {
                0
            };
            left_shift | right_shift
        } else {
            2048
        };
        term1 | term2
    } else {
        0
    }
}

pub static D: AtomicI32 = AtomicI32::new(E);

pub static G: AtomicI32 = AtomicI32::new(E);

use std::sync::atomic::Ordering;

#[allow(non_snake_case)]
pub fn e() -> i32 {
    let mut ret_h: i32 = 0;
    let mut limit_l: i32 = 3;
    while {
        let q_val = q.load(Ordering::SeqCst) as i32;
        (q_val < E)
            | ((q_val.wrapping_sub(33) as u32) < 9)
            | ((q_val.wrapping_sub(50) as u32) < 8)
            | ((q_val.wrapping_sub(17) as u32) < 9)
    } {
        let q_val = q.load(Ordering::SeqCst) as i32;
        if limit_l != 0 {
            ret_h = ret_h.wrapping_mul(64).wrapping_add(q_val).wrapping_add(1);
            limit_l = limit_l.wrapping_sub(1);
        }
        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
        l.store(next_l, Ordering::SeqCst);

        let addr = next_l as usize;
        let next_q = if let Ok(b_guard) = B.lock() {
            let start = b_guard.as_ptr() as usize;
            let end = start.wrapping_add(b_guard.len());
            if addr >= start && addr < end {
                b_guard[addr.wrapping_sub(start)]
            } else if let Ok(z_guard) = Z.lock() {
                let z_start = z_guard.as_ptr() as usize;
                let z_end = z_start.wrapping_add(z_guard.len());
                if addr >= z_start && addr < z_end {
                    z_guard[addr.wrapping_sub(z_start)]
                } else {
                    let h_start = h.as_ptr() as usize;
                    let h_end = h_start.wrapping_add(h.len());
                    if addr >= h_start && addr < h_end {
                        h[addr.wrapping_sub(h_start)] as i8
                    } else {
                        0
                    }
                }
            } else {
                0
            }
        } else {
            0
        };
        q.store(next_q, Ordering::SeqCst);
    }
    ret_h
}

fn read_byte(ptr: *mut i8) -> i8 {
    let addr = ptr as usize;
    if let Ok(b_guard) = B.lock() {
        let start = b_guard.as_ptr() as usize;
        let end = start.wrapping_add(b_guard.len());
        if addr >= start && addr < end {
            return b_guard[addr.wrapping_sub(start)];
        }
    }
    if let Ok(z_guard) = Z.lock() {
        let z_start = z_guard.as_ptr() as usize;
        let z_end = z_start.wrapping_add(z_guard.len());
        if addr >= z_start && addr < z_end {
            return z_guard[addr.wrapping_sub(z_start)];
        }
    }
    let h_start = h.as_ptr() as usize;
    let h_end = h_start.wrapping_add(h.len());
    if addr >= h_start && addr < h_end {
        return h[addr.wrapping_sub(h_start)] as i8;
    }
    0
}

#[allow(non_snake_case)]
pub fn f() -> f32 {
    let mut z_buf = [0u8; 33];
    let cur_l = l.load(Ordering::SeqCst);
    for k_idx in 0..32 {
        let byte = read_byte(cur_l.wrapping_add(k_idx));
        let h_idx = (byte as u8) as usize;
        z_buf[k_idx] = if h_idx < h.len() { h[h_idx] } else { 0 };
    }
    z_buf[32] = 0;

    if let Ok(mut z_guard) = Z.lock() {
        for k_idx in 0..32 {
            z_guard[k_idx] = z_buf[k_idx] as i8;
        }
        z_guard[32] = 0;
    }

    let mut idx = 0;
    while idx < 32
        && (z_buf[idx] == b' '
            || z_buf[idx] == b'\t'
            || z_buf[idx] == b'\n'
            || z_buf[idx] == b'\r'
            || z_buf[idx] == 11
            || z_buf[idx] == 12)
    {
        idx += 1;
    }

    let sign_start = idx;
    if idx < 32 && (z_buf[idx] == b'+' || z_buf[idx] == b'-') {
        idx += 1;
    }

    let mut has_digits = false;
    while idx < 32 && z_buf[idx].is_ascii_digit() {
        has_digits = true;
        idx += 1;
    }
    if idx < 32 && z_buf[idx] == b'.' {
        idx += 1;
        while idx < 32 && z_buf[idx].is_ascii_digit() {
            has_digits = true;
            idx += 1;
        }
    }

    let mut consumed = 0;
    let mut parsed_val = 0.0f32;
    if has_digits {
        let exp_save = idx;
        if idx < 32 && (z_buf[idx] == b'e' || z_buf[idx] == b'E') {
            idx += 1;
            if idx < 32 && (z_buf[idx] == b'+' || z_buf[idx] == b'-') {
                idx += 1;
            }
            let exp_digits_start = idx;
            while idx < 32 && z_buf[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx == exp_digits_start {
                idx = exp_save;
            }
        }
        consumed = idx;
        if let Ok(s) = std::str::from_utf8(&z_buf[sign_start..consumed]) {
            if let Ok(val) = s.parse::<f32>() {
                parsed_val = val;
            }
        }
    }

    if let Ok(mut w_guard) = W.lock() {
        *w_guard = parsed_val;
    }

    let q_val = (consumed as i32).wrapping_sub(1);
    Q.store(q_val, Ordering::SeqCst);

    let l_after_q = cur_l.wrapping_offset(q_val as isize);
    l.store(l_after_q, Ordering::SeqCst);

    let next_l = l_after_q.wrapping_add(1);
    l.store(next_l, Ordering::SeqCst);
    let next_q = read_byte(next_l);
    q.store(next_q, Ordering::SeqCst);

    let q_byte = next_q as i32;
    let cond1 = (q_byte.wrapping_sub(33) as u32) < 9;
    let cond2 = (q_byte.wrapping_sub(50) as u32) < 8;
    let cond3 = (q_byte.wrapping_sub(17) as u32) < 9;
    let cond_val = if cond1 | cond2 | cond3 { 1i32 } else { 0i32 };

    let z_q = if q_val >= 0 && (q_val as usize) < 32 {
        z_buf[q_val as usize] as i32
    } else {
        0
    };
    let term = if q_val < 0 || z_q.wrapping_sub(46) != 0 {
        0i32
    } else {
        cond_val
    };
    let sub = term.wrapping_add(1);

    let l_adj = next_l.wrapping_offset(-(sub as isize));
    l.store(l_adj, Ordering::SeqCst);

    let final_l = l_adj.wrapping_add(1);
    l.store(final_l, Ordering::SeqCst);
    let final_q = read_byte(final_l);
    q.store(final_q, Ordering::SeqCst);

    parsed_val
}

pub static T: Mutex<[p; 8388608]> = Mutex::new([p { re: 0.0, im: 0.0 }; 8388608]);

pub static n: AtomicPtr<i8> = AtomicPtr::new(std::ptr::null_mut());

fn c_pow(a: p, b: p) -> p {
    let r = a.re.hypot(a.im);
    if r == 0.0 {
        return p { re: 0.0, im: 0.0 };
    }
    let theta = a.im.atan2(a.re);
    let ln_r = r.ln();
    let real_part = b.re * ln_r - b.im * theta;
    let imag_part = b.im * ln_r + b.re * theta;
    let exp_r = real_part.exp();
    p {
        re: exp_r * imag_part.cos(),
        im: exp_r * imag_part.sin(),
    }
}

fn c_div(a: p, b: p) -> p {
    let denom = b.re * b.re + b.im * b.im;
    p {
        re: (a.re * b.re + a.im * b.im) / denom,
        im: (a.im * b.re - a.re * b.im) / denom,
    }
}

fn c_mul(a: p, b: p) -> p {
    p {
        re: a.re * b.re - a.im * b.im,
        im: a.re * b.im + a.im * b.re,
    }
}

#[allow(non_snake_case)]
pub fn g(v_val: i32) -> p {
    let advance_l = || -> i8 {
        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
        l.store(next_l, Ordering::SeqCst);
        let next_q = read_byte(next_l);
        q.store(next_q, Ordering::SeqCst);
        next_q
    };

    let mut p_val: p;
    let mut b_val = p { re: 0.0, im: 0.0 };
    let mut h_val: i32;
    let mut u_val = 1i32;
    let mut g_val: f32 = 0.0;
    let mut j_val: f32 = 0.0;

    let q_cur = q.load(Ordering::SeqCst) as i32;
    let l1 = read_byte(l.load(Ordering::SeqCst).wrapping_add(1)) as i32;

    if v_val != 0 && ((q_cur == 27) & (l1 == 37)) {
        let new_l = l.load(Ordering::SeqCst).wrapping_add(4);
        l.store(new_l, Ordering::SeqCst);
        advance_l();
        let res = g(1);
        p_val = p {
            re: if res.re == 0.0 && res.im == 0.0 { 1.0 } else { 0.0 },
            im: 0.0,
        };
    } else if (v_val > 2) & (q_cur == 32) {
        advance_l();
        let res = g(4);
        p_val = p {
            re: -res.re,
            im: -res.im,
        };
    } else if v_val > 5 {
        if q.load(Ordering::SeqCst) as i32 == 60 {
            advance_l();
            p_val = g(0);
            advance_l();
        } else {
            p_val = p { re: f(), im: 0.0 };
            if Q.load(Ordering::SeqCst) < 0 {
                h_val = e();
                if let Ok(t_guard) = T.lock() {
                    let idx = ((h_val as usize) % t_guard.len()) as usize;
                    p_val = t_guard[idx];
                }
                if q.load(Ordering::SeqCst) as i32 == 60 {
                    advance_l();
                    p_val = g(0);
                    if q.load(Ordering::SeqCst) as i32 == 59 {
                        advance_l();
                        b_val = g(3);
                    }
                    advance_l();
                    h_val = h_val.wrapping_rem(28);
                    g_val = p_val.re;
                    Q.store(g_val as i32, Ordering::SeqCst);
                    j_val = b_val.re;
                    p_val = if h_val != 20 {
                        if h_val != 25 {
                            if h_val != 19 {
                                if h_val != 15 {
                                    if h_val != 3 {
                                        if h_val != 23 {
                                            if h_val != 11 {
                                                if h_val != 4 {
                                                    if h_val != E {
                                                        p { re: g_val, im: 0.0 }
                                                    } else {
                                                        p { re: g_val.sin(), im: 0.0 }
                                                    }
                                                } else {
                                                    p {
                                                        re: Q.load(Ordering::SeqCst) as f32,
                                                        im: 0.0,
                                                    }
                                                }
                                            } else {
                                                p { re: g_val.abs(), im: 0.0 }
                                            }
                                        } else {
                                            p { re: g_val.ln(), im: 0.0 }
                                        }
                                    } else {
                                        p { re: g_val % j_val, im: 0.0 }
                                    }
                                } else {
                                    p { re: p_val.re.hypot(p_val.im), im: 0.0 }
                                }
                            } else {
                                p { re: g_val.cos(), im: 0.0 }
                            }
                        } else {
                            j_val = p_val.im;
                            p { re: j_val, im: 0.0 }
                        }
                    } else {
                        p { re: g_val, im: j_val }
                    };
                }
            }
        }
    } else {
        p_val = g(v_val.wrapping_add(1));
    }

    loop {
        if u_val != 0 {
            g_val = p_val.re;
        }
        let e_cur = l.load(Ordering::SeqCst);
        let q_now = q.load(Ordering::SeqCst) as i32;
        if q_now == 27 {
            u_val = 1;
            let q_next = advance_l() as i32;
            h_val = if q_next != 38 {
                if q_next != 17 {
                    2i32.wrapping_add(e().wrapping_rem(13).wrapping_mul(64))
                } else {
                    25
                }
            } else {
                80
            };
        } else {
            u_val = 0;
            h_val = if q_now != 44 {
                if q_now != 49 {
                    if q_now != 16 {
                        if q_now != 32 {
                            7
                        } else {
                            259
                        }
                    } else {
                        451
                    }
                } else {
                    516
                }
            } else {
                let l1_byte = read_byte(l.load(Ordering::SeqCst).wrapping_add(1)) as i32;
                if l1_byte != 44 {
                    580
                } else {
                    333
                }
            };
        }

        if (h_val.wrapping_sub(v_val) & 7) != 0 {
            l.store(e_cur, Ordering::SeqCst);
            q.store(read_byte(e_cur), Ordering::SeqCst);
            return p_val;
        }

        let shift = (h_val.wrapping_div(8) & 7) as isize;
        let new_l = l.load(Ordering::SeqCst).wrapping_offset(shift);
        l.store(new_l, Ordering::SeqCst);
        advance_l();

        b_val = g(v_val.wrapping_add(1));
        j_val = b_val.re;
        let op = h_val.wrapping_shr(6);
        p_val = match op {
            0 => p {
                re: if g_val != 0.0 && j_val != 0.0 { 1.0 } else { 0.0 },
                im: 0.0,
            },
            1 => p {
                re: if g_val != 0.0 || j_val != 0.0 { 1.0 } else { 0.0 },
                im: 0.0,
            },
            2 => p {
                re: if g_val > j_val { 1.0 } else { 0.0 },
                im: 0.0,
            },
            3 => p {
                re: if g_val < j_val { 1.0 } else { 0.0 },
                im: 0.0,
            },
            4 => p {
                re: p_val.re - b_val.re,
                im: p_val.im - b_val.im,
            },
            5 => c_pow(p_val, b_val),
            6 => p {
                re: if g_val == j_val { 1.0 } else { 0.0 },
                im: 0.0,
            },
            7 => p {
                re: p_val.re + b_val.re,
                im: p_val.im + b_val.im,
            },
            8 => c_div(p_val, b_val),
            9 => c_mul(p_val, b_val),
            10 => p {
                re: if g_val != j_val { 1.0 } else { 0.0 },
                im: 0.0,
            },
            11 => p {
                re: if g_val >= j_val { 1.0 } else { 0.0 },
                im: 0.0,
            },
            _ => p {
                re: if g_val <= j_val { 1.0 } else { 0.0 },
                im: 0.0,
            },
        };
    }
}

pub static U: &Mutex<[p; 8388608]> = &T;

use std::io::Read;

fn write_byte(ptr: *mut i8, val: i8) {
    let addr = ptr as usize;
    if let Ok(mut b_guard) = B.lock() {
        let start = b_guard.as_ptr() as usize;
        let end = start.wrapping_add(b_guard.len());
        if addr >= start && addr < end {
            b_guard[addr.wrapping_sub(start)] = val;
            return;
        }
    }
    if let Ok(mut z_guard) = Z.lock() {
        let z_start = z_guard.as_ptr() as usize;
        let z_end = z_start.wrapping_add(z_guard.len());
        if addr >= z_start && addr < z_end {
            z_guard[addr.wrapping_sub(z_start)] = val;
        }
    }
}

fn read_a(ptr: *mut i32) -> i32 {
    let addr = ptr as usize;
    if let Ok(guard) = A.lock() {
        let start = guard.as_ptr() as usize;
        let end = start.wrapping_add(guard.len().wrapping_mul(4));
        if addr >= start && addr < end {
            return guard[(addr.wrapping_sub(start)) / 4];
        }
    }
    0
}

fn write_a(ptr: *mut i32, val: i32) {
    let addr = ptr as usize;
    if let Ok(mut guard) = A.lock() {
        let start = guard.as_ptr() as usize;
        let end = start.wrapping_add(guard.len().wrapping_mul(4));
        if addr >= start && addr < end {
            guard[(addr.wrapping_sub(start)) / 4] = val;
        }
    }
}

fn or_a(ptr: *mut i32, val: i32) {
    let addr = ptr as usize;
    if let Ok(mut guard) = A.lock() {
        let start = guard.as_ptr() as usize;
        let end = start.wrapping_add(guard.len().wrapping_mul(4));
        if addr >= start && addr < end {
            guard[(addr.wrapping_sub(start)) / 4] |= val;
        }
    }
}

fn get_b_str(offset: usize, max_len: Option<usize>) -> String {
    if let Ok(b_guard) = B.lock() {
        if offset >= b_guard.len() {
            return String::new();
        }
        let slice = &b_guard[offset..];
        let mut len = 0;
        while len < slice.len() && slice[len] != 0 {
            if let Some(max_l) = max_len {
                if len >= max_l {
                    break;
                }
            }
            len += 1;
        }
        slice[..len].iter().map(|&b| b as u8 as char).collect()
    } else {
        String::new()
    }
}

#[allow(non_snake_case, unused_assignments, unused_mut, unused_variables)]
pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut b_arg = args.len() as i32;

    if n.load(Ordering::SeqCst).is_null() {
        if let Ok(mut b_guard) = B.lock() {
            n.store(b_guard.as_mut_ptr(), Ordering::SeqCst);
        }
    }

    {
        let mut J_inner: i32 = 0;
        let mut r: i32;
        let mut y_inner: i32 = 0;

        if let Ok(mut a_guard) = A.lock() {
            j.store(a_guard.as_mut_ptr().wrapping_add(5), Ordering::SeqCst);
        }

        let stdin = std::io::stdin();
        let mut stdin_bytes = stdin.lock().bytes();

        loop {
            r = match stdin_bytes.next() {
                Some(Ok(byte)) => byte as i32,
                _ => -1,
            };

            let p_val = P.load(Ordering::SeqCst) as usize;
            if let Ok(mut z_guard) = Z.lock() {
                if p_val < z_guard.len() {
                    z_guard[p_val] = r as i8;
                }
            }

            if r == -1 {
                break;
            }

            let s_val = S.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
            if s_val < 3 {
                J_inner = J_inner.wrapping_add(r);
                D.store(
                    s_val.wrapping_sub(1).wrapping_mul(J_inner).wrapping_rem(9),
                    Ordering::SeqCst,
                );
            }

            if r == E {
                if D.load(Ordering::SeqCst) > 2 {
                    let parsed = if let Ok(z_guard) = Z.lock() {
                        let mut end = 1;
                        while end < z_guard.len()
                            && z_guard[end] != 0
                            && z_guard[end] != b'\n' as i8
                            && z_guard[end] != b'\r' as i8
                        {
                            end += 1;
                        }
                        let s = z_guard[1..end]
                            .iter()
                            .map(|&b| b as u8 as char)
                            .collect::<String>();
                        s.trim().parse::<f32>().unwrap_or(0.0)
                    } else {
                        0.0
                    };
                    let u_idx = u.fetch_add(1, Ordering::SeqCst) as usize;
                    if let Ok(mut t_guard) = T.lock() {
                        if u_idx < t_guard.len() {
                            t_guard[u_idx] = p {
                                re: parsed,
                                im: 0.0,
                            };
                        }
                    }
                }
                m.fetch_add(1, Ordering::SeqCst);
                if G.load(Ordering::SeqCst) > 19 {
                    if F.load(Ordering::SeqCst) != 0 {
                        let j_cur = j.load(Ordering::SeqCst);
                        let h_val = (read_a(j_cur) != 33) as i32;
                        H.store(h_val, Ordering::SeqCst);
                        let q_new = read_a(j_cur.wrapping_add(5)).wrapping_mul(h_val);
                        Q.store(q_new, Ordering::SeqCst);
                        let r_new = if q_new != 0 && q_new.wrapping_sub(4) != 0 {
                            q_new.wrapping_sub(4)
                        } else {
                            0
                        };
                        R.store(r_new, Ordering::SeqCst);
                        let l_new = (!r_new.wrapping_neg()) | 1;
                        L.store(l_new, Ordering::SeqCst);
                        write_a(j_cur.wrapping_add(5), 0);

                        for k_idx in 0..80i32 {
                            write_byte(n.load(Ordering::SeqCst).wrapping_offset(k_idx as isize), Y as i8);
                        }

                        let limit = 72i32.wrapping_sub(r_new.wrapping_mul(6));
                        for k_idx in 0..limit {
                            let p_new = read_a(j_cur.wrapping_offset((k_idx.wrapping_add(r_new.wrapping_mul(6))) as isize))
                                .wrapping_mul(h_val);
                            P.store(p_new, Ordering::SeqCst);
                            if p_new != 0 {
                                let mut inner_k = 0i32;
                                while inner_k < 64 && c(inner_k).wrapping_sub(p_new) != 0 {
                                    inner_k = inner_k.wrapping_add(1);
                                }
                                let l_old = L.fetch_add(1, Ordering::SeqCst);
                                write_byte(n.load(Ordering::SeqCst).wrapping_offset(l_old as isize), inner_k as i8);
                            }
                            if (k_idx == 4) & (r_new == 0) {
                                l.store(n.load(Ordering::SeqCst), Ordering::SeqCst);
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);

                                let f_res = f() as i32;
                                let u_val = u.load(Ordering::SeqCst);
                                if let Ok(mut v_guard) = V.lock() {
                                    if (u_val as usize) < v_guard.len() {
                                        v_guard[u_val as usize] = f_res;
                                    }
                                }
                                if let Ok(mut x_guard) = X.lock() {
                                    let f_idx = f_res as usize;
                                    if f_idx < x_guard.len() {
                                        x_guard[f_idx] = u_val;
                                    }
                                }
                                let u_old = u.fetch_add(1, Ordering::SeqCst) as usize;
                                if u_old < k.len() {
                                    k[u_old].store(l.load(Ordering::SeqCst), Ordering::SeqCst);
                                }
                            }
                        }

                        j.store(j.load(Ordering::SeqCst).wrapping_add(99), Ordering::SeqCst);
                        let l_inc = L.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                        n.store(n.load(Ordering::SeqCst).wrapping_offset(l_inc as isize), Ordering::SeqCst);
                    }
                    m.store(0, Ordering::SeqCst);
                    let f_cur = F.load(Ordering::SeqCst);
                    F.store((f_cur == 0) as i32, Ordering::SeqCst);
                }
                P.store(0, Ordering::SeqCst);
                G.store(0, Ordering::SeqCst);
            }

            if r == 45 {
                G.fetch_add(1, Ordering::SeqCst);
            }

            if r == 226 && (F.load(Ordering::SeqCst).wrapping_mul(m.load(Ordering::SeqCst)) != 0) {
                O.store(2, Ordering::SeqCst);
                let shift = (m.load(Ordering::SeqCst).wrapping_sub(1) & 31) as u32;
                or_a(
                    j.load(Ordering::SeqCst).wrapping_offset(P.load(Ordering::SeqCst).wrapping_sub(5) as isize),
                    1i32.wrapping_shl(shift),
                );
            }

            let o_dec = O.fetch_sub(1, Ordering::SeqCst).wrapping_sub(1);
            if o_dec < 0 {
                P.fetch_add(1, Ordering::SeqCst);
            }

            if (D.load(Ordering::SeqCst) == 0)
                & (r < 33)
                & (S.load(Ordering::SeqCst) > 465)
                & (y_inner < 603)
            {
                C.fetch_add(1, Ordering::SeqCst);
                let mut h_acc = H.load(Ordering::SeqCst).wrapping_mul(5);
                let term = if r > 13 {
                    0
                } else if r.wrapping_sub(9) != 0 {
                    if r.wrapping_sub(E) != 0 {
                        r.wrapping_sub(9)
                    } else {
                        4
                    }
                } else {
                    1
                };
                h_acc = h_acc.wrapping_add(term);
                H.store(h_acc, Ordering::SeqCst);

                let l_val = L.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                if l_val > 7 {
                    if let Ok(mut b_guard) = B.lock() {
                        for _ in 0..3 {
                            let idx = 219usize.wrapping_add(y_inner as usize);
                            if idx < b_guard.len() {
                                b_guard[idx] = (h_acc.wrapping_rem(64)) as i8;
                            }
                            y_inner = y_inner.wrapping_add(1);
                            h_acc = h_acc.wrapping_div(64);
                        }
                    }
                    H.store(h_acc, Ordering::SeqCst);
                    L.store(0, Ordering::SeqCst);
                }
            } else if C.load(Ordering::SeqCst) != 0 {
                let r_new = R.load(Ordering::SeqCst)
                    .wrapping_mul(4)
                    .wrapping_add(C.load(Ordering::SeqCst))
                    .wrapping_sub(1);
                R.store(r_new, Ordering::SeqCst);

                let q_old = Q.fetch_add(1, Ordering::SeqCst);
                if q_old > 1 {
                    let m_idx = M.load(Ordering::SeqCst) as usize;
                    if let Ok(mut b_guard) = B.lock() {
                        if m_idx < b_guard.len() {
                            let r_idx = (r_new as usize) % h.len();
                            b_guard[m_idx] = if m_idx < 38 { h[r_idx] as i8 } else { r_new as i8 };
                        }
                    }
                    M.fetch_add(1, Ordering::SeqCst);
                    R.store(0, Ordering::SeqCst);
                    Q.store(0, Ordering::SeqCst);
                }
                C.store(0, Ordering::SeqCst);
            }
        }
        M.fetch_add(y_inner, Ordering::SeqCst);
    }

    b_arg = b_arg.wrapping_sub(1);
    if b_arg != 0 {
        let arg1 = args.get(1).map(|s| s.as_bytes()).unwrap_or(&[]);
        let mut arg_idx = 0;
        if let Ok(mut b_guard) = B.lock() {
            for k_idx in 0..6usize {
                let b_val = if arg_idx < arg1.len() && arg1[arg_idx] != 0 {
                    let ch = arg1[arg_idx];
                    arg_idx += 1;
                    (ch as i32).wrapping_sub(Y) as i8
                } else {
                    Y as i8
                };
                if k_idx.wrapping_add(53) < b_guard.len() {
                    b_guard[k_idx.wrapping_add(53)] = b_val;
                }
            }
        }
    }

    let d_shifted = D.load(Ordering::SeqCst) >> 2;
    D.store(d_shifted, Ordering::SeqCst);
    if d_shifted != 0 {
        let u_val = u.load(Ordering::SeqCst);
        let s_val = ((u_val as f64 / 2.0).sqrt() as i32).wrapping_mul(2);
        S.store(s_val, Ordering::SeqCst);

        print!("P{} {} {} {} ", 2, s_val, s_val.wrapping_div(2), 255);

        let f_init = (d_shifted < 2) as i32;
        F.store(f_init, Ordering::SeqCst);

        let d_pow4_2 = d_shifted
            .wrapping_mul(d_shifted)
            .wrapping_mul(d_shifted)
            .wrapping_mul(d_shifted)
            .wrapping_mul(2);

        let mut rng_state: u64 = 0x1234_ABCD_330E;

        for k_outer in 0..d_pow4_2 {
            R.store(k_outer, Ordering::SeqCst);
            for k_inner in 0..u_val {
                H.store(k_inner, Ordering::SeqCst);

                rng_state = rng_state
                    .wrapping_mul(0x5DEECE66D)
                    .wrapping_add(0xB)
                    & 0xFFFF_FFFF_FFFF;
                let y_val = (rng_state as f64 / 281474976710656.0) as f32;

                let u_k = if let Ok(t_guard) = T.lock() {
                    t_guard[k_inner as usize % t_guard.len()].re
                } else {
                    0.0
                };
                let x_val = u_k;
                let mut w_val = u_k;

                if w_val != 0.0 {
                    let w64 = w_val as f64;
                    let term1 = if w64 < 0.3 {
                        0.3
                    } else if w64 < 0.5 {
                        4.0 * w64 - 0.9
                    } else {
                        1.1
                    };
                    let term2 = 1.9 * w64.ln() / w64.powf(0.03);
                    let term3 = if (y_val as f64) < 0.05 { 1.0 } else { 0.0 };
                    let term4 = ((x_val + y_val) as f64).cos();
                    w_val = (term1 - term2 - term3 - term4) as f32;
                }

                if F.load(Ordering::SeqCst) != 0 {
                    w_val = if x_val == 0.0 { 1.0 } else { 0.0 };
                }

                if let Ok(mut w_guard) = W.lock() {
                    *w_guard = w_val;
                }

                let k_idx = k_inner as usize;
                if let Ok(mut a_guard) = A.lock() {
                    if k_idx < a_guard.len() {
                        let cur_a = a_guard[k_idx];
                        a_guard[k_idx] = if k_outer.wrapping_rem(31) != 0 {
                            cur_a
                        } else if k_outer != 0 {
                            ((cur_a == 0) as i32).wrapping_mul(6)
                        } else {
                            (w_val > 0.0) as i32
                        };
                    }
                }

                let q_val = w_val as u32;
                let a_cur = if let Ok(a_guard) = A.lock() {
                    if k_idx < a_guard.len() { a_guard[k_idx] } else { 0 }
                } else {
                    0
                };

                if a_cur != 0 && q_val == (k_outer as u32) {
                    let r_coord = (k_inner.wrapping_rem(s_val)) as f32;
                    let n_coord = (k_inner.wrapping_div(s_val)) as f32;
                    let q_comp = p { re: r_coord, im: n_coord };

                    let limit = (12.0 * (w_val as f64) * (w_val as f64) / (d_shifted as f64)) as i32;
                    for k_sub in 0..limit {
                        let theta = (k_sub as f64 * 2.4 + (H.load(Ordering::SeqCst) as f64) * 7.8) as f32;
                        let factor = ((k_sub as f64).sqrt() * 0.45) as f32;
                        let p_comp = p {
                            re: q_comp.re + factor * theta.cos(),
                            im: q_comp.im + factor * theta.sin(),
                        };

                        let mut n_sub = (1.0 + p_comp.re) as u32;
                        let mut e_sub = (1.0 + p_comp.im) as u32;

                        e_sub = e_sub.wrapping_sub(1);
                        n_sub = n_sub.wrapping_sub(1);

                        let k_target = (e_sub.wrapping_mul(s_val as u32).wrapping_add(n_sub)) as usize;

                        if n_sub < (s_val as u32) && e_sub < ((s_val.wrapping_div(2)) as u32) {
                            if let Ok(mut a_guard) = A.lock() {
                                if k_target < a_guard.len() {
                                    let threshold = (16i32.wrapping_div(d_shifted)).wrapping_shr(d_shifted as u32);
                                    if a_guard[k_target] < threshold {
                                        let f_val = F.load(Ordering::SeqCst);
                                        a_guard[k_target] = a_guard[k_target].wrapping_mul(f_val).wrapping_add(f_val);
                                    }
                                }
                            }
                        }
                    }

                    if F.load(Ordering::SeqCst) == 0 {
                        if let Ok(mut a_guard) = A.lock() {
                            if k_idx < a_guard.len() {
                                a_guard[k_idx] = 3;
                            }
                        }
                    }
                }
            }
        }

        for k_idx in 0..u_val {
            let out_val = if b_arg != 0 {
                let u_k = if let Ok(t_guard) = T.lock() {
                    t_guard[k_idx as usize % t_guard.len()].re
                } else {
                    0.0
                };
                let h_res = (u_k as f64 * 89.2) as i32;
                H.store(h_res, Ordering::SeqCst);
                h_res
            } else {
                let a_val = if let Ok(a_guard) = A.lock() {
                    if (k_idx as usize) < a_guard.len() { a_guard[k_idx as usize] } else { 0 }
                } else {
                    0
                };
                a_val.wrapping_mul(31)
            };
            println!("{}", out_val);
        }
    } else {
        let mut J_val: usize = 0;
        let mut k_loop: i32 = 0;

        while k_loop < u.load(Ordering::SeqCst) {
            let m_val = k_loop;
            m.store(m_val, Ordering::SeqCst);
            if (m_val as usize) < k.len() {
                n.store(k[m_val as usize].load(Ordering::SeqCst), Ordering::SeqCst);
            }

            'v_loop: loop {
                l.store(n.load(Ordering::SeqCst).wrapping_offset(-1), Ordering::SeqCst);
                loop {
                    let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                    l.store(next_l, Ordering::SeqCst);
                    let q_byte = read_byte(next_l);
                    q.store(q_byte, Ordering::SeqCst);
                    let q_i32 = q_byte as i32;
                    let cond = (q_i32 < E)
                        | (((q_i32.wrapping_sub(33)) as u32) < 9)
                        | (((q_i32.wrapping_sub(50)) as u32) < 8)
                        | (((q_i32.wrapping_sub(17)) as u32) < 9);
                    if !cond {
                        break;
                    }
                }

                let h_new = q.load(Ordering::SeqCst) as i32;
                H.store(h_new, Ordering::SeqCst);

                l.store(n.load(Ordering::SeqCst).wrapping_offset(-1), Ordering::SeqCst);
                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                l.store(next_l, Ordering::SeqCst);
                q.store(read_byte(next_l), Ordering::SeqCst);

                if h_new.wrapping_sub(60) != 0 {
                    O.store(e(), Ordering::SeqCst);
                    let q_cur = q.load(Ordering::SeqCst) as i32;
                    if q_cur == 11 {
                        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                        l.store(next_l, Ordering::SeqCst);
                        q.store(read_byte(next_l), Ordering::SeqCst);

                        let w_local = g(3);

                        if q.load(Ordering::SeqCst) as i32 == 59 {
                            let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                            l.store(next_l, Ordering::SeqCst);
                            q.store(read_byte(next_l), Ordering::SeqCst);

                            let g3_res = g(3).re as i32;
                            if let Ok(mut z_guard) = z.lock() {
                                if J_val < z_guard.len() {
                                    z_guard[J_val] = g3_res;
                                }
                            }

                            let a_val = if q.load(Ordering::SeqCst) as i32 == 59 {
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);
                                g(3).re as i32
                            } else {
                                1
                            };
                            if let Ok(mut a_guard) = A.lock() {
                                if J_val < a_guard.len() {
                                    a_guard[J_val] = a_val;
                                }
                            }

                            l.store(n.load(Ordering::SeqCst).wrapping_offset(1), Ordering::SeqCst);
                            let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                            l.store(next_l, Ordering::SeqCst);
                            q.store(read_byte(next_l), Ordering::SeqCst);

                            let f_res = f() as i32;
                            if let Ok(mut x_guard) = x.lock() {
                                if J_val < x_guard.len() {
                                    x_guard[J_val] = f_res;
                                }
                            }

                            let e_res = e();
                            if let Ok(mut y_guard) = y.lock() {
                                if J_val < y_guard.len() {
                                    y_guard[J_val] = e_res;
                                }
                            }
                            if let Ok(mut t_guard) = T.lock() {
                                let idx = (e_res as usize) % t_guard.len();
                                t_guard[idx] = w_local;
                            }
                            if let Ok(mut w_arr) = w.lock() {
                                if J_val < w_arr.len() {
                                    w_arr[J_val] = k_loop;
                                }
                            }
                            J_val = J_val.wrapping_add(1);
                        } else {
                            let o_idx = (O.load(Ordering::SeqCst) as usize) % 8388608;
                            if let Ok(mut t_guard) = T.lock() {
                                t_guard[o_idx] = w_local;
                            }
                        }
                    } else {
                        l.store(n.load(Ordering::SeqCst).wrapping_offset(3), Ordering::SeqCst);
                        let q_n = read_byte(n.load(Ordering::SeqCst));
                        q.store(q_n, Ordering::SeqCst);

                        if q_n == 23 {
                            let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                            l.store(next_l, Ordering::SeqCst);
                            q.store(read_byte(next_l), Ordering::SeqCst);

                            let o_val = g(3).re as i32;
                            O.store(o_val, Ordering::SeqCst);
                            let x_val = if let Ok(x_guard) = X.lock() {
                                if (o_val as usize) < x_guard.len() {
                                    x_guard[o_val as usize]
                                } else {
                                    0
                                }
                            } else {
                                0
                            };
                            k_loop = x_val.wrapping_sub(1);
                        } else if q_n == 17 {
                            for _ in 0..3 {
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);
                            }
                            f();
                            for _ in 0..2 {
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);
                            }
                            let e_res = e();
                            let w_val = if let Ok(w_guard) = W.lock() { *w_guard } else { 0.0 };
                            if let Ok(mut t_guard) = T.lock() {
                                let idx = (e_res as usize) % t_guard.len();
                                t_guard[idx] = p { re: w_val, im: 0.0 };
                            }
                        }
                    }
                } else {
                    let q_cur = q.load(Ordering::SeqCst) as i32;
                    if q_cur == 25 {
                        for _ in 0..3 {
                            let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                            l.store(next_l, Ordering::SeqCst);
                            q.store(read_byte(next_l), Ordering::SeqCst);
                        }
                        let l_res = g(0).re as i32;
                        L.store(l_res, Ordering::SeqCst);

                        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                        l.store(next_l, Ordering::SeqCst);
                        q.store(read_byte(next_l), Ordering::SeqCst);

                        n.store(l.load(Ordering::SeqCst), Ordering::SeqCst);
                        if l_res != 0 {
                            continue 'v_loop;
                        }
                    } else if q_cur == 54 {
                        R.store(0, Ordering::SeqCst);
                        l.store(l.load(Ordering::SeqCst).wrapping_offset(7), Ordering::SeqCst);

                        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                        l.store(next_l, Ordering::SeqCst);
                        q.store(read_byte(next_l), Ordering::SeqCst);

                        let o_val = f() as i32;
                        O.store(o_val, Ordering::SeqCst);
                        let x_val = if let Ok(x_guard) = X.lock() {
                            if (o_val as usize) < x_guard.len() {
                                x_guard[o_val as usize] as usize
                            } else {
                                0
                            }
                        } else {
                            0
                        };
                        let k_base = if x_val < k.len() {
                            k[x_val].load(Ordering::SeqCst)
                        } else {
                            std::ptr::null_mut()
                        };
                        n.store(k_base.wrapping_offset(6), Ordering::SeqCst);

                        while {
                            let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                            l.store(next_l, Ordering::SeqCst);
                            let q_byte = read_byte(next_l);
                            q.store(q_byte, Ordering::SeqCst);
                            (q_byte as i32).wrapping_sub(Y) != 0
                        } {
                            let r_old = R.fetch_add(1, Ordering::SeqCst) as usize;
                            let g0_res = g(0);
                            if let Ok(mut t_guard) = T.lock() {
                                if r_old < t_guard.len() {
                                    t_guard[r_old] = g0_res;
                                }
                            }
                        }

                        l.store(n.load(Ordering::SeqCst), Ordering::SeqCst);
                        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                        l.store(next_l, Ordering::SeqCst);
                        q.store(read_byte(next_l), Ordering::SeqCst);

                        let mut k_sub = 0i32;
                        while k_sub < R.load(Ordering::SeqCst) || (q.load(Ordering::SeqCst) as i32).wrapping_sub(28) != 0 {
                            f();
                            D.store(q.load(Ordering::SeqCst) as i32, Ordering::SeqCst);
                            let w_val = if let Ok(w_guard) = W.lock() { *w_guard } else { 0.0 };

                            if w_val != 0.0 {
                                let w_limit = w_val as i32;
                                for _ in 0..w_limit {
                                    let d_cur = D.load(Ordering::SeqCst);
                                    let ch_idx = if d_cur.wrapping_sub(55) != 0 {
                                        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                        l.store(next_l, Ordering::SeqCst);
                                        let q_b = read_byte(next_l);
                                        q.store(q_b, Ordering::SeqCst);
                                        q_b as usize
                                    } else {
                                        Y as usize
                                    };
                                    print!("{}", h[ch_idx % h.len()] as char);
                                }
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);
                                k_sub = k_sub.wrapping_sub(1);
                            } else {
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);

                                let o_val = (f() * (E as f32)) as i32;
                                O.store(o_val, Ordering::SeqCst);

                                let d_cur = D.load(Ordering::SeqCst);
                                let t_val = if let Ok(t_guard) = T.lock() {
                                    t_guard[k_sub as usize % t_guard.len()].re
                                } else {
                                    0.0
                                };
                                let val_to_print = if d_cur.wrapping_sub(22) != 0 {
                                    H.store(t_val as i32, Ordering::SeqCst);
                                    t_val
                                } else {
                                    t_val
                                };
                                if let Ok(mut w_guard) = W.lock() {
                                    *w_guard = val_to_print;
                                }

                                let w_width = (o_val.wrapping_div(E)) as usize;
                                let p_prec = (o_val.wrapping_rem(E)) as usize;
                                print!("{:width$.prec$}", val_to_print, width = w_width, prec = p_prec);
                            }

                            if q.load(Ordering::SeqCst) as i32 == 59 {
                                let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
                                l.store(next_l, Ordering::SeqCst);
                                q.store(read_byte(next_l), Ordering::SeqCst);
                            }
                            k_sub = k_sub.wrapping_add(1);
                        }
                        println!();
                    }
                }

                loop {
                    let vm = if let Ok(v_guard) = V.lock() {
                        if (m_val as usize) < v_guard.len() { v_guard[m_val as usize] } else { 0 }
                    } else {
                        0
                    };
                    if vm != 0 && k_loop == m_val && J_val != 0 {
                        let mut r_idx = J_val as i32;
                        let mut found = false;
                        while r_idx > 0 {
                            r_idx -= 1;
                            let xr = if let Ok(x_guard) = X.lock() {
                                if (r_idx as usize) < x_guard.len() { x_guard[r_idx as usize] } else { 0 }
                            } else {
                                0
                            };
                            if xr == vm {
                                found = true;
                                break;
                            }
                        }
                        if found {
                            J_val = r_idx as usize;
                            let yr = if let Ok(y_guard) = y.lock() {
                                if (r_idx as usize) < y_guard.len() { y_guard[r_idx as usize] as usize } else { 0 }
                            } else {
                                0
                            };
                            let ar = if let Ok(a_guard) = A.lock() {
                                if (r_idx as usize) < a_guard.len() { a_guard[r_idx as usize] as f32 } else { 0.0 }
                            } else {
                                0.0
                            };
                            let mut new_w = 0.0f32;
                            if let Ok(mut t_guard) = T.lock() {
                                let idx = yr % t_guard.len();
                                t_guard[idx].re += ar;
                                new_w = t_guard[idx].re;
                            }
                            if let Ok(mut w_guard) = W.lock() {
                                *w_guard = new_w;
                            }
                            let zr = if let Ok(z_guard) = z.lock() {
                                if (r_idx as usize) < z_guard.len() { z_guard[r_idx as usize] as f32 } else { 0.0 }
                            } else {
                                0.0
                            };
                            if new_w <= zr {
                                J_val = J_val.wrapping_add(1);
                                let wr = if let Ok(w_arr) = w.lock() {
                                    if (r_idx as usize) < w_arr.len() { w_arr[r_idx as usize] } else { 0 }
                                } else {
                                    0
                                };
                                k_loop = wr;
                                break;
                            } else if r_idx > 0 {
                                let x_prev = if let Ok(x_guard) = x.lock() {
                                    if ((r_idx - 1) as usize) < x_guard.len() { x_guard[(r_idx - 1) as usize] } else { 0 }
                                } else {
                                    0
                                };
                                if x_prev == vm {
                                    continue;
                                }
                            }
                        }
                    }
                    break;
                }
                break;
            }
            k_loop = k_loop.wrapping_add(1);
        }
    }

    if let Ok(mut b_guard) = B.lock() {
        n.store(b_guard.as_mut_ptr().wrapping_add(38), Ordering::SeqCst);
    }
    l.store(n.load(Ordering::SeqCst).wrapping_offset(-1), Ordering::SeqCst);

    let m_limit = M.load(Ordering::SeqCst).wrapping_sub(38);
    for _ in 0..m_limit {
        let next_l = l.load(Ordering::SeqCst).wrapping_add(1);
        l.store(next_l, Ordering::SeqCst);
        let q_val = read_byte(next_l);
        q.store(q_val, Ordering::SeqCst);

        if q_val == 62 {
            let n_byte = read_byte(n.load(Ordering::SeqCst));
            if (n_byte as i32) < E {
                L.store(n_byte as i32, Ordering::SeqCst);
                n.store(n.load(Ordering::SeqCst).wrapping_add(1), Ordering::SeqCst);
            } else {
                L.store(Y, Ordering::SeqCst);
            }
            S.store(80, Ordering::SeqCst);

            for inner_k in 0..1200i32 {
                let N_val = inner_k / 80;
                let r_val = inner_k % 80;
                let o_val = if r_val.wrapping_sub(4) != 0 {
                    let cond = (r_val > 5)
                        & (((n.load(Ordering::SeqCst) as usize).wrapping_add((r_val - 6) as usize))
                            < (l.load(Ordering::SeqCst) as usize));
                    if cond {
                        read_byte(n.load(Ordering::SeqCst).wrapping_offset((r_val - 6) as isize)) as i32
                    } else {
                        Y
                    }
                } else {
                    L.load(Ordering::SeqCst)
                };
                O.store(o_val, Ordering::SeqCst);

                let prec = if r_val == 0 { 4 } else { 0 };
                let off1 = (if N_val < 3 {
                    N_val
                } else if N_val < 14 {
                    3
                } else {
                    4
                }) * 4;

                let off2 = 20 + if N_val % 14 != 0 {
                    if (o_val.wrapping_sub(Y) != 0) && (((c(o_val) >> (N_val - 2)) & 1) != 0) {
                        2
                    } else {
                        6
                    }
                } else {
                    0
                };

                let s1 = get_b_str(off1 as usize, Some(prec));
                let s2 = get_b_str(off2 as usize, None);
                print!("{}{}", s1, s2);

                if r_val > 78 {
                    let puts_off = 31 - (if N_val == 0 { 3 } else { 0 }) + (N_val / 14) * 3;
                    println!("{}", get_b_str(puts_off as usize, None));
                }
            }
            n.store(l.load(Ordering::SeqCst).wrapping_add(1), Ordering::SeqCst);
        }
    }
}