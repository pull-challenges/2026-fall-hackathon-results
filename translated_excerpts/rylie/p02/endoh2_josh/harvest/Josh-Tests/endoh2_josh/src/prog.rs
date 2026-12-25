use std::process;

// Global variables from C code (simulated as local for now)
// In C: int*p,*q,s[1<<20],j,x,y,z=1;

// Compile-time configuration from CMake (default: 80x24 terminal)
// These match the C preprocessor macros w and h
const W_TERM: i32 = 80;  // TERM_COLS default
const H_TERM: i32 = 24;  // TERM_ROWS default

pub fn run_prog() {
    // Global variables from C code
    let mut p: *mut i32;
    let mut q: *mut i32;
    let mut s = vec![0i32; 1 << 20];  // s[1<<20] array
    let mut j: i32 = 0;
    let mut x: i32;
    let mut y: i32;
    let mut z = 1i32;

    // Calculate dimensions based on terminal width/height
    // W = w/2, H = h/2
    let w = W_TERM / 2;
    let h = H_TERM / 2;

    // M = W - ~W = W - (-(W+1)) = 2W + 1
    let m = w - !w;  // In Rust: !w is bitwise NOT, mathematically -(w+1)
    let n = w * h;
    let t = m * h * 2;

    // Initial i value: N + (2 - W - H*3)/2
    let mut i = n + (2 - w - h * 3) / 2;
    // Use process ID as seed, matching C code behavior
    let r = process::id() as i32;
    let mut r_var = r;

    // Convert to raw pointers for the pointer arithmetic
    let s_ptr = s.as_mut_ptr();
    p = unsafe { s_ptr.add((t * 2) as usize) };

    // First segment: initialization
    unsafe {
        // *p = i + i%(W+W-3)/(W-1)*2 + i/(M-4)*4 - ~W
        // In C: ~W is bitwise NOT = -(W+1), so -~W = +(W+1)
        let init_val = i + i % (w + w - 3) / (w - 1) * 2 + i / (m - 4) * 4 + (w + 1);
        *p = init_val;
        s[init_val as usize] = 7;
    }

    // Main loop with z iterations
    while z > 0 {
        // First update R and compute new i
        r_var = 65535 & (r_var * 3533 + 1);
        i = r_var % z;
        z -= 1;

        // Now read x using the NEW i value
        x = unsafe { *p.add(i as usize) };

        unsafe {
            // C code: p[i]=*p,*p++=x
            // This means: p[i] = *p; *p = x; p++
            let orig_p_val = *p;      // Read current value at p
            *p.add(i as usize) = orig_p_val;  // Write it to p[i]
            *p = x;                   // Write x to p
            p = p.offset(1);          // Increment p
        }

        i = 7;

        // Inner loop: check and store positions
        // C condition: W<=x&&x<M*H&&x%M%W&&x%M-W+1&&--i
        // This means: pre-decrement i as part of condition check
        loop {
            // Check the first four conditions
            if !(w <= x && x < m * h && x % m % w != 0 && x % m - w + 1 != 0) {
                break;
            }

            // Pre-decrement i as part of condition, check if non-zero
            i -= 1;
            if i <= 0 {
                break;
            }

            // Loop body: calculate and store positions
            // y = x + ~-i/2*W - W - i%2 + i/4
            // where ~-i = i-1, so we compute (i-1)/2*W not i/2*W
            // Note: at this point i has been decremented
            let y_offset = x + (i - 1) / 2 * w - w - i % 2 + i / 4;

            unsafe {
                if s[y_offset as usize] == 0 {
                    // C code: s[p[z++]=y]=i, s[y+T]=x
                    // This means: p[z] = y_offset; z++; s[y_offset] = i; s[y_offset+T] = x
                    *p.add(z as usize) = y_offset;  // Write y_offset to p[z]
                    z += 1;
                    s[y_offset as usize] = i;      // Write i to s[y_offset]
                    s[(y_offset + t) as usize] = x; // Write x to s[y_offset+T]
                }
            }
        }
    }

    // Second segment: stack processing
    // C code: for(;p>s+T*2;*q|=*q*20<N?7:0,s[q[T]]+=*q/8*8+8){q=s+*--p;}
    unsafe {
        while p > s_ptr.add((t * 2) as usize) {
            // Body: q = s + *--p (pre-decrement p, read index, set q to s[index])
            p = p.offset(-1);           // Pre-decrement p
            let index = *p as usize;    // Read the index stored at p
            q = s_ptr.add(index);       // q = s + index

            // Increment clause operations - NOTE: *q is MODIFIED by the first statement
            // and the MODIFIED value is used in the second statement

            // *q |= (*q*20 < N) ? 7 : 0
            if *q * 20 < n {
                *q = *q | 7;
            } else {
                *q = *q | 0;
            }

            // s[q[T]] += *q/8*8+8
            // This is: s[s[index+T]] += ... (double indirection!)
            // The value at s[index+T] is itself an index into s
            let target_index = s[index + (t as usize)] as usize;
            s[target_index] += *q / 8 * 8 + 8;
        }
    }

    // Third segment: output rendering
    // The C code is: for(;j<T;i=j&1,y=p[W+1],z=x+y+*p,printf(...)){x=W[p=j++/2+s];}
    // The order is: check condition, execute body, execute increment
    unsafe {
        loop {
            if j >= t {
                break;
            }

            // For loop body: x = W[p = j/2 + s]; then j++
            // NOTE: In C, W[p] where W is an int and p is int* is equivalent to p[W]
            // This reads from s[j/2 + W], not s[j/2]
            p = s_ptr.add((j / 2) as usize);
            // W[p] in C is equivalent to p[W], so we read from s[j/2 + w]
            x = *p.add(w as usize);
            j += 1;

            // For loop increment clause (printf happens here, using updated j)
            i = j & 1;
            y = *p.add((w + 1) as usize);
            z = x + y + *p;

            let color_code = if z > n * 4 {
                1
            } else if z > n {
                0
            } else {
                2
            };

            let color = if x % 8 != 3 && y % 8 != 4 {
                33
            } else {
                4
            };

            let char_code = if j % m != 0 {
                let check_val = if i == 0 { x } else { y };
                // C expression: *p%8+~i && (i?x:y)%8-6+i ? 32 : i?47:92
                // This checks if both expressions are non-zero
                let lhs = (*p % 8) + (!i);  // ~i in C is bitwise NOT
                let rhs = (check_val % 8) - 6 + i;
                if lhs != 0 && rhs != 0 {
                    32  // space
                } else {
                    if i == 0 { 92 } else { 47 }  // \ or /
                }
            } else {
                10  // newline
            };

            print!("\x1b[{};33;{}m{}\x1b[0m", color_code, color, char_code as u8 as char);
        }
    }
}
