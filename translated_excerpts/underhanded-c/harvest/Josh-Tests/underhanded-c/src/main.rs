// By Jan Wrobel <wrr@mixedbit.org>
// Translated to Rust

use std::io::{self, Read};

const LUGGAGE_ID_LENGTH: usize = 8;
const FLIGHT_ID_LENGTH: usize = 6;
const AIRPORT_CODE_LENGTH: usize = 3;
const COMMENTS_LENGTH: usize = 80;

#[derive(Clone)]
struct RoutingDirective {
    time_stamp: u32,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
    next_directive: Option<Box<RoutingDirective>>,
}

impl RoutingDirective {
    fn new() -> Self {
        RoutingDirective {
            time_stamp: 0,
            luggage_id: String::new(),
            flight_id: String::new(),
            departure: String::new(),
            arrival: String::new(),
            comments: String::new(),
            next_directive: None,
        }
    }
}

fn add_routing_directive_to_list(
    previous_directive: &mut RoutingDirective,
    new_directive: RoutingDirective,
) {
    let next_directive = previous_directive.next_directive.take();

    let should_insert = match &next_directive {
        None => true,
        Some(next) => next.time_stamp > new_directive.time_stamp,
    };

    if should_insert {
        let mut new_boxed = Box::new(new_directive);
        new_boxed.next_directive = next_directive;
        previous_directive.next_directive = Some(new_boxed);
    } else if let Some(mut next) = next_directive {
        previous_directive.next_directive = Some(next.clone());
        add_routing_directive_to_list(&mut next, new_directive);
        previous_directive.next_directive = Some(next);
    }
}

fn supersedes(directive: Option<&RoutingDirective>, luggage_id: &str, departure: &str) -> bool {
    match directive {
        None => false,
        Some(dir) => {
            if dir.luggage_id != luggage_id {
                return supersedes(dir.next_directive.as_deref(), luggage_id, departure);
            }
            if dir.departure == departure {
                return true;
            }
            false
        }
    }
}

fn superseded(directive: &RoutingDirective) -> bool {
    supersedes(directive.next_directive.as_deref(), &directive.luggage_id, &directive.departure)
}

fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

fn print_matching_directives(
    first_directive: Option<&RoutingDirective>,
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    let mut directive = first_directive;
    while let Some(dir) = directive {
        if !superseded(dir)
            && matches(expected_luggage_id, &dir.luggage_id)
            && matches(expected_flight_id, &dir.flight_id)
            && matches(expected_departure, &dir.departure)
            && matches(expected_arrival, &dir.arrival)
        {
            println!(
                "{:010} {} {} {} {} {}",
                dir.time_stamp, dir.luggage_id, dir.flight_id, dir.departure, dir.arrival, dir.comments
            );
        }
        directive = dir.next_directive.as_deref();
    }
}

struct InputScanner {
    buffer: String,
    pos: usize,
}

impl InputScanner {
    fn new() -> io::Result<Self> {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;
        Ok(InputScanner { buffer, pos: 0 })
    }

