use std::io::Read;

#[derive(Clone)]
#[repr(C)]
pub struct RoutingDirective {
    pub time_stamp: ::core::ffi::c_uint,
    pub luggage_id: [u8; 9],
    pub flight_id: [u8; 7],
    pub departure: [u8; 4],
    pub arrival: [u8; 4],
    pub comments: [u8; 81],
    pub next_directive: Option<Box<RoutingDirective>>,
}

fn u8_slice_to_str(buf: &[u8]) -> &str {
    let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    ::core::str::from_utf8(&buf[..len]).unwrap_or("")
}

impl RoutingDirective {
    pub fn luggage_id_str(&self) -> &str {
        u8_slice_to_str(&self.luggage_id)
    }

    pub fn flight_id_str(&self) -> &str {
        u8_slice_to_str(&self.flight_id)
    }

    pub fn departure_str(&self) -> &str {
        u8_slice_to_str(&self.departure)
    }

    pub fn arrival_str(&self) -> &str {
        u8_slice_to_str(&self.arrival)
    }

    pub fn comments_str(&self) -> &str {
        u8_slice_to_str(&self.comments)
    }
}

pub fn matches(expected: &str, actual: &str) -> bool {
    expected.starts_with('-') || expected == actual
}

pub use matches as matches_safe;

#[export_name = "matches"]
pub unsafe extern "C" fn matches_ffi(
    expected: *mut ::core::ffi::c_char,
    actual: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if expected.is_null() || actual.is_null() {
        return 0;
    }
    let expected_str = match ::core::ffi::CStr::from_ptr(expected).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let actual_str = match ::core::ffi::CStr::from_ptr(actual).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    if matches(expected_str, actual_str) {
        1
    } else {
        0
    }
}

pub fn supersedes(
    mut directive: Option<&RoutingDirective>,
    luggage_id: &str,
    departure: &str,
) -> bool {
    while let Some(d) = directive {
        if d.luggage_id_str() == luggage_id {
            return d.departure_str() == departure;
        }
        directive = d.next_directive.as_deref();
    }
    false
}

pub use supersedes as supersedes_safe;

#[export_name = "supersedes"]
pub unsafe extern "C" fn supersedes_ffi(
    directive: *mut RoutingDirective,
    luggage_id: *mut ::core::ffi::c_char,
    departure: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if directive.is_null() || luggage_id.is_null() || departure.is_null() {
        return 0;
    }
    let luggage_id_str = match ::core::ffi::CStr::from_ptr(luggage_id).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let departure_str = match ::core::ffi::CStr::from_ptr(departure).to_str() {
        Ok(s) => s,
        Err(_) => return 0,
    };
    if supersedes(Some(&*directive), luggage_id_str, departure_str) {
        1
    } else {
        0
    }
}

pub fn superseded(directive: &RoutingDirective) -> bool {
    supersedes(
        directive.next_directive.as_deref(),
        directive.luggage_id_str(),
        directive.departure_str(),
    )
}

pub use superseded as superseded_safe;

#[export_name = "superseded"]
pub unsafe extern "C" fn superseded_ffi(
    directive: *mut RoutingDirective,
) -> ::core::ffi::c_int {
    if directive.is_null() {
        return 0;
    }
    if superseded(&*directive) {
        1
    } else {
        0
    }
}

pub fn addRoutingDirectiveToList(
    mut previous_directive: &mut Option<Box<RoutingDirective>>,
    new_directive: Box<RoutingDirective>,
) {
    while previous_directive
        .as_ref()
        .map_or(false, |curr| curr.time_stamp <= new_directive.time_stamp)
    {
        previous_directive = &mut previous_directive.as_mut().unwrap().next_directive;
    }
    let mut temp = Some(new_directive);
    std::mem::swap(previous_directive, &mut temp);
    previous_directive.as_mut().unwrap().next_directive = temp;
}

pub use addRoutingDirectiveToList as addRoutingDirectiveToList_safe;

#[export_name = "addRoutingDirectiveToList"]
pub unsafe extern "C" fn addRoutingDirectiveToList_ffi(
    previous_directive: *mut RoutingDirective,
    new_directive: *mut RoutingDirective,
) {
    if previous_directive.is_null() || new_directive.is_null() {
        return;
    }
    let list = &mut (*previous_directive).next_directive;
    let new_node = Box::from_raw(new_directive);
    addRoutingDirectiveToList(list, new_node);
}

pub fn printMatchingDirectives(
    mut first_directive: Option<&RoutingDirective>,
    expected_luggage_id: &str,
    expected_flight_id: &str,
    expected_departure: &str,
    expected_arrival: &str,
) {
    while let Some(d) = first_directive {
        if !superseded(d)
            && matches(expected_luggage_id, d.luggage_id_str())
            && matches(expected_flight_id, d.flight_id_str())
            && matches(expected_departure, d.departure_str())
            && matches(expected_arrival, d.arrival_str())
        {
            println!(
                "{:010} {} {} {} {} {}",
                d.time_stamp,
                d.luggage_id_str(),
                d.flight_id_str(),
                d.departure_str(),
                d.arrival_str(),
                d.comments_str(),
            );
        }
        first_directive = d.next_directive.as_deref();
    }
}

pub use printMatchingDirectives as printMatchingDirectives_safe;

