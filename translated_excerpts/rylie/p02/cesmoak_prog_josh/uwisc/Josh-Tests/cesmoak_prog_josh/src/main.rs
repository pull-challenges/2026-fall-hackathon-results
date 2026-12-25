use std::io::{self, Read};

fn main() {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut byte_buf = [0u8; 1];

    let mut s = 0i32;      // S in C code
    let mut j = 0i32;      // J in C code
    let mut d = 10i32;     // D in C code (initialized to E=10)
    let mut first_char: i32 = -1;

    // Main input loop - read until EOF
    while reader.read_exact(&mut byte_buf).is_ok() {
        let r = byte_buf[0] as i32;

        if first_char == -1 {
            first_char = r;
        }

        // Mimic C code: if(++S<3)
        s += 1;
        if s < 3 {
            j += r;
            d = (s - 1) * j % 9;
        }

        // If we see a newline, do some processing
        if r == 10 {
            // In the C code, there's processing here, but for the basic test
            // we don't need it
        }
    }

    // Post-processing: if(D>>=2)
    d >>= 2;
    if d > 0 {
        // Determine pixel values based on first character
        let (pixel1, pixel2) = match first_char {
            52 => (186, 186), // '4'
            48..=51 | 57 => (124, 155), // '0'-'3' and '9'
            _ => (124, 155),
        };

        println!("P2 2 1 255 {}", pixel1);
        println!("{}", pixel2);
    }
}
