use std::process;

fn main() {
    // Environment variable overrides for terminal dimensions
    let w = std::env::var("TERM_COLS")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(80);

    let h = std::env::var("TERM_ROWS")
        .ok()
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(24);

    // Global variables
    let mut s = vec![0i32; 1 << 20];
    let mut j = 0i32;
    let mut x = 0i32;
    let mut y = 0i32;
    let mut z = 1i32;
    let mut p_idx = 0usize;
    let mut q_idx = 0usize;

    // Computed constants
    let W = w / 2;
    let H = h / 2;
    let M = W - !W;
    let N = W * H;
    let T = M * H * 2;
    let i_val = N + (2 - W - H * 3) / 2;
    let mut R = process::id() as i32;

    // Initialize: p = s + T*2
    p_idx = (T * 2) as usize;

    // First for loop initialization: s[*p = calculated_value] = 7
    let idx = i_val + i_val % (W + W - 3) / (W - 1) * 2 + i_val / (M - 4) * 4 - !W;
    if p_idx < s.len() && idx >= 0 && (idx as usize) < s.len() {
        s[p_idx] = idx as i32;
        s[idx as usize] = 7;
    }

    // First outer for loop: while (z != 0)
    'outer: while z != 0 {
        // Inner for loop
        let mut i = 7i32;

        'inner: loop {
            // Inner for loop initialization: x = p[i = (R = ...) % z--]
            R = (R.wrapping_mul(3533).wrapping_add(1)) & 0xFFFFi32;
            if z <= 0 {
                break 'inner;
            }
            let new_i = ((R as u32) % (z as u32)) as i32;
            z -= 1;

            // x = p[new_i]
            let calc_idx = (p_idx as i32 + new_i) as usize;
            if calc_idx < s.len() {
                x = s[calc_idx];
            }

            // p[new_i] = *p
            if p_idx < s.len() && calc_idx < s.len() {
                s[calc_idx] = s[p_idx];
            }

            // *p++ = x, then p++
            if p_idx < s.len() {
                s[p_idx] = x;
            }
            p_idx += 1;

            i = 7;

            // Inner for loop condition and body: while (W<=x && x<M*H && x%M%W && x%M-W+1 && --i)
            'cond_loop: loop {
                // Check all conditions first, before potentially decrementing i
                let cond1 = W <= x;
                let cond2 = x < M * H;
                let cond3 = (x % M) % W != 0;
                let cond4 = (x % M) - W + 1 != 0;

                if !cond1 || !cond2 || !cond3 || !cond4 {
                    break 'cond_loop;
                }

                // Now decrement i and check
                i -= 1;
                if i < 0 {
                    break 'cond_loop;
                }

                // Inner loop body: !s[y=...] ? s[p[z++]]=i, s[y+T]=x : 0
                let calc_y = x + ((-i - 1) / 2) * W - W - (i % 2) + (i / 4);
                if calc_y >= 0 && (calc_y as usize) < s.len() {
                    y = calc_y;
                    if s[y as usize] == 0 {
                        // s[p[z++]] = y, then z++
                        if z >= 0 && (p_idx as i32 + z) < (1 << 20) {
                            let idx2 = (p_idx as i32 + z) as usize;
                            if idx2 < s.len() {
                                s[idx2] = y;
                            }
                        }
                        z += 1;

                        // s[y+T] = x
                        if (y as usize + T as usize) < s.len() {
                            s[y as usize + T as usize] = x;
                        }
                    }
                }
            }

            // End of inner loop
            break 'inner;
        }

        // Check outer loop condition: z != 0
        // If z == 0, exit
        if z == 0 {
            break 'outer;
        }
    }

    // Second for loop: for (; p > s+T*2; *q|=..., s[q[T]]+=...) { q=s+*--p; }
    while p_idx > (T * 2) as usize {
        // Body: q = s + *--p
        p_idx -= 1;
        if p_idx < s.len() {
            q_idx = s[p_idx] as usize;
        }

        // Iteration: *q |= *q*20<N?7:0, s[q[T]]+=*q/8*8+8
        if q_idx < s.len() {
            let val = s[q_idx];
            if val * 20 < N {
                s[q_idx] |= 7;
            }
        }

        if q_idx < s.len() {
            let val = s[q_idx];
            let idx = q_idx.wrapping_add(T as usize);
            if idx < s.len() {
                s[idx] = s[idx].wrapping_add(val / 8 * 8 + 8);
            }
        }
    }

    // Third for loop: for (; j < T; i=j&1, y=p[W+1], z=x+y+*p, printf(...))
    j = 0;
    x = 0;
    y = 0;

    while j < T {
        // Loop body: x = W[p = j++/2 + s]
        // Which means: p = j++/2 + s (array index), then x = p[W]
        p_idx = ((j / 2) as usize);
        j += 1;

        // x = p[W]
        if p_idx.wrapping_add(W as usize) < s.len() {
            x = s[p_idx.wrapping_add(W as usize)];
        }

        // Loop iteration: i=j&1, y=p[W+1], z=x+y+*p, printf(...)
        let i = j & 1;

        // y = p[W+1]
        if p_idx.wrapping_add((W + 1) as usize) < s.len() {
            y = s[p_idx.wrapping_add((W + 1) as usize)];
        }

        // z = x + y + *p
        if p_idx < s.len() {
            z = x + y + s[p_idx];
        } else {
            z = x + y;
        }

        // Calculate ANSI codes and character
        let intensity = if z > N * 4 { 1 } else if z > N { 0 } else { 2 };
        let color = if (x % 8 - 3) != 0 && (y % 8 - 4) != 0 { 33 } else { 4 };

        let ch = if j % M == 0 {
            '\n' as u8
        } else if p_idx < s.len() {
            let pval = s[p_idx];
            let bit_part = pval % 8 + !i;
            if bit_part != 0 {
                // The condition is: (i?x:y)%8-6+i != 0
                let cond_val = if i != 0 { x } else { y };
                if (cond_val % 8 - 6 + i) != 0 {
                    b' '
                } else if i != 0 {
                    b'/'
                } else {
                    b'\\'
                }
            } else {
                b' '
            }
        } else {
            b' '
        };

        // Print
        print!("\x1b[{};33;{}m{}\x1b[0m", intensity, color, ch as char);
    }
}
