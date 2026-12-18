use std::process;

const W_TERM: i32 = 80;
const H_TERM: i32 = 24;

pub fn debug_trace() {
    println!("=== INITIALIZATION TRACE ===\n");

    // Global variables from C code
    let mut p: *mut i32;
    let mut q: *mut i32;
    let mut s = vec![0i32; 1 << 20];
    let mut j: i32 = 0;
    let mut x: i32;
    let mut y: i32;
    let mut z = 1i32;

    // Calculate dimensions
    let w = W_TERM / 2;  // 40
    let h = H_TERM / 2;  // 12
    let m = w - !w;      // 81
    let n = w * h;       // 480
    let t = m * h * 2;   // 1944

    println!("Terminal: 80x24");
    println!("w={}, h={}, m={}, n={}, t={}\n", w, h, m, n, t);

    // Initial i value
    let mut i = n + (2 - w - h * 3) / 2;
    println!("Initial i calculation:");
    println!("  n + (2 - w - h*3)/2 = {} + (2 - {} - {})/2 = {} + {}/2 = {}\n",
             n, w, h*3, n, 2 - w - h*3, i);

    // Setup pointer and seed (use fixed seed for reproducibility)
    let r = 12345i32;
    let mut r_var = r;
    let s_ptr = s.as_mut_ptr();
    p = unsafe { s_ptr.add((t * 2) as usize) };

    println!("Initial setup:");
    println!("  p points to s[{}] (s + t*2)", t * 2);
    println!("  r_var (seed) = {}\n", r_var);

    // FIRST SEGMENT: Initialization
    println!("=== PHASE 1: INITIALIZATION ===\n");

    unsafe {
        let init_val = i + i % (w + w - 3) / (w - 1) * 2 + i / (m - 4) * 4 + (w + 1);
        println!("Init value calculation (NOTE: -~w becomes +(w+1)):");
        println!("  i + i%(w+w-3)/(w-1)*2 + i/(m-4)*4 + (w+1)");
        println!("  = {} + {}%{}/{} * 2 + {}/{} * 4 + {}", i, i, w+w-3, w-1, i, m-4, w+1);
        println!("  = {} + {} / {} * 2 + {} * 4 + {}", i, i%(w+w-3), w-1, i/(m-4), w+1);
        println!("  = {} + {} * 2 + {} * 4 + {}", i, (i%(w+w-3))/(w-1), i/(m-4), w+1);
        println!("  = {} + {} + {} + {}", i, ((i%(w+w-3))/(w-1))*2, (i/(m-4))*4, w+1);
        println!("  = {}\n", init_val);

        *p = init_val;
        s[init_val as usize] = 7;
        println!("*p = {}, s[{}] = 7\n", init_val, init_val);
    }

    // Main loop with z iterations
    println!("=== PHASE 1: MAIN LOOP ===\n");
    let mut iteration = 0;
    while z > 0 {
        iteration += 1;
        if iteration > 10 {
            println!("... (more iterations)\n");
            break;
        }
        println!("Iteration {}: z={}", iteration, z);

        r_var = 65535 & (r_var * 3533 + 1);

        i = r_var % z;
        z -= 1;
        println!("  i = r_var % z = {} % {} = {}", r_var, z+1, i);

        x = unsafe { *p.add(i as usize) };
        println!("  Read x from p[{}] = p[i], x = {}", i, x);
        println!("  After swap: p incremented, z = {}", z);

        unsafe {
            // C code: p[i]=*p,*p++=x
            let orig_p_val = *p;
            *p.add(i as usize) = orig_p_val;
            *p = x;
            println!("  Swap: p was at s[{}], wrote {} to p[{}]=s[{}], wrote {} to *p=s[{}]",
                     p.offset_from(s_ptr), orig_p_val, i, p.offset_from(s_ptr)+i as isize, x, p.offset_from(s_ptr));
            p = p.offset(1);
            println!("  After p++: p now points to s[{}]", p.offset_from(s_ptr));
        }

        i = 7;

        println!("  Inner loop check: x={}", x);
        println!("    w <= x? {} <= {} = {}", w, x, w <= x);
        println!("    x < m*h? {} < {} = {}", x, m*h, x < m*h);
        println!("    x%m%w != 0? {}%{}%{} != 0 = {}", x, m, w, x%m%w != 0);
        println!("    x%m - w + 1 != 0? {}%{} - {} + 1 != 0 = {}", x, m, w, x%m - w + 1 != 0);

        // Inner loop: C condition is W<=x&&x<M*H&&x%M%W&&x%M-W+1&&--i
        let mut inner_iterations = 0;
        loop {
            // Check the first four conditions
            if !(w <= x && x < m * h && x % m % w != 0 && x % m - w + 1 != 0) {
                break;
            }

            // Pre-decrement i as part of condition
            i -= 1;
            inner_iterations += 1;
            if i <= 0 {
                break;
            }

            // Loop body
            let y_offset = x + (i - 1) / 2 * w - w - i % 2 + i / 4;

            unsafe {
                if s[y_offset as usize] == 0 {
                    // C code: s[p[z++]=y]=i, s[y+T]=x
                    *p.add(z as usize) = y_offset;
                    s[y_offset as usize] = i;
                    if y_offset < 50 || y_offset > 450 {
                        println!("    i={}: y_offset={}, storing at p[{}], s[{}]={}, s[{}]={}", i, y_offset, z, y_offset, i, y_offset + t, x);
                    }
                    z += 1;
                    s[(y_offset + t) as usize] = x;
                }
            }
        }
        println!("  Inner loop iterations: {} (z now = {})\n", inner_iterations, z);
    }

    println!("\n=== After Phase 1 ===");
    println!("p now points to offset {}", unsafe { p.offset_from(s_ptr) });

    // Check values
    unsafe {
        println!("s[0]={}, s[40]={}, s[41]={}, s[80]={}, s[81]={}", s[0], s[40], s[41], s[80], s[81]);
        println!("First 20 non-zero values in s:");
        let mut count = 0;
        for idx in 0..1000 {
            if s[idx] != 0 {
                print!("s[{}]={} ", idx, s[idx]);
                count += 1;
                if count >= 20 { break; }
            }
        }
        println!();
    }

    // SECOND SEGMENT: Stack processing
    println!("\n=== PHASE 2: STACK PROCESSING ===\n");

    let mut phase2_iteration = 0;
    unsafe {
        while p > s_ptr.add((t * 2) as usize) {
            phase2_iteration += 1;

            // Pre-decrement p and read the index
            p = p.offset(-1);
            let index = *p as usize;

            println!("Iteration {}: p at offset {}, s[p] = {} (index)", phase2_iteration, p.offset_from(s_ptr), index);

            q = s_ptr.add(index);
            println!("  q = s + {} = s[{}], *q before modification = {}", index, index, *q);

            // Modify *q first, then use the modified value
            if *q * 20 < n {
                *q = *q | 7;
                println!("  {} * 20 < {} (n), set *q |= 7", (*q) & !7, n);
            } else {
                *q = *q | 0;
                println!("  {} * 20 >= {} (n), set *q |= 0", *q, n);
            }

            let addition = *q / 8 * 8 + 8;
            println!("  *q after modification = {}, addition = {}", *q, addition);
            s[index + (t as usize)] += addition;
            println!("  s[{} + {}] += {}", index, t, addition);
            println!();

            if phase2_iteration > 10 {
                println!("... (more iterations)\n");
                break;
            }
        }
    }

    // THIRD SEGMENT: Output rendering
    println!("\n=== PHASE 3: OUTPUT (First 3 iterations) ===\n");

    j = 0;
    for _ in 0..3 {
        unsafe {
            if j >= t {
                break;
            }

            // For loop body: set p and read x
            p = s_ptr.add((j / 2) as usize);
            let p_offset = p.offset_from(s_ptr);
            x = *p.add(w as usize);
            j += 1;

            // For loop increment
            i = j & 1;
            y = *p.add((w + 1) as usize);
            z = x + y + *p;

            println!("j={} (iteration {}):", j - 1, (j - 1) + 1);
            println!("  p = s + {}", p_offset);
            println!("  x = p[{}] = s[{}] = {}", w, p_offset + w as isize, x);
            println!("  i = j & 1 = {} & 1 = {}", j, i);
            println!("  y = p[{}] = s[{}] = {}", w+1, p_offset + w as isize + 1, y);
            println!("  *p = s[{}] = {}", p_offset, *p);
            println!("  z = x + y + *p = {} + {} + {} = {}", x, y, *p, z);

            let color_code = if z > n * 4 { 1 } else if z > n { 0 } else { 2 };
            println!("  color_code = {}", color_code);
            println!("  Expected: z={} > n*4={} ? 1 : z > n={} ? 0 : 2", z, n*4, n);
            println!();
        }
    }

    println!("\nKey insight:");
    println!("At j=0, we access s[40] and s[41]");
    println!("Current s[40] = {}, s[41] = {}", s[40], s[41]);
    println!("These determine z at first output");
}
