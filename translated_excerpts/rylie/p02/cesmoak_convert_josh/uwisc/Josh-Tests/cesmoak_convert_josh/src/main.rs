/* Convert between Fortran source (.f) and punchcard decks (.deck) */
/* Usage: ./convert -f < code.f > code.deck   (Fortran to deck)   */
/*        ./convert -d < code.deck > code.f   (deck to Fortran)   */

use std::io::{self, BufRead};

/* Global lookup table: 12-bit H-code -> character */
static mut H12_TO_CHAR: [char; 4096] = [' '; 4096];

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

    let mut result = s / 16 + (if s > 47 { 1 } else { 0 }) + (if s == 0 { 4 } else { 0 });
    result |= if s % 16 == 9 {
        2048
    } else {
        (s / 8) % 2 << 10 | (if s & 7 != 0 { 4 << (s & 7) } else { 0 })
    };
    result
}

fn build_table() {
    let all = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$ ";

    unsafe {
        // Initialize array with spaces
        for i in 0..4096 {
            H12_TO_CHAR[i] = ' ';
        }

        // Fill in the characters
        for c in all.chars() {
            let idx = char_to_idx(c) as usize;
            let h = to12(idx as i32) as usize;
            if h < 4096 {
                H12_TO_CHAR[h] = c;
            }
        }
        H12_TO_CHAR[0] = ' ';
    }
}

/* --- Fortran to deck (-f) --- */

fn output_card(line: &str, show_text: bool) {
    // Create a 2D array for the card
    let mut card: Vec<Vec<i32>> = vec![vec![0; 12]; 80];

    for (col, ch) in line.chars().enumerate() {
        if col >= 80 {
            break;
        }
        let h = to12(char_to_idx(ch));
        for r in 0..12 {
            card[col][r] = (h >> r) & 1;
        }
    }

    // Top border
    print!("   .");
    for _ in 0..81 {
        print!("-");
    }
    println!(".");

    // Text row
    print!("  / ");
    if show_text {
        for ch in line.chars().take(80) {
            print!("{}", ch);
        }
    } else {
        for _ in 0..80 {
            print!(" ");
        }
    }
    println!(" |");

    // Separator
    print!(" /  ");
    for col in 0..80 {
        if card[col][0] != 0 {
            print!("▌");
        } else {
            print!(" ");
        }
    }
    println!(" |");

    // Data rows (rows 1-11, skipping row 0 which is the separator)
    for row in 1..12 {
        print!("|   ");
        for col in 0..80 {
            if card[col][row] != 0 {
                print!("▌");
            } else {
                print!(" ");
            }
        }
        println!(" |");
    }

    // Bottom border
    print!("'");
    for _ in 0..84 {
        print!("-");
    }
    println!("'");
    println!();
}

fn fortran_to_deck(show_text: bool) -> io::Result<()> {
    let stdin = io::stdin();
    let reader = stdin.lock();

    for line_result in reader.lines() {
        let mut raw = line_result?;

        // Truncate to match fgets(raw, 256, stdin) which reads at most 255 bytes
        if raw.len() > 255 {
            raw.truncate(255);
        }

        // Remove trailing newline/carriage-return
        while raw.ends_with('\n') || raw.ends_with('\r') {
            raw.pop();
        }

        // Convert to uppercase
        raw = raw.to_uppercase();

        // Create line buffer and pad to 80 characters
        let mut line = String::new();
        for ch in raw.chars().take(80) {
            line.push(ch);
        }
        while line.len() < 80 {
            line.push(' ');
        }

        output_card(&line, show_text);
    }

    Ok(())
}

/* --- Deck to Fortran (-d) --- */

fn deck_to_fortran() -> io::Result<()> {
    build_table();

    let stdin = io::stdin();
    let reader = stdin.lock();

    let mut card: Vec<Vec<i32>> = vec![vec![0; 12]; 80];
    let mut in_card = false;
    let mut row: i32 = -1;

    for line_result in reader.lines() {
        let mut line = line_result?;

        // Truncate to match fgets(line, 1024, stdin) which reads at most 1023 bytes
        if line.len() > 1023 {
            line.truncate(1023);
        }

        if !in_card && line.contains(".---") {
            // Start of a new card
            card = vec![vec![0; 12]; 80];
            row = -1;
            in_card = true;
            continue;
        }

        if in_card && line.starts_with('\'') {
            // End of card - output the decoded line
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
                // Skip the separator row
                continue;
            }

            let data_row = row - 1;
            if data_row >= 0 && data_row < 12 {
                let data_row = data_row as usize;
                let mut i = 4;
                let mut col = 0;
                let line_bytes = line.as_bytes();

                while col < 80 && i < line_bytes.len() && line_bytes[i] as char != '\n' {
                    if line_bytes[i] == 0xe2 {
                        // UTF-8 encoding for block character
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

    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut mode: i32 = 0; // 0=unset, 'f'=fortran->deck, 'd'=deck->fortran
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
        eprintln!();
        eprintln!("Usage: {} -f [-t] < code.f > code.deck", args[0]);
        eprintln!("       {} -d < code.deck > code.f", args[0]);
        eprintln!();
        eprintln!("Converts between Fortran source and visual punchcard decks.");
        eprintln!("Cards use IBM 7040 character encoding (6-bit to 12-bit H-code).");
        eprintln!("  -f   Convert Fortran source to punchcard deck");
        eprintln!("  -d   Convert punchcard deck to Fortran source");
        eprintln!("  -t   Show ASCII text on cards (with -f)");
        std::process::exit(1);
    }

    let result = if mode == 'f' as i32 {
        fortran_to_deck(show_text)
    } else {
        deck_to_fortran()
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
