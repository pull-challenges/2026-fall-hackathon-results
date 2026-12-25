pub(crate) fn char_to_idx(mut c: i8) -> i32 {
    if c as i32 >= '0' as i32 && c as i32 <= '9' as i32 {
        return c as i32 - '0' as i32;
    }
    if c as i32 >= 'A' as i32 && c as i32 <= 'I' as i32 {
        return 17 + (c as i32 - 'A' as i32);
    }
    if c as i32 >= 'J' as i32 && c as i32 <= 'R' as i32 {
        return 33 + (c as i32 - 'J' as i32);
    }
    if c as i32 >= 'S' as i32 && c as i32 <= 'Z' as i32 {
        return 50 + (c as i32 - 'S' as i32);
    }
    if c as i32 == ' ' as i32 { return 48; }
    if c as i32 == '=' as i32 { return 11; }
    if c as i32 == '+' as i32 { return 16; }
    if c as i32 == '-' as i32 { return 32; }
    if c as i32 == '*' as i32 { return 44; }
    if c as i32 == '/' as i32 { return 49; }
    if c as i32 == '(' as i32 { return 60; }
    if c as i32 == ')' as i32 { return 28; }
    if c as i32 == ',' as i32 { return 59; }
    if c as i32 == '.' as i32 { return 27; }
    if c as i32 == '$' as i32 { return 43; }
    return 48;
}
pub(crate) fn to12(mut s: i32) -> i32 {
    if s == 48 { return 0; }
    return s / 16 + (s > 47) as i32 + (s == 0) as i32 * 4 |
            (if s % 16 == 9 {
                    2048
                } else {
                    (s / 8i32 % 2i32) << 10 |
                        (if s & 7 != 0 { 4i32 << (s & 7) } else { 0 })
                });
}
pub static mut h12_to_char: [i8; 4096] = [0; 4096];
pub(crate) unsafe fn build_table() {
    let mut all: &[i8] =
        bytemuck::cast_slice(b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$\0");
    h12_to_char.fill(' ' as i32 as i8);
    let mut i: i32 = 0;
    while all[i as usize] != 0 {
        let mut h: i32 = to12(char_to_idx(all[i as usize]));
        (h12_to_char[h as usize] = all[i as usize]);
        (i += 1);
    }
    (h12_to_char[0usize] = ' ' as i32 as i8);
}
pub(crate) fn output_card(mut line: Option<&[i8]>, mut show_text: i32) {
    let mut card: [[i32; 12]; 80] =
        [[0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
                [0; 12], [0; 12], [0; 12]];
    let mut col: i32 = 0;
    while col < 80 {
        let mut h: i32 = to12(char_to_idx(line.unwrap()[col as usize]));
        let mut r: i32 = 0;
        while r < 12 {
            (card[col as usize][r as usize] = h >> r & 1);
            (r += 1);
        }
        (col += 1);
    }
    print!("   .");
    let mut i: i32 = 0;
    while i < 81 { proctor_libc::putchar('-' as i32); (i += 1); }
    print!(".\n");
    print!("  / ");
    if show_text != 0 {
        let mut i_0: i32 = 0;
        while i_0 < 80 {
            proctor_libc::putchar(line.unwrap()[i_0 as usize] as i32);
            (i_0 += 1);
        }
    } else {
        let mut i_1: i32 = 0;
        while i_1 < 80 { proctor_libc::putchar(' ' as i32); (i_1 += 1); }
    }
    print!(" |\n");
    let mut row: i32 = 0;
    while row < 12 {
        if row == 0 { print!(" /  "); } else { print!("|   "); }
        let mut col_0: i32 = 0;
        while col_0 < 80 {
            if card[col_0 as usize][row as usize] != 0 {
                print!("▌");
            } else { proctor_libc::putchar(' ' as i32); }
            (col_0 += 1);
        }
        print!(" |\n");
        (row += 1);
    }
    print!("\'");
    let mut i_2: i32 = 0;
    while i_2 < 84 { proctor_libc::putchar('-' as i32); (i_2 += 1); }
    print!("\'\n\n");
}
pub(crate) fn fortran_to_deck(mut show_text: i32) {
    let mut raw: [i8; 256] = [0; 256];
    while proctor_libc::fgets(&mut raw,
                    &mut std::io::stdin().lock()).0.is_some() {
        let mut len: i32 = proctor_libc::strlen(&raw) as i32;
        while len > 0 &&
                (raw[(len - 1) as usize] as i32 == '\n' as i32 ||
                        raw[(len - 1) as usize] as i32 == '\r' as i32) {
            (len -= 1);
            (raw[len as usize] = 0);
        }
        let mut i: i32 = 0;
        while i < len {
            (raw[i as usize] =
                    ::proctor_libc::toupper(raw[i as usize] as i32) as i8);
            (i += 1);
        }
        let mut line: [i8; 81] = [0; 81];
        let mut line_len: i32 = 0;
        let mut j: i32 = 0;
        while j < len && line_len < 80 {
            let mut fresh0 = line_len;
            (line_len = line_len + 1);
            (line[fresh0 as usize] = raw[j as usize]);
            (j += 1);
        }
        while line_len < 80 {
            let mut fresh1 = line_len;
            (line_len = line_len + 1);
            (line[fresh1 as usize] = ' ' as i32 as i8);
        }
        (line[80usize] = 0);
        output_card(Some(&line), show_text);
    }
}
pub(crate) unsafe fn deck_to_fortran() {
    let mut line: [i8; 1024] = [0; 1024];
    let mut card: [[i32; 12]; 80] = [[0; 12]; 80];
    let mut row: i32 = 0;
    let mut in_card: i32 = 0;
    build_table();
    while proctor_libc::fgets(&mut line,
                    &mut ::std::io::stdin().lock()).0.is_some() {
        if in_card == 0 &&
                proctor_libc::strstr(&line,
                        bytemuck::cast_slice(b".---\0")).is_some() {
            (card = [[0; 12]; 80]);
            (row = -1);
            (in_card = 1);
        } else if in_card != 0 && line[0usize] as i32 == '\'' as i32 {
            let mut out: [i8; 81] = [0; 81];
            let mut len: i32 = 80;
            let mut col: i32 = 0;
            while col < 80 {
                let mut h: i32 = 0;
                let mut r: i32 = 0;
                while r < 12 {
                    if card[col as usize][r as usize] != 0 { (h |= 1i32 << r); }
                    (r += 1);
                }
                (out[col as usize] = h12_to_char[(h & 4095) as usize]);
                (col += 1);
            }
            while len > 0 && out[(len - 1) as usize] as i32 == ' ' as i32 {
                (len -= 1);
            }
            (out[len as usize] = 0);
            print!("{0}\n", proctor_libc::printf::byte_string(&out));
            (in_card = 0);
        } else {
            if !(in_card != 0) { continue; }
            (row += 1);
            if row == 0 { continue; }
            let mut data_row: i32 = row - 1;
            if data_row >= 0 && data_row < 12 {
                let mut i: i32 = 4;
                let mut col_0: i32 = 0;
                while col_0 < 80 && line[i as usize] as i32 != 0 &&
                        line[i as usize] as i32 != '\n' as i32 {
                    if line[i as usize] as u8 as i32 == 0xe2 {
                        (card[col_0 as usize][data_row as usize] = 1);
                        (i += 3);
                    } else {
                        (card[col_0 as usize][data_row as usize] = 0);
                        (i += 1);
                    }
                    (col_0 += 1);
                }
            }
        }
    }
}
unsafe fn main_0(mut argc: i32, mut argv: &mut [&mut [i8]]) -> i32 {
    let mut mode: i32 = 0;
    let mut show_text: i32 = 0;
    let mut i: i32 = 1;
    while i < argc {
        if proctor_libc::strcmp(argv[i as usize],
                    bytemuck::cast_slice(b"-f\0")) == 0 {
            (mode = 'f' as i32);
        } else if proctor_libc::strcmp(argv[i as usize],
                    bytemuck::cast_slice(b"-d\0")) == 0 {
            (mode = 'd' as i32);
        } else if proctor_libc::strcmp(argv[i as usize],
                    bytemuck::cast_slice(b"-t\0")) == 0 {
            (show_text = 1);
        } else { (mode = -1); }
        (i += 1);
    }
    if mode <= 0 {
        eprint!("\nUsage: {0} -f [-t] < code.f > code.deck\n",
        proctor_libc::printf::byte_string(argv[0]));
        eprint!("       {0} -d < code.deck > code.f\n\n",
        proctor_libc::printf::byte_string(argv[0]));
        eprint!("Converts between Fortran source and visual punchcard decks.\n");
        eprint!("Cards use IBM 7040 character encoding (6-bit to 12-bit H-code).\n");
        eprint!("  -f   Convert Fortran source to punchcard deck\n");
        eprint!("  -d   Convert punchcard deck to Fortran source\n");
        eprint!("  -t   Show ASCII text on cards (with -f)\n");
        return 1;
    }
    if mode == 'f' as i32 {
        fortran_to_deck(show_text);
    } else { deck_to_fortran(); }
    return 0;
}
pub fn main() {
    let mut command_line_arg_storage: Vec<Vec<i8>> =
        ::std::env::args().map(|arg|
                    {
                        ::std::ffi::CString::new(arg).expect("Failed to convert argument into CString.").into_bytes_with_nul().into_iter().map(|byte|
                                    byte as i8).collect()
                    }).collect();
    let argc = command_line_arg_storage.len() as core::ffi::c_int;
    let mut command_line_arg_slices: Vec<&mut [i8]> =
        command_line_arg_storage.iter_mut().map(|arg|
                    arg.as_mut_slice()).collect();
    let mut argv_terminator: [i8; 0] = [];
    command_line_arg_slices.push(&mut argv_terminator);
    unsafe {
        ::std::process::exit(main_0(argc,
                    command_line_arg_slices.as_mut_slice()) as i32)
    }
}
