#[derive(Clone)]
#[repr(C)]
pub struct RoutingDirective {
    pub time_stamp: ::core::ffi::c_uint,
    pub luggage_id: [::core::ffi::c_char; 9],
    pub flight_id: [::core::ffi::c_char; 7],
    pub departure: [::core::ffi::c_char; 4],
    pub arrival: [::core::ffi::c_char; 4],
    pub comments: [::core::ffi::c_char; 81],
    pub next_directive: Option<Box<RoutingDirective>>,
}
pub fn addRoutingDirectiveToList(
    previous_directive: &mut RoutingDirective,
    mut new_directive: Box<RoutingDirective>,
) {
    let new_time_stamp = new_directive.as_ref().time_stamp;
    if let Some(next) = previous_directive.next_directive.as_deref_mut() {
        if next.time_stamp <= new_time_stamp {
            addRoutingDirectiveToList(next, new_directive);
            return;
        }
    }
    let new_ref = new_directive.as_mut();
    new_ref.next_directive = previous_directive.next_directive.take();
    previous_directive.next_directive = Some(new_directive);
}
#[export_name = "addRoutingDirectiveToList"]
pub unsafe extern "C" fn addRoutingDirectiveToList_ffi(
    mut previous_directive: *mut RoutingDirective,
    mut new_directive: *mut RoutingDirective,
) {
    if previous_directive.is_null() || new_directive.is_null() {
        return;
    }
    let prev = &mut *previous_directive;
    let new = Box::from_raw(new_directive);
    addRoutingDirectiveToList(prev, new);
}
pub fn supersedes(
    mut directive: Option<&RoutingDirective>,
    luggage_id: &::core::ffi::CStr,
    departure: &::core::ffi::CStr,
) -> bool {
    while let Some(d) = directive {
        let d_luggage_bytes = d.luggage_id.map(|c| c as u8);
        let d_luggage = ::core::ffi::CStr::from_bytes_until_nul(&d_luggage_bytes).unwrap();
        if d_luggage != luggage_id {
            directive = d.next_directive.as_deref();
            continue;
        }
        let d_departure_bytes = d.departure.map(|c| c as u8);
        let d_departure = ::core::ffi::CStr::from_bytes_until_nul(&d_departure_bytes).unwrap();
        return d_departure == departure;
    }
    false
}
#[export_name = "supersedes"]
pub unsafe extern "C" fn supersedes_ffi(
    mut directive: *mut RoutingDirective,
    mut luggage_id: *mut ::core::ffi::c_char,
    mut departure: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if luggage_id.is_null() || departure.is_null() {
        return 0;
    }
    let luggage_id_cstr = ::core::ffi::CStr::from_ptr(luggage_id);
    let departure_cstr = ::core::ffi::CStr::from_ptr(departure);
    supersedes(directive.as_ref(), luggage_id_cstr, departure_cstr) as ::core::ffi::c_int
}
pub fn superseded(directive: &RoutingDirective) -> bool {
    let luggage_id_bytes = directive.luggage_id.map(|c| c as u8);
    let departure_bytes = directive.departure.map(|c| c as u8);
    let luggage_id = ::core::ffi::CStr::from_bytes_until_nul(&luggage_id_bytes).unwrap();
    let departure = ::core::ffi::CStr::from_bytes_until_nul(&departure_bytes).unwrap();
    supersedes(directive.next_directive.as_deref(), luggage_id, departure)
}
#[export_name = "superseded"]
pub unsafe extern "C" fn superseded_ffi(
    mut directive: *mut RoutingDirective,
) -> ::core::ffi::c_int {
    if let Some(d) = directive.as_ref() {
        superseded(d) as ::core::ffi::c_int
    } else {
        0
    }
}
pub fn matches(
    expected: &::core::ffi::CStr,
    actual: &::core::ffi::CStr,
) -> bool {
    expected.to_bytes().first() == Some(&b'-') || expected == actual
}
#[export_name = "matches"]
pub unsafe extern "C" fn matches_ffi(
    mut expected: *mut ::core::ffi::c_char,
    mut actual: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if expected.is_null() || actual.is_null() {
        return 0;
    }
    let expected_cstr = ::core::ffi::CStr::from_ptr(expected);
    let actual_cstr = ::core::ffi::CStr::from_ptr(actual);
    matches(expected_cstr, actual_cstr) as ::core::ffi::c_int
}
pub fn printMatchingDirectives(
    mut directive: Option<&RoutingDirective>,
    expected_luggage_id: &::core::ffi::CStr,
    expected_flight_id: &::core::ffi::CStr,
    expected_departure: &::core::ffi::CStr,
    expected_arrival: &::core::ffi::CStr,
) {
    while let Some(d) = directive {
        let luggage_id_bytes = d.luggage_id.map(|c| c as u8);
        let flight_id_bytes = d.flight_id.map(|c| c as u8);
        let departure_bytes = d.departure.map(|c| c as u8);
        let arrival_bytes = d.arrival.map(|c| c as u8);
        let act_luggage_id = ::core::ffi::CStr::from_bytes_until_nul(&luggage_id_bytes).unwrap();
        let act_flight_id = ::core::ffi::CStr::from_bytes_until_nul(&flight_id_bytes).unwrap();
        let act_departure = ::core::ffi::CStr::from_bytes_until_nul(&departure_bytes).unwrap();
        let act_arrival = ::core::ffi::CStr::from_bytes_until_nul(&arrival_bytes).unwrap();
        if !superseded(d)
            && matches(
                expected_luggage_id,
                act_luggage_id,
            )
            && matches(
                expected_flight_id,
                act_flight_id,
            )
            && matches(
                expected_departure,
                act_departure,
            )
            && matches(
                expected_arrival,
                act_arrival,
            )
        {
            let comments_bytes = d.comments.map(|c| c as u8);
            let act_comments = ::core::ffi::CStr::from_bytes_until_nul(&comments_bytes).unwrap();
            println!(
                "{:010} {} {} {} {} {}",
                d.time_stamp,
                act_luggage_id.to_string_lossy(),
                act_flight_id.to_string_lossy(),
                act_departure.to_string_lossy(),
                act_arrival.to_string_lossy(),
                act_comments.to_string_lossy(),
            );
        }
        directive = d.next_directive.as_deref();
    }
}
#[export_name = "printMatchingDirectives"]
pub unsafe extern "C" fn printMatchingDirectives_ffi(
    mut first_directive: *mut RoutingDirective,
    mut expected_luggage_id: *mut ::core::ffi::c_char,
    mut expected_flight_id: *mut ::core::ffi::c_char,
    mut expected_departure: *mut ::core::ffi::c_char,
    mut expected_arrival: *mut ::core::ffi::c_char,
) {
    if expected_luggage_id.is_null()
        || expected_flight_id.is_null()
        || expected_departure.is_null()
        || expected_arrival.is_null()
    {
        return;
    }
    let exp_luggage_id = ::core::ffi::CStr::from_ptr(expected_luggage_id);
    let exp_flight_id = ::core::ffi::CStr::from_ptr(expected_flight_id);
    let exp_departure = ::core::ffi::CStr::from_ptr(expected_departure);
    let exp_arrival = ::core::ffi::CStr::from_ptr(expected_arrival);
    printMatchingDirectives(
        first_directive.as_ref(),
        exp_luggage_id,
        exp_flight_id,
        exp_departure,
        exp_arrival,
    );
}
fn is_c_whitespace(b: u8) -> bool {
    b == b' ' || b == b'\t' || b == b'\n' || b == b'\r' || b == 0x0b || b == 0x0c
}

