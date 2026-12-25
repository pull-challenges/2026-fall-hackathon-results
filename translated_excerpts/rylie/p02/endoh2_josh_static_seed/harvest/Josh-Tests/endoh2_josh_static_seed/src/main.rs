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

    let mut j: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut z: i32 = 1;
    let mut R = 4128i32;

    let mut p_idx: i32 = T * 2;

    let init_i = N + (2 - W - H * 3) / 2;
    let init_val = init_i + init_i % (W + W - 3) / (W - 1) * 2 + init_i / (M - 4) * 4 - (-W - 1);

    if init_val >= 0 && init_val < slen {
        s[init_val as usize] = 7;
    }
    if p_idx >= 0 && p_idx < slen {
        s[p_idx as usize] = init_val;
    }

    // First loop - outer for loop continues while z != 0
    // for(s[*p=...]=7;z;) { for(x=p[i=(R=...)%z--],...;...&&--i;){...} }
    loop {
        if z == 0 {
            break;
        }

        // Inner for loop initialization (happens once per outer iteration)
        // C code: i=(R=65535&(R*3533+1))%z--
        // This means: R is updated to 65535&(...), then i = R % z, then z--
        R = 65535 & (R * 3533 + 1);  // Update R to the AND result
        let i_idx = (R % z) as usize;  // Compute i from R % z_old
        z -= 1;  // Then decrement z

        let idx1 = (p_idx as usize).wrapping_add(i_idx);
        if idx1 < s.len() && p_idx >= 0 && p_idx < slen {
            x = s[idx1];
            s[idx1] = s[p_idx as usize];
            s[p_idx as usize] = x;
        }
        p_idx += 1;

        // Inner for loop: while(W<=x&&x<M*H&&x%M%W&&x%M-W+1&&--i)
        // Note: the while condition includes --i which decrements i
        let mut i = 7i32;  // Start at 7 (will be decremented to 6 in first loop check)

        loop {
            i -= 1;

            // Check all conditions: if any are false, break
            if !(W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 != 0) {
                break;
            }
            // The C code's --i returns 0 when i goes from 1 to 0, which is falsy
            if i == 0 {
                break;
            }

            // Loop body: !s[y=...]?s[p[z++]=y]=i,s[y+T]=x:0
            // Note: ~-i in C is bitwise NOT of (-i)
            // In Rust: ~x = !x = -(x+1), so ~(-i) = -(-i+1) = i-1
            let not_neg_i = i - 1;  // This is equivalent to ~(-i)
            let calc_y = x + not_neg_i / 2 * W - W - i % 2 + i / 4;

            if calc_y >= 0 && calc_y < slen {
                let y_idx = calc_y as usize;
                if s[y_idx] == 0 {
                    // s[p[z++]=y]=i means: s[p[z]]=y; then s[y]=i; then z++
                    let zidx = (p_idx + z) as usize;
                    if zidx < s.len() {
                        s[zidx] = calc_y as i32;  // This writes y to s[p_idx+z]
                    }
                    s[y_idx] = i;  // Then s[y] = i
                    z += 1;
                    if y_idx + (T as usize) < s.len() {
                        s[y_idx + (T as usize)] = x;
                    }
                }
            }
        }
    }

    // Second loop
    // C: for(;p>s+T*2;*q|=*q*20<N?7:0, s[q[T]]+=*q/8*8+8){q=s+*--p;}
    // The key: *q gets modified first, then that modified value is used in s[q[T]]+=
    while p_idx > T * 2 {
        p_idx -= 1;
        if p_idx >= 0 && p_idx < slen {
            let val_at_p = s[p_idx as usize];
            let q_idx = val_at_p as usize;

            if q_idx < s.len() {
                // First, potentially modify the value at q_idx
                let val = s[q_idx];
                if val * 20 < N {
                    s[q_idx] |= 7;
                }

                // Then use the MODIFIED value for the increment
                let modified_val = s[q_idx];

                // s[q[T]] means s[*(q+T)], so first get q[T] then use as index
                if q_idx + (T as usize) < s.len() {
                    let qt_val = s[q_idx + (T as usize)] as usize;
                    if qt_val < s.len() {
                        s[qt_val] += modified_val / 8 * 8 + 8;
                    }
                }
            }
        }
    }

    // Third loop
    // C for loop: for(;j<T;i=j&1,y=p[W+1],z=x+y+*p,printf(...)){x=W[p=j++/2+s];}
    // The body sets p = s + (j/2) before incrementing j
    // Then the update uses the new j for i, and the new p for y and *p
    j = 0;
    let mut p_third_loop = T / 2;  // Track p offset in third loop, starts at s+0 when j=0
    while j < T {
        // Body: x=W[p=j++/2+s]
        // This sets p = s + (j/2), then increments j, then x = W[s + (j/2)]
        p_third_loop = j / 2;  // p is now s + (j/2)
        j += 1;
        let x_idx = p_third_loop + W;
        if x_idx >= 0 && x_idx < slen {
            x = s[x_idx as usize];
        }

        // Update: i=j&1, y=p[W+1], z=x+y+*p, printf(...)
        let i_bit = j & 1;
        let y_idx = p_third_loop + W + 1;
        if y_idx >= 0 && y_idx < slen {
            y = s[y_idx as usize];
        }

        let p_val = if p_third_loop >= 0 && p_third_loop < slen {
            s[p_third_loop as usize]
        } else {
            0
        };

        let z_val = x + y + p_val;

        let color = if z_val > N * 4 { 1 } else if z_val > N { 0 } else { 2 };
        let bg_color = if x % 8 - 3 != 0 && y % 8 - 4 != 0 { 33 } else { 4 };

        let ch = if j % M != 0 {
            let base_val = p_val;
            let cond1 = base_val % 8 + (-i_bit - 1) != 0;
            let cond2_val = if i_bit != 0 { x } else { y };
            let cond2 = cond2_val % 8 - 6 + i_bit != 0;

            if cond1 && cond2 { 32 } else if i_bit != 0 { 47 } else { 92 }
        } else {
            10
        };

        print!("\x1b[{};33;{}m{}\x1b[0m", color, bg_color, ch as u8 as char);
    }
}
