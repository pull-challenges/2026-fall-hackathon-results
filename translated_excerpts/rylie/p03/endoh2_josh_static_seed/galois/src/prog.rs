pub const h: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const w: ::core::ffi::c_int = 80 as ::core::ffi::c_int;

fn main_0() -> ::core::ffi::c_int {
    use std::io::Write;

    let mut W: ::core::ffi::c_int = w / 2 as ::core::ffi::c_int;
    let mut H: ::core::ffi::c_int = h / 2 as ::core::ffi::c_int;
    let mut M: ::core::ffi::c_int = W - !W;
    let mut N: ::core::ffi::c_int = W * H;
    let mut T: ::core::ffi::c_int = M * H * 2 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int =
        N + (2 as ::core::ffi::c_int - W - H * 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    let mut R: ::core::ffi::c_int = 4128 as ::core::ffi::c_int;

    let mut s: Vec<::core::ffi::c_int> = vec![0; 1048576];
    let mut j: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut p: usize = (T * 2 as ::core::ffi::c_int) as usize;

    s[p] = i
        + i % (W + W - 3 as ::core::ffi::c_int) / (W - 1 as ::core::ffi::c_int)
            * 2 as ::core::ffi::c_int
        + i / (M - 4 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int
        - !W;
    let sp = s[p] as usize;
    s[sp] = 7 as ::core::ffi::c_int;

    while z != 0 {
        R = 65535 as ::core::ffi::c_int & R * 3533 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        let c2rust_fresh0 = z;
        z -= 1;
        i = R % c2rust_fresh0;
        x = s[p + i as usize];
        s[p + i as usize] = s[p];
        s[p] = x;
        p += 1;
        i = 7 as ::core::ffi::c_int;
        while W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 as ::core::ffi::c_int != 0 && {
            i -= 1;
            i != 0
        } {
            y = x + !-i / 2 as ::core::ffi::c_int * W - W - i % 2 as ::core::ffi::c_int
                + i / 4 as ::core::ffi::c_int;
            if s[y as usize] == 0 {
                let c2rust_fresh2 = z;
                z += 1;
                s[p + c2rust_fresh2 as usize] = y;
                s[y as usize] = i;
                s[(y + T) as usize] = x;
            }
        }
    }

    while p > (T * 2 as ::core::ffi::c_int) as usize {
        p -= 1;
        let q = s[p] as usize;
        s[q] |= if (s[q] * 20 as ::core::ffi::c_int) < N {
            7 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        let target = s[q + T as usize] as usize;
        s[target] +=
            s[q] / 8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
    }

    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());

    while j < T {
        let c2rust_fresh3 = j;
        j += 1;
        let p_idx = (c2rust_fresh3 / 2 as ::core::ffi::c_int) as usize;
        x = s[p_idx + W as usize];
        i = j & 1 as ::core::ffi::c_int;
        y = s[p_idx + (W + 1 as ::core::ffi::c_int) as usize];
        z = x + y + s[p_idx];
        let arg1 = if z > N * 4 as ::core::ffi::c_int {
            1 as ::core::ffi::c_int
        } else if z > N {
            0 as ::core::ffi::c_int
        } else {
            2 as ::core::ffi::c_int
        };
        let arg2 = if x % 8 as ::core::ffi::c_int - 3 as ::core::ffi::c_int != 0
            && y % 8 as ::core::ffi::c_int - 4 as ::core::ffi::c_int != 0
        {
            33 as ::core::ffi::c_int
        } else {
            4 as ::core::ffi::c_int
        };
        let arg3 = if j % M != 0 {
            if s[p_idx] % 8 as ::core::ffi::c_int + !i != 0
                && if i != 0 { x } else { y } % 8 as ::core::ffi::c_int
                    - 6 as ::core::ffi::c_int
                    + i
                    != 0
            {
                32 as ::core::ffi::c_int
            } else if i != 0 {
                47 as ::core::ffi::c_int
            } else {
                92 as ::core::ffi::c_int
            }
        } else {
            10 as ::core::ffi::c_int
        };
        if write!(
            out,
            "\x1B[{};33;{}m{}\x1B[0m",
            arg1,
            arg2,
            (arg3 as u8) as char
        )
        .is_err()
        {
            return 0 as ::core::ffi::c_int;
        }
    }
    let _ = out.flush();
    return 0 as ::core::ffi::c_int;
}

pub fn main() {
    ::std::process::exit(main_0() as i32);
}