fn skip_whitespace(input: &[u8], mut pos: usize) -> usize {
    while pos < input.len() && is_c_whitespace(input[pos]) {
        pos += 1;
    }
    pos
}

pub fn main_0(args: &[String]) -> ::core::ffi::c_int {
    if args.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        ::std::process::exit(1);
    }
    let mut directive_list_head: RoutingDirective = RoutingDirective {
        time_stamp: 0,
        luggage_id: [0; 9],
        flight_id: [0; 7],
        departure: [0; 4],
        arrival: [0; 4],
        comments: [0; 81],
        next_directive: None,
    };

    let mut input = Vec::new();
    let _ = ::std::io::Read::read_to_end(&mut ::std::io::stdin(), &mut input);
    let mut pos = 0;

    let mut time_stamp: ::core::ffi::c_uint = 0;
    let mut luggage_id: [::core::ffi::c_char; 9] = [0; 9];
    let mut flight_id: [::core::ffi::c_char; 7] = [0; 7];
    let mut departure: [::core::ffi::c_char; 4] = [0; 4];
    let mut arrival: [::core::ffi::c_char; 4] = [0; 4];

    loop {
        let mut comments: [::core::ffi::c_char; 81] = [0; 81];
        comments[0] = 0;

        pos = skip_whitespace(&input, pos);
        if pos >= input.len() {
            break;
        }

        let start_pos = pos;
        let mut sign: i64 = 1;
        if pos < input.len() && (input[pos] == b'+' || input[pos] == b'-') {
            if input[pos] == b'-' {
                sign = -1;
            }
            pos += 1;
        }
        let num_start = pos;
        while pos < input.len() && input[pos].is_ascii_digit() {
            pos += 1;
        }
        if pos == num_start {
            pos = start_pos;
        } else {
            if let Ok(digits_str) = ::core::str::from_utf8(&input[num_start..pos]) {
                if let Ok(num) = digits_str.parse::<i64>() {
                    let val = sign.wrapping_mul(num);
                    time_stamp = val as ::core::ffi::c_uint;
                }
            }
            pos = skip_whitespace(&input, pos);
        }

        if pos >= input.len() {
            break;
        }
        let s1_start = pos;
        while pos < input.len()
            && (pos - s1_start) < 8
            && (input[pos].is_ascii_uppercase() || input[pos].is_ascii_digit())
        {
            pos += 1;
        }
        if pos > s1_start {
            luggage_id = [0; 9];
            for (i, &b) in input[s1_start..pos].iter().enumerate() {
                luggage_id[i] = b as ::core::ffi::c_char;
            }
            pos = skip_whitespace(&input, pos);
            let s2_start = pos;
            while pos < input.len()
                && (pos - s2_start) < 6
                && (input[pos].is_ascii_uppercase() || input[pos].is_ascii_digit())
            {
                pos += 1;
            }
            if pos > s2_start {
                flight_id = [0; 7];
                for (i, &b) in input[s2_start..pos].iter().enumerate() {
                    flight_id[i] = b as ::core::ffi::c_char;
                }
                pos = skip_whitespace(&input, pos);
            }
        }

        if pos >= input.len() {
            break;
        }
        let s1_start = pos;
        while pos < input.len() && (pos - s1_start) < 3 && input[pos].is_ascii_uppercase() {
            pos += 1;
        }
        if pos > s1_start {
            departure = [0; 4];
            for (i, &b) in input[s1_start..pos].iter().enumerate() {
                departure[i] = b as ::core::ffi::c_char;
            }
            pos = skip_whitespace(&input, pos);
            let s2_start = pos;
            while pos < input.len() && (pos - s2_start) < 3 && input[pos].is_ascii_uppercase() {
                pos += 1;
            }
            if pos > s2_start {
                arrival = [0; 4];
                for (i, &b) in input[s2_start..pos].iter().enumerate() {
                    arrival[i] = b as ::core::ffi::c_char;
                }
            }
        }

        if pos >= input.len() {
            break;
        }
        let c_start = pos;
        while pos < input.len() && (pos - c_start) < 80 && input[pos] != b'\n' {
            pos += 1;
        }
        if pos > c_start {
            for (i, &b) in input[c_start..pos].iter().enumerate() {
                comments[i] = b as ::core::ffi::c_char;
            }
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
        addRoutingDirectiveToList(&mut directive_list_head, new_directive);
    }

    let exp_luggage_id = ::std::ffi::CString::new(args[1].as_str()).unwrap_or_default();
    let exp_flight_id = ::std::ffi::CString::new(args[2].as_str()).unwrap_or_default();
    let exp_departure = ::std::ffi::CString::new(args[3].as_str()).unwrap_or_default();
    let exp_arrival = ::std::ffi::CString::new(args[4].as_str()).unwrap_or_default();
    printMatchingDirectives(
        directive_list_head.next_directive.as_deref(),
        exp_luggage_id.as_c_str(),
        exp_flight_id.as_c_str(),
        exp_departure.as_c_str(),
        exp_arrival.as_c_str(),
    );
    0
}

pub fn main() {
    let args: Vec<String> = ::std::env::args().collect();
    ::std::process::exit(main_0(&args));
}
