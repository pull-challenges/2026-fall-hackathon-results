fn main() {
    const W: i32 = 80 / 2;
    const H: i32 = 24 / 2;
    const M: i32 = W - (!W);
    const N: i32 = W * H;
    const T: i32 = M * H * 2;

    let mut s = vec![0i32; 1 << 20];
    let mut z = 1i32;
    let mut p = T * 2;
    let mut r = 4128i32;

    let i_init = N + (2 - W - H * 3) / 2;
    let start_idx = (i_init + (i_init % (W + W - 3) / (W - 1)) * 2 + (i_init / (M - 4)) * 4 - (!W)) as usize;
    s[p as usize] = start_idx as i32;
    s[start_idx] = 7;

    while z != 0 {
        r = (r * 3533 + 1) & 65535;
        z -= 1;
        let rand_idx = (p + r % (z + 1)) as usize;
        let x = s[rand_idx];
        s[rand_idx] = s[p as usize];
        s[p as usize] = x;
        p += 1;

        let mut i = 7i32;
        while W <= x && x < M * H && (x % M % W) != 0 && (x % M - W + 1) != 0 && {
            i -= 1;
            i != 0
        } {
            let y = x + (i - 1) / 2 * W - W - i % 2 + i / 4;
            if s[y as usize] == 0 {
                s[(p + z) as usize] = y;
                z += 1;
                s[y as usize] = i;
                s[(y + T) as usize] = x;
            }
        }
    }

    while p > T * 2 {
        p -= 1;
        let q = s[p as usize] as usize;
        if s[q] * 20 < N {
            s[q] |= 7;
        }
        let target = s[q + T as usize] as usize;
        s[target] += (s[q] / 8) * 8 + 8;
    }

    let mut j = 0i32;
    let mut x;

    while j < T {
        let p_idx = (j / 2) as usize;
        j += 1;
        x = s[p_idx + W as usize];

        let i = j & 1;
        let y = s[p_idx + W as usize + 1];
        let z_val = x + y + s[p_idx];

        let color1 = if z_val > N * 4 {
            1
        } else if z_val > N {
            0
        } else {
            2
        };

        let color2 = if (x % 8 - 3 != 0) && (y % 8 - 4 != 0) {
            33
        } else {
            4
        };

        let ch = if j % M != 0 {
            if (s[p_idx] % 8 + (!i) != 0) && ((if i != 0 { x } else { y }) % 8 - 6 + i != 0) {
                ' '
            } else if i != 0 {
                '/'
            } else {
                '\\'
            }
        } else {
            '\n'
        };

        print!("\x1b[{};33;{}m{}\x1b[0m", color1, color2, ch);
    }
}