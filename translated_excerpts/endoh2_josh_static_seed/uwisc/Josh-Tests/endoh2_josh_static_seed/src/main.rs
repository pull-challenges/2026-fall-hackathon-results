// Translate of heavily obfuscated C animation program
// Original: test_case/src/prog.c

use std::ptr;

// Compile-time constants (from CMake: w, h)
const W_TERM: i32 = 80;  // Default terminal width
const H_TERM: i32 = 24;  // Default terminal height

// Global variables matching C declarations: int*p,*q,s[1<<20],j,x,y,z=1;
static mut S: [i32; 1 << 20] = [0; 1 << 20];
static mut J: i32 = 0;
static mut X: i32 = 0;
static mut Y: i32 = 0;
static mut Z: i32 = 1;
static mut P: *mut i32 = ptr::null_mut();
static mut Q: *mut i32 = ptr::null_mut();

// Helper functions for raw pointer operations
unsafe fn s_read(index: i32) -> i32 {
    let base = S.as_mut_ptr();
    *base.offset(index as isize)
}

unsafe fn s_write(index: i32, value: i32) {
    let base = S.as_mut_ptr();
    *base.offset(index as isize) = value;
}

fn main() {
    // Local variables in main()
    let w = W_TERM;
    let h = H_TERM;

    let w_div_2 = w / 2;      // W = w/2 = 40
    let h_div_2 = h / 2;      // H = h/2 = 12
    let m = w_div_2 - (!w_div_2);  // M = W - !W = W + 1
    let n = w_div_2 * h_div_2;      // N = W*H
    let t = m * h_div_2 * 2;        // T = M*H*2
    let mut i = n + (2 - w_div_2 - h_div_2 * 3) / 2;  // i = N + (2-W-H*3)/2
    let mut r = 4128i32;     // R = 4128

    unsafe {
        // p = s + T*2 (T*02 in octal is T*2)
        P = S.as_mut_ptr().add((t as usize) * 2);

        // First loop (outer): for(s[*p=...]=7;z;){...}
        loop {
            if Z == 0 {
                break;
            }

            // Outer loop initialization: s[*p=...]=7
            let idx_val = i + i % (w_div_2 + w_div_2 - 3) / (w_div_2 - 1) * 2
                        + i / (m - 4) * 4 - (!w_div_2);
            *P = idx_val;
            s_write(idx_val, 7);

            // Inner loop (second for loop):
            // for(x=p[i=(R=65535&(R*3533+1))%z--],p[i]=*p,*p++=x,i=7;
            //     W<=x&&x<M*H&&x%M%W&&x%M-W+1&&--i;){...}

            // Initialize inner loop
            r = (r.wrapping_mul(3533) + 1) & 65535;
            i = r % Z;
            Z -= 1;  // This is the z-- part
            let x_val = *P.offset(i as isize);
            X = x_val;
            *P.offset(i as isize) = *P;
            *P = X;
            P = P.offset(1);
            let mut cond_i = 7i32;

            // Inner loop condition and body
            loop {
                // Check the first four conditions
                let cond_part = w_div_2 <= X && X < m * h_div_2 && X % m % w_div_2 != 0
                     && X % m - w_div_2 + 1 != 0;

                // Now check and apply --i
                // Important: in C, negative i is non-zero (truthy), so the loop continues!
                cond_i -= 1;

                // The condition is true if cond_part AND (cond_i != 0)
                // The loop exits when: cond_part is false OR cond_i == 0
                if !cond_part || cond_i == 0 {
                    break;
                }

                // Body: !s[y=x+~-i/2*W-W-i%2+i/4]?s[p[z++]=y]=i,s[y+T]=x:0;
                // ~-i/2 means ~((-i)/2)
                let y_val = X + (!((-cond_i) / 2)) * w_div_2 - w_div_2
                          - cond_i % 2 + cond_i / 4;
                Y = y_val;

                if s_read(y_val) == 0 {
                    let p_z_idx = *P.add(Z as usize);
                    s_write(p_z_idx, Y);
                    Z += 1;  // This is the z++ part
                    s_write(y_val + t, X);
                }
            }
        }

        // Second loop: for(;p>s+T*2;*q|=*q*20<N?7:0,s[q[T]]+=*q/8*8+8){q=s+*--p;}
        loop {
            if P <= S.as_mut_ptr().add((t as usize) * 2) {
                break;
            }

            P = P.offset(-1);
            Q = S.as_mut_ptr().offset(*P as isize);

            if *Q * 20 < n {
                *Q |= 7;
            }

            let q_val = *Q;
            let q_t_offset = (*Q) + t;
            let q_t_val = s_read(q_t_offset);
            s_write(q_t_offset, q_t_val + q_val / 8 * 8 + 8);
        }

        // Third loop: for(;j<T;i=j&1,y=p[W+1],z=x+y+*p,printf(...)){x=W[p=j++/2+s];}
        while J < t {
            i = J & 1;
            Y = *P.offset((w_div_2 + 1) as isize);
            let z = X + Y + *P;

            // Calculate the first parameter for printf: z>N*4?1:z>N?0:2
            let color_param = if z > n * 4 { 1 } else if z > n { 0 } else { 2 };

            // Calculate the second parameter: x%8-3&&y%8-4?33:4
            let attr_param = if X % 8 - 3 != 0 && Y % 8 - 4 != 0 { 33 } else { 4 };

            // Calculate the character parameter
            let char_param: u8 = if J % m == 0 {
                10  // newline
            } else {
                let inner_cond = X % 8 + (!(i)) != 0;
                let val = if i != 0 { X } else { Y };
                let check = val % 8 - 6 + i;

                if inner_cond && check != 0 {
                    32  // space
                } else if i != 0 {
                    47  // '/'
                } else {
                    92  // '\'
                }
            };

            // Print the ANSI escape sequence
            print!("\x1b[{};33;{}m{}\x1b[0m", color_param, attr_param, char_param as char);

            // Increment: x = W[p = j++/2+s]
            // This is accessing s[(j/2) + W] after updating p
            let new_p_offset = (J / 2);
            P = S.as_mut_ptr().offset(new_p_offset as isize);
            J += 1;
            X = *P.offset(w_div_2 as isize);
        }
    }
}
