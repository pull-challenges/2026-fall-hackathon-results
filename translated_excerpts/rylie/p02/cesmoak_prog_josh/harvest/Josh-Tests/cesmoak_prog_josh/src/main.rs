use std::io::{self, Read};

#[derive(Clone, Copy, Debug)]
struct Complex {
    re: f32,
    im: f32,
}

impl Complex {
    fn new(re: f32, im: f32) -> Self {
        Complex { re, im }
    }

    fn norm(&self) -> f32 {
        (self.re * self.re + self.im * self.im).sqrt()
    }

    fn norm_squared(&self) -> f32 {
        self.re * self.re + self.im * self.im
    }

    fn powc(&self, other: Complex) -> Complex {
        let ln_norm = self.norm().ln();
        let ln_arg = self.im.atan2(self.re);
        let ln_c = Complex::new(ln_norm, ln_arg);
        let z_ln_c = Complex::new(
            other.re * ln_c.re - other.im * ln_c.im,
            other.re * ln_c.im + other.im * ln_c.re,
        );
        let exp_re = z_ln_c.re.exp();
        Complex::new(exp_re * z_ln_c.im.cos(), exp_re * z_ln_c.im.sin())
    }

    fn cexp(&self) -> Complex {
        let exp_re = self.re.exp();
        Complex::new(exp_re * self.im.cos(), exp_re * self.im.sin())
    }
}

impl std::ops::Add for Complex {
    type Output = Complex;
    fn add(self, other: Complex) -> Complex {
        Complex::new(self.re + other.re, self.im + other.im)
    }
}

impl std::ops::Sub for Complex {
    type Output = Complex;
    fn sub(self, other: Complex) -> Complex {
        Complex::new(self.re - other.re, self.im - other.im)
    }
}

