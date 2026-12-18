use std::env;

fn main() {
    let w: i32 = env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(80);
    let h: i32 = env::var("LINES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(24);

    let W = w / 2;
    let H = h / 2;
    let M = W - (-W - 1);
    let N = W * H;
    let T = M * H * 2;

    let mut s = vec![0i32; 1 << 20];
    let slen = s.len() as i32;

    let mut z: i32 = 1;
    let mut R = 4128i32;
    let mut x: i32 = 0;

    let mut p_idx: i32 = T * 2;

    let init_i = N + (2 - W - H * 3) / 2;
    let init_val = init_i + init_i % (W + W - 3) / (W - 1) * 2 + init_i / (M - 4) * 4 - (-W - 1);

    if init_val >= 0 && init_val < slen {
        s[init_val as usize] = 7;
    }
    if p_idx >= 0 && p_idx < slen {
        s[p_idx as usize] = init_val;
    }

    eprintln!("Init: init_val={}, s[{}]={}", init_val, init_val as usize, s[init_val as usize]);
    eprintln!("Init: p_idx={}, s[{}]={}", p_idx, p_idx as usize, s[p_idx as usize]);

    // First loop
    let mut outer_iter = 0;
    loop {
        if z == 0 {
            break;
        }

        R = 65535 & (R * 3533 + 1);
        let i_idx = (R % z) as usize;
        z -= 1;

        let idx1 = (p_idx as usize).wrapping_add(i_idx);
        if idx1 < s.len() && p_idx >= 0 && p_idx < slen {
            x = s[idx1];
            s[idx1] = s[p_idx as usize];
            s[p_idx as usize] = x;
        }
        p_idx += 1;

        let mut i = 7i32;

        let mut inner_iter = 0;
        loop {
            i -= 1;

            if !(W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 != 0) {
                break;
            }
            if i == 0 {
                break;
            }

            let not_neg_i = i - 1;
            let calc_y = x + not_neg_i / 2 * W - W - i % 2 + i / 4;

            if calc_y >= 0 && calc_y < slen {
                let y_idx = calc_y as usize;
                if s[y_idx] == 0 {
                    let zidx = (p_idx as usize).wrapping_add(z as usize);
                    if zidx < s.len() {
                        let target_idx = s[zidx] as usize;
                        if target_idx < s.len() {
                            s[target_idx] = i;
                            if inner_iter < 3 {
                                eprintln!("  outer={}, inner={}, z={}, target_idx={}, set s[{}]={}", outer_iter, inner_iter, z, target_idx, target_idx, i);
                            }
                        }
                    }
                    z += 1;
                    s[y_idx] = i;
                    if y_idx + (T as usize) < s.len() {
                        s[y_idx + (T as usize)] = x;
                    }
                }
            }
            inner_iter += 1;
        }

        outer_iter += 1;
        if outer_iter < 3 {
            eprintln!("After outer loop {}, z={}, p_idx={}", outer_iter - 1, z, p_idx);
        }
        if outer_iter >= 10 {
            break;
        }
    }

    eprintln!("After first loop: z={}, p_idx={}", z, p_idx);
}
