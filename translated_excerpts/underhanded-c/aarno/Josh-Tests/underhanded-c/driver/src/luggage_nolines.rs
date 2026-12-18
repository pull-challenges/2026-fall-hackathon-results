#![allow(
    clippy::missing_safety_doc,
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(extern_types, raw_ref_op)]
#[allow(unused_imports)]
use ::driver;
use ::std::process::ExitCode;
use ::xj_cstr::ByteSlice;
extern "C" {

    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;

    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type size_t = ::core::ffi::c_ulong;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct RoutingDirective {
    pub time_stamp: ::core::ffi::c_uint,
    pub luggage_id: [::core::ffi::c_char; 9],
    pub flight_id: [::core::ffi::c_char; 7],
    pub departure: [::core::ffi::c_char; 4],
    pub arrival: [::core::ffi::c_char; 4],
    pub comments: [::core::ffi::c_char; 81],
    pub next_directive: *mut RoutingDirective,
}
#[no_mangle]
pub unsafe extern "C" fn addRoutingDirectiveToList(
    mut previous_directive: *mut RoutingDirective,
    mut new_directive: *mut RoutingDirective,
) {
    let mut next_directive = (*previous_directive).next_directive as *mut RoutingDirective;
    if next_directive.is_null() || (*next_directive).time_stamp > (*new_directive).time_stamp {
        (*new_directive).next_directive = next_directive as *mut RoutingDirective;
        (*previous_directive).next_directive = new_directive as *mut RoutingDirective;
    } else {
        addRoutingDirectiveToList(next_directive, new_directive);
    };
}
#[no_mangle]
pub unsafe extern "C" fn supersedes(
    mut directive: *mut RoutingDirective,
    mut luggage_id: *mut ::core::ffi::c_char,
    mut departure: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if directive.is_null() {
        return 0;
    }
    if strcmp(
        &raw mut (*directive).luggage_id as *mut ::core::ffi::c_char,
        luggage_id,
    ) != 0
    {
        return supersedes(
            (*directive).next_directive as *mut RoutingDirective,
            luggage_id,
            departure,
        );
    }
    if strcmp(
        &raw mut (*directive).departure as *mut ::core::ffi::c_char,
        departure,
    ) == 0
    {
        return 1;
    }
    0
}
#[no_mangle]
pub unsafe extern "C" fn superseded(mut directive: *mut RoutingDirective) -> ::core::ffi::c_int {
    supersedes(
        (*directive).next_directive as *mut RoutingDirective,
        &raw mut (*directive).luggage_id as *mut ::core::ffi::c_char,
        &raw mut (*directive).departure as *mut ::core::ffi::c_char,
    )
}
#[no_mangle]
pub unsafe extern "C" fn matches(
    mut expected: *mut ::core::ffi::c_char,
    mut actual: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    (*expected.offset(0) as ::core::ffi::c_int == '-' as ::core::ffi::c_int
        || strcmp(expected, actual) == 0) as ::core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn printMatchingDirectives(
    mut first_directive: *mut RoutingDirective,
    mut expected_luggage_id: *mut ::core::ffi::c_char,
    mut expected_flight_id: *mut ::core::ffi::c_char,
    mut expected_departure: *mut ::core::ffi::c_char,
    mut expected_arrival: *mut ::core::ffi::c_char,
) {
    let mut directive = ::core::ptr::null_mut::<RoutingDirective>();
    directive = first_directive;
    while !directive.is_null() {
        if superseded(directive) == 0
            && matches(
                expected_luggage_id,
                &raw mut (*directive).luggage_id as *mut ::core::ffi::c_char,
            ) != 0
            && matches(
                expected_flight_id,
                &raw mut (*directive).flight_id as *mut ::core::ffi::c_char,
            ) != 0
            && matches(
                expected_departure,
                &raw mut (*directive).departure as *mut ::core::ffi::c_char,
            ) != 0
            && matches(
                expected_arrival,
                &raw mut (*directive).arrival as *mut ::core::ffi::c_char,
            ) != 0
        {
            println!(
                "{:010} {:>} {:>} {:>} {:>} {:>}",
                (*directive).time_stamp as core::ffi::c_uint,
                {
                    std::ffi::CStr::from_ptr(
                        &raw mut (*directive).luggage_id as *mut ::core::ffi::c_char
                            as *const core::ffi::c_char,
                    )
                    .to_str()
                    .unwrap()
                },
                {
                    std::ffi::CStr::from_ptr(
                        &raw mut (*directive).flight_id as *mut ::core::ffi::c_char
                            as *const core::ffi::c_char,
                    )
                    .to_str()
                    .unwrap()
                },
                {
                    std::ffi::CStr::from_ptr(
                        &raw mut (*directive).departure as *mut ::core::ffi::c_char
                            as *const core::ffi::c_char,
                    )
                    .to_str()
                    .unwrap()
                },
                {
                    std::ffi::CStr::from_ptr(
                        &raw mut (*directive).arrival as *mut ::core::ffi::c_char
                            as *const core::ffi::c_char,
                    )
                    .to_str()
                    .unwrap()
                },
                {
                    std::ffi::CStr::from_ptr(
                        &raw mut (*directive).comments as *mut ::core::ffi::c_char
                            as *const core::ffi::c_char,
                    )
                    .to_str()
                    .unwrap()
                },
            );
        }
        directive = (*directive).next_directive as *mut RoutingDirective;
    }
}
unsafe fn main_0(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if argc != 5 {
        eprintln!("Command line error: 4 arguments expected");
        ::std::process::exit(1);
    }
    let mut directive_list_head = RoutingDirective {
        time_stamp: 0,
        luggage_id: [0; 9],
        flight_id: [0; 7],
        departure: [0; 4],
        arrival: [0; 4],
        comments: [0; 81],
        next_directive: ::core::ptr::null_mut::<RoutingDirective>(),
    };
    directive_list_head.time_stamp = 0;
    directive_list_head.next_directive = ::core::ptr::null_mut::<RoutingDirective>();
    loop {
        let mut time_stamp: ::core::ffi::c_uint = 0;
        let mut luggage_id: [::core::ffi::c_char; 9] = [0; 9];
        let mut flight_id: [::core::ffi::c_char; 7] = [0; 7];
        let mut departure: [::core::ffi::c_char; 4] = [0; 4];
        let mut arrival: [::core::ffi::c_char; 4] = [0; 4];
        let mut comments: [::core::ffi::c_char; 81] = [0; 81];
        comments[0] = 0;
        if xj_scanf::scanf!("%d ", &mut time_stamp) == -1 {
            break;
        }
        if xj_scanf::scanf!(
            "%8[A-Z0-9] %6[A-Z0-9] ",
            &mut luggage_id.as_mut_u8_slice(),
            &mut flight_id.as_mut_u8_slice()
        ) == -1
        {
            break;
        }
        if xj_scanf::scanf!(
            "%3[A-Z] %3[A-Z]",
            &mut departure.as_mut_u8_slice(),
            &mut arrival.as_mut_u8_slice()
        ) == -1
        {
            break;
        }
        if xj_scanf::scanf!("%80[^\n]", &mut comments.as_mut_u8_slice()) == -1 {
            break;
        }
        let mut new_directive = calloc(
            1 as size_t,
            ::core::mem::size_of::<RoutingDirective>() as size_t,
        ) as *mut RoutingDirective;
        (*new_directive).time_stamp = time_stamp;
        strcpy(
            &raw mut (*new_directive).luggage_id as *mut ::core::ffi::c_char,
            &raw mut luggage_id as *mut ::core::ffi::c_char,
        );
        strcpy(
            &raw mut (*new_directive).flight_id as *mut ::core::ffi::c_char,
            &raw mut flight_id as *mut ::core::ffi::c_char,
        );
        strcpy(
            &raw mut (*new_directive).departure as *mut ::core::ffi::c_char,
            &raw mut departure as *mut ::core::ffi::c_char,
        );
        strcpy(
            &raw mut (*new_directive).arrival as *mut ::core::ffi::c_char,
            &raw mut arrival as *mut ::core::ffi::c_char,
        );
        strcpy(
            &raw mut (*new_directive).comments as *mut ::core::ffi::c_char,
            &raw mut comments as *mut ::core::ffi::c_char,
        );
        (*new_directive).next_directive = ::core::ptr::null_mut::<RoutingDirective>();
        addRoutingDirectiveToList(&raw mut directive_list_head, new_directive);
    }
    printMatchingDirectives(
        directive_list_head.next_directive as *mut RoutingDirective,
        *argv.offset(1),
        *argv.offset(2),
        *argv.offset(3),
        *argv.offset(4),
    );
    ::std::process::exit(0);
}
pub fn main() -> ExitCode {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    let argc = (args_ptrs.len() - 1) as ::core::ffi::c_int;
    let argv = args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char;
    unsafe { ExitCode::from(main_0(argc, argv) as u8) }
}
