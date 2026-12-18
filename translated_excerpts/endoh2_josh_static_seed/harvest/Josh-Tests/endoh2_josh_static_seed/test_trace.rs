fn main() {
    let w: i32 = 80;
    let h: i32 = 24;

    let W = w / 2;
    let H = h / 2;
    let M = W - (-W - 1);  // Current Rust implementation
    let N = W * H;
    let T = M * H * 2;

    println!("w={}, h={}", w, h);
    println!("W={}, H={}, M={}, N={}, T={}", W, H, M, N, T);

    let mut s = vec![0i32; 1 << 20];
    let slen = s.len() as i32;

    let mut z: i32 = 1;
    let mut R = 4128i32;

    let mut p_idx: i32 = T * 2;

    let init_i = N + (2 - W - H * 3) / 2;
    println!("init_i = {} + (2 - {} - {} * 3) / 2 = {} + (2 - {} - {}) / 2 = {} + {} / 2 = {} + {} = {}",
             N, W, H, N, W, H*3, N, 2-W-H*3, N, (2-W-H*3)/2, init_i);
    
    let init_val = init_i + init_i % (W + W - 3) / (W - 1) * 2 + init_i / (M - 4) * 4 - (-W - 1);
    println!("init_val calculation:");
    println!("  init_i = {}", init_i);
    println!("  init_i % (W+W-3) = {} % {} = {}", init_i, W+W-3, init_i % (W+W-3));
    println!("  (init_i % (W+W-3)) / (W-1) = {} / {} = {}", init_i % (W+W-3), W-1, (init_i % (W+W-3)) / (W-1));
    println!("  ((init_i % (W+W-3)) / (W-1)) * 2 = {} * 2 = {}", (init_i % (W+W-3)) / (W-1), (init_i % (W+W-3)) / (W-1) * 2);
    println!("  init_i / (M-4) = {} / {} = {}", init_i, M-4, init_i / (M-4));
    println!("  (init_i / (M-4)) * 4 = {} * 4 = {}", init_i / (M-4), (init_i / (M-4)) * 4);
    println!("  -(-W-1) = -(-({})-1) = {}", W, -(-W-1));
    println!("  init_val = {} + {} + {} - ({}) = {}", 
             init_i,
             (init_i % (W+W-3)) / (W-1) * 2,
             (init_i / (M-4)) * 4,
             -(-W-1),
             init_val);

    if init_val >= 0 && init_val < slen {
        s[init_val as usize] = 7;
    }
    if p_idx >= 0 && p_idx < slen {
        s[p_idx as usize] = init_val;
    }

    println!("\nStarting first loop with z={}", z);
    
    // Trace first few iterations
    let mut iter = 0;
    loop {
        if z == 0 {
            break;
        }

        println!("\n--- Iteration {} (z={}) ---", iter, z);

        R = 65535 & (R * 3533 + 1);
        let i_idx = (R % z) as usize;
        println!("R = 65535 & ({} * 3533 + 1) = {}", R ^ (65535 & (R * 3533 + 1)), R);
        println!("i_idx = R % z = {} % {} = {}", R, z, i_idx);
        z -= 1;
        println!("z decremented to {}", z);

        let idx1 = (p_idx as usize).wrapping_add(i_idx);
        let mut x = 0i32;
        if idx1 < s.len() && p_idx >= 0 && p_idx < slen {
            x = s[idx1];
            s[idx1] = s[p_idx as usize];
            s[p_idx as usize] = x;
        }
        println!("Swapped s[{}] and s[{}]", idx1, p_idx as usize);
        println!("x = {}", x);
        p_idx += 1;

        // Inner loop
        let mut i = 7i32;
        println!("Inner loop starting with i=7");
        
        loop {
            i -= 1;
            println!("  i = {}", i);

            if !(W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 != 0) {
                println!("  Breaking: condition failed");
                break;
            }
            if i == 0 {
                println!("  Breaking: i == 0");
                break;
            }

            let not_neg_i = i - 1;
            let calc_y = x + not_neg_i / 2 * W - W - i % 2 + i / 4;
            println!("    calc_y = {} + {} / 2 * {} - {} - {} % 2 + {} / 4 = {}", x, not_neg_i, W, W, i, i, calc_y);

            if calc_y >= 0 && calc_y < slen {
                let y_idx = calc_y as usize;
                if s[y_idx] == 0 {
                    println!("    s[{}] is 0, setting values", y_idx);
                    z += 1;
                    s[y_idx] = i;
                    if y_idx + (T as usize) < s.len() {
                        s[y_idx + (T as usize)] = x;
                    }
                }
            }
        }

        iter += 1;
        if iter >= 5 {
            println!("\nStopping trace after 5 iterations");
            break;
        }
    }
}
