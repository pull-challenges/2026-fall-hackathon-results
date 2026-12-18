fn peek<R: std::io::BufRead>(mut stream: R, err: Option<&mut i32>, eof: Option<&mut i32>) -> u8 {
    match stream.fill_buf() {
        Ok([c, ..]) => return *c,
        Ok([]) => {
            if let Some(eof) = eof {
                *eof = 1;
            }
        }
        Err(_) => {
            if let Some(err) = err {
                *err = 1;
            }
        }
    }
    0xff
}
fn parse_decimal<R: std::io::BufRead>(
    mut stream: R,
    width: Option<usize>,
    err: Option<&mut i32>,
    eof: Option<&mut i32>,
) -> Option<u64> {
    parse_integer(&mut stream, 10, true, width, err, eof).0
}
fn is_eof<R: std::io::BufRead>(
    mut stream: R,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
    consume_whitespace: bool,
) -> bool {
    if consume_whitespace {
        while peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut()).is_ascii_whitespace() {
            stream.consume(1);
        }
    }
    peek(&mut stream, err, eof) == 0xff
}
#[inline]
fn parse_integer<R: std::io::BufRead>(
    mut stream: R,
    mut base: u32,
    signed: bool,
    width: Option<usize>,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
) -> (Option<u64>, bool) {
    let width_reached = |len: usize| width.is_some_and(|w| len >= w);
    while peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut()).is_ascii_whitespace() {
        stream.consume(1);
    }
    let mut len = 0;
    let mut negative = false;
    let c = peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut());
    if c == b'+' {
        stream.consume(1);
        len += 1;
    } else if c == b'-' {
        negative = true;
        stream.consume(1);
        len += 1;
    }
    if width_reached(len) {
        return (None, false);
    }
    let mut num = String::new();
    if base == 0 || base == 16 {
        let c = peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut());
        if c == b'0' {
            stream.consume(1);
            len += 1;
            let c = peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut());
            if c == b'x' || c == b'X' {
                base = 16;
                stream.consume(1);
                len += 1;
            } else {
                num.push('0');
                if base == 0 {
                    base = 8;
                }
            }
        } else if base == 0 {
            base = 10;
        }
    }
    while !width_reached(len) {
        let c = peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut());
        if (base <= 10 && (b'0'..b'0' + (base as u8)).contains(&c))
            || (base > 10
                && (c.is_ascii_digit()
                    || (b'a'..b'a' + (base - 10) as u8).contains(&c)
                    || (b'A'..b'A' + (base - 10) as u8).contains(&c)))
        {
            num.push(c as char);
            stream.consume(1);
            len += 1;
        } else {
            break;
        }
    }
    if num.is_empty() {
        return (None, false);
    }
    match u64::from_str_radix(&num, base) {
        Ok(v) => {
            if !signed {
                (Some(if negative { v.wrapping_neg() } else { v }), false)
            } else if !negative {
                if v > i64::MAX as u64 {
                    (Some(i64::MAX as u64), true)
                } else {
                    (Some(v), false)
                }
            } else if v > (i64::MIN as u64).wrapping_neg() {
                (Some(i64::MIN as u64), true)
            } else {
                (Some(v.wrapping_neg()), false)
            }
        }
        Err(_) => {
            if !signed {
                (Some(u64::MAX), true)
            } else if !negative {
                (Some(i64::MAX as u64), true)
            } else {
                (Some(i64::MIN as u64), true)
            }
        }
    }
}
fn parse_scan_set<R: std::io::BufRead>(
    mut stream: R,
    width: Option<usize>,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
    pos: bool,
    set: &[u8],
) -> Option<Vec<i8>> {
    fn scan_set_contains(set: &[u8], c: u8) -> bool {
        let mut i = 0;
        while i < set.len() {
            if i + 2 < set.len() && set[i + 1] == b'-' && set[i] <= set[i + 2] {
                if (set[i]..=set[i + 2]).contains(&c) {
                    return true;
                }
                i += 3;
            } else {
                if set[i] == c {
                    return true;
                }
                i += 1;
            }
        }
        false
    }
    let mut v: Vec<i8> = Vec::new();
    while width.is_none_or(|lim| v.len() < lim) {
        let c = peek(&mut stream, err.as_deref_mut(), eof.as_deref_mut());
        if c == 0xff || scan_set_contains(set, c) != pos {
            break;
        }
        v.push(c as i8);
        stream.consume(1);
    }
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}
pub(crate) fn scan_w8_true_65_45_90_0_45_9_w6_lead_ws_true_65_45_90_0_45_9_trail_ws<
    R: std::io::BufRead,