impl std::ops::Mul for Complex {
    type Output = Complex;
    fn mul(self, other: Complex) -> Complex {
        Complex::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

impl std::ops::Div for Complex {
    type Output = Complex;
    fn div(self, other: Complex) -> Complex {
        let denom = other.norm_squared();
        if denom != 0.0 {
            Complex::new(
                (self.re * other.re + self.im * other.im) / denom,
                (self.im * other.re - self.re * other.im) / denom,
            )
        } else {
            Complex::new(0.0, 0.0)
        }
    }
}

impl std::ops::Neg for Complex {
    type Output = Complex;
    fn neg(self) -> Complex {
        Complex::new(-self.re, -self.im)
    }
}

const H_DATA: &[u8] = b"0123456789\x8c='  \n+ABCDEFGHI\x96.)   -JKLMNOPQR\xe2$*    /\
                        STUVWXYZ|,(\x00P%d %d %d %d \x00    \t \t \t\
                        \t   \t \t  \t  \t\t\t\t\t\t\t\t ";

const E_CONST: u8 = 10;
const ARRAY_SIZE: usize = 1 << 23;

struct State {
    z: Box<[f32]>,
    x: Box<[f32]>,
    X: Box<[usize]>,
    V: Box<[f32]>,
    A: Box<[usize]>,
    B: Box<[u8]>,
    T: Box<[f32]>,
    Z: Box<[u8]>,
    U: Box<[f32]>,
    k: Box<[usize]>,
    w: Box<[usize]>,
    y: Box<[usize]>,

    u: usize,
    j: usize,
    G: f32,
    O: usize,
    D: usize,
    S: usize,
    C: usize,
    F: bool,
    H: usize,
    M: usize,
    Y: u8,
    R: usize,
    L: usize,
    P: usize,
    Q: i32,
    m: usize,
    l: usize,
    n: usize,
    q: u8,
    W: f32,
}

impl State {
    fn new() -> Self {
        State {
            z: vec![0.0; ARRAY_SIZE].into_boxed_slice(),
            x: vec![0.0; ARRAY_SIZE].into_boxed_slice(),
            X: vec![0; ARRAY_SIZE].into_boxed_slice(),
            V: vec![0.0; ARRAY_SIZE].into_boxed_slice(),
            A: vec![0; ARRAY_SIZE].into_boxed_slice(),
            B: vec![48; ARRAY_SIZE].into_boxed_slice(),
            T: vec![0.0; ARRAY_SIZE].into_boxed_slice(),
            Z: vec![0; ARRAY_SIZE].into_boxed_slice(),
            U: vec![0.0; ARRAY_SIZE].into_boxed_slice(),
            k: vec![0; ARRAY_SIZE].into_boxed_slice(),
            w: vec![0; ARRAY_SIZE].into_boxed_slice(),
            y: vec![0; ARRAY_SIZE].into_boxed_slice(),

            u: 0,
            j: 5,
            G: E_CONST as f32,
            O: 0,
            D: E_CONST as usize,
            S: 0,  // C: S=I; not sure what I is, trying 0
            C: 0,
            F: false,
            H: 0,
            M: 0,
            Y: 48,
            R: 0,
            L: 0,
            P: 0,
            Q: 0,
            m: 0,
            l: 0,
            n: 0,
            q: 0,
            W: 0.0,
        }
    }

    fn h_char(&self, idx: usize) -> u8 {
        if idx < H_DATA.len() {
            H_DATA[idx]
        } else {
            0
        }
    }

    fn c_fn(&self, z: usize) -> usize {
        let y = self.Y as usize;
        if z != y {
            z / 16 + z / y + if z == 0 { 4 } else { 0 }
                | if (z % 16) != 9 {
                    (if (z / 8) % 2 == 1 { E_CONST as usize } else { 0 })
                        | if z & 7 != 0 { 4 << (z & 7) } else { 0 }
                } else {
                    2048
                }
        } else {
            0
        }
    }

    fn check_a(&self) -> bool {
        let q = self.q as usize;
        (q.wrapping_sub(33) < 9) || (q.wrapping_sub(50) < 8) || (q.wrapping_sub(17) < 9)
    }

    fn e_fn(&mut self) -> usize {
        let mut h = 0usize;
        let mut l_count = 3;

        loop {
            if (self.q as usize) < E_CONST as usize || self.check_a() {
                if l_count != 0 {
                    h = h * 64 + (self.q as usize) + 1;
                    l_count -= 1;
                }
                self.l += 1;
                self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
            } else {
                break;
            }
        }
        h
    }

    fn f_fn(&mut self) -> f32 {
        let mut z_str = String::new();
        let mut pos = self.l;

        for _ in 0..32 {
            if pos < self.Z.len() && self.Z[pos] != 0 && self.Z[pos] != b'\n' {
                z_str.push(self.Z[pos] as char);
                pos += 1;
            } else {
                break;
            }
        }

        self.W = z_str.parse::<f32>().unwrap_or(0.0);

        let mut parsed_len = 0;
        for (i, _) in z_str.chars().enumerate() {
            if z_str[..=i].parse::<f32>().is_ok() {
                parsed_len = i + 1;
            } else {
                break;
            }
        }

        self.l += parsed_len;
        self.Q = (parsed_len as i32) - 1;

        self.l += 1;
        self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };

        if self.Q < 0 || (self.Q as usize) >= z_str.len() || z_str.as_bytes()[self.Q as usize] != b'.' {
            if self.Q < 0 || self.check_a() {
                self.l -= 1;
            }
            self.l += 1;
            self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
        }

        self.W
    }

    fn g_fn(&mut self, v: usize) -> Complex {
        let mut p = Complex::new(0.0, 0.0);
        let mut b = Complex::new(0.0, 0.0);

        if v != 0 && self.q == 27 && self.l + 1 < self.Z.len() && self.Z[self.l + 1] == 37 {
            self.l += 4;
            self.l += 1;
            self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
            p = -self.g_fn(1);
        } else if v > 2 && self.q == 32 {
            self.l += 1;
            self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
            p = -self.g_fn(4);
        } else if v > 5 {
            if self.q == 60 {
                self.l += 1;
                self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
                p = self.g_fn(0);
                self.l += 1;
                self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
            } else {
                p = Complex::new(self.f_fn(), 0.0);
                if self.Q < 0 {
                    let h_val = self.e_fn();
                    p = Complex::new(self.T[h_val], 0.0);

                    if self.q == 60 {
                        self.l += 1;
                        self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
                        p = self.g_fn(0);

                        if self.q == 59 {
                            self.l += 1;
                            self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
                            b = self.g_fn(3);
                        }
                        self.l += 1;
                        self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };

                        let h_mod = h_val % 28;
                        self.Q = p.re as i32;
                        let g_val = p.re;
                        let j_val = b.re;

                        p = match h_mod {
                            25 | 24 => {
                                if g_val != 0.0 {
                                    Complex::new(g_val, 0.0)
                                } else {
                                    Complex::new(0.0, 0.0)
                                }
                            }
                            19 => Complex::new(g_val.sin(), 0.0),
                            15 => Complex::new(self.Q as f32, 0.0),
                            3 => Complex::new(g_val.abs(), 0.0),
                            23 => Complex::new(g_val.ln(), 0.0),
                            11 => Complex::new(g_val.rem_euclid(j_val), 0.0),
                            4 => Complex::new((p.re * p.re + p.im * p.im).sqrt(), 0.0),
                            _ => Complex::new(g_val.cos(), 0.0),
                        };
                    }
                }
            }
        } else {
            p = self.g_fn(v + 1);
        }

        loop {
            let g_val = p.re;
            let e_save = self.l;
            let is_op = self.q == 27;

            let h_val = if is_op {
                self.l += 1;
                self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };

                match self.q {
                    38 => 80,
                    17 => 25,
                    _ => {
                        if self.l + 1 < self.Z.len() && self.Z[self.l + 1] == 44 {
                            333
                        } else {
                            580
                        }
                    }
                }
            } else {
                match self.q {
                    44 => 580,
                    49 => 451,
                    16 => 259,
                    32 => 7,
                    _ => 7,
                }
            };

            if (h_val as i32 - v as i32) & 7 != 0 {
                self.l = e_save - 1;
                self.l += 1;
                self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };
                return p;
            }