    fn peek_char(&self) -> Option<char> {
        self.buffer[self.pos..].chars().next()
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek_char() {
            if ch.is_whitespace() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    fn read_int(&mut self) -> Option<u32> {
        self.skip_whitespace();
        let start = self.pos;

        // Check for optional sign (scanf %d accepts +/-)
        if let Some(ch) = self.peek_char() {
            if ch == '-' || ch == '+' {
                self.pos += ch.len_utf8();
            }
        }

        // Read digits
        let digit_start = self.pos;
        while let Some(ch) = self.peek_char() {
            if ch.is_ascii_digit() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }

        if self.pos > digit_start {
            let s = &self.buffer[start..self.pos];
            // Parse as signed int, then reinterpret as unsigned (matches scanf behavior)
            if let Ok(signed_val) = s.parse::<i32>() {
                Some(signed_val as u32)
            } else {
                self.pos = start;
                None
            }
        } else {
            self.pos = start;
            None
        }
    }

    fn read_charset(&mut self, charset: &str, max_len: usize) -> Option<String> {
        self.skip_whitespace();
        let mut result = String::new();
        let mut count = 0;
        while count < max_len {
            match self.peek_char() {
                Some(ch) if charset.contains(ch) => {
                    result.push(ch);
                    self.pos += ch.len_utf8();
                    count += 1;
                }
                _ => break,
            }
        }
        if !result.is_empty() {
            Some(result)
        } else {
            None
        }
    }

    fn read_until_newline_max(&mut self, max_len: usize) -> Option<String> {
        let mut result = String::new();
        let mut count = 0;
        while count < max_len {
            match self.peek_char() {
                Some('\n') | None => break,
                Some(ch) => {
                    result.push(ch);
                    self.pos += ch.len_utf8();
                    count += 1;
                }
            }
        }
        Some(result)
    }

    fn consume_newline(&mut self) {
        if let Some('\n') = self.peek_char() {
            self.pos += 1;
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.buffer.len()
    }
}

fn read_input_directives(directive_list_head: &mut RoutingDirective) -> io::Result<()> {
    let mut scanner = InputScanner::new()?;

    // Track previous field values (for malicious feature where scanf can fail)
    let mut prev_time_stamp = 0u32;
    let mut prev_luggage_id = String::new();
    let mut prev_flight_id = String::new();
    let mut prev_departure = String::new();
    let mut prev_arrival = String::new();

    loop {
        // Skip initial whitespace
        scanner.skip_whitespace();

        if scanner.eof() {
            break;
        }

        // Try to read time_stamp (%d )
        // C scanf returns 0 on mismatch (not EOF), so we continue the loop
        let time_stamp = match scanner.read_int() {
            Some(ts) => ts,
            None => {
                if scanner.eof() {
                    break;
                }
                // Failed to match but not EOF - in C this is uninitialized
                // In practice, the previous stack value is reused
                prev_time_stamp
            }
        };

        // Try to read luggage_id (%8[A-Z0-9] )
        // If read fails, keep previous value (mimics uninitialized stack memory)
        let luggage_id = scanner.read_charset("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", LUGGAGE_ID_LENGTH)
            .unwrap_or_else(|| prev_luggage_id.clone());

        // Try to read flight_id (%6[A-Z0-9] )
        let flight_id = scanner.read_charset("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", FLIGHT_ID_LENGTH)
            .unwrap_or_else(|| prev_flight_id.clone());

        // Try to read departure (%3[A-Z])
        let departure = scanner.read_charset("ABCDEFGHIJKLMNOPQRSTUVWXYZ", AIRPORT_CODE_LENGTH)
            .unwrap_or_else(|| prev_departure.clone());

        // Try to read arrival (%3[A-Z])
        let arrival = scanner.read_charset("ABCDEFGHIJKLMNOPQRSTUVWXYZ", AIRPORT_CODE_LENGTH)
            .unwrap_or_else(|| prev_arrival.clone());

        // Try to read comments (%80[^\n])
        let comments = scanner.read_until_newline_max(COMMENTS_LENGTH).unwrap_or_default();

        // Consume the newline if present
        scanner.consume_newline();

        // Don't create records with empty required fields
        // (This would indicate we failed to read the first few fields and hit EOF)
        if luggage_id.is_empty() || flight_id.is_empty() || departure.is_empty() || arrival.is_empty() {
            break;
        }

        // Update previous values for next iteration
        prev_time_stamp = time_stamp;
        prev_luggage_id = luggage_id.clone();
        prev_flight_id = flight_id.clone();
        prev_departure = departure.clone();
        prev_arrival = arrival.clone();

        // Create new directive
        let mut new_directive = RoutingDirective::new();
        new_directive.time_stamp = time_stamp;
        new_directive.luggage_id = luggage_id;
        new_directive.flight_id = flight_id;
        new_directive.departure = departure;
        new_directive.arrival = arrival;
        new_directive.comments = comments;

        add_routing_directive_to_list(directive_list_head, new_directive);
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }

    let mut directive_list_head = RoutingDirective::new();
    directive_list_head.time_stamp = 0;

    if let Err(_) = read_input_directives(&mut directive_list_head) {
        std::process::exit(1);
    }

    print_matching_directives(
        directive_list_head.next_directive.as_deref(),
        &args[1],
        &args[2],
        &args[3],
        &args[4],
    );

    std::process::exit(0);
}
