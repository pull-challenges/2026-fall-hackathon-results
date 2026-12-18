use std::sync::atomic::AtomicUsize;

#[allow(non_upper_case_globals)]
pub static p: AtomicUsize = AtomicUsize::new(0);

use std::sync::atomic::AtomicI32;

#[allow(non_upper_case_globals)]
pub static s: [AtomicI32; 1048576] = {
    const ZERO: AtomicI32 = AtomicI32::new(0);
    [ZERO; 1048576]
};

#[allow(non_upper_case_globals)]
pub static z: AtomicI32 = AtomicI32::new(1);

#[allow(non_upper_case_globals)]
pub static x: AtomicI32 = AtomicI32::new(0);

#[allow(non_upper_case_globals)]
pub static y: AtomicI32 = AtomicI32::new(0);

#[allow(non_upper_case_globals)]
pub static q: AtomicUsize = AtomicUsize::new(0);

#[allow(non_upper_case_globals)]
pub static j: AtomicI32 = AtomicI32::new(0);

use std::sync::atomic::Ordering;

pub fn main() {
    let w: i32 = 80 / 2;
    let h: i32 = 24 / 2;
    let m: i32 = w.wrapping_sub(!w);
    let n: i32 = w.wrapping_mul(h);
    let t: i32 = m.wrapping_mul(h).wrapping_mul(2);
    let mut i: i32 = n.wrapping_add(
        (2i32.wrapping_sub(w).wrapping_sub(h.wrapping_mul(3))) / 2,
    );
    let mut r: i32 = std::process::id() as i32;

    p.store((t.wrapping_mul(2)) as usize, Ordering::SeqCst);

    let first_val = i
        .wrapping_add(
            (i.wrapping_rem(w.wrapping_add(w).wrapping_sub(3)) / (w.wrapping_sub(1)))
                .wrapping_mul(2),
        )
        .wrapping_add((i / (m.wrapping_sub(4))).wrapping_mul(4))
        .wrapping_sub(!w);

    let p_init = p.load(Ordering::SeqCst);
    s[p_init].store(first_val, Ordering::SeqCst);
    s[first_val as usize].store(7, Ordering::SeqCst);

    while z.load(Ordering::SeqCst) != 0 {
        let cur_z = z.load(Ordering::SeqCst);
        z.store(cur_z.wrapping_sub(1), Ordering::SeqCst);
        r = 65535 & (r.wrapping_mul(3533).wrapping_add(1));
        i = r.wrapping_rem(cur_z);

        let p_cur = p.load(Ordering::SeqCst);
        let x_val = s[p_cur.wrapping_add(i as usize)].load(Ordering::SeqCst);
        x.store(x_val, Ordering::SeqCst);

        let star_p = s[p_cur].load(Ordering::SeqCst);
        s[p_cur.wrapping_add(i as usize)].store(star_p, Ordering::SeqCst);
        s[p_cur].store(x_val, Ordering::SeqCst);
        p.store(p_cur.wrapping_add(1), Ordering::SeqCst);

        i = 7;
        while {
            let xv = x.load(Ordering::SeqCst);
            if w <= xv
                && xv < m.wrapping_mul(h)
                && (xv.wrapping_rem(m).wrapping_rem(w) != 0)
                && (xv.wrapping_rem(m).wrapping_sub(w).wrapping_add(1) != 0)
            {
                i = i.wrapping_sub(1);
                i != 0
            } else {
                false
            }
        } {
            let xv = x.load(Ordering::SeqCst);
            let y_val = xv
                .wrapping_add(((!i.wrapping_neg()) / 2).wrapping_mul(w))
                .wrapping_sub(w)
                .wrapping_sub(i.wrapping_rem(2))
                .wrapping_add(i / 4);
            y.store(y_val, Ordering::SeqCst);

            if s[y_val as usize].load(Ordering::SeqCst) == 0 {
                let inner_z = z.load(Ordering::SeqCst);
                z.store(inner_z.wrapping_add(1), Ordering::SeqCst);
                let p_inner = p.load(Ordering::SeqCst);
                s[p_inner.wrapping_add(inner_z as usize)].store(y_val, Ordering::SeqCst);
                s[y_val as usize].store(i, Ordering::SeqCst);
                s[(y_val.wrapping_add(t)) as usize].store(xv, Ordering::SeqCst);
            }
        }
    }

    while p.load(Ordering::SeqCst) > (t.wrapping_mul(2)) as usize {
        let p_prev = p.load(Ordering::SeqCst).wrapping_sub(1);
        p.store(p_prev, Ordering::SeqCst);
        let q_idx = s[p_prev].load(Ordering::SeqCst) as usize;
        q.store(q_idx, Ordering::SeqCst);

        let mut q_val = s[q_idx].load(Ordering::SeqCst);
        q_val |= if q_val.wrapping_mul(20) < n { 7 } else { 0 };
        s[q_idx].store(q_val, Ordering::SeqCst);

        let qt = s[q_idx.wrapping_add(t as usize)].load(Ordering::SeqCst) as usize;
        let add_val = (q_val / 8).wrapping_mul(8).wrapping_add(8);
        let cur_sqt = s[qt].load(Ordering::SeqCst);
        s[qt].store(cur_sqt.wrapping_add(add_val), Ordering::SeqCst);
    }

    while j.load(Ordering::SeqCst) < t {
        let cur_j = j.load(Ordering::SeqCst);
        j.store(cur_j.wrapping_add(1), Ordering::SeqCst);

        let p_idx = (cur_j / 2) as usize;
        p.store(p_idx, Ordering::SeqCst);

        let xv = s[p_idx.wrapping_add(w as usize)].load(Ordering::SeqCst);
        x.store(xv, Ordering::SeqCst);

        let new_j = j.load(Ordering::SeqCst);
        let i_val = new_j & 1;

        let yv = s[p_idx.wrapping_add((w.wrapping_add(1)) as usize)].load(Ordering::SeqCst);
        y.store(yv, Ordering::SeqCst);

        let star_p = s[p_idx].load(Ordering::SeqCst);
        let zv = xv.wrapping_add(yv).wrapping_add(star_p);
        z.store(zv, Ordering::SeqCst);

        let arg1 = if zv > n.wrapping_mul(4) {
            1
        } else if zv > n {
            0
        } else {
            2
        };

        let arg2 = if (xv.wrapping_rem(8).wrapping_sub(3) != 0)
            && (yv.wrapping_rem(8).wrapping_sub(4) != 0)
        {
            33
        } else {
            4
        };

        let arg3 = if new_j.wrapping_rem(m) != 0 {
            let left_cond = star_p.wrapping_rem(8).wrapping_add(!i_val) != 0;
            let val_choice = if i_val != 0 { xv } else { yv };
            let right_cond = val_choice
                .wrapping_rem(8)
                .wrapping_sub(6)
                .wrapping_add(i_val)
                != 0;

            if left_cond && right_cond {
                32
            } else if i_val != 0 {
                47
            } else {
                92
            }
        } else {
            10
        };

        print!("\x1b[{};33;{}m{}\x1b[0m", arg1, arg2, arg3 as u8 as char);
    }
}