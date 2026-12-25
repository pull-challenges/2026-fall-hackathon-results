pub static mut p: *mut i32 = std::ptr::null_mut();

pub static mut s: [i32; 1048576] = [0; 1048576];

pub static mut z: i32 = 1;

pub static mut x: i32 = 0;

pub static mut y: i32 = 0;

pub static mut q: *mut i32 = std::ptr::null_mut();

pub static mut j: i32 = 0;

pub fn main() {
    let mut s_arr = vec![0i32; 1048576];
    let mut z_val: i32 = 1;
    let mut x_val: i32 = 0;
    let mut y_val: i32;
    let mut j_val: i32 = 0;

    let w: i32 = 80 / 2;
    let h: i32 = 24 / 2;
    let m: i32 = w.wrapping_sub(!w);
    let n: i32 = w.wrapping_mul(h);
    let t: i32 = m.wrapping_mul(h).wrapping_mul(2);
    let mut i: i32 = n.wrapping_add((2i32.wrapping_sub(w).wrapping_sub(h.wrapping_mul(3))).wrapping_div(2));
    let mut r: i32 = 4128;

    let mut p_idx: usize = t.wrapping_mul(2) as usize;

    let init_val = i
        .wrapping_add(
            (i.wrapping_rem(w.wrapping_add(w).wrapping_sub(3)))
                .wrapping_div(w.wrapping_sub(1))
                .wrapping_mul(2),
        )
        .wrapping_add(i.wrapping_div(m.wrapping_sub(4)).wrapping_mul(4))
        .wrapping_sub(!w);
    s_arr[p_idx] = init_val;
    s_arr[init_val as usize] = 7;

    while z_val != 0 {
        r = 65535 & (r.wrapping_mul(3533).wrapping_add(1));
        let i_idx = (r.wrapping_rem(z_val)) as usize;
        z_val = z_val.wrapping_sub(1);
        x_val = s_arr[p_idx.wrapping_add(i_idx)];
        s_arr[p_idx.wrapping_add(i_idx)] = s_arr[p_idx];
        s_arr[p_idx] = x_val;
        p_idx = p_idx.wrapping_add(1);
        i = 7;

        while w <= x_val
            && x_val < m.wrapping_mul(h)
            && (x_val.wrapping_rem(m).wrapping_rem(w)) != 0
            && (x_val.wrapping_rem(m)).wrapping_sub(w).wrapping_add(1) != 0
        {
            i = i.wrapping_sub(1);
            if i == 0 {
                break;
            }

            y_val = x_val
                .wrapping_add(((!i.wrapping_neg()).wrapping_div(2)).wrapping_mul(w))
                .wrapping_sub(w)
                .wrapping_sub(i.wrapping_rem(2))
                .wrapping_add(i.wrapping_div(4));

            if s_arr[y_val as usize] == 0 {
                s_arr[p_idx.wrapping_add(z_val as usize)] = y_val;
                z_val = z_val.wrapping_add(1);
                s_arr[y_val as usize] = i;
                s_arr[(y_val.wrapping_add(t)) as usize] = x_val;
            }
        }
    }

    let mut q_idx: usize;
    while p_idx > (t.wrapping_mul(2)) as usize {
        p_idx = p_idx.wrapping_sub(1);
        q_idx = s_arr[p_idx] as usize;

        if s_arr[q_idx].wrapping_mul(20) < n {
            s_arr[q_idx] |= 7;
        }
        let target = s_arr[q_idx.wrapping_add(t as usize)] as usize;
        s_arr[target] = s_arr[target].wrapping_add(s_arr[q_idx].wrapping_div(8).wrapping_mul(8).wrapping_add(8));
    }

    while j_val < t {
        let cur_j = j_val;
        j_val = j_val.wrapping_add(1);
        p_idx = (cur_j.wrapping_div(2)) as usize;
        x_val = s_arr[p_idx.wrapping_add(w as usize)];

        i = j_val & 1;
        y_val = s_arr[p_idx.wrapping_add((w.wrapping_add(1)) as usize)];
        z_val = x_val.wrapping_add(y_val).wrapping_add(s_arr[p_idx]);

        let arg1 = if z_val > n.wrapping_mul(4) {
            1
        } else if z_val > n {
            0
        } else {
            2
        };

        let arg2 = if (x_val.wrapping_rem(8) != 3) && (y_val.wrapping_rem(8) != 4) {
            33
        } else {
            4
        };

        let arg3 = if (j_val.wrapping_rem(m)) != 0 {
            let cond1 = (s_arr[p_idx].wrapping_rem(8)).wrapping_add(!i) != 0;
            let val = if i != 0 { x_val } else { y_val };
            let cond2 = (val.wrapping_rem(8)).wrapping_sub(6).wrapping_add(i) != 0;
            if cond1 && cond2 {
                ' '
            } else if i != 0 {
                '/'
            } else {
                '\\'
            }
        } else {
            '\n'
        };

        print!("\x1b[{};33;{}m{}\x1b[0m", arg1, arg2, arg3);
    }
}