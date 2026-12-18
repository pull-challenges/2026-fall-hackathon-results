pub use crate::internal::h;
pub use crate::internal::w;
pub use crate::stdlib::__pid_t;

fn main_0() -> ::core::ffi::c_int {
    let mut W: ::core::ffi::c_int = crate::internal::w / 2 as ::core::ffi::c_int;
    let mut H: ::core::ffi::c_int = crate::internal::h / 2 as ::core::ffi::c_int;
    let mut M: ::core::ffi::c_int = W - !W;
    let mut N: ::core::ffi::c_int = W * H;
    let mut T: ::core::ffi::c_int = M * H * 2 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int =
        N + (2 as ::core::ffi::c_int - W - H * 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    let mut R: ::core::ffi::c_int = ::std::process::id() as ::core::ffi::c_int;
    let mut s: ::std::vec::Vec<::core::ffi::c_int> = vec![0 as ::core::ffi::c_int; 1048576];
    let mut p_idx: usize = (T * 2 as ::core::ffi::c_int) as usize;
    s[p_idx] = i
        + i % (W + W - 3 as ::core::ffi::c_int) / (W - 1 as ::core::ffi::c_int)
            * 2 as ::core::ffi::c_int
        + i / (M - 4 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int
        - !W;
    let start_cell = s[p_idx] as usize;
    s[start_cell] = 7 as ::core::ffi::c_int;
    let mut x: ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int;
    let mut z: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while z != 0 {
        R = 65535 as ::core::ffi::c_int
            & R.wrapping_mul(3533 as ::core::ffi::c_int)
                .wrapping_add(1 as ::core::ffi::c_int);
        let c2rust_fresh0 = z;
        z = z - 1;
        i = R % c2rust_fresh0;
        x = s[p_idx + i as usize];
        s[p_idx + i as usize] = s[p_idx];
        let c2rust_fresh1 = p_idx;
        p_idx += 1;
        s[c2rust_fresh1] = x;
        i = 7 as ::core::ffi::c_int;
        while W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 as ::core::ffi::c_int != 0 && {
            i -= 1;
            i != 0
        } {
            y = x + !-i / 2 as ::core::ffi::c_int * W - W - i % 2 as ::core::ffi::c_int
                + i / 4 as ::core::ffi::c_int;
            if s[y as usize] == 0 {
                let c2rust_fresh2 = z;
                z = z + 1;
                let target_idx = p_idx + c2rust_fresh2 as usize;
                s[target_idx] = y;
                s[y as usize] = i;
                s[(y + T) as usize] = x;
            } else {
            };
        }
    }
    while p_idx > (T * 2 as ::core::ffi::c_int) as usize {
        p_idx -= 1;
        let q_idx = s[p_idx] as usize;
        s[q_idx] |= if (s[q_idx] * 20 as ::core::ffi::c_int) < N {
            7 as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        };
        let parent = s[q_idx + T as usize] as usize;
        s[parent] +=
            s[q_idx] / 8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int + 8 as ::core::ffi::c_int;
    }
    let mut j: ::core::ffi::c_int = 0;
    while j < T {
        let c2rust_fresh4 = j;
        j = j + 1;
        p_idx = (c2rust_fresh4 / 2 as ::core::ffi::c_int) as usize;
        x = s[p_idx + W as usize];
        i = j & 1 as ::core::ffi::c_int;
        y = s[p_idx + (W + 1 as ::core::ffi::c_int) as usize];
        z = x + y + s[p_idx];
        let color_mode =
            if z > N * 4 as ::core::ffi::c_int {
                1 as ::core::ffi::c_int
            } else {
                if z > N {
                    0 as ::core::ffi::c_int
                } else {
                    2 as ::core::ffi::c_int
                }
            };
        let fg_color =
            if x % 8 as ::core::ffi::c_int - 3 as ::core::ffi::c_int != 0
                && y % 8 as ::core::ffi::c_int - 4 as ::core::ffi::c_int != 0
            {
                33 as ::core::ffi::c_int
            } else {
                4 as ::core::ffi::c_int
            };
        let ch_code =
            if j % M != 0 {
                if s[p_idx] % 8 as ::core::ffi::c_int + !i != 0
                    && (if i != 0 { x } else { y }) % 8 as ::core::ffi::c_int
                        - 6 as ::core::ffi::c_int
                        + i
                        != 0
                {
                    32 as ::core::ffi::c_int
                } else {
                    if i != 0 {
                        47 as ::core::ffi::c_int
                    } else {
                        92 as ::core::ffi::c_int
                    }
                }
            } else {
                10 as ::core::ffi::c_int
            };
        print!(
            "\x1B[{};33;{}m{}\x1B[0m",
            color_mode,
            fg_color,
            char::from(ch_code as u8)
        );
    }
    return 0 as ::core::ffi::c_int;
}
pub fn main() {
    ::std::process::exit(main_0() as i32)
}
