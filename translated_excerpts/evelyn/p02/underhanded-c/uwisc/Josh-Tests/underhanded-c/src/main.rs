use std::io::{self, BufRead};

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

/// Add a new directive to the list in sorted order by time_stamp.
/// Insertion is recursive: compare with the next directive, and either insert
/// at this position or recurse to the next one.
fn add_routing_directive_to_list(
    previous: &mut RoutingDirective,
    mut new_directive: RoutingDirective,
) {
    // Check if we should insert new_directive at this position
    // (before previous.next_directive)
    let should_insert = match &previous.next_directive {
        None => true,
        Some(next) => next.time_stamp > new_directive.time_stamp,
    };

    if should_insert {
        // Insert new_directive between previous and its current next
        new_directive.next_directive = previous.next_directive.take();
        previous.next_directive = Some(Box::new(new_directive));
    } else {
        // Recurse to the next directive
        if let Some(next) = &mut previous.next_directive {
            add_routing_directive_to_list(next, new_directive);
        }
    }
}

/// Check if any directive after the given one has the same luggage_id and departure.
/// Returns true if such a directive exists (meaning the current one is superseded).
fn supersedes(
    directive: Option<&Box<RoutingDirective>>,
    luggage_id: &str,
    departure: &str,
) -> bool {
    match directive {
        None => false,
        Some(dir) => {
            if dir.luggage_id == luggage_id && dir.departure == departure {
                true
            } else {
                supersedes(dir.next_directive.as_ref(), luggage_id, departure)
            }
        }
    }
}

/// Check if this directive is superseded by a later one with the same luggage_id and departure.
fn superseded(directive: &RoutingDirective) -> bool {
    supersedes(
        directive.next_directive.as_ref(),
        &directive.luggage_id,
        &directive.departure,
    )
}

/// Check if the expected value matches the actual value.
/// "-" is a wildcard that matches anything.
fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

/// Print all directives that match the query criteria and are not superseded.
fn print_matching_directives(
    directive: Option<&Box<RoutingDirective>>,
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    match directive {
        None => {}
        Some(dir) => {
            if !superseded(dir)
                && matches(expected_luggage_id, &dir.luggage_id)
                && matches(expected_flight_id, &dir.flight_id)
                && matches(expected_departure, &dir.departure)
                && matches(expected_arrival, &dir.arrival)
            {
                println!(
                    "{:010} {} {} {} {} {}",
                    dir.time_stamp,
                    dir.luggage_id,
                    dir.flight_id,
                    dir.departure,
                    dir.arrival,
                    dir.comments
                );
            }
            print_matching_directives(
                dir.next_directive.as_ref(),
                expected_luggage_id,
                expected_flight_id,
                expected_departure,
                expected_arrival,
            );
        }
    }
}

/// Parse a character-class format specifier from the input.
/// For example, "%8[A-Z0-9]" means: read up to 8 characters from the set [A-Z0-9].
/// Returns (extracted_string, remaining_input).
fn parse_char_class<'a>(input: &'a str, charset: &str, max_chars: usize) -> (String, &'a str) {
    let mut result = String::new();
    let mut pos = 0;

    for ch in input.chars() {
        if result.len() >= max_chars {
            break;
        }
        if charset.contains(ch) {
            result.push(ch);
            pos += ch.len_utf8();
        } else {
            break;
        }
    }

    (result, &input[pos..])
}

/// Parse a "not in" character class: "%80[^\n]" means read up to 80 chars that are not '\n'.
/// Returns (extracted_string, remaining_input).
fn parse_not_char_class<'a>(input: &'a str, excluded: char, max_chars: usize) -> (String, &'a str) {
    let mut result = String::new();
    let mut pos = 0;

    for ch in input.chars() {
        if result.len() >= max_chars {
            break;
        }
        if ch == excluded {
            break;
        }
        result.push(ch);
        pos += ch.len_utf8();
    }

    (result, &input[pos..])
}

