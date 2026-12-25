use std::process;

const W_TERM: i32 = 80;
const H_TERM: i32 = 24;
const FIXED_SEED: i32 = 12345;

pub fn trace_phase2() {
    let mut p: *mut i32;
    let mut q: *mut i32;
    let mut s = vec![0i32; 1 << 20];
    let mut j: i32 = 0;
    let mut x: i32;
    let mut y: i32;
    let mut z = 1i32;

    let w = W_TERM / 2;
    let h = H_TERM / 2;
    let m = w - !w;
    let n = w * h;
    let t = m * h * 2;

    let mut i = n + (2 - w - h * 3) / 2;
    let mut r_var = FIXED_SEED;
    let s_ptr = s.as_mut_ptr();
    p = unsafe { s_ptr.add((t * 2) as usize) };

    // Phase 1
    unsafe {
        let init_val = i + i % (w + w - 3) / (w - 1) * 2 + i / (m - 4) * 4 + (w + 1);
        *p = init_val;
        s[init_val as usize] = 7;
    }

    while z > 0 {
        r_var = 65535 & (r_var * 3533 + 1);
        i = r_var % z;
        z -= 1;

        x = unsafe { *p.add(i as usize) };

        unsafe {
            let orig_p_val = *p;
            *p.add(i as usize) = orig_p_val;
            *p = x;
            p = p.offset(1);
        }

        i = 7;

        loop {
            if !(w <= x && x < m * h && x % m % w != 0 && x % m - w + 1 != 0) {
                break;
            }

            i -= 1;
            if i <= 0 {
                break;
            }

            let y_offset = x + (i - 1) / 2 * w - w - i % 2 + i / 4;

            unsafe {
                if s[y_offset as usize] == 0 {
                    *p.add(z as usize) = y_offset;
                    z += 1;
                    s[y_offset as usize] = i;
                    s[(y_offset + t) as usize] = x;
                }
            }
        }
    }

    println!("After Phase 1: s[0]={}, s[40]={}, s[41]={}", s[0], s[40], s[41]);

    unsafe {
        println!("After Phase 1: p points to s[{}]", p.offset_from(s_ptr));
        println!("First 20 queue entries (starting from initial p):");
        let start_p = unsafe { s_ptr.add((t * 2 + 1) as usize) };  // s[3889]
        for idx in 0..20 {
            let entry = *start_p.add(idx);
            println!("  s[{}] = {}", 3889 + idx, entry);
        }
    }

    // Phase 2: Trace first 5 iterations
    println!("\nPhase 2 trace:");
    let mut iter_count = 0;
    unsafe {
        let initial_p = p;
        while p > s_ptr.add((t * 2) as usize) {
            iter_count += 1;
            if iter_count > 5 {
                break;
            }

            p = p.offset(-1);
            let p_offset = p.offset_from(s_ptr);
            let index = *p as usize;

            println!("Iter {}: p at s[{}], *p={} (index)", iter_count, p_offset, *p);

            q = s_ptr.add(index);
            let q_val_before = *q;
            println!("  q=s[{}], *q before={}", index, q_val_before);

            if *q * 20 < n {
                *q = *q | 7;
            } else {
                *q = *q | 0;
            }

            let q_val_after = *q;
            let addition = *q / 8 * 8 + 8;
            println!("  *q after={}, addition={}", q_val_after, addition);
            println!("  s[{}+{}] += {}", index, t, addition);

            // s[q[T]] += ... is double indirection: s[s[index+T]] += ...
            let target_index = s[index + (t as usize)] as usize;
            s[target_index] += *q / 8 * 8 + 8;
        }
    }

    println!("\nAfter Phase 2: s[0]={}, s[40]={}, s[41]={}", s[0], s[40], s[41]);
    println!("s[0+t]={}, s[40+t]={}, s[41+t]={}", s[t as usize], s[40 + (t as usize)], s[41 + (t as usize)]);
}
