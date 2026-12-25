extern "C" {
    fn printf(__format: *const i8, ...)
    -> i32;
}
pub static mut p: *mut i32 = 0 as *const i32 as *mut i32;
pub static mut q: *mut i32 = 0 as *const i32 as *mut i32;
pub static mut s: [i32; 1048576] = [0; 1048576];
pub static mut j: i32 = 0;
pub static mut x: i32 = 0;
pub static mut y: i32 = 0;
pub static mut z: i32 = 1;
unsafe fn main_0() -> i32 {
    let mut W: i32 = w / 2;
    let mut H: i32 = h / 2;
    let mut M: i32 = W - !W;
    let mut N: i32 = W * H;
    let mut T: i32 = M * H * 2;
    let mut i: i32 = N + (2 - W - H * 3) / 2;
    let mut R: i32 = std::process::id() as i32;
    (p = s.as_mut_ptr().offset((T * 0o2) as isize));
    (*p = i + i % (W + W - 3) / (W - 1) * 2 + i / (M - 4) * 4 - !W);
    (s[(*p) as usize] = 7);
    while z != 0 {
        (R = 65535 & R * 3533 + 1);
        let mut fresh0: i32 = z;
        (z = z - 1);
        (i = R % fresh0);
        (x = *p.offset(i as isize));
        (*p.offset(i as isize) = *p);
        let mut fresh1: Option<&mut i32> = p.as_mut();
        (p = p.offset(1));
        (*fresh1.unwrap() = x);
        (i = 7);
        while W <= x && x < M * H && x % M % W != 0 && x % M - W + 1 != 0 &&
                { i -= 1; i != 0 } {
            (y = x + !-i / 2 * W - W - i % 2 + i / 4);
            if s[y as usize] == 0 {
                let mut fresh2: i32 = z;
                (z = z + 1);
                (*p.offset(fresh2 as isize) = y);
                (s[(*p.offset(fresh2 as isize)) as usize] = i);
                (s[(y + T) as usize] = x);
            } else {};
        }
    }
    while p > s.as_mut_ptr().offset((T * 2) as isize) {
        (p = p.offset(-1));
        (q = s.as_mut_ptr().offset((*p) as isize));
        (*q |= (if (*q * 20) < N { 7 } else { 0 }));
        (s[(*q.offset(T as isize)) as usize] += *q / 8 * 8 + 8);
    }
    while j < T {
        let mut fresh4: i32 = j;
        (j = j + 1);
        (p = s.as_mut_ptr().offset((fresh4 / 2) as isize));
        (x = *p.offset(W as isize));
        (i = j & 1);
        (y = *p.offset((W + 1) as isize));
        (z = x + y + *p);
        printf(b"\x1B[%d;33;%dm%c\x1B[0m\0" as *const u8 as *const i8,
            (if z > N * 4 { 1 } else { (if z > N { 0 } else { 2 }) }),
            (if x % 8 - 3 != 0 && y % 8 - 4 != 0 { 33 } else { 4 }),
            (if j % M != 0 {
                    (if *p % 8 + !i != 0 &&
                                (if i != 0 { x } else { y }) % 8 - 6 + i != 0 {
                            32
                        } else { (if i != 0 { 47 } else { 92 }) })
                } else { 10 }));
    }
    return 0;
}
pub const h: i32 = 24;
pub const w: i32 = 80;
pub fn main() { unsafe { ::std::process::exit(main_0()) } }
