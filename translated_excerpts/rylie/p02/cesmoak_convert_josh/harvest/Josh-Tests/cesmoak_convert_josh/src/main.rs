/* Convert between Fortran source (.f) and punchcard decks (.deck) */
/* Usage: ./convert -f < code.f > code.deck   (Fortran to deck)   */
/*        ./convert -d < code.deck > code.f   (deck to Fortran)   */

use std::env;
use std::io::{self, BufRead};

/* Character to 6-bit 9-code encoding (IBM 7040) */
fn char_to_idx(c: char) -> i32 {
    match c {
        '0'..='9' => (c as i32) - ('0' as i32),
        'A'..='I' => 17 + (c as i32) - ('A' as i32),
        'J'..='R' => 33 + (c as i32) - ('J' as i32),
        'S'..='Z' => 50 + (c as i32) - ('S' as i32),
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

/* 6-bit 9-code to 12-bit H-code */
fn to12(s: i32) -> i32 {
    if s == 48 {
        return 0;
    }

    let result = (s / 16) + (if s > 47 { 1 } else { 0 }) + (if s == 0 { 4 } else { 0 });

    let second_part = if s % 16 == 9 {
        2048
    } else {
        ((s / 8) % 2) << 10 | if s & 7 != 0 { 4 << (s & 7) } else { 0 }
    };

    result | second_part
}

/* Reverse lookup: 12-bit H-code -> character */
static mut H12_TO_CHAR: [char; 4096] = ['?'; 4096];

#[allow(static_mut_refs)]
fn build_table() {
    let all = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$";

    unsafe {
        // Initialize array to spaces
        for entry in &mut H12_TO_CHAR {
            *entry = ' ';
        }

        // Fill in the table
        for c in all.chars() {
            let h = to12(char_to_idx(c)) as usize;
            if h < 4096 {
                H12_TO_CHAR[h] = c;
            }
        }

        H12_TO_CHAR[0] = ' ';
    }
}

/* --- Fortran to deck (-f) --- */

fn output_card(line: &str, show_text: bool) {
    let mut card = [[0i32; 12]; 80];

    for (col, c) in line.chars().enumerate() {
        if col >= 80 {
            break;
        }
        let h = to12(char_to_idx(c));
        for r in 0..12 {
            card[col][r] = (h >> r) & 1;
        }
    }

    print!("   .");
    for _ in 0..81 {
        print!("-");
    }
    println!(".");

    print!("  / ");
    if show_text {
        for (i, c) in line.chars().enumerate() {
            if i >= 80 {
                break;
            }
            print!("{}", c);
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
                print!("▌");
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
    println!("'");
    println!();
}

fn fortran_to_deck(show_text: bool) {
    let stdin = io::stdin();
    let reader = stdin.lock();

    for line_result in reader.lines() {
        if let Ok(raw) = line_result {
            let raw_upper = raw.to_uppercase();

            // Pad or truncate to exactly 80 characters
            let mut line = String::new();
            for (i, c) in raw_upper.chars().enumerate() {
                if i >= 80 {
                    break;
                }
                line.push(c);
            }
            while line.len() < 80 {
                line.push(' ');
            }

            output_card(&line, show_text);
        }
    }
}

/* --- Deck to Fortran (-d) --- */

#[allow(static_mut_refs)]
fn deck_to_fortran() {
    build_table();

    let stdin = io::stdin();
    let reader = stdin.lock();
    let mut lines = reader.lines();

    let mut in_card = false;
    let mut card = [[0i32; 12]; 80];
    let mut row = -1;

    while let Some(Ok(line)) = lines.next() {
        if !in_card && line.contains(".---") {
            card = [[0i32; 12]; 80];
            row = -1;
            in_card = true;
            continue;
        }

        if in_card && line.starts_with('\'') {
            let mut out = String::new();
            for col in 0..80 {
                let mut h = 0i32;
                for r in 0..12 {
                    if card[col][r] != 0 {
                        h |= 1 << r;
                    }
                }
                unsafe {
                    out.push(H12_TO_CHAR[(h & 4095) as usize]);
                }
            }

            // Trim trailing spaces
            while out.ends_with(' ') {
                out.pop();
            }

            println!("{}", out);
            in_card = false;
            continue;
        }

        if in_card {
            row += 1;
            if row == 0 {
                continue;
            }
            let data_row = (row - 1) as usize;
            if data_row < 12 {
                let mut i = 4;
                let mut col = 0;
                let line_bytes = line.as_bytes();

                while col < 80 && i < line_bytes.len() && line_bytes[i] as char != '\n' {
                    // Check for UTF-8 block character (▌ is 0xe2 0x96 0x8c)
                    if line_bytes[i] == 0xe2 {
                        card[col][data_row] = 1;
                        i += 3;
                    } else {
                        card[col][data_row] = 0;
                        i += 1;
                    }
                    col += 1;
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut mode: i32 = 0; /* 0=unset, 'f'=fortran->deck, 'd'=deck->fortran */
    let mut show_text = false;

    for i in 1..args.len() {
        match args[i].as_str() {
            "-f" => mode = 'f' as i32,
            "-d" => mode = 'd' as i32,
            "-t" => show_text = true,
            _ => mode = -1,
        }
    }

    if mode <= 0 {
        eprintln!("\nUsage: {} -f [-t] < code.f > code.deck", args[0]);
        eprintln!("       {} -d < code.deck > code.f\n", args[0]);
        eprintln!("Converts between Fortran source and visual punchcard decks.");
        eprintln!("Cards use IBM 7040 character encoding (6-bit to 12-bit H-code).");
        eprintln!("  -f   Convert Fortran source to punchcard deck");
        eprintln!("  -d   Convert punchcard deck to Fortran source");
        eprintln!("  -t   Show ASCII text on cards (with -f)");
        std::process::exit(1);
    }

    if mode == ('f' as i32) {
        fortran_to_deck(show_text);
    } else {
        deck_to_fortran();
    }
}
