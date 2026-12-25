#[repr(C)]
pub struct RoutingDirective {
    pub time_stamp: u32,
    pub luggage_id: [i8; 9],
    pub flight_id: [i8; 7],
    pub departure: [i8; 4],
    pub arrival: [i8; 4],
    pub comments: [i8; 81],
    pub next_directive: *mut RoutingDirective,
}
pub const EOF: i32 = -1;
pub(crate) unsafe fn addRoutingDirectiveToList(
    previous_directive: *mut RoutingDirective,
    new_directive: *mut RoutingDirective,
) {
    let next_directive: *mut RoutingDirective =
        (*previous_directive).next_directive as *mut RoutingDirective;
    if next_directive.is_null() || (*next_directive).time_stamp > (*new_directive).time_stamp {
        (*new_directive).next_directive = next_directive as *mut RoutingDirective;
        (*previous_directive).next_directive = new_directive as *mut RoutingDirective;
    } else {
        addRoutingDirectiveToList(next_directive, new_directive);
    };
}
pub(crate) unsafe fn supersedes(
    directive: Option<&mut RoutingDirective>,
    luggage_id: &[i8],
    departure: &[i8],
) -> i32 {
    if directive.is_none() {
        return 0;
    }
    if crate::c_lib::strcmp(
        bytemuck::cast_slice::<_, u8>(&directive.as_deref().unwrap().luggage_id),
        bytemuck::cast_slice::<_, u8>(luggage_id),
    ) != 0
    {
        return supersedes(
            directive.as_deref().unwrap().next_directive.as_mut(),
            luggage_id,
            departure,
        );
    }
    if crate::c_lib::strcmp(
        bytemuck::cast_slice::<_, u8>(&directive.as_deref().unwrap().departure),
        bytemuck::cast_slice::<_, u8>(departure),
    ) == 0
    {
        return 1;
    }
    0
}
pub(crate) unsafe fn superseded(directive: *mut RoutingDirective) -> i32 {
    let __crat_borrowed_directive = directive.as_mut().unwrap();
    supersedes(
        __crat_borrowed_directive.next_directive.as_mut(),
        &(&__crat_borrowed_directive.luggage_id)[..],
        &(&__crat_borrowed_directive.departure)[..],
    )
}
pub(crate) fn matches(expected: &[i8], actual: &[i8]) -> i32 {
    ((&expected[0..])[0] as i32 == '-' as i32
        || crate::c_lib::strcmp(
            bytemuck::cast_slice::<_, u8>(expected),
            bytemuck::cast_slice::<_, u8>(actual),
        ) == 0) as i32
}
pub(crate) unsafe fn printMatchingDirectives(
    first_directive: *mut RoutingDirective,
    expected_luggage_id: &[i8],
    expected_flight_id: &[i8],
    expected_departure: &[i8],
    expected_arrival: &[i8],
) {
    let mut directive: *mut RoutingDirective;
    directive = first_directive;
    while !directive.is_null() {
        if superseded(directive) == 0
            && matches(expected_luggage_id, &(&(*directive).luggage_id)[..]) != 0
            && matches(expected_flight_id, &(&(*directive).flight_id)[..]) != 0
            && matches(expected_departure, &(&(*directive).departure)[..]) != 0
            && matches(expected_arrival, &(&(*directive).arrival)[..]) != 0
        {
            println!(
                "{0:>010} {1} {2} {3} {4} {5}",
                (*directive).time_stamp,
                std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice(
                    &(*directive).luggage_id
                ))
                .unwrap()
                .to_str()
                .unwrap(),
                std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice(&(*directive).flight_id))
                    .unwrap()
                    .to_str()
                    .unwrap(),
                std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice(&(*directive).departure))
                    .unwrap()
                    .to_str()
                    .unwrap(),
                std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice(&(*directive).arrival))
                    .unwrap()
                    .to_str()
                    .unwrap(),
                std::ffi::CStr::from_bytes_until_nul(bytemuck::cast_slice(&(*directive).comments))
                    .unwrap()
                    .to_str()
                    .unwrap()
            );
        }
        directive = (*directive).next_directive as *mut RoutingDirective;
    }
}
unsafe fn main_0(argc: i32, argv: &[*mut i8]) -> i32 {
    if argc != 5 {
        eprintln!("Command line error: 4 arguments expected");
        std::process::exit(1);
    }
    let mut directive_list_head: RoutingDirective = RoutingDirective {
        time_stamp: 0,
        luggage_id: [0; 9],
        flight_id: [0; 7],
        departure: [0; 4],
        arrival: [0; 4],
        comments: [0; 81],
        next_directive: std::ptr::null_mut::<RoutingDirective>(),
    };
    directive_list_head.time_stamp = 0;
    directive_list_head.next_directive = std::ptr::null_mut();
    loop {
        let mut time_stamp: u32 = 0;
        let mut luggage_id: [i8; 9] = [0; 9];
        let mut flight_id: [i8; 7] = [0; 7];
        let mut departure: [i8; 4] = [0; 4];
        let mut arrival: [i8; 4] = [0; 4];
        let mut comments: [i8; 81] = [0; 81];
        comments[0usize] = 0;
        if crate::c_lib::scan_d_trail_ws(
            std::io::stdin().lock(),
            None,
            None,
            &mut *((&raw mut time_stamp) as *mut i32),
        ) == EOF
        {
            break;
        }
        if {
            let mut ___v_1 = Vec::new();
            let mut ___v_2 = Vec::new();
            let ___res =
                crate::c_lib::scan_w8_true_65_45_90_0_45_9_w6_lead_ws_true_65_45_90_0_45_9_trail_ws(
                    std::io::stdin().lock(),
                    None,
                    None,
                    &mut ___v_1,
                    &mut ___v_2,
                );
            luggage_id[..___v_1.len()].copy_from_slice(&___v_1);
            flight_id[..___v_2.len()].copy_from_slice(&___v_2);
            ___res
        } == EOF
        {
            break;
        }
        if {
            let mut ___v_1 = Vec::new();
            let mut ___v_2 = Vec::new();
            let ___res = crate::c_lib::scan_w3_true_65_45_90_w3_lead_ws_true_65_45_90(
                std::io::stdin().lock(),
                None,
                None,
                &mut ___v_1,
                &mut ___v_2,
            );
            departure[..___v_1.len()].copy_from_slice(&___v_1);
            arrival[..___v_2.len()].copy_from_slice(&___v_2);
            ___res
        } == EOF
        {
            break;
        }
        if {
            let mut ___v_1 = Vec::new();
            let ___res =
                crate::c_lib::scan_w80_false_10(std::io::stdin().lock(), None, None, &mut ___v_1);
            comments[..___v_1.len()].copy_from_slice(&___v_1);
            ___res
        } == EOF
        {
            break;
        }
        let new_directive: *mut RoutingDirective = Box::leak(Box::new(RoutingDirective {
            time_stamp: <u32 as Default>::default(),
            luggage_id: std::array::from_fn(|_| <i8 as Default>::default()),
            flight_id: std::array::from_fn(|_| <i8 as Default>::default()),
            departure: std::array::from_fn(|_| <i8 as Default>::default()),
            arrival: std::array::from_fn(|_| <i8 as Default>::default()),
            comments: std::array::from_fn(|_| <i8 as Default>::default()),
            next_directive: std::ptr::null_mut::<RoutingDirective>(),
        })) as *mut RoutingDirective;
        (*new_directive).time_stamp = time_stamp;
        crate::c_lib::strcpy(
            bytemuck::cast_slice_mut::<_, u8>(&mut (*new_directive).luggage_id),
            bytemuck::cast_slice::<_, u8>(&luggage_id),
        );
        crate::c_lib::strcpy(
            bytemuck::cast_slice_mut::<_, u8>(&mut (*new_directive).flight_id),
            bytemuck::cast_slice::<_, u8>(&flight_id),
        );
        crate::c_lib::strcpy(
            bytemuck::cast_slice_mut::<_, u8>(&mut (*new_directive).departure),
            bytemuck::cast_slice::<_, u8>(&departure),
        );
        crate::c_lib::strcpy(
            bytemuck::cast_slice_mut::<_, u8>(&mut (*new_directive).arrival),
            bytemuck::cast_slice::<_, u8>(&arrival),
        );
        crate::c_lib::strcpy(
            bytemuck::cast_slice_mut::<_, u8>(&mut (*new_directive).comments),
            bytemuck::cast_slice::<_, u8>(&comments),
        );
        (*new_directive).next_directive = std::ptr::null_mut();
        addRoutingDirectiveToList(&raw mut directive_list_head, new_directive);
    }
    printMatchingDirectives(
        directive_list_head.next_directive as *mut RoutingDirective,
        if (&argv[1..])[0].is_null() {
            &[]
        } else {
            std::slice::from_raw_parts((&argv[1..])[0], 1_000_000)
        },
        if (&argv[2..])[0].is_null() {
            &[]
        } else {
            std::slice::from_raw_parts((&argv[2..])[0], 1_000_000)
        },
        if (&argv[3..])[0].is_null() {
            &[]
        } else {
            std::slice::from_raw_parts((&argv[3..])[0], 1_000_000)
        },
        if (&argv[4..])[0].is_null() {
            &[]
        } else {
            std::slice::from_raw_parts((&argv[4..])[0], 1_000_000)
        },
    );
    std::process::exit(0);
}
pub fn main() {
    let mut args: Vec<*mut i8> = Vec::new();
    for arg in ::std::env::args() {
        args.push(
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_raw(),
        );
    }
    args.push(::core::ptr::null_mut());
    unsafe { ::std::process::exit(main_0((args.len() - 1) as i32, &args)) }
}