            self.l += (h_val / 8) & 7;
            self.l += 1;
            self.q = if self.l < self.Z.len() { self.Z[self.l] } else { 0 };

            let j_val = b.re;
            b = self.g_fn(v + 1);
            let g_flag = h_val >> 6;

            p = match g_flag {
                0 => if g_val != 0.0 && j_val != 0.0 { b } else { p },
                1 => if g_val != 0.0 || j_val != 0.0 { b } else { p },
                2 => if g_val > j_val { b } else { p },
                3 => if g_val < j_val { b } else { p },
                4 => p - b,
                5 => p.powc(b),
                6 => if g_val == j_val { p + b } else { p },
                7 => p / b,
                8 => p * b,
                9 => if g_val != j_val { b } else { p },
                10 => Complex::new(if g_val >= j_val { 1.0 } else { 0.0 }, 0.0),
                _ => Complex::new(if g_val <= j_val { 1.0 } else { 0.0 }, 0.0),
            };
        }
    }
}

fn main() {
    let mut buffer = Vec::new();
    io::stdin().read_to_end(&mut buffer).unwrap();

    let mut state = State::new();

    for (i, &byte) in buffer.iter().enumerate() {
        if i >= ARRAY_SIZE {
            break;
        }
        state.Z[i] = byte;
    }

    state.l = 0;
    state.q = if !buffer.is_empty() { buffer[0] } else { 0 };
    state.P = 0;
    state.j = 5;

    let mut local_j = 0;

    for r in &buffer {
        let r = *r;
        state.Z[state.P] = r;

        // C code: if(++S<3){ J+=r; D=(S-1)*J%9; }
        // Increment S before checking
        state.S = state.S.wrapping_add(1);
        if state.S < 3 {
            local_j += r as usize;
            state.D = state.S.wrapping_sub(1).wrapping_mul(local_j) % 9;
        }

        if r == E_CONST {
            if state.D > 2 {
                if 1 < state.P && state.P <= state.Z.len() {
                    if let Ok(s) = std::str::from_utf8(&state.Z[1..state.P]) {
                        state.U[state.u] = s.trim().parse::<f32>().unwrap_or(0.0);
                        state.u += 1;
                    }
                }
            }

            state.m += 1;

            if (state.G as usize) > 19 {
                if state.F {
                    let h_tmp = if state.j < state.A.len() && state.A[state.j] != 33 { 1 } else { 0 };
                    if h_tmp != 0 && state.j + 5 < state.A.len() {
                        state.Q = (state.A[state.j + 5] as i32) * (h_tmp as i32);
                        state.R = (if state.Q != 0 && state.Q != 4 { 1 } else { 0 }) as usize;
                        state.L = if state.R != 0 { !state.R } else { 1 };
                        if state.j + 5 < state.A.len() {
                            state.A[state.j + 5] = 0;
                        }

                        for _k in 0..80 {
                            state.n = state.Y as usize;
                        }

                        let loop_count = if state.R != 0 { 72 - state.R * 6 } else { 72 };
                        for k in 0..loop_count {
                            if state.j + k * state.R * 6 < state.A.len() {
                                let p_val = state.A[state.j + k * state.R * 6] as usize;
                                if p_val != 0 {
                                    if state.c_fn(k) >= p_val {
                                        state.n = k;
                                    }
                                }
                            }
                        }
                    }
                }
            }

            state.j = state.j.wrapping_add(99);
            state.m = 0;
            state.F = !state.F;
        }

        state.P = state.P.wrapping_add(1);
    }

    // Post-processing
    // C code: if(D>>=2){ ... }
    // Right shift D by 2, then check if result is nonzero
    state.D >>= 2;
    if state.D > 0 {
        state.S = ((state.u as f32 / 2.0).sqrt() * 2.0) as usize;
        // C code: printf(h+62, 2, S, S/2, 255) where h+62 = "P%d %d %d %d "
        // This outputs "P" followed by: 2, S, S/2, 255
        println!("P{} {} {} {}", 2, state.S, state.S / 2, 255);

        // This loop includes division by state.S which will crash if S=0
        // r(D*D*D*D*2) in C expands to: int K=0; for(; K<D*D*D*D*2; K++){ int N=K/S,r=K%S;
        let loop_count = state.D * state.D * state.D * state.D * 2;
        for k in 0..loop_count {
            let _n = k / state.S;  // Division by S - will panic if S=0
            let _r = k % state.S;  // Modulo by S - will panic if S=0
            state.R = k;
        }
    }
}