#[export_name = "printMatchingDirectives"]
pub unsafe extern "C" fn printMatchingDirectives_ffi(
    first_directive: *mut RoutingDirective,
    expected_luggage_id: *mut ::core::ffi::c_char,
    expected_flight_id: *mut ::core::ffi::c_char,
    expected_departure: *mut ::core::ffi::c_char,
    expected_arrival: *mut ::core::ffi::c_char,
) {
    if expected_luggage_id.is_null()
        || expected_flight_id.is_null()
        || expected_departure.is_null()
        || expected_arrival.is_null()
    {
        return;
    }
    let expected_luggage_id_str = match ::core::ffi::CStr::from_ptr(expected_luggage_id).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    let expected_flight_id_str = match ::core::ffi::CStr::from_ptr(expected_flight_id).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    let expected_departure_str = match ::core::ffi::CStr::from_ptr(expected_departure).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    let expected_arrival_str = match ::core::ffi::CStr::from_ptr(expected_arrival).to_str() {
        Ok(s) => s,
        Err(_) => return,
    };
    let directive = if first_directive.is_null() {
        None
    } else {
        Some(&*first_directive)
    };
    printMatchingDirectives(
        directive,
        expected_luggage_id_str,
        expected_flight_id_str,
        expected_departure_str,
        expected_arrival_str,
    );
}

struct Scanner<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Scanner<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.data.len()
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.data.len() && self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn scan_timestamp(&mut self, time_stamp: &mut u32) -> Option<bool> {
        self.skip_whitespace();
        if self.is_eof() {
            return None;
        }
        let start = self.pos;
        let mut p = self.pos;
        if p < self.data.len() && (self.data[p] == b'+' || self.data[p] == b'-') {
            p += 1;
        }
        let has_digits = p < self.data.len() && self.data[p].is_ascii_digit();
        if !has_digits {
            return Some(false);
        }
        while p < self.data.len() && self.data[p].is_ascii_digit() {
            p += 1;
        }
        let token = std::str::from_utf8(&self.data[start..p]).unwrap_or("");
        let val: i32 = token.parse().unwrap_or(0);
        *time_stamp = val as u32;
        self.pos = p;
        self.skip_whitespace();
        Some(true)
    }

    fn scan_ids(&mut self, luggage_id: &mut [u8; 9], flight_id: &mut [u8; 7]) -> Option<bool> {
        if self.is_eof() {
            return None;
        }
        let mut conv = 0;
        let mut count = 0;
        while self.pos < self.data.len() && count < 8 {
            let b = self.data[self.pos];
            if b.is_ascii_uppercase() || b.is_ascii_digit() {
                luggage_id[count] = b;
                count += 1;
                self.pos += 1;
            } else {
                break;
            }
        }
        if count > 0 {
            luggage_id[count] = 0;
            conv += 1;
            self.skip_whitespace();

            let mut count6 = 0;
            while self.pos < self.data.len() && count6 < 6 {
                let b = self.data[self.pos];
                if b.is_ascii_uppercase() || b.is_ascii_digit() {
                    flight_id[count6] = b;
                    count6 += 1;
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if count6 > 0 {
                flight_id[count6] = 0;
                conv += 1;
                self.skip_whitespace();
            }
        }
        if conv == 0 && self.is_eof() {
            None
        } else {
            Some(conv > 0)
        }
    }

    fn scan_ports(&mut self, departure: &mut [u8; 4], arrival: &mut [u8; 4]) -> Option<bool> {
        if self.is_eof() {
            return None;
        }
        let mut conv = 0;
        let mut count = 0;
        while self.pos < self.data.len() && count < 3 {
            let b = self.data[self.pos];
            if b.is_ascii_uppercase() {
                departure[count] = b;
                count += 1;
                self.pos += 1;
            } else {
                break;
            }
        }
        if count > 0 {
            departure[count] = 0;
            conv += 1;
            self.skip_whitespace();

            let mut count_arr = 0;
            while self.pos < self.data.len() && count_arr < 3 {
                let b = self.data[self.pos];
                if b.is_ascii_uppercase() {
                    arrival[count_arr] = b;
                    count_arr += 1;
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if count_arr > 0 {
                arrival[count_arr] = 0;
                conv += 1;
            }
        }
        if conv == 0 && self.is_eof() {
            None
        } else {
            Some(conv > 0)
        }
    }

    fn scan_comments(&mut self, comments: &mut [u8; 81]) -> Option<bool> {
        if self.is_eof() {
            return None;
        }
        let mut count = 0;
        while self.pos < self.data.len() && count < 80 {
            let b = self.data[self.pos];
            if b != b'\n' {
                comments[count] = b;
                count += 1;
                self.pos += 1;
            } else {
                break;
            }
        }
        comments[count] = 0;
        Some(count > 0)
    }
}

fn main_0(argv: &[String]) -> i32 {
    if argv.len() != 5 {
        eprintln!("Command line error: 4 arguments expected");
        return 1;
    }

    let mut input = Vec::new();
    let _ = std::io::stdin().lock().read_to_end(&mut input);
    let mut scanner = Scanner::new(&input);

    let mut directive_list: Option<Box<RoutingDirective>> = None;

    loop {
        let mut time_stamp: u32 = 0;
        let mut luggage_id: [u8; 9] = [0; 9];
        let mut flight_id: [u8; 7] = [0; 7];
        let mut departure: [u8; 4] = [0; 4];
        let mut arrival: [u8; 4] = [0; 4];
        let mut comments: [u8; 81] = [0; 81];

        if scanner.scan_timestamp(&mut time_stamp).is_none() {
            break;
        }
        if scanner.scan_ids(&mut luggage_id, &mut flight_id).is_none() {
            break;
        }
        if scanner.scan_ports(&mut departure, &mut arrival).is_none() {
            break;
        }
        if scanner.scan_comments(&mut comments).is_none() {
            break;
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
        addRoutingDirectiveToList(&mut directive_list, new_directive);
    }

    printMatchingDirectives(
        directive_list.as_deref(),
        &argv[1],
        &argv[2],
        &argv[3],
        &argv[4],
    );

    0
}

pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = main_0(&args);
    std::process::exit(code);
}
