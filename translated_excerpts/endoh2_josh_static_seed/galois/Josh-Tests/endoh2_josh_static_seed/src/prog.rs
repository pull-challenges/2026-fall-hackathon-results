use std::io::Write;

fn main_0() -> ::core::ffi::c_int {
    let W: ::core::ffi::c_int = w / 2;
    let H: ::core::ffi::c_int = h / 2;
    let M: ::core::ffi::c_int = W - !W;
    let N: ::core::ffi::c_int = W * H;
    let T: ::core::ffi::c_int = M * H * 2;
    let mut i: ::core::ffi::c_int =
        N + (2 - W - H * 3) / 2;
    let mut R: ::core::ffi::c_int = 4128;
    let mut s: Vec<::core::ffi::c_int> = vec![0; 1048576];
    let mut p_idx: usize = (T * 2) as usize;
    s[p_idx] = i
        + i % (W + W - 3) / (W - 1)
            * 2
        + i / (M - 4) * 4
        - !W;
    let start_node = s[p_idx] as usize;
    s[start_node] = 7;
    let mut z: ::core::ffi::c_int = 1;
    let mut x: ::core::ffi::c_int;
    let mut y: ::core::ffi::c_int;
    while z != 0 {
        R = 65535 & (R * 3533 + 1);
        let old_z = z;
        z -= 1;
        i = R % old_z;
        s.swap(p_idx, p_idx + i as usize);
        x = s[p_idx];
        p_idx += 1;
        i = 7;
        while W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 != 0 && {
            i -= 1;
            i != 0
        } {
            y = x + !-i / 2 * W - W - i % 2
                + i / 4;
            if s[y as usize] == 0 {
                let fresh2 = z as usize;
                z += 1;
                s[p_idx + fresh2] = y;
                s[y as usize] = i;
                s[(y + T) as usize] = x;
            }
        }
    }
    while p_idx > (T * 2) as usize {
        p_idx -= 1;
        let q_idx = s[p_idx] as usize;
        s[q_idx] |= if s[q_idx] * 20 < N {
            7
        } else {
            0
        };
        let parent_idx = s[q_idx + T as usize] as usize;
        s[parent_idx] += s[q_idx] / 8 * 8 + 8;
    }
    let mut j: ::core::ffi::c_int = 0;
    while j < T {
        let c2rust_fresh4 = j;
        j += 1;
        let base_idx = (c2rust_fresh4 / 2) as usize;
        x = s[base_idx + W as usize];
        i = j & 1;
        y = s[base_idx + (W + 1) as usize];
        let cell_z = x + y + s[base_idx];
        let arg1 = if cell_z > N * 4 {
            1
        } else if cell_z > N {
            0
        } else {
            2
        };
        let arg2 = if x % 8 - 3 != 0 && y % 8 - 4 != 0 {
            33
        } else {
            4
        };
        let ch = if j % M != 0 {
            if s[base_idx] % 8 + !i != 0
                && (if i != 0 { x } else { y }) % 8 - 6 + i != 0
            {
                32
            } else {
                if i != 0 { 47 } else { 92 }
            }
        } else {
            10
        };
        print!("\x1B[{};33;{}m{}\x1B[0m", arg1, arg2, (ch as u8) as char);
    }
    let _ = std::io::stdout().flush();
    0
}
pub const h: ::core::ffi::c_int = 24 as ::core::ffi::c_int;
pub const w: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
pub fn main() {
    ::std::process::exit(main_0() as i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main_0() {
        assert_eq!(main_0(), 0);
    }
}
