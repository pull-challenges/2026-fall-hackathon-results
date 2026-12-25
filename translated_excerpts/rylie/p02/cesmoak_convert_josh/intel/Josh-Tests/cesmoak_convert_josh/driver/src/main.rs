use std::sync::Mutex;

#[allow(non_upper_case_globals)]
pub static h12_to_char: Mutex<[u8; 4096]> = Mutex::new([0; 4096]);

pub fn to12(s: i32) -> i32 {
    if s == 48 {
        return 0;
    }

    let left = s
        .wrapping_div(16)
        .wrapping_add(if s > 47 { 1 } else { 0 })
        .wrapping_add(if s == 0 { 4 } else { 0 });

    let right = if s.wrapping_rem(16) == 9 {
        2048
    } else {
        let high = s.wrapping_div(8).wrapping_rem(2).wrapping_shl(10);
        let low = if (s & 7) != 0 {
            4i32.wrapping_shl((s & 7) as u32)
        } else {
            0
        };
        high | low
    };

    left | right
}

pub fn char_to_idx(c: char) -> i32 {
    match c {
        '0'..='9' => (c as i32).wrapping_sub('0' as i32),
        'A'..='I' => 17i32.wrapping_add((c as i32).wrapping_sub('A' as i32)),
        'J'..='R' => 33i32.wrapping_add((c as i32).wrapping_sub('J' as i32)),
        'S'..='Z' => 50i32.wrapping_add((c as i32).wrapping_sub('S' as i32)),
        ' ' => 48,
        '=' => 11,
        '+' => 16,
        '-' => 32,
        '*' => 44,
        '/' => 49,
        '(' => 60,
        ')' => 28,
        ',' => 59,
        '.' => 27,
        '$' => 43,
        _ => 48,
    }
}

pub fn build_table() {
    const ALL: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$";
    let mut table = h12_to_char.lock().unwrap();
    table.fill(b' ');
    for c in ALL.chars() {
        let h = to12(char_to_idx(c));
        if let Some(slot) = table.get_mut(h as usize) {
            *slot = c as u8;
        }
    }
    table[0] = b' ';
}

pub fn output_card(line: &str, show_text: bool) {
    let line_chars: Vec<char> = line.chars().chain(std::iter::repeat(' ')).take(80).collect();
    let mut card = [[0i32; 12]; 80];

    for col in 0..80 {
        let h = to12(char_to_idx(line_chars[col]));
        for r in 0..12 {
            card[col][r] = (h.wrapping_shr(r as u32)) & 1;
        }
    }

    print!("   .");
    for _ in 0..81 {
        print!("-");
    }
    println!(".");

    print!("  / ");
    if show_text {
        for &c in &line_chars[..80] {
            print!("{c}");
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
            if card[col][row] != 0 {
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

use std::io::BufRead;

pub fn deck_to_fortran() {
    build_table();
    let mut card = [[0i32; 12]; 80];
    let mut row: i32 = 0;
    let mut in_card = false;

    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };

        if !in_card && line.contains(".---") {
            card = [[0i32; 12]; 80];
            row = -1;
            in_card = true;
            continue;
        }

        if in_card && line.starts_with('\'') {
            let table = h12_to_char.lock().unwrap();
            let mut out = [b' '; 80];
            for col in 0..80 {
                let mut h = 0i32;
                for r in 0..12 {
                    if card[col][r] != 0 {
                        h |= 1i32.wrapping_shl(r as u32);
                    }
                }
                out[col] = table[(h & 4095) as usize];
            }

            let mut len = 80;
            while len > 0 && out[len - 1] == b' ' {
                len -= 1;
            }

            let s = std::str::from_utf8(&out[..len]).unwrap_or("");
            println!("{s}");
            in_card = false;
            continue;
        }

        if in_card {
            row = row.wrapping_add(1);
            if row == 0 {
                continue;
            }
            let data_row = row.wrapping_sub(1);
            if (0..12).contains(&data_row) {
                let bytes = line.as_bytes();
                let mut i = 4usize;
                let mut col = 0usize;
                while col < 80 && i < bytes.len() && bytes[i] != 0 && bytes[i] != b'\n' {
                    if bytes[i] == 226 {
                        card[col][data_row as usize] = 1;
                        i = i.wrapping_add(3);
                    } else {
                        card[col][data_row as usize] = 0;
                        i = i.wrapping_add(1);
                    }
                    col = col.wrapping_add(1);
                }
            }
        }
    }
}

pub fn fortran_to_deck(show_text: bool) {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(raw) = line else {
            break;
        };
        let trimmed = raw.trim_end_matches(['\r', '\n']);
        let mut line_chars: Vec<char> = trimmed
            .chars()
            .take(80)
            .map(|c| c.to_ascii_uppercase())
            .collect();
        while line_chars.len() < 80 {
            line_chars.push(' ');
        }
        let line: String = line_chars.into_iter().collect();
        output_card(&line, show_text);
    }
}

pub fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut mode = 0i32;
    let mut show_text = false;

    for arg in args.iter().skip(1) {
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
        let prog = args.first().map(|s| s.as_str()).unwrap_or("");
        eprintln!("\nUsage: {prog} -f [-t] < code.f > code.deck");
        eprintln!("       {prog} -d < code.deck > code.f\n");
        eprintln!("Converts between Fortran source and visual punchcard decks.");
        eprintln!("Cards use IBM 7040 character encoding (6-bit to 12-bit H-code).");
        eprintln!("  -f   Convert Fortran source to punchcard deck");
        eprintln!("  -d   Convert punchcard deck to Fortran source");
        eprintln!("  -t   Show ASCII text on cards (with -f)");
        return std::process::ExitCode::from(1u8);
    }

    if mode == 'f' as i32 {
        fortran_to_deck(show_text);
    } else {
        deck_to_fortran();
    }

    std::process::ExitCode::SUCCESS
}