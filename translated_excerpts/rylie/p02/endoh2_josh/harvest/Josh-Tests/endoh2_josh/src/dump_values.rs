use std::process;

const W_TERM: i32 = 80;
const H_TERM: i32 = 24;

pub fn dump_values() {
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

    let mut i = n + (2 - w - h * 3) / 2;
    let r = process::id() as i32;
    let mut r_var = r;
    let s_ptr = s.as_mut_ptr();
    p = unsafe { s_ptr.add((t * 2) as usize) };

    // Phase 1 initialization
    unsafe {
        let init_val = i + i % (w + w - 3) / (w - 1) * 2 + i / (m - 4) * 4 + (w + 1);
        *p = init_val;
        s[init_val as usize] = 7;
    }

    // Phase 1 main loop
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

    println!("After Phase 1:");
    println!("s[0]={}, s[40]={}, s[41]={}", s[0], s[40], s[41]);

    // Phase 2: stack processing
    unsafe {
        while p > s_ptr.add((t * 2) as usize) {
            p = p.offset(-1);
            let index = *p as usize;
            q = s_ptr.add(index);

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

    // Check the z value at first output
    j = 0;
    unsafe {
        p = s_ptr.add((j / 2) as usize);
        x = *p.add(w as usize);
        j += 1;

        i = j & 1;
        y = *p.add((w + 1) as usize);
        let z_val = x + y + *p;

        println!("First output: p=s[0], x=s[40]={}, y=s[41]={}, *p=s[0]={}", x, y, *p);
        println!("z = x + y + *p = {} + {} + {} = {}", x, y, *p, z_val);
        println!("color_code: z > n*4? {} > {} = {}", z_val, n*4, z_val > n*4);
        println!("color_code: z > n? {} > {} = {}", z_val, n, z_val > n);
        let color_code = if z_val > n * 4 { 1 } else if z_val > n { 0 } else { 2 };
        println!("color_code = {}", color_code);
    }
}