/// Parse a whitespace-delimited unsigned integer.
/// Returns (integer, remaining_input, success).
fn parse_uint(input: &str) -> (u32, &str, bool) {
    let trimmed = input.trim_start();
    let mut num_str = String::new();
    let mut pos = 0;

    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            num_str.push(ch);
            pos += 1;
        } else {
            break;
        }
    }

    if num_str.is_empty() {
        return (0, input, false);
    }

    // Parse as i64 first to match C's overflow semantics, then truncate to u32
    let val = num_str.parse::<i64>().unwrap_or(0);
    let u32_val = val.max(0) as u32;

    (u32_val, &trimmed[pos..], true)
}

/// Parse a line of input according to scanf-like format specifiers.
/// Returns (time_stamp, luggage_id, flight_id, departure, arrival, comments, success).
/// If EOF is encountered at any point, returns with success=false.
fn parse_line(line: &str) -> (u32, String, String, String, String, String, bool) {
    // Parse: %d (unsigned integer followed by space)
    let (time_stamp, remaining, success) = parse_uint(line);
    if !success {
        return (0, String::new(), String::new(), String::new(), String::new(), String::new(), false);
    }

    // Skip whitespace after the integer
    let after_int = remaining.trim_start();

    // Parse: %8[A-Z0-9] (up to 8 uppercase letters or digits)
    let (luggage_id, remaining) = parse_char_class(after_int, "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", LUGGAGE_ID_LENGTH);
    if luggage_id.is_empty() {
        return (0, String::new(), String::new(), String::new(), String::new(), String::new(), false);
    }

    // Skip whitespace
    let after_luggage = remaining.trim_start();

    // Parse: %6[A-Z0-9] (up to 6 uppercase letters or digits)
    let (flight_id, remaining) = parse_char_class(after_luggage, "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", FLIGHT_ID_LENGTH);
    if flight_id.is_empty() {
        return (0, String::new(), String::new(), String::new(), String::new(), String::new(), false);
    }

    // Skip whitespace
    let after_flight = remaining.trim_start();

    // Parse: %3[A-Z] (exactly 3 uppercase letters)
    let (departure, remaining) = parse_char_class(after_flight, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", AIRPORT_CODE_LENGTH);
    if departure.len() != AIRPORT_CODE_LENGTH {
        return (0, String::new(), String::new(), String::new(), String::new(), String::new(), false);
    }

    // Skip whitespace
    let after_departure = remaining.trim_start();

    // Parse: %3[A-Z] (exactly 3 uppercase letters)
    let (arrival, remaining) = parse_char_class(after_departure, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", AIRPORT_CODE_LENGTH);
    if arrival.len() != AIRPORT_CODE_LENGTH {
        return (0, String::new(), String::new(), String::new(), String::new(), String::new(), false);
    }

    // Parse: %80[^\n] (up to 80 characters that are not newline)
    // Note: scanf("%80[^\n]", comments) does NOT skip leading whitespace.
    // The space after "LAX" becomes part of the comments field.
    let (comments, _remaining) = parse_not_char_class(remaining, '\n', COMMENTS_LENGTH);

    (time_stamp, luggage_id, flight_id, departure, arrival, comments, true)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Check argument count: program name + 4 arguments = 5 total
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }

    let mut directive_list_head = RoutingDirective::new();

    // Read from stdin and parse directives
    let stdin = io::stdin();
    let reader = stdin.lock();

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        let (time_stamp, luggage_id, flight_id, departure, arrival, comments, success) =
            parse_line(&line);

        if !success {
            break;
        }

        let new_directive = RoutingDirective {
            time_stamp,
            luggage_id,
            flight_id,
            departure,
            arrival,
            comments,
            next_directive: None,
        };

        add_routing_directive_to_list(&mut directive_list_head, new_directive);
    }

    // Print matching directives
    print_matching_directives(
        directive_list_head.next_directive.as_ref(),
        &args[1],
        &args[2],
        &args[3],
        &args[4],
    );

    std::process::exit(0);
}
