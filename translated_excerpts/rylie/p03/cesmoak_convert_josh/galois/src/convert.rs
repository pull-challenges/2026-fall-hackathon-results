use ::std::io::BufRead;
pub const fn char_to_idx(c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if c as ::core::ffi::c_int >= '0' as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= '9' as ::core::ffi::c_int
    {
        return c as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int >= 'A' as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= 'I' as ::core::ffi::c_int
    {
        return 17 as ::core::ffi::c_int + (c as ::core::ffi::c_int - 'A' as ::core::ffi::c_int);
    }
    if c as ::core::ffi::c_int >= 'J' as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= 'R' as ::core::ffi::c_int
    {
        return 33 as ::core::ffi::c_int + (c as ::core::ffi::c_int - 'J' as ::core::ffi::c_int);
    }
    if c as ::core::ffi::c_int >= 'S' as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= 'Z' as ::core::ffi::c_int
    {
        return 50 as ::core::ffi::c_int + (c as ::core::ffi::c_int - 'S' as ::core::ffi::c_int);
    }
    if c as ::core::ffi::c_int == ' ' as ::core::ffi::c_int {
        return 48 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '=' as ::core::ffi::c_int {
        return 11 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '+' as ::core::ffi::c_int {
        return 16 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '-' as ::core::ffi::c_int {
        return 32 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '*' as ::core::ffi::c_int {
        return 44 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '/' as ::core::ffi::c_int {
        return 49 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '(' as ::core::ffi::c_int {
        return 60 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == ')' as ::core::ffi::c_int {
        return 28 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == ',' as ::core::ffi::c_int {
        return 59 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '.' as ::core::ffi::c_int {
        return 27 as ::core::ffi::c_int;
    }
    if c as ::core::ffi::c_int == '$' as ::core::ffi::c_int {
        return 43 as ::core::ffi::c_int;
    }
    return 48 as ::core::ffi::c_int;
}
#[export_name = "char_to_idx"]
pub unsafe extern "C" fn char_to_idx_ffi(mut c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    char_to_idx(c)
}
pub const fn to12(s: ::core::ffi::c_int) -> ::core::ffi::c_int {
    if s == 48 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    return s / 16 as ::core::ffi::c_int
        + (s > 47 as ::core::ffi::c_int) as ::core::ffi::c_int
        + (s == 0) as ::core::ffi::c_int * 4 as ::core::ffi::c_int
        | if s % 16 as ::core::ffi::c_int == 9 as ::core::ffi::c_int {
            2048 as ::core::ffi::c_int
        } else {
            (s / 8 as ::core::ffi::c_int % 2 as ::core::ffi::c_int) << 10 as ::core::ffi::c_int
                | if s & 7 as ::core::ffi::c_int != 0 {
                    (4 as ::core::ffi::c_int) << (s & 7 as ::core::ffi::c_int)
                } else {
                    0 as ::core::ffi::c_int
                }
        };
}
#[export_name = "to12"]
pub unsafe extern "C" fn to12_ffi(mut s: ::core::ffi::c_int) -> ::core::ffi::c_int {
    to12(s)
}
const fn init_h12_to_char() -> [u8; 4096] {
    let mut table = [b' '; 4096];
    let all: &'static [u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$";
    let mut i = 0;
    while i < all.len() {
        let h = to12(char_to_idx(all[i] as ::core::ffi::c_char));
        table[h as usize] = all[i];
        i += 1;
    }
    table[0] = b' ';
    table
}

#[no_mangle]
pub static h12_to_char: [u8; 4096] = init_h12_to_char();

pub fn build_table() {
    let _ = &h12_to_char;
}
#[export_name = "build_table"]
pub unsafe extern "C" fn build_table_ffi() {
    build_table();
}
pub fn output_card(line: &[u8; 80], show_text: bool) {
    let mut card = [[false; 12]; 80];
    for (col, &ch) in line.iter().enumerate() {
        let h = to12(char_to_idx(ch as ::core::ffi::c_char));
        for r in 0..12 {
            card[col][r] = ((h >> r) & 1) != 0;
        }
    }
    print!("   .");
    for _ in 0..81 {
        print!("-");
    }
    println!(".");
    print!("  / ");
    if show_text {
        for &ch in line {
            print!("{}", ch as char);
        }
    } else {
        for _ in 0..80 {
            print!(" ");
        }
    }
    println!(" |");
    for row in 0..12 {
        if row == 0 {
            print!(" /  ");
        } else {
            print!("|   ");
        }
        for col in 0..80 {
            if card[col][row] {
                print!("\u{258c}");
            } else {
                print!(" ");
            }
        }
        println!(" |");
    }
    print!("'");
    for _ in 0..84 {
        print!("-");
    }
    print!("'\n\n");
}
#[export_name = "output_card"]
pub unsafe extern "C" fn output_card_ffi(
    mut line: *mut ::core::ffi::c_char,
    mut show_text: ::core::ffi::c_int,
) {
    if line.is_null() {
        return;
    }
    let line_array = unsafe { &*(line as *const [u8; 80]) };
    output_card(line_array, show_text != 0);
}
pub fn fortran_to_deck(show_text: bool) {
    let mut stdin_lock = ::std::io::stdin().lock();
    let mut raw = Vec::new();
    while stdin_lock.read_until(b'\n', &mut raw).unwrap_or(0) > 0 {
        while let Some(&last) = raw.last() {
            if last == b'\n' || last == b'\r' {
                raw.pop();
            } else {
                break;
            }
        }
        let mut line = [b' '; 80];
        for (i, &b) in raw.iter().take(80).enumerate() {
            line[i] = b.to_ascii_uppercase();
        }
        output_card(&line, show_text);
        raw.clear();
    }
}
#[export_name = "fortran_to_deck"]
pub unsafe extern "C" fn fortran_to_deck_ffi(mut show_text: ::core::ffi::c_int) {
    fortran_to_deck(show_text != 0)
}
pub fn deck_to_fortran() {
    let mut card = [[false; 12]; 80];
    let mut row: i32 = 0;
    let mut in_card = false;

    build_table();

    let mut stdin_lock = ::std::io::stdin().lock();
    let mut line = Vec::new();
    while stdin_lock.read_until(b'\n', &mut line).unwrap_or(0) > 0 {
        if !in_card && line.windows(4).any(|w| w == b".---") {
            card = [[false; 12]; 80];
            row = -1;
            in_card = true;
            line.clear();
            continue;
        }

        if in_card && line.first() == Some(&b'\'') {
            let mut out = [b' '; 80];
            for col in 0..80 {
                let mut h: u16 = 0;
                for r in 0..12 {
                    if card[col][r] {
                        h |= 1 << r;
                    }
                }
                out[col] = h12_to_char[(h & 4095) as usize];
            }
            let mut len = 80;
            while len > 0 && out[len - 1] == b' ' {
                len -= 1;
            }
            let s = ::std::str::from_utf8(&out[..len]).unwrap_or("");
            println!("{}", s);
            in_card = false;
            line.clear();
            continue;
        }

        if in_card {
            row += 1;
            if row == 0 {
                line.clear();
                continue;
            }
            let data_row = row - 1;
            if data_row >= 0 && data_row < 12 {
                let mut i = 4;
                let mut col = 0;
                while col < 80 && i < line.len() && line[i] != 0 && line[i] != b'\n' && line[i] != b'\r' {
                    if line[i] == 0xe2 {
                        card[col][data_row as usize] = true;
                        i = (i + 3).min(line.len());
                    } else {
                        card[col][data_row as usize] = false;
                        i += 1;
                    }
                    col += 1;
                }
            }
        }
        line.clear();
    }
}
#[export_name = "deck_to_fortran"]
pub unsafe extern "C" fn deck_to_fortran_ffi() {
    deck_to_fortran()
}
pub fn main_0(argv: &[String]) -> i32 {
    let mut mode: i32 = 0;
    let mut show_text: bool = false;
    for arg in argv.iter().skip(1) {
        if arg == "-f" {
            mode = 'f' as i32;
        } else if arg == "-d" {
            mode = 'd' as i32;
        } else if arg == "-t" {
            show_text = true;
        } else {
            mode = -1;
        }
    }
    if mode <= 0 {
        let prog = argv.first().map(|s| s.as_str()).unwrap_or("driver");
        eprintln!("\nUsage: {} -f [-t] < code.f > code.deck", prog);
        eprintln!("       {} -d < code.deck > code.f\n", prog);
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
    let args: Vec<String> = ::std::env::args().collect();
    ::std::process::exit(main_0(&args));
}
