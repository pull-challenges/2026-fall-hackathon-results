use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    static mut stdin: *mut FILE;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn putchar(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn toupper(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Clone, BitfieldStruct)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: Option<Box<::core::ffi::c_char>>,
    pub _IO_write_ptr: Option<Box<::core::ffi::c_char>>,
    pub _IO_write_end: Option<Box<::core::ffi::c_char>>,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: Option<Box<::core::ffi::c_char>>,
    pub _IO_backup_base: Option<Box<::core::ffi::c_char>>,
    pub _IO_save_end: Option<Box<::core::ffi::c_char>>,
    pub _markers: *mut _IO_marker,
    pub _chain: Option<Box<_IO_FILE>>,
    pub _fileno: ::core::ffi::c_int,
    #[bitfield(name = "_flags2", ty = "::core::ffi::c_int", bits = "0..=23")]
    pub _flags2: [u8; 3],
    pub _short_backupbuf: [::core::ffi::c_char; 1],
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: Option<Box<_IO_FILE>>,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub _prevchain: Option<Box<Option<Box<_IO_FILE>>>>,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub unsafe extern "C" fn char_to_idx(mut c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if c as ::core::ffi::c_int >= '0' as i32 && c as ::core::ffi::c_int <= '9' as i32 {
        return c as ::core::ffi::c_int - '0' as i32;
    }
    if c as ::core::ffi::c_int >= 'A' as i32 && c as ::core::ffi::c_int <= 'I' as i32 {
        return 17 as ::core::ffi::c_int + (c as ::core::ffi::c_int - 'A' as i32);
    }
    if c as ::core::ffi::c_int >= 'J' as i32 && c as ::core::ffi::c_int <= 'R' as i32 {
        return 33 as ::core::ffi::c_int + (c as ::core::ffi::c_int - 'J' as i32);
    }
    if c as ::core::ffi::c_int >= 'S' as i32 && c as ::core::ffi::c_int <= 'Z' as i32 {
        return 50 as ::core::ffi::c_int + (c as ::core::ffi::c_int - 'S' as i32);
    }
    if c as ::core::ffi::c_int == ' ' as i32 {
        return 48 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '=' as i32 {
        return 11 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '+' as i32 {
        return 16 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '-' as i32 {
        return 32 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '*' as i32 {
        return 44 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '/' as i32 {
        return 49 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '(' as i32 {
        return 60 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == ')' as i32 {
        return 28 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == ',' as i32 {
        return 59 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '.' as i32 {
        return 27 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '$' as i32 {
        return 43 as ::core::ffi::c_int;
    }
    return 48 as ::core::ffi::c_int;
}
#[export_name = "char_to_idx"]
pub unsafe extern "C" fn char_to_idx_ffi(mut c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    char_to_idx(c)
}
pub unsafe extern "C" fn to12(mut s: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if s == 48 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    return s / 16 as ::core::ffi::c_int
        + (s > 47 as ::core::ffi::c_int) as ::core::ffi::c_int
        + (s == 0) as ::core::ffi::c_int * 4 as ::core::ffi::c_int
        | (if s % 16 as ::core::ffi::c_int == 9 as ::core::ffi::c_int {
            2048 as ::core::ffi::c_int
        } else {
            (s / 8 as ::core::ffi::c_int % 2 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                | (if s & 7 as ::core::ffi::c_int != 0 {
                    (4 as ::core::ffi::c_int) << (s & 7 as ::core::ffi::c_int)
                } else {
                    0 as ::core::ffi::c_int
                })
        });
}
#[export_name = "to12"]
pub unsafe extern "C" fn to12_ffi(mut s: ::core::ffi::c_int) -> ::core::ffi::c_int {
    to12(s)
}
#[no_mangle]
pub static mut h12_to_char: [::core::ffi::c_char; 4096] = [0; 4096];
pub unsafe extern "C" fn build_table() {
    let mut all: *const ::core::ffi::c_char =
        b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$\0".as_ptr() as *const ::core::ffi::c_char;
    memset(
        &raw mut h12_to_char as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        ' ' as i32,
        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as size_t,
    );
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while *all.offset(i as isize) != 0 {
        let mut h: ::core::ffi::c_int = to12(char_to_idx(*all.offset(i as isize)));
        h12_to_char[h as usize] = *all.offset(i as isize);
        i += 1;
    }
    h12_to_char[0 as ::core::ffi::c_int as usize] = ' ' as i32 as ::core::ffi::c_char;
}
#[export_name = "build_table"]
pub unsafe extern "C" fn build_table_ffi() {
    build_table()
}
pub unsafe extern "C" fn output_card(
    mut line: *mut ::core::ffi::c_char,
    mut show_text: ::core::ffi::c_int,
) {
    let mut card: [[::core::ffi::c_int; 12]; 80] = [
        [0 as ::core::ffi::c_int; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
        [0; 12],
    ];
    let mut col: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while col < 80 as ::core::ffi::c_int {
        let mut h: ::core::ffi::c_int = to12(char_to_idx(*line.offset(col as isize)));
        let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while r < 12 as ::core::ffi::c_int {
            card[col as usize][r as usize] = h >> r & 1 as ::core::ffi::c_int;
            r += 1;
        }
        col += 1;
    }
    printf(b"   .\0".as_ptr() as *const ::core::ffi::c_char);
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < 81 as ::core::ffi::c_int {
        putchar('-' as i32);
        i += 1;
    }
    printf(b".\n\0".as_ptr() as *const ::core::ffi::c_char);
    printf(b"  / \0".as_ptr() as *const ::core::ffi::c_char);
    if show_text != 0 {
        let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i_0 < 80 as ::core::ffi::c_int {
            putchar(*line.offset(i_0 as isize) as ::core::ffi::c_int);
            i_0 += 1;
        }
    } else {
        let mut i_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i_1 < 80 as ::core::ffi::c_int {
            putchar(' ' as i32);
            i_1 += 1;
        }
    }
    printf(b" |\n\0".as_ptr() as *const ::core::ffi::c_char);
    let mut row: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while row < 12 as ::core::ffi::c_int {
        if row == 0 as ::core::ffi::c_int {
            printf(b" /  \0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            printf(b"|   \0".as_ptr() as *const ::core::ffi::c_char);
        }
        let mut col_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while col_0 < 80 as ::core::ffi::c_int {
            if card[col_0 as usize][row as usize] != 0 {
                printf(b"\xE2\x96\x8C\0".as_ptr() as *const ::core::ffi::c_char);
            } else {
                putchar(' ' as i32);
            }
            col_0 += 1;
        }
        printf(b" |\n\0".as_ptr() as *const ::core::ffi::c_char);
        row += 1;
    }
    printf(b"'\0".as_ptr() as *const ::core::ffi::c_char);
    let mut i_2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i_2 < 84 as ::core::ffi::c_int {
        putchar('-' as i32);
        i_2 += 1;
    }
    printf(b"'\n\n\0".as_ptr() as *const ::core::ffi::c_char);
}
#[export_name = "output_card"]
pub unsafe extern "C" fn output_card_ffi(
    mut line: *mut ::core::ffi::c_char,
    mut show_text: ::core::ffi::c_int,
) {
    output_card(line, show_text)
}
pub unsafe extern "C" fn fortran_to_deck(mut show_text: ::core::ffi::c_int) {
    let mut raw: [::core::ffi::c_char; 256] = [0; 256];
    while !fgets(
        &raw mut raw as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ::core::ffi::c_int,
        stdin,
    )
    .is_null()
    {
        let mut len: ::core::ffi::c_int =
            strlen(&raw mut raw as *mut ::core::ffi::c_char) as ::core::ffi::c_int;
        while len > 0 as ::core::ffi::c_int
            && (raw[(len - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int == '\n' as i32
                || raw[(len - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    == '\r' as i32)
        {
            len -= 1;
            raw[len as usize] = 0 as ::core::ffi::c_char;
        }
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while i < len {
            raw[i as usize] = toupper(raw[i as usize] as ::core::ffi::c_int) as ::core::ffi::c_char;
            i += 1;
        }
        let mut line: [::core::ffi::c_char; 81] = [0; 81];
        let mut line_len: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while j < len && line_len < 80 as ::core::ffi::c_int {
            let c2rust_fresh0 = line_len;
            line_len = line_len + 1;
            line[c2rust_fresh0 as usize] = raw[j as usize];
            j += 1;
        }
        while line_len < 80 as ::core::ffi::c_int {
            let c2rust_fresh1 = line_len;
            line_len = line_len + 1;
            line[c2rust_fresh1 as usize] = ' ' as i32 as ::core::ffi::c_char;
        }
        line[80 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_char;
        output_card(&raw mut line as *mut ::core::ffi::c_char, show_text);
    }
}
#[export_name = "fortran_to_deck"]
pub unsafe extern "C" fn fortran_to_deck_ffi(mut show_text: ::core::ffi::c_int) {
    fortran_to_deck(show_text)
}
pub unsafe extern "C" fn deck_to_fortran() {
    let mut line: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut card: [[::core::ffi::c_int; 12]; 80] = [[0; 12]; 80];
    let mut row: ::core::ffi::c_int = 0;
    let mut in_card: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    build_table();
    while !fgets(
        &raw mut line as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>() as ::core::ffi::c_int,
        stdin,
    )
    .is_null()
    {
        if in_card == 0
            && !strstr(
                &raw mut line as *mut ::core::ffi::c_char,
                b".---\0".as_ptr() as *const ::core::ffi::c_char,
            )
            .is_null()
        {
            memset(
                &raw mut card as *mut [::core::ffi::c_int; 12] as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<[[::core::ffi::c_int; 12]; 80]>() as size_t,
            );
            row = -1 as ::core::ffi::c_int;
            in_card = 1 as ::core::ffi::c_int;
        } else if in_card != 0
            && line[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int == '\'' as i32
        {
            let mut out: [::core::ffi::c_char; 81] = [0; 81];
            let mut len: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
            let mut col: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while col < 80 as ::core::ffi::c_int {
                let mut h: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while r < 12 as ::core::ffi::c_int {
                    if card[col as usize][r as usize] != 0 {
                        h |= (1 as ::core::ffi::c_int) << r;
                    }
                    r += 1;
                }
                out[col as usize] = h12_to_char[(h & 4095 as ::core::ffi::c_int) as usize];
                col += 1;
            }
            while len > 0 as ::core::ffi::c_int
                && out[(len - 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int == ' ' as i32
            {
                len -= 1;
            }
            out[len as usize] = 0 as ::core::ffi::c_char;
            printf(
                b"%s\n\0".as_ptr() as *const ::core::ffi::c_char,
                &raw mut out as *mut ::core::ffi::c_char,
            );
            in_card = 0 as ::core::ffi::c_int;
        } else {
            if !(in_card != 0) {
                continue;
            }
            row += 1;
            if row == 0 as ::core::ffi::c_int {
                continue;
            }
            let mut data_row: ::core::ffi::c_int = row - 1 as ::core::ffi::c_int;
            if data_row >= 0 as ::core::ffi::c_int && data_row < 12 as ::core::ffi::c_int {
                let mut i: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
                let mut col_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                while col_0 < 80 as ::core::ffi::c_int
                    && line[i as usize] as ::core::ffi::c_int != 0
                    && line[i as usize] as ::core::ffi::c_int != '\n' as i32
                {
                    if line[i as usize] as ::core::ffi::c_uchar as ::core::ffi::c_int
                        == 0xe2 as ::core::ffi::c_int
                    {
                        card[col_0 as usize][data_row as usize] = 1 as ::core::ffi::c_int;
                        i += 3 as ::core::ffi::c_int;
                    } else {
                        card[col_0 as usize][data_row as usize] = 0 as ::core::ffi::c_int;
                        i += 1;
                    }
                    col_0 += 1;
                }
            }
        }
    }
}
#[export_name = "deck_to_fortran"]
pub unsafe extern "C" fn deck_to_fortran_ffi() {
    deck_to_fortran()
}
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut mode: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut show_text: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while i < argc {
        if strcmp(
            *argv.offset(i as isize),
            b"-f\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            mode = 'f' as i32;
        } else if strcmp(
            *argv.offset(i as isize),
            b"-d\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            mode = 'd' as i32;
        } else if strcmp(
            *argv.offset(i as isize),
            b"-t\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
        {
            show_text = 1 as ::core::ffi::c_int;
        } else {
            mode = -1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    if mode <= 0 as ::core::ffi::c_int {
        fprintf(
            stderr,
            b"\nUsage: %s -f [-t] < code.f > code.deck\n\0".as_ptr() as *const ::core::ffi::c_char,
            *argv.offset(0 as ::core::ffi::c_int as isize),
        );
        fprintf(
            stderr,
            b"       %s -d < code.deck > code.f\n\n\0".as_ptr() as *const ::core::ffi::c_char,
            *argv.offset(0 as ::core::ffi::c_int as isize),
        );
        fprintf(
            stderr,
            b"Converts between Fortran source and visual punchcard decks.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        fprintf(
            stderr,
            b"Cards use IBM 7040 character encoding (6-bit to 12-bit H-code).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        fprintf(
            stderr,
            b"  -f   Convert Fortran source to punchcard deck\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        fprintf(
            stderr,
            b"  -d   Convert punchcard deck to Fortran source\n\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        fprintf(
            stderr,
            b"  -t   Show ASCII text on cards (with -f)\n\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    if mode == 'f' as i32 {
        fortran_to_deck(show_text);
    } else {
        deck_to_fortran();
    }
    return 0 as ::core::ffi::c_int;
}
pub fn main() {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    unsafe {
        ::std::process::exit(main_0(
            (args_ptrs.len() - 1) as ::core::ffi::c_int,
            args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
        ) as i32)
    }
}
