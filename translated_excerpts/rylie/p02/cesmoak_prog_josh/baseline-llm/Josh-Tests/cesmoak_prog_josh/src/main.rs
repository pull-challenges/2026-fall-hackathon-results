use std::env;
use std::io::{self, Read};

const E: i32 = 10;
const Y: i32 = 48;

static H_STR: &[u8] = b"0123456789\x8c='  \n+ABCDEFGHI\x96.)   -JKLMNOPQR\xe2$*    /STUVWXYZ|,(\0P%d %d %d %d \0 \x0c   \t\x0c \x0c\t \x0c\t\x0c\x0c    \x0c\t\t\t\x0c \t \x0c  \x0c\t\t  \x0c\t\t\t\x0c\t ";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Complex {
    re: f32,
    im: f32,
}

impl Complex {
    fn new(re: f32, im: f32) -> Self {
        Complex { re, im }
    }

    fn cabs(self) -> f32 {
        self.re.hypot(self.im)
    }

    fn cpow(self, b: Complex) -> Complex {
        if self.re == 0.0 && self.im == 0.0 {
            if b.re > 0.0 {
                Complex::new(0.0, 0.0)
            } else {
                Complex::new(f32::NAN, f32::NAN)
            }
        } else {
            let r = self.cabs();
            let theta = self.im.atan2(self.re);
            let ln_r = r.ln();
            let u = b.re * ln_r - b.im * theta;
            let v = b.re * theta + b.im * ln_r;
            let exp_u = u.exp();
            Complex::new(exp_u * v.cos(), exp_u * v.sin())
        }
    }
}

