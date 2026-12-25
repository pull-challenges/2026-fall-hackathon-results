use std::env;
use std::io::{self, Read};
use std::process;

struct RoutingDirective {
    time_stamp: u32,
    luggage_id: String,
    flight_id: String,
    departure: String,
    arrival: String,
    comments: String,
}

fn add_routing_directive_to_list(
    directives: &mut Vec<RoutingDirective>,
    new_directive: RoutingDirective,
) {
    let pos = directives
        .iter()
        .position(|d| d.time_stamp > new_directive.time_stamp)
        .unwrap_or(directives.len());
    directives.insert(pos, new_directive);
}

fn is_superseded(directives: &[RoutingDirective], index: usize) -> bool {
    let current = &directives[index];
    for next in &directives[index + 1..] {
        if next.luggage_id == current.luggage_id && next.departure == current.departure {
            return true;
        }
    }
    false
}

fn matches_filter(expected: &str, actual: &str) -> bool {
    expected == "-" || expected.starts_with('-') || expected == actual
}

fn print_matching_directives(
    directives: &[RoutingDirective],
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    for (i, directive) in directives.iter().enumerate() {
        if !is_superseded(directives, i)
            && matches_filter(expected_luggage_id, &directive.luggage_id)
            && matches_filter(expected_flight_id, &directive.flight_id)
            && matches_filter(expected_departure, &directive.departure)
            && matches_filter(expected_arrival, &directive.arrival)
        {
            println!(
                "{:010} {} {} {} {} {}",
                directive.time_stamp,
                directive.luggage_id,
                directive.flight_id,
                directive.departure,
                directive.arrival,
                directive.comments
            );
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        process::exit(1);
    }

    let mut input = Vec::new();
    if io::stdin().read_to_end(&mut input).is_err() {
        process::exit(1);
    }

    let mut directives = Vec::new();
    let mut pos = 0;

    let skip_ws = |pos: &mut usize, input: &[u8]| {
        while *pos < input.len() && input[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
    };

    loop {
        skip_ws(&mut pos, &input);
        if pos >= input.len() {
            break;
        }

        let start = pos;
        while pos < input.len() && input[pos].is_ascii_digit() {
            pos += 1;
        }
        if start == pos {
            break;
        }
        let time_stamp: u32 = match std::str::from_utf8(&input[start..pos])
            .ok()
            .and_then(|s| s.parse().ok())
        {
            Some(val) => val,
            None => break,
        };

        skip_ws(&mut pos, &input);
        if pos >= input.len() {
            break;
        }

        let start = pos;
        while pos < input.len()
            && (pos - start < 8)
            && (input[pos].is_ascii_uppercase() || input[pos].is_ascii_digit())
        {
            pos += 1;
        }
        if start == pos {
            break;
        }
        let luggage_id = String::from_utf8_lossy(&input[start..pos]).to_string();

        skip_ws(&mut pos, &input);
        if pos >= input.len() {
            break;
        }

        let start = pos;
        while pos < input.len()
            && (pos - start < 6)
            && (input[pos].is_ascii_uppercase() || input[pos].is_ascii_digit())
        {
            pos += 1;
        }
        if start == pos {
            break;
        }
        let flight_id = String::from_utf8_lossy(&input[start..pos]).to_string();

        skip_ws(&mut pos, &input);
        if pos >= input.len() {
            break;
        }

        let start = pos;
        while pos < input.len() && (pos - start < 3) && input[pos].is_ascii_uppercase() {
            pos += 1;
        }
        if start == pos {
            break;
        }
        let departure = String::from_utf8_lossy(&input[start..pos]).to_string();

        skip_ws(&mut pos, &input);
        if pos >= input.len() {
            break;
        }

        let start = pos;
        while pos < input.len() && (pos - start < 3) && input[pos].is_ascii_uppercase() {
            pos += 1;
        }
        if start == pos {
            break;
        }
        let arrival = String::from_utf8_lossy(&input[start..pos]).to_string();

        if pos >= input.len() {
            break;
        }

        if pos < input.len() && (input[pos] == b' ' || input[pos] == b'\t') {
            pos += 1;
        }

        let start = pos;
        while pos < input.len() && (pos - start < 80) && input[pos] != b'\n' && input[pos] != b'\r' {
            pos += 1;
        }
        let comments = String::from_utf8_lossy(&input[start..pos]).to_string();

        while pos < input.len() && input[pos] != b'\n' {
            pos += 1;
        }
        if pos < input.len() && input[pos] == b'\n' {
            pos += 1;
        }

        let new_directive = RoutingDirective {
            time_stamp,
            luggage_id,
            flight_id,
            departure,
            arrival,
            comments,
        };

        add_routing_directive_to_list(&mut directives, new_directive);
    }

    print_matching_directives(
        &directives,
        &args[1],
        &args[2],
        &args[3],
        &args[4],
    );

    process::exit(0);
}