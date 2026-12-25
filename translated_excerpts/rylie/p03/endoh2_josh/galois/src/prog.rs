use std::io::Write;

pub use crate::internal::h;
pub use crate::internal::w;

pub fn main_0() -> ::core::ffi::c_int {
    let W = crate::internal::w / 2i32;
    let H = crate::internal::h / 2i32;
    let M = W - !W;
    let N = W * H;
    let T = M * H * 2i32;
    let mut i = N + (2i32 - W - H * 3i32) / 2i32;
    let mut R = std::process::id() as i32;

    let mut s = vec![0i32; 1048576];
    let mut z = 1i32;
    let mut p = (T * 2i32) as usize;
    let mut x: i32;
    let mut y: i32;

    s[p] = i + i % (W + W - 3i32) / (W - 1i32) * 2i32 + i / (M - 4i32) * 4i32 - !W;
    let init_idx = s[p] as usize;
    s[init_idx] = 7i32;

    while z != 0 {
        R = 65535i32 & (R * 3533i32 + 1i32);
        let fresh0 = z;
        z -= 1;
        i = R % fresh0;
        x = s[p + i as usize];
        s[p + i as usize] = s[p];
        s[p] = x;
        p += 1;
        i = 7i32;
        while W <= x && x < M * H && x % M % W != 0 && x % M - W + 1i32 != 0 && {
            i -= 1;
            i != 0
        } {
            y = x + !-i / 2i32 * W - W - i % 2i32 + i / 4i32;
            if s[y as usize] == 0 {
                let fresh2 = z;
                z += 1;
                s[p + fresh2 as usize] = y;
                s[y as usize] = i;
                s[(y + T) as usize] = x;
            }
        }
    }

    while p > (T * 2i32) as usize {
        p -= 1;
        let q = s[p] as usize;
        s[q] |= if (s[q] * 20i32) < N { 7i32 } else { 0i32 };
        let parent = s[q + T as usize] as usize;
        let delta = s[q] / 8i32 * 8i32 + 8i32;
        s[parent] += delta;
    }

    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    let mut j = 0i32;
    while j < T {
        let fresh3 = j;
        j += 1;
        let p_idx = (fresh3 / 2i32) as usize;
        x = s[p_idx + W as usize];
        let i = j & 1i32;
        y = s[p_idx + (W + 1i32) as usize];
        let z = x + y + s[p_idx];

        let arg1 = if z > N * 4i32 {
            1i32
        } else if z > N {
            0i32
        } else {
            2i32
        };
        let arg2 = if x % 8i32 - 3i32 != 0 && y % 8i32 - 4i32 != 0 {
            33i32
        } else {
            4i32
        };
        let ch = if j % M != 0 {
            if s[p_idx] % 8i32 + !i != 0 && (if i != 0 { x } else { y }) % 8i32 - 6i32 + i != 0 {
                32i32
            } else if i != 0 {
                47i32
            } else {
                92i32
            }
        } else {
            10i32
        };

        if write!(handle, "\x1B[{};33;{}m{}\x1B[0m", arg1, arg2, (ch as u8) as char).is_err() {
            break;
        }
    }
    let _ = handle.flush();

    0i32
}

pub fn main() {
    ::std::process::exit(main_0());
}