impl std::ops::Add for Complex {
    type Output = Complex;
    fn add(self, rhs: Complex) -> Complex {
        Complex::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl std::ops::Sub for Complex {
    type Output = Complex;
    fn sub(self, rhs: Complex) -> Complex {
        Complex::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl std::ops::Mul for Complex {
    type Output = Complex;
    fn mul(self, rhs: Complex) -> Complex {
        Complex::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

impl std::ops::Div for Complex {
    type Output = Complex;
    fn div(self, rhs: Complex) -> Complex {
        let denom = rhs.re * rhs.re + rhs.im * rhs.im;
        Complex::new(
            (self.re * rhs.re + self.im * rhs.im) / denom,
            (self.im * rhs.re - self.re * rhs.im) / denom,
        )
    }
}

impl std::ops::Neg for Complex {
    type Output = Complex;
    fn neg(self) -> Complex {
        Complex::new(-self.re, -self.im)
    }
}

fn is_a(q: i32) -> bool {
    let uq = q as u32;
    uq.wrapping_sub(33) < 9 || uq.wrapping_sub(50) < 8 || uq.wrapping_sub(17) < 9
}

fn c(z: i32) -> i32 {
    if z != Y {
        let part1 = z / 16 + z / Y + (if z == 0 { 4 } else { 0 });
        let part2 = if z % 16 != 9 {
            (((z / 8) % 2) << E) | (if (z & 7) != 0 { 4 << (z & 7) } else { 0 })
        } else {
            2048
        };
        part1 | part2
    } else {
        0
    }
}

fn strtof_prefix(buf: &[u8]) -> (f32, usize) {
    let mut i = 0;
    while i < buf.len()
        && (buf[i] == b' '
            || buf[i] == b'\t'
            || buf[i] == b'\n'
            || buf[i] == b'\r'
            || buf[i] == 0x0c
            || buf[i] == 0x0b)
    {
        i += 1;
    }
    let start_num = i;
    if i < buf.len() && (buf[i] == b'+' || buf[i] == b'-') {
        i += 1;
    }
    let mut has_digits = false;
    while i < buf.len() && buf[i].is_ascii_digit() {
        has_digits = true;
        i += 1;
    }
    if i < buf.len() && buf[i] == b'.' {
        i += 1;
        while i < buf.len() && buf[i].is_ascii_digit() {
            has_digits = true;
            i += 1;
        }
    }
    if !has_digits {
        return (0.0, 0);
    }
    let exp_pos = i;
    if i < buf.len() && (buf[i] == b'e' || buf[i] == b'E') {
        i += 1;
        if i < buf.len() && (buf[i] == b'+' || buf[i] == b'-') {
            i += 1;
        }
        let exp_digits_start = i;
        while i < buf.len() && buf[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_digits_start {
            i = exp_pos;
        }
    }
    let s = std::str::from_utf8(&buf[start_num..i]).unwrap_or("");
    let val = s.parse::<f32>().unwrap_or(0.0);
    (val, i)
}

struct State {
    q: i32,
    l: isize,
    w_float: f32,
    q_int: i32,
    b_mem: Vec<u8>,
    z_mem: Vec<u8>,
    t_mem: Vec<Complex>,
}

impl State {
    fn e(&mut self) -> i32 {
        let mut h = 0;
        let mut l_cnt = 3;
        while self.q < E || is_a(self.q) {
            if l_cnt > 0 {
                h = h * 64 + self.q + 1;
                l_cnt -= 1;
            }
            self.l += 1;
            self.q = self.b_mem[self.l as usize] as i32;
        }
        h
    }

    fn f(&mut self) -> f32 {
        for k in 0..32 {
            self.z_mem[k] = H_STR[self.b_mem[(self.l + k as isize) as usize] as usize];
        }
        self.z_mem[32] = 0;
        let (val, end_idx) = strtof_prefix(&self.z_mem[..32]);
        self.w_float = val;
        self.q_int = end_idx as i32 - 1;
        self.l += self.q_int as isize;

        self.l += 1;
        self.q = self.b_mem[self.l as usize] as i32;

        let cond = if self.q_int < 0 || (self.z_mem[self.q_int as usize] != 46) {
            0
        } else if is_a(self.q) {
            1
        } else {
            0
        };
        self.l -= (cond + 1) as isize;

        self.l += 1;
        self.q = self.b_mem[self.l as usize] as i32;

        self.w_float
    }

    fn g(&mut self, v_arg: i32) -> Complex {
        let mut p_val: Complex;
        let mut b_val: Complex;
        let mut h_var: i32;
        let mut u_var = 1;
        let mut g_flt = 0.0f32;
        let mut j_flt = 0.0f32;

        if v_arg != 0 && self.q == 27 && self.b_mem[(self.l + 1) as usize] == 37 {
            self.l += 4;
            self.l += 1;
            self.q = self.b_mem[self.l as usize] as i32;
            let res = self.g(1);
            p_val = if res.re == 0.0 && res.im == 0.0 {
                Complex::new(1.0, 0.0)
            } else {
                Complex::new(0.0, 0.0)
            };
        } else if v_arg > 2 && self.q == 32 {
            self.l += 1;
            self.q = self.b_mem[self.l as usize] as i32;
            let res = self.g(4);
            p_val = -res;
        } else if v_arg > 5 {
            if self.q == 60 {
                self.l += 1;
                self.q = self.b_mem[self.l as usize] as i32;
                p_val = self.g(0);
                self.l += 1;
                self.q = self.b_mem[self.l as usize] as i32;
            } else {
                let f_res = self.f();
                p_val = Complex::new(f_res, 0.0);
                if self.q_int < 0 {
                    h_var = self.e();
                    p_val = self.t_mem[h_var as usize];
                    if self.q == 60 {
                        self.l += 1;
                        self.q = self.b_mem[self.l as usize] as i32;
                        p_val = self.g(0);
                        b_val = Complex::new(0.0, 0.0);
                        if self.q == 59 {
                            self.l += 1;
                            self.q = self.b_mem[self.l as usize] as i32;
                            b_val = self.g(3);
                        }
                        self.l += 1;
                        self.q = self.b_mem[self.l as usize] as i32;
                        h_var %= 28;
                        g_flt = p_val.re;
                        self.q_int = g_flt as i32;
                        j_flt = b_val.re;
                        p_val = if h_var == 20 {
                            Complex::new(g_flt, j_flt)
                        } else if h_var == 25 {
                            j_flt = p_val.im;
                            Complex::new(j_flt, 0.0)
                        } else if h_var == 19 {
                            Complex::new(g_flt.cos(), 0.0)
                        } else if h_var == 15 {
                            Complex::new(p_val.cabs(), 0.0)
                        } else if h_var == 3 {
                            Complex::new(g_flt % j_flt, 0.0)
                        } else if h_var == 23 {
                            Complex::new(g_flt.ln(), 0.0)
                        } else if h_var == 11 {
                            Complex::new(g_flt.abs(), 0.0)
                        } else if h_var == 4 {
                            Complex::new(self.q_int as f32, 0.0)
                        } else if h_var == E {
                            Complex::new(g_flt.sin(), 0.0)
                        } else {
                            Complex::new(g_flt, 0.0)
                        };
                    }
                }
            }
        } else {
            p_val = self.g(v_arg + 1);
            loop {
                if u_var != 0 {
                    g_flt = p_val.re;
                }
                let e_ptr = self.l;
                if self.q == 27 {
                    u_var = 1;
                    self.l += 1;
                    self.q = self.b_mem[self.l as usize] as i32;
                    h_var = if self.q != 38 {
                        if self.q != 17 {
                            2 + (self.e() % 13) * 64
                        } else {
                            25
                        }
                    } else {
                        80
                    };
                } else {
                    u_var = 0;
                    h_var = if self.q != 44 {
                        if self.q != 49 {
                            if self.q != 16 {
                                if self.q != 32 {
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
                    } else if self.b_mem[(self.l + 1) as usize] != 44 {
                        580
                    } else {
                        333
                    };
                }
                if ((h_var - v_arg) & 7) != 0 {
                    self.l = e_ptr - 1;
                    self.l += 1;
                    self.q = self.b_mem[self.l as usize] as i32;
                    return p_val;
                }
                self.l += ((h_var / 8) & 7) as isize;
                self.l += 1;
                self.q = self.b_mem[self.l as usize] as i32;
                b_val = self.g(v_arg + 1);
                j_flt = b_val.re;
                let g_op = h_var >> 6;
                p_val = match g_op {
                    0 => Complex::new(
                        if g_flt != 0.0 && j_flt != 0.0 { 1.0 } else { 0.0 },
                        0.0,
                    ),
                    1 => Complex::new(
                        if g_flt != 0.0 || j_flt != 0.0 { 1.0 } else { 0.0 },
                        0.0,
                    ),
                    2 => Complex::new(if g_flt > j_flt { 1.0 } else { 0.0 }, 0.0),
                    3 => Complex::new(if g_flt < j_flt { 1.0 } else { 0.0 }, 0.0),
                    4 => p_val - b_val,
                    5 => p_val.cpow(b_val),
                    6 => Complex::new(if g_flt == j_flt { 1.0 } else { 0.0 }, 0.0),
                    7 => p_val + b_val,
                    8 => p_val / b_val,
                    9 => p_val * b_val,
                    10 => Complex::new(if g_flt != j_flt { 1.0 } else { 0.0 }, 0.0),
                    11 => Complex::new(if g_flt >= j_flt { 1.0 } else { 0.0 }, 0.0),
                    _ => Complex::new(if g_flt <= j_flt { 1.0 } else { 0.0 }, 0.0),
                };
            }
        }
        p_val
    }
}

fn print_c_str(b: &[u8], start: usize, max_len: Option<usize>) {
    let mut end = start;
    while end < b.len() && b[end] != 0 {
        if let Some(m) = max_len {
            if end - start >= m {
                break;
            }
        }
        end += 1;
    }
    if let Ok(s) = std::str::from_utf8(&b[start..end]) {
        print!("{}", s);
    }
}

fn puts_c_str(b: &[u8], start: usize) {
    let mut end = start;
    while end < b.len() && b[end] != 0 {
        end += 1;
    }
    if let Ok(s) = std::str::from_utf8(&b[start..end]) {
        println!("{}", s);
    } else {
        println!();
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut b_argc = (args.len() as i32) - 1;

    let sz = 1 << 23;
    let mut y_mem = vec![0i32; sz];
    let mut z_tab = vec![0i32; sz];
    let mut x_tab = vec![0i32; sz];
    let mut w_tab = vec![0i32; sz];
    let mut x_arr = vec![0i32; sz];
    let mut v_arr = vec![0i32; sz];
    let mut a_mem = vec![0i32; sz];
    let mut k_mem = vec![0usize; sz];

    let mut state = State {
        q: 0,
        l: 0,
        w_float: 0.0,
        q_int: 0,
        b_mem: vec![0u8; sz],
        z_mem: vec![0u8; sz],
        t_mem: vec![Complex::new(0.0, 0.0); sz],
    };

    let mut u_cnt = 0usize;
    let mut g_var = E;
    let mut o_var = 0i32;
    let mut d_var = E;
    let mut s_var = 0i32;
    let mut c_var = 0i32;
    let mut f_flag = 0i32;
    let mut h_var = 0i32;
    let mut m_var = 0i32;
    let mut r_var = 0i32;
    let mut l_var = 0i32;
    let mut p_var = 0i32;
    let mut q_scalar = 0i32;
    let mut line_m = 0i32;
    let mut n_idx = 0usize;

    let mut j_sum = 0i32;
    let mut y_cnt = 0i32;
    let mut j_offset = 5usize;

    let stdin = io::stdin();
    let mut stdin_lock = stdin.lock();
    let mut byte_buf = [0u8; 1];

    while stdin_lock.read_exact(&mut byte_buf).is_ok() {
        let r_in = byte_buf[0] as i32;
        state.z_mem[p_var as usize] = r_in as u8;

        s_var += 1;
        if s_var < 3 {
            j_sum += r_in;
            d_var = (s_var - 1) * j_sum % 9;
        }

        if r_in == E {
            if d_var > 2 {
                let null_pos = state.z_mem[1..]
                    .iter()
                    .position(|&b| b == 0)
                    .unwrap_or(state.z_mem.len() - 1);
                let s = std::str::from_utf8(&state.z_mem[1..=null_pos]).unwrap_or("");
                let val = s.trim().parse::<f32>().unwrap_or(0.0);
                state.t_mem[u_cnt] = Complex::new(val, 0.0);
                u_cnt += 1;
            }
            line_m += 1;
            if g_var > 19 {
                if f_flag != 0 {
                    h_var = if a_mem[j_offset] != 33 { 1 } else { 0 };
                    q_scalar = a_mem[j_offset + 5] * h_var;
                    r_var = if q_scalar != 0 && q_scalar != 4 { 1 } else { 0 };
                    l_var = (-r_var) | 1;
                    a_mem[j_offset + 5] = 0;
                    for k in 0..80 {
                        state.b_mem[n_idx + k] = Y as u8;
                    }
                }
                for k_outer in 0..(72 - r_var * 6) {
                    p_var = a_mem[j_offset + (k_outer + r_var * 6) as usize] * h_var;
                    if p_var != 0 {
                        let mut k_inner = 0;
                        while k_inner < 64 && (c(k_inner) - p_var != 0) {
                            k_inner += 1;
                        }
                        state.b_mem[n_idx + l_var as usize] = k_inner as u8;
                        l_var += 1;
                    }
                    if k_outer == 4 && r_var == 0 {
                        state.l = n_idx as isize;
                        state.l += 1;
                        state.q = state.b_mem[state.l as usize] as i32;
                        let f_val = state.f() as i32;
                        v_arr[u_cnt] = f_val;
                        x_arr[f_val as usize] = u_cnt as i32;
                        k_mem[u_cnt] = state.l as usize;
                        u_cnt += 1;
                    }
                }
                j_offset += 99;
                l_var += 1;
                n_idx += l_var as usize;
            }
            line_m = 0;
            f_flag = if f_flag == 0 { 1 } else { 0 };
            p_var = 0;
            g_var = 0;
        } else {
            g_var += if r_in == 45 { 1 } else { 0 };
            if r_in == 226 && (f_flag * line_m != 0) {
                o_var = 2;
                a_mem[j_offset + (p_var - 5) as usize] |= 1 << (line_m - 1);
            }
            o_var -= 1;
            if o_var < 0 {
                p_var += 1;
            }
            if d_var == 0 && r_in < 33 && s_var > 465 && y_cnt < 603 {
                c_var += 1;
                h_var *= 5;
                h_var += if r_in > 13 {
                    0
                } else if r_in != 9 {
                    if r_in != E {
                        r_in - 9
                    } else {
                        4
                    }
                } else {
                    1
                };
                l_var += 1;
                if l_var > 7 {
                    for _ in 0..3 {
                        state.b_mem[219 + y_cnt as usize] = (h_var % 64) as u8;
                        y_cnt += 1;
                        h_var /= 64;
                    }
                    l_var = 0;
                }
            } else if c_var != 0 {
                r_var = r_var * 4 + c_var - 1;
                let old_q = q_scalar;
                q_scalar += 1;
                if old_q > 1 {
                    state.b_mem[m_var as usize] = if m_var < 38 {
                        H_STR[r_var as usize]
                    } else {
                        r_var as u8
                    };
                    m_var += 1;
                    r_var = 0;
                    q_scalar = 0;
                }
                c_var = 0;
            }
        }
    }

    m_var += y_cnt;

    if b_argc > 0 {
        b_argc -= 1;
        let mut arg_chars = args[1].bytes();
        for k in 0..6 {
            state.b_mem[k + 53] = match arg_chars.next() {
                Some(ch) => ch.wrapping_sub(Y as u8),
                None => Y as u8,
            };
        }
    }

    d_var >>= 2;
    if d_var != 0 {
        let s_dim = (((u_cnt as f64 / 2.0).sqrt()) * 2.0) as i32;
        print!("P{} {} {} {} ", 2, s_dim, s_dim / 2, 255);
        f_flag = if d_var < 2 { 1 } else { 0 };

        let mut rng_state: u64 = 0x1234_abcd_330e;
        let mut drand48 = || -> f32 {
            rng_state = (rng_state.wrapping_mul(0x5DEECE66D).wrapping_add(0xB)) & 0xFFFF_FFFF_FFFF;
            (rng_state as f64 / ((1u64 << 48) as f64)) as f32
        };

        for k_outer in 0..(d_var * d_var * d_var * d_var * 2) {
            r_var = k_outer;
            for k in 0..u_cnt {
                h_var = k as i32;
                let y_rnd = drand48();
                let x_val = state.t_mem[k].re;
                state.w_float = x_val;
                if state.w_float != 0.0 {
                    let term1 = if state.w_float < 0.3 {
                        0.3
                    } else if state.w_float < 0.5 {
                        4.0 * state.w_float - 0.9
                    } else {
                        1.1
                    };
                    let term2 = 1.9 * state.w_float.ln() / state.w_float.powf(0.03);
                    let term3 = if y_rnd < 0.05 { 1.0 } else { 0.0 };
                    let term4 = (x_val + y_rnd).cos();
                    state.w_float = term1 - term2 - term3 - term4;
                }
                if f_flag != 0 {
                    state.w_float = if x_val == 0.0 { 1.0 } else { 0.0 };
                }
                a_mem[k] = if r_var % 31 != 0 {
                    a_mem[k]
                } else if r_var != 0 {
                    (if a_mem[k] == 0 { 1 } else { 0 }) * 6
                } else if state.w_float > 0.0 {
                    1
                } else {
                    0
                };
                let q_val = state.w_float as u32;
                if a_mem[k] != 0 && q_val == r_var as u32 {
                    let n_val = k as i32 / s_dim;
                    let r_coord = k as i32 % s_dim;
                    let q_c = Complex::new(r_coord as f32, n_val as f32);
                    let limit = (12.0 * state.w_float * state.w_float / d_var as f32) as i32;
                    for k_inner in 0..limit {
                        let rad = (k_inner as f32).sqrt() * 0.45;
                        let ang = k_inner as f32 * 2.4 + h_var as f32 * 7.8;
                        let p_c = q_c + Complex::new(rad * ang.cos(), rad * ang.sin());
                        let mut n_px = (1.0 + p_c.re) as u32;
                        let mut e_px = (1.0 + p_c.im) as u32;
                        e_px = e_px.wrapping_sub(1);
                        n_px = n_px.wrapping_sub(1);
                        let k_idx = (e_px as i32 * s_dim + n_px as i32) as usize;
                        if (n_px as i32) < s_dim && (e_px as i32) < s_dim / 2 {
                            let shift_val = (16 / d_var) >> d_var;
                            if k_idx < a_mem.len() && a_mem[k_idx] < shift_val {
                                a_mem[k_idx] = a_mem[k_idx] * f_flag + f_flag;
                            }
                        }
                    }
                }
                if f_flag == 0 {
                    a_mem[k] = 3;
                }
            }
        }
        for k in 0..u_cnt {
            if b_argc != 0 {
                h_var = (state.t_mem[k].re * 89.2) as i32;
                println!("{}", h_var);
            } else {
                println!("{}", a_mem[k] * 31);
            }
        }
    } else {
        let mut j_pos = 0usize;
        let mut k_loop = 0usize;
        while k_loop < u_cnt {
            let m_line = k_loop;
            let mut cur_n = k_mem[m_line];

            'v_loop: loop {
                state.l = cur_n as isize - 1;
                loop {
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    if !(state.q < E || is_a(state.q)) {
                        break;
                    }
                }
                h_var = state.q;
                state.l = cur_n as isize - 1;
                state.l += 1;
                state.q = state.b_mem[state.l as usize] as i32;

                if h_var != 60 {
                    o_var = state.e();
                    if state.q == 11 {
                        state.l += 1;
                        state.q = state.b_mem[state.l as usize] as i32;
                        let w_val = state.g(3);
                        if state.q == 59 {
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            z_tab[j_pos] = state.g(3).re as i32;
                            a_mem[j_pos] = if state.q == 59 {
                                state.l += 1;
                                state.q = state.b_mem[state.l as usize] as i32;
                                state.g(3).re as i32
                            } else {
                                1
                            };
                            state.l = cur_n as isize + 1;
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            x_tab[j_pos] = state.f() as i32;
                            y_mem[j_pos] = state.e();
                            state.t_mem[y_mem[j_pos] as usize] = w_val;
                            w_tab[j_pos] = k_loop as i32;
                            j_pos += 1;
                        } else {
                            state.t_mem[o_var as usize] = w_val;
                        }
                    } else {
                        state.l = cur_n as isize + 3;
                        state.q = state.b_mem[cur_n] as i32;
                        if state.q == 23 {
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            o_var = state.g(3).re as i32;
                            k_loop = (x_arr[o_var as usize] - 1) as usize;
                        } else if state.q == 17 {
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            state.f();
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            state.l += 1;
                            state.q = state.b_mem[state.l as usize] as i32;
                            let idx = state.e();
                            state.t_mem[idx as usize] = Complex::new(state.w_float, 0.0);
                        }
                    }
                } else if state.q == 25 {
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    l_var = state.g(0).re as i32;
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    cur_n = state.l as usize;
                    if l_var != 0 {
                        continue 'v_loop;
                    }
                } else if state.q == 54 {
                    r_var = 0;
                    state.l += 7;
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    o_var = state.f() as i32;
                    cur_n = k_mem[x_arr[o_var as usize] as usize] + 6;
                    loop {
                        state.l += 1;
                        state.q = state.b_mem[state.l as usize] as i32;
                        if state.q == Y {
                            break;
                        }
                        state.t_mem[r_var as usize] = state.g(0);
                        r_var += 1;
                    }
                    state.l = cur_n as isize;
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    if r_var != 0 || (state.q - 28 != 0) {
                        state.f();
                    }
                    d_var = state.q;
                    if state.w_float != 0.0 {
                        for _ in 0..(state.w_float as i32) {
                            let ch_idx = if d_var != 55 {
                                state.l += 1;
                                state.q = state.b_mem[state.l as usize] as i32;
                                state.q
                            } else {
                                Y
                            };
                            print!("{}", H_STR[ch_idx as usize] as char);
                        }
                    }
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    k_loop = k_loop.wrapping_sub(1);
                } else {
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                    o_var = (state.f() * E as f32) as i32;
                    let val = if d_var != 22 {
                        h_var = state.t_mem[k_loop].re as i32;
                        h_var as f32
                    } else {
                        state.t_mem[k_loop].re
                    };
                    state.w_float = val;
                    let width = (o_var / E) as usize;
                    let prec = (o_var % E) as usize;
                    print!("{:>width$.prec$}", val, width = width, prec = prec);
                }
                if state.q == 59 {
                    state.l += 1;
                    state.q = state.b_mem[state.l as usize] as i32;
                }
                println!();
                break;
            }

            'n_loop: loop {
                if v_arr[m_line] != 0 && k_loop == m_line && j_pos != 0 {
                    let mut r_idx = j_pos as i32;
                    while r_idx > 0 && x_tab[(r_idx - 1) as usize] != v_arr[m_line] {
                        r_idx -= 1;
                    }
                    r_idx -= 1;
                    if r_idx >= 0 {
                        j_pos = r_idx as usize;
                        let val = state.t_mem[y_mem[r_idx as usize] as usize].re
                            + a_mem[r_idx as usize] as f32;
                        state.t_mem[y_mem[r_idx as usize] as usize] = Complex::new(val, 0.0);
                        state.w_float = val;
                        if state.w_float <= z_tab[r_idx as usize] as f32 {
                            j_pos += 1;
                            k_loop = w_tab[r_idx as usize] as usize;
                        } else if r_idx > 0 && x_tab[(r_idx - 1) as usize] == v_arr[m_line] {
                            continue 'n_loop;
                        }
                    }
                }
                break;
            }

            k_loop = k_loop.wrapping_add(1);
        }
    }

    n_idx = 38;
    state.l = n_idx as isize - 1;
    let limit_m = m_var.saturating_sub(38);
    for _ in 0..limit_m {
        state.l += 1;
        state.q = state.b_mem[state.l as usize] as i32;
        if state.q == 62 {
            l_var = if (state.b_mem[n_idx] as i32) < E {
                let v = state.b_mem[n_idx] as i32;
                n_idx += 1;
                v
            } else {
                Y
            };
            let s_col = 80;
            for k in 0..1200 {
                let n_row = k / s_col;
                let r_col = k % s_col;
                o_var = if r_col != 4 {
                    if r_col > 5 && (n_idx as isize + r_col as isize - 6) < state.l {
                        state.b_mem[(n_idx as isize + r_col as isize - 6) as usize] as i32
                    } else {
                        Y
                    }
                } else {
                    l_var
                };

                let s1_len = if r_col == 0 { 4 } else { 0 };
                let s1_idx = (if n_row < 3 {
                    n_row
                } else if n_row < 14 {
                    3
                } else {
                    4
                }) * 4;

                let s2_offset = if n_row % 14 != 0 {
                    if o_var != Y && (((c(o_var) >> (n_row - 2)) & 1) != 0) {
                        2
                    } else {
                        6
                    }
                } else {
                    0
                };
                let s2_idx = 20 + s2_offset;

                print_c_str(&state.b_mem, s1_idx as usize, Some(s1_len));
                print_c_str(&state.b_mem, s2_idx as usize, None);

                if r_col > 78 {
                    let puts_offset =
                        31 - (if n_row == 0 { 3 } else { 0 }) + (n_row / 14) * 3;
                    puts_c_str(&state.b_mem, puts_offset as usize);
                }
            }
            n_idx = (state.l + 1) as usize;
        }
    }
}