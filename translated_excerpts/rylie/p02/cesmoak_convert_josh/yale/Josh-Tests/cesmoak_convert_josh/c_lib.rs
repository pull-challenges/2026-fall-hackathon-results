#[inline]
pub(crate) fn rs_fputc<W: std::io::Write>(c: i32, mut stream: W) -> (i32, i32) {
    let c = c as u8;
    match stream.write_all(&[c]) {
        Ok(_) => (c as i32, 0),
        Err(_) => (-1, 1),
    }
}
pub(crate) fn rs_fgets<R: std::io::BufRead>(
    s: &mut [i8],
    mut stream: R,
    err: Option<&mut i32>,
    eof: Option<&mut i32>,
) -> *mut i8 {
    let mut pos = 0;
    while pos < s.len() - 1 {
        let available = match stream.fill_buf() {
            Ok(buf) => buf,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    if let Some(eof) = eof {
                        *eof = 1;
                    }
                } else if let Some(err) = err {
                    *err = 1;
                }
                return std::ptr::null_mut();
            }
        };
        if available.is_empty() {
            if let Some(eof) = eof {
                *eof = 1;
            }
            break;
        }
        s[pos] = available[0] as i8;
        stream.consume(1);
        pos += 1;
        if s[pos - 1] == b'\n' as i8 {
            break;
        }
    }
    if pos == 0 {
        std::ptr::null_mut()
    } else {
        s[pos] = 0;
        s.as_mut_ptr()
    }
}
pub(crate) fn strstr(haystack: &[u8], needle: &[u8]) -> *mut u8 {
    let haystack = std::ffi::CStr::from_bytes_until_nul(haystack)
        .unwrap()
        .to_bytes();
    let needle = std::ffi::CStr::from_bytes_until_nul(needle)
        .unwrap()
        .to_bytes();
    if needle.is_empty() {
        return haystack.as_ptr() as *mut u8;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
        .map_or(std::ptr::null_mut(), |i| haystack[i..].as_ptr() as *mut u8)
}
