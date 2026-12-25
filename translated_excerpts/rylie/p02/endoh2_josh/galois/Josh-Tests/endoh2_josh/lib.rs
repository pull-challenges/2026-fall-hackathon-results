#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![feature(register_tool)]
#![register_tool(c2rust)]

pub mod internal {
    pub const h: ::core::ffi::c_int = 24 as ::core::ffi::c_int;

    pub const w: ::core::ffi::c_int = 80 as ::core::ffi::c_int;
}
pub mod stdlib {
    pub type __pid_t = ::core::ffi::c_int;
}
pub mod src {
    pub mod prog;
} // mod src