>(
    mut stream: R,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
    v1: &mut Vec<i8>,
    v2: &mut Vec<i8>,
) -> i32 {
    let mut count = 0;
    if is_eof(&mut stream, err.as_deref_mut(), eof.as_deref_mut(), false) {
        return -1;
    }
    let _v = parse_scan_set(
        &mut stream,
        Some(8),
        err.as_deref_mut(),
        eof.as_deref_mut(),
        true,
        b"A-Z0-9",
    );
    if let Some(mut _v) = _v {
        v1.append(&mut _v);
        v1.push(0);
        count += 1;
    } else {
        return count;
    }
    let _ = is_eof(&mut stream, err.as_deref_mut(), eof.as_deref_mut(), true);
    let _v = parse_scan_set(
        &mut stream,
        Some(6),
        err.as_deref_mut(),
        eof.as_deref_mut(),
        true,
        b"A-Z0-9",
    );
    if let Some(mut _v) = _v {
        v2.append(&mut _v);
        v2.push(0);
        count += 1;
    } else {
        return count;
    }
    let _ = is_eof(&mut stream, err, eof, true);
    count
}
pub(crate) fn scan_d_trail_ws<R: std::io::BufRead>(
    mut stream: R,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
    v1: &mut i32,
) -> i32 {
    let mut count = 0;
    if is_eof(&mut stream, err.as_deref_mut(), eof.as_deref_mut(), true) {
        return -1;
    }
    let _v = parse_decimal(&mut stream, None, err.as_deref_mut(), eof.as_deref_mut());
    if let Some(mut _v) = _v {
        *v1 = _v as i32;
        count += 1;
    } else {
        return count;
    }
    let _ = is_eof(&mut stream, err, eof, true);
    count
}
pub(crate) fn scan_w3_true_65_45_90_w3_lead_ws_true_65_45_90<R: std::io::BufRead>(
    mut stream: R,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
    v1: &mut Vec<i8>,
    v2: &mut Vec<i8>,
) -> i32 {
    let mut count = 0;
    if is_eof(&mut stream, err.as_deref_mut(), eof.as_deref_mut(), false) {
        return -1;
    }
    let _v = parse_scan_set(
        &mut stream,
        Some(3),
        err.as_deref_mut(),
        eof.as_deref_mut(),
        true,
        b"A-Z",
    );
    if let Some(mut _v) = _v {
        v1.append(&mut _v);
        v1.push(0);
        count += 1;
    } else {
        return count;
    }
    let _ = is_eof(&mut stream, err.as_deref_mut(), eof.as_deref_mut(), true);
    let _v = parse_scan_set(&mut stream, Some(3), err, eof, true, b"A-Z");
    if let Some(mut _v) = _v {
        v2.append(&mut _v);
        v2.push(0);
        count += 1;
    } else {
        return count;
    }
    count
}
pub(crate) fn scan_w80_false_10<R: std::io::BufRead>(
    mut stream: R,
    mut err: Option<&mut i32>,
    mut eof: Option<&mut i32>,
    v1: &mut Vec<i8>,
) -> i32 {
    let mut count = 0;
    if is_eof(&mut stream, err.as_deref_mut(), eof.as_deref_mut(), false) {
        return -1;
    }
    let _v = parse_scan_set(&mut stream, Some(80), err, eof, false, b"\n");
    if let Some(mut _v) = _v {
        v1.append(&mut _v);
        v1.push(0);
        count += 1;
    } else {
        return count;
    }
    count
}
pub(crate) fn strncmp(s1: &[u8], s2: &[u8], n: usize) -> i32 {
    for i in 0..n {
        let c1 = s1.get(i).copied().unwrap_or(0);
        let c2 = s2.get(i).copied().unwrap_or(0);
        if c1 != c2 || c1 == 0 {
            return c1 as i32 - c2 as i32;
        }
    }
    0
}
pub(crate) fn strcmp(s1: &[u8], s2: &[u8]) -> i32 {
    strncmp(s1, s2, usize::MAX)
}
pub(crate) fn strcpy(dst: &mut [u8], src: &[u8]) -> *mut u8 {
    let len = src
        .iter()
        .position(|&c| c == 0)
        .map_or(src.len(), |i| i + 1);
    dst[..len].copy_from_slice(&src[..len]);
    dst.as_mut_ptr()
}
