use std::process;

const W_TERM: i32 = 80;
const H_TERM: i32 = 24;
const FIXED_SEED: i32 = 12345;

pub fn test_maze() {
    let mut p: *mut i32;
    let mut q: *mut i32;
    let mut s = vec![0i32; 1 << 20];
    let mut j: i32 = 0;
    let mut x: i32;
    let mut y: i32;
    let mut z = 1i32;

    // Calculate dimensions
    let w = W_TERM / 2;
    let h = H_TERM / 2;
    let m = w - !w;
    let n = w * h;
    let t = m * h * 2;

    println!("=== TEST MAZE ===");
    println!("w={}, h={}, m={}, n={}, t={}", w, h, m, n, t);

    // Initial i value
    let mut i = n + (2 - w - h * 3) / 2;
    let mut r_var = FIXED_SEED;
    let s_ptr = s.as_mut_ptr();
    p = unsafe { s_ptr.add((t * 2) as usize) };

    // Phase 1 initialization
    unsafe {
        let init_val = i + i % (w + w - 3) / (w - 1) * 2 + i / (m - 4) * 4 + (w + 1);
        *p = init_val;
        s[init_val as usize] = 7;
        println!("Init: *p = {}", init_val);
    }

    // Phase 1 main loop
    let mut iteration = 0;
    while z > 0 {
        iteration += 1;

        r_var = 65535 & (r_var * 3533 + 1);
        i = r_var % z;
        z -= 1;

        x = unsafe { *p.add(i as usize) };

        if iteration <= 3 {
            println!("Iteration {}: i={}, x={}, z now {}", iteration, i, x, z);
        }

        unsafe {
            let orig_p_val = *p;
            *p.add(i as usize) = orig_p_val;
            *p = x;
            p = p.offset(1);
        }

        i = 7;

        loop {
            if !(w <= x && x < m * h && x % m % w != 0 && x % m - w + 1 != 0) {
                if iteration <= 3 {
                    println!("  Inner loop exited: x={}", x);
                }
                break;
            }

            i -= 1;
            if i <= 0 {
                break;
            }

            let y_offset = x + (i - 1) / 2 * w - w - i % 2 + i / 4;

            if iteration <= 3 {
                println!("  i={}, y_offset={}, s[y_offset]={}", i, y_offset, unsafe { s[y_offset as usize] });
            }

            unsafe {
                if s[y_offset as usize] == 0 {
                    let p_base = p.offset_from(s_ptr) as i32;
                    *p.add(z as usize) = y_offset;
                    if iteration <= 3 || y_offset < 50 {
                        println!("    Enqueued y_offset={} at p[{}]=s[{}], z now {}",
                                 y_offset, z, p_base + z, z + 1);
                    }
                    z += 1;
                    s[y_offset as usize] = i;
                    s[(y_offset + t) as usize] = x;
                } else if iteration <= 3 {
                    println!("    y_offset={} already visited, s[y_offset]={}", y_offset, s[y_offset as usize]);
                }
            }
        }
    }

    // Check after phase 1
    println!("\nAfter Phase 1:");
    println!("s[0]={}, s[40]={}, s[41]={}", s[0], s[40], s[41]);

    // Phase 2: stack processing
    unsafe {
        while p > s_ptr.add((t * 2) as usize) {
            p = p.offset(-1);
            let index = *p as usize;
            q = s_ptr.add(index);

            // Modify *q first, then use the modified value
            if *q * 20 < n {
                *q = *q | 7;
            } else {
                *q = *q | 0;
            }

            // s[q[T]] += ... is double indirection: s[s[index+T]] += ...
            let target_index = s[index + (t as usize)] as usize;
            s[target_index] += *q / 8 * 8 + 8;
        }
    }

    println!("After Phase 2:");
    println!("s[0]={}, s[40]={}, s[41]={}", s[0], s[40], s[41]);
}
