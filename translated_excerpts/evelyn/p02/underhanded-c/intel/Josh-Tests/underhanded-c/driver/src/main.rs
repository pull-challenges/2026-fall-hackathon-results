#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RoutingDirective {
    pub time_stamp: u32,
    pub luggage_id: String,
    pub flight_id: String,
    pub departure: String,
    pub arrival: String,
    pub comments: String,
    pub next_directive: Option<Box<RoutingDirective>>,
}

pub fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

pub fn add_routing_directive_to_list(
    previous_directive: &mut RoutingDirective,
    mut new_directive: Box<RoutingDirective>,
) {
    let mut current = previous_directive;
    loop {
        let should_insert = match current.next_directive.as_ref() {
            None => true,
            Some(next) => next.time_stamp > new_directive.time_stamp,
        };
        if should_insert {
            break;
        }
        current = current.next_directive.as_mut().unwrap();
    }
    new_directive.next_directive = current.next_directive.take();
    current.next_directive = Some(new_directive);
}

#[allow(non_snake_case)]
pub fn addRoutingDirectiveToList(
    previous_directive: &mut RoutingDirective,
    new_directive: Box<RoutingDirective>,
) {
    add_routing_directive_to_list(previous_directive, new_directive);
}

pub fn supersedes(directive: Option<&RoutingDirective>, luggage_id: &str, departure: &str) -> bool {
    let mut current = directive;
    while let Some(dir) = current {
        if dir.luggage_id != luggage_id {
            current = dir.next_directive.as_deref();
        } else {
            return dir.departure == departure;
        }
    }
    false
}

pub fn superseded(directive: &RoutingDirective) -> bool {
    supersedes(
        directive.next_directive.as_deref(),
        &directive.luggage_id,
        &directive.departure,
    )
}

pub fn print_matching_directives(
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
                dir.time_stamp,
                dir.luggage_id,
                dir.flight_id,
                dir.departure,
                dir.arrival,
                dir.comments
            );
        }
        directive = dir.next_directive.as_deref();
    }
}

#[allow(non_snake_case)]
pub fn printMatchingDirectives(
    first_directive: Option<&RoutingDirective>,
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    print_matching_directives(
        first_directive,
        expected_luggage_id,
        expected_flight_id,
        expected_departure,
        expected_arrival,
    );
}

use std::io::{self, Read};

pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }

    let mut directive_list_head = RoutingDirective {
        time_stamp: 0,
        next_directive: None,
        ..Default::default()
    };

    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);

    let bytes = input.as_bytes();
    let mut pos = 0;

    let skip_whitespace = |pos: &mut usize| {
        while *pos < bytes.len() && bytes[*pos].is_ascii_whitespace() {
            *pos += 1;
        }
    };

    while pos < bytes.len() {
        skip_whitespace(&mut pos);
        if pos >= bytes.len() {
            break;
        }

        let start = pos;
        if bytes[pos] == b'+' || bytes[pos] == b'-' {
            pos += 1;
        }
        let digit_start = pos;
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
        if pos == digit_start {
            break;
        }
        let int_str = std::str::from_utf8(&bytes[start..pos]).unwrap_or("0");
        let time_stamp = int_str.parse::<i32>().unwrap_or(0) as u32;

        skip_whitespace(&mut pos);

        if pos >= bytes.len() {
            break;
        }
        let mut luggage_id = String::new();
        while pos < bytes.len()
            && luggage_id.len() < 8
            && (bytes[pos].is_ascii_uppercase() || bytes[pos].is_ascii_digit())
        {
            luggage_id.push(bytes[pos] as char);
            pos += 1;
        }
        skip_whitespace(&mut pos);

        let mut flight_id = String::new();
        while pos < bytes.len()
            && flight_id.len() < 6
            && (bytes[pos].is_ascii_uppercase() || bytes[pos].is_ascii_digit())
        {
            flight_id.push(bytes[pos] as char);
            pos += 1;
        }
        skip_whitespace(&mut pos);

        if pos >= bytes.len() {
            break;
        }
        let mut departure = String::new();
        while pos < bytes.len() && departure.len() < 3 && bytes[pos].is_ascii_uppercase() {
            departure.push(bytes[pos] as char);
            pos += 1;
        }
        skip_whitespace(&mut pos);

        let mut arrival = String::new();
        while pos < bytes.len() && arrival.len() < 3 && bytes[pos].is_ascii_uppercase() {
            arrival.push(bytes[pos] as char);
            pos += 1;
        }

        if pos >= bytes.len() {
            break;
        }
        let mut comments = String::new();
        while pos < bytes.len() && comments.len() < 80 && bytes[pos] != b'\n' {
            comments.push(bytes[pos] as char);
            pos += 1;
        }

        let new_directive = Box::new(RoutingDirective {
            time_stamp,
            luggage_id,
            flight_id,
            departure,
            arrival,
            comments,
            next_directive: None,
        });

        add_routing_directive_to_list(&mut directive_list_head, new_directive);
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