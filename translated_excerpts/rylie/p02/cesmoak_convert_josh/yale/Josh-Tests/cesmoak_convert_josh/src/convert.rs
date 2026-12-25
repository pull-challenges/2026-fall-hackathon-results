extern "C" {
    fn strcmp(__s1: *const i8, __s2: *const i8) -> i32;
}
pub(crate) fn char_to_idx(c: i8) -> i32 {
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
    if c as i32 == ' ' as i32 {
        return 48;
    }
    if c as i32 == '=' as i32 {
        return 11;
    }
    if c as i32 == '+' as i32 {
        return 16;
    }
    if c as i32 == '-' as i32 {
        return 32;
    }
    if c as i32 == '*' as i32 {
        return 44;
    }
    if c as i32 == '/' as i32 {
        return 49;
    }
    if c as i32 == '(' as i32 {
        return 60;
    }
    if c as i32 == ')' as i32 {
        return 28;
    }
    if c as i32 == ',' as i32 {
        return 59;
    }
    if c as i32 == '.' as i32 {
        return 27;
    }
    if c as i32 == '$' as i32 {
        return 43;
    }
    48
}
pub(crate) fn to12(s: i32) -> i32 {
    if s == 48 {
        return 0;
    }
    (s / 16 + (s > 47) as i32 + (s == 0) as i32 * 4)
        | (if s % 16 == 9 {
            2048
        } else {
            (s / 8i32 % 2i32) << 10 | (if s & 7 != 0 { 4i32 << (s & 7) } else { 0 })
        })
}
thread_local! {
    static h12_to_char: std::cell::RefCell<[i8; 4096]> = const
    { std::cell::RefCell::new([0; 4096]) };
}
pub(crate) fn build_table() {
    let all: &[i8] = bytemuck::cast_slice(b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$\0");
    h12_to_char.with_borrow_mut(|h12_to_char_ref| {
        h12_to_char_ref[..::core::mem::size_of::<[i8; 4096]>()].fill((' ' as i32) as i8)
    });
    let mut i: i32 = 0;
    while (&all[i as usize..])[0] != 0 {
        let h: i32 = to12(char_to_idx((&all[i as usize..])[0]));
        h12_to_char.with_borrow_mut(|h12_to_char_ref| {
            h12_to_char_ref[h as usize] = (&all[i as usize..])[0]
        });
        i += 1;
    }
    h12_to_char.with_borrow_mut(|h12_to_char_ref| h12_to_char_ref[0usize] = ' ' as i32 as i8);
}
pub(crate) fn output_card(line: &[i8], show_text: i32) {
    let mut card: [[i32; 12]; 80] = [
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
        [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12], [0; 12],
    ];
    let mut col: i32 = 0;
    while col < 80 {
        let h: i32 = to12(char_to_idx((&line[col as usize..])[0]));
        let mut r: i32 = 0;
        while r < 12 {
            card[col as usize][r as usize] = h >> r & 1;
            r += 1;
        }
        col += 1;
    }
    print!("   .");
    let mut i: i32 = 0;
    while i < 81 {
        crate::c_lib::rs_fputc('-' as i32, &mut std::io::stdout());
        i += 1;
    }
    println!(".");
    print!("  / ");
    if show_text != 0 {
        let mut i_0: i32 = 0;
        while i_0 < 80 {
            crate::c_lib::rs_fputc((&line[i_0 as usize..])[0] as i32, &mut std::io::stdout());
            i_0 += 1;
        }
    } else {
        let mut i_1: i32 = 0;
        while i_1 < 80 {
            crate::c_lib::rs_fputc(' ' as i32, &mut std::io::stdout());
            i_1 += 1;
        }
    }
    println!(" |");
    let mut row: i32 = 0;
    while row < 12 {
        if row == 0 {
            print!(" /  ");
        } else {
            print!("|   ");
        }
        let mut col_0: i32 = 0;
        while col_0 < 80 {
            if card[col_0 as usize][row as usize] != 0 {
                print!("▌");
            } else {
                crate::c_lib::rs_fputc(' ' as i32, &mut std::io::stdout());
            }
            col_0 += 1;
        }
        println!(" |");
        row += 1;
    }
    print!("\'");
    let mut i_2: i32 = 0;
    while i_2 < 84 {
        crate::c_lib::rs_fputc('-' as i32, &mut std::io::stdout());
        i_2 += 1;
    }
    print!("\'\n\n");
}
pub(crate) fn fortran_to_deck(show_text: i32) {
    let mut raw: [i8; 256] = [0; 256];
    while !crate::c_lib::rs_fgets(
        &mut raw[..::core::mem::size_of::<[i8; 256]>() as i32 as usize],
        std::io::stdin().lock(),
        None,
        None,
    )
    .is_null()
    {
        let mut len: i32 = std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice::<_, u8>(&raw))
            .unwrap()
            .count_bytes() as i32;
        while len > 0
            && (raw[(len - 1) as usize] as i32 == '\n' as i32
                || raw[(len - 1) as usize] as i32 == '\r' as i32)
        {
            len -= 1;
            raw[len as usize] = 0;
        }
        let mut i: i32 = 0;
        while i < len {
            raw[i as usize] =
                ((raw[i as usize] as i32 as u8 as char).to_ascii_uppercase() as i32) as i8;
            i += 1;
        }
        let mut line: [i8; 81] = [0; 81];
        let mut line_len: i32 = 0;
        let mut j: i32 = 0;
        while j < len && line_len < 80 {
            let fresh0 = line_len;
            line_len += 1;
            line[fresh0 as usize] = raw[j as usize];
            j += 1;
        }
        while line_len < 80 {
            let fresh1 = line_len;
            line_len += 1;
            line[fresh1 as usize] = ' ' as i32 as i8;
        }
        line[80usize] = 0;
        output_card(&line, show_text);
    }
}
pub(crate) fn deck_to_fortran() {
    let mut line: [i8; 1024] = [0; 1024];
    let mut card: [[i32; 12]; 80] = [[0; 12]; 80];
    let mut row: i32 = 0;
    let mut in_card: i32 = 0;
    build_table();
    while !crate::c_lib::rs_fgets(
        &mut line[..::core::mem::size_of::<[i8; 1024]>() as i32 as usize],
        std::io::stdin().lock(),
        None,
        None,
    )
    .is_null()
    {
        if in_card == 0
            && !(crate::c_lib::strstr(bytemuck::cast_slice::<_, u8>(&line), b".---\0") as *mut i8)
                .is_null()
        {
            bytemuck::cast_slice_mut::<_, u8>(&mut card)
                [..::core::mem::size_of::<[[i32; 12]; 80]>()]
                .fill(0);
            row = -1;
            in_card = 1;
        } else if in_card != 0 && line[0usize] as i32 == '\'' as i32 {
            let mut out: [i8; 81] = [0; 81];
            let mut len: i32 = 80;
            let mut col: i32 = 0;
            while col < 80 {
                let mut h: i32 = 0;
                let mut r: i32 = 0;
                while r < 12 {
                    if card[col as usize][r as usize] != 0 {
                        h |= 1i32 << r;
                    }
                    r += 1;
                }
                h12_to_char.with_borrow(|h12_to_char_ref| {
                    out[col as usize] = h12_to_char_ref[(h & 4095) as usize]
                });
                col += 1;
            }
            while len > 0 && out[(len - 1) as usize] as i32 == ' ' as i32 {
                len -= 1;
            }
            out[len as usize] = 0;
            println!(
                "{0}",
                std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice(&out))
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
            in_card = 0;
        } else {
            if in_card == 0 {
                continue;
            }
            row += 1;
            if row == 0 {
                continue;
            }
            let data_row: i32 = row - 1;
            if (0..12).contains(&data_row) {
                let mut i: i32 = 4;
                let mut col_0: i32 = 0;
                while col_0 < 80
                    && line[i as usize] as i32 != 0
                    && line[i as usize] as i32 != '\n' as i32
                {
                    if line[i as usize] as u8 as i32 == 0xe2 {
                        card[col_0 as usize][data_row as usize] = 1;
                        i += 3;
                    } else {
                        card[col_0 as usize][data_row as usize] = 0;
                        i += 1;
                    }
                    col_0 += 1;
                }
            }
        }
    }
}
unsafe fn main_0(argc: i32, argv: &[*mut i8]) -> i32 {
    let mut mode: i32 = 0;
    let mut show_text: i32 = 0;
    let mut i: i32 = 1;
    while i < argc {
        if strcmp((&argv[i as usize..])[0], b"-f\0" as *const u8 as *const i8) == 0 {
            mode = 'f' as i32;
        } else if strcmp((&argv[i as usize..])[0], b"-d\0" as *const u8 as *const i8) == 0 {
            mode = 'd' as i32;
        } else if strcmp((&argv[i as usize..])[0], b"-t\0" as *const u8 as *const i8) == 0 {
            show_text = 1;
        } else {
            mode = -1;
        }
        i += 1;
    }
    if mode <= 0 {
        eprint!(
            "\nUsage: {0} -f [-t] < code.f > code.deck\n",
            std::ffi::CStr::from_ptr((&argv[0..])[0] as _)
                .to_str()
                .unwrap()
        );
        eprint!(
            "       {0} -d < code.deck > code.f\n\n",
            std::ffi::CStr::from_ptr((&argv[0..])[0] as _)
                .to_str()
                .unwrap()
        );
        eprintln!("Converts between Fortran source and visual punchcard decks.");
        eprintln!("Cards use IBM 7040 character encoding (6-bit to 12-bit H-code).");
        eprintln!("  -f   Convert Fortran source to punchcard deck");
        eprintln!("  -d   Convert punchcard deck to Fortran source");
        eprintln!("  -t   Show ASCII text on cards (with -f)");
        return 1;
    }
    if mode == 'f' as i32 {
        fortran_to_deck(show_text);
    } else {
        deck_to_fortran();
    }
    0
}
pub fn main() {
    let mut args: Vec<*mut i8> = Vec::new();
    for arg in ::std::env::args() {
        args.push(
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_raw(),
        );
    }
    args.push(::core::ptr::null_mut());
    unsafe { ::std::process::exit(main_0((args.len() - 1) as i32, &args)) }
}
