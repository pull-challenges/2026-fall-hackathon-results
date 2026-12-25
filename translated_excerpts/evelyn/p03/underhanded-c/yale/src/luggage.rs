#[repr(C)]
pub struct RoutingDirective<'a> {
    pub time_stamp: u32,
    pub luggage_id: [i8; 9],
    pub flight_id: [i8; 7],
    pub departure: [i8; 4],
    pub arrival: [i8; 4],
    pub comments: [i8; 81],
    pub next_directive: Option<&'a mut RoutingDirective<'a>>,
}
pub const EOF: i32 = -1;
pub(crate) unsafe fn addRoutingDirectiveToList<'a>(mut previous_directive:
        *mut RoutingDirective<'a>,
    mut new_directive: *mut RoutingDirective<'a>) {
    let mut next_directive: Option<&mut RoutingDirective<'_>> =
        (*previous_directive).next_directive.as_deref_mut();
    if next_directive.is_none() ||
            next_directive.as_ref().unwrap().time_stamp >
                (*new_directive).time_stamp {
        ((*new_directive).next_directive =
                (*previous_directive).next_directive.take());
        ((*previous_directive).next_directive = Some(&mut *new_directive));
    } else {
        addRoutingDirectiveToList(next_directive.unwrap() as *mut _,
            new_directive);
    };
}
pub(crate) fn supersedes<'b: 'a,
    'a>(mut directive: Option<&'a mut RoutingDirective<'b>>,
    mut luggage_id: Option<&[i8]>, mut departure: Option<&[i8]>) -> i32 {
    if directive.is_none() { return 0; }
    if proctor_libc::strcmp(&directive.as_ref().unwrap().luggage_id,
                luggage_id.unwrap()) != 0 {
        return supersedes(directive.unwrap().next_directive.as_deref_mut(),
                luggage_id, departure);
    }
    if proctor_libc::strcmp(&directive.as_ref().unwrap().departure,
                departure.unwrap()) == 0 {
        return 1;
    }
    return 0;
}
pub(crate) fn superseded<'b, 'a>(mut directive: &'a mut RoutingDirective<'b>)
    -> i32 {
    return supersedes(directive.next_directive.as_deref_mut(),
            Some(&directive.luggage_id), Some(&directive.departure));
}
pub(crate) fn matches(mut expected: Option<&[i8]>, mut actual: Option<&[i8]>)
    -> i32 {
    return (expected.unwrap()[0] as i32 == '-' as i32 ||
                    proctor_libc::strcmp(expected.unwrap(), actual.unwrap()) ==
                        0) as i32;
}
pub(crate) fn printMatchingDirectives<'b,
    'a>(mut first_directive: Option<&'a mut RoutingDirective<'b>>,
    mut expected_luggage_id: Option<&[i8]>,
    mut expected_flight_id: Option<&[i8]>,
    mut expected_departure: Option<&[i8]>,
    mut expected_arrival: Option<&[i8]>) {
    let mut directive: Option<&mut RoutingDirective<'_>>;
    (directive = first_directive);
    while directive.is_some() {
        if superseded(directive.as_deref_mut().unwrap()) == 0 &&
                            matches(expected_luggage_id,
                                    Some(&directive.as_ref().unwrap().luggage_id)) != 0 &&
                        matches(expected_flight_id,
                                Some(&directive.as_ref().unwrap().flight_id)) != 0 &&
                    matches(expected_departure,
                            Some(&directive.as_ref().unwrap().departure)) != 0 &&
                matches(expected_arrival,
                        Some(&directive.as_ref().unwrap().arrival)) != 0 {
            print!("{0:010} {1} {2} {3} {4} {5}\n",
            proctor_libc::printf::unsigned(directive.as_ref().unwrap().time_stamp),
            proctor_libc::printf::byte_string(&directive.as_ref().unwrap().luggage_id),
            proctor_libc::printf::byte_string(&directive.as_ref().unwrap().flight_id),
            proctor_libc::printf::byte_string(&directive.as_ref().unwrap().departure),
            proctor_libc::printf::byte_string(&directive.as_ref().unwrap().arrival),
            proctor_libc::printf::byte_string(&directive.as_ref().unwrap().comments));
        }
        (directive = directive.unwrap().next_directive.as_deref_mut());
    }
}
unsafe fn main_0(mut argc: i32, mut argv: &mut [&mut [i8]]) -> i32 {
    if argc != 5 {
        ::std::io::Write::write_all(&mut ::std::io::stderr(),
                b"Command line error: 4 arguments expected\n").unwrap();
        ::std::process::exit(1);
    }
    let mut directive_list_head: RoutingDirective<'_> =
        RoutingDirective {
            time_stamp: 0,
            luggage_id: [0; 9],
            flight_id: [0; 7],
            departure: [0; 4],
            arrival: [0; 4],
            comments: [0; 81],
            next_directive: None,
        };
    (directive_list_head.time_stamp = 0);
    (directive_list_head.next_directive = None);
    loop {
        let mut time_stamp: u32 = 0;
        let mut luggage_id: [i8; 9] = [0; 9];
        let mut flight_id: [i8; 7] = [0; 7];
        let mut departure: [i8; 4] = [0; 4];
        let mut arrival: [i8; 4] = [0; 4];
        let mut comments: [i8; 81] = [0; 81];
        (comments[0usize] = 0);
        if xj_scanf::legacy::scanf("%d ", &mut [&mut time_stamp]) == EOF {
            break;
        }
        if xj_scanf::legacy::scanf("%8[A-Z0-9] %6[A-Z0-9] ",
                    &mut [&mut bytemuck::cast_slice_mut::<i8,
                                            u8>(&mut luggage_id),
                                &mut bytemuck::cast_slice_mut::<i8, u8>(&mut flight_id)]) ==
                EOF {
            break;
        }
        if xj_scanf::legacy::scanf("%3[A-Z] %3[A-Z]",
                    &mut [&mut bytemuck::cast_slice_mut::<i8,
                                            u8>(&mut departure),
                                &mut bytemuck::cast_slice_mut::<i8, u8>(&mut arrival)]) ==
                EOF {
            break;
        }
        if xj_scanf::legacy::scanf("%80[^\n]",
                    &mut [&mut bytemuck::cast_slice_mut::<i8,
                                            u8>(&mut comments)]) == EOF {
            break;
        }
        let mut new_directive: Box<RoutingDirective<'_>> =
            Box::new(RoutingDirective {
                    time_stamp: 0,
                    luggage_id: [0; 9],
                    flight_id: [0; 7],
                    departure: [0; 4],
                    arrival: [0; 4],
                    comments: [0; 81],
                    next_directive: None,
                });
        ((*new_directive).time_stamp = time_stamp);
        proctor_libc::strcpy(&mut (*new_directive).luggage_id, &luggage_id);
        proctor_libc::strcpy(&mut (*new_directive).flight_id, &flight_id);
        proctor_libc::strcpy(&mut (*new_directive).departure, &departure);
        proctor_libc::strcpy(&mut (*new_directive).arrival, &arrival);
        proctor_libc::strcpy(&mut (*new_directive).comments, &comments);
        ((*new_directive).next_directive = None);
        addRoutingDirectiveToList(&mut directive_list_head,
            Box::into_raw(new_directive));
    }
    printMatchingDirectives(directive_list_head.next_directive.as_deref_mut(),
        Some(&*argv[1]), Some(&*argv[2]), Some(&*argv[3]), Some(&*argv[4]));
    ::std::process::exit(0);
}
pub fn main() {
    let mut command_line_arg_storage: Vec<Vec<i8>> =
        ::std::env::args().map(|arg|
                    {
                        ::std::ffi::CString::new(arg).expect("Failed to convert argument into CString.").into_bytes_with_nul().into_iter().map(|byte|
                                    byte as i8).collect()
                    }).collect();
    let argc = command_line_arg_storage.len() as core::ffi::c_int;
    let mut command_line_arg_slices: Vec<&mut [i8]> =
        command_line_arg_storage.iter_mut().map(|arg|
                    arg.as_mut_slice()).collect();
    let mut argv_terminator: [i8; 0] = [];
    command_line_arg_slices.push(&mut argv_terminator);
    unsafe {
        ::std::process::exit(main_0(argc,
                    command_line_arg_slices.as_mut_slice()) as i32)
    }
}
