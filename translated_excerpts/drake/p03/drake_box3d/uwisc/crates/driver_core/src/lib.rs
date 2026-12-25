#![forbid(unsafe_code)]
//! Safe core for C target(s): `driver`.
//! forclift: split by owner (previously a bindgen import/export skeleton) — do not edit; the pipeline owns this file and regenerates it
//! Module INDEX only — fill each generated translation-unit file, not this
//! index or a sibling. The `pub use` lines below re-export this crate's SHARED
//! TYPES for dependent crates (`<crate>::Type`), and nothing else. Inside this
//! crate, import each item from the shard file that defines it —
//! `use crate::shared_2::Type;`, `use crate::f_<source>_c_a::function;` —
//! there is no crate-wide glob.
//!
//! `forbid`, not `deny`: the compiler REFUSES a local `#[allow(unsafe_code)]`
//! here, so there is no override to justify. A platform operation goes through
//! an operator-admitted reviewed-support capability (errno, owned malloc bytes,
//! a `scoped_call` FFI wrapper crate); raw ABI work stays in CAPI. `deny` was a
//! migration setting for the period before that route existed.

pub mod shared;
pub mod f_arena_allocator_c_all;
pub mod f_core_c_all;
pub mod f_math_functions_c_a;
pub mod f_math_functions_c_b;
pub mod f_math_functions_c_c;
pub mod f_types_c_all;
pub mod f_math_functions_c_all;

#[allow(unused_imports)]
pub use shared::*;
pub mod shared_1;
#[allow(unused_imports)]
pub use shared_1::*;
pub mod shared_2;
#[allow(unused_imports)]
pub use shared_2::*;
pub mod shared_3;
#[allow(unused_imports)]
pub use shared_3::*;
pub mod shared_4;
#[allow(unused_imports)]
pub use shared_4::*;
pub mod shared_5;
#[allow(unused_imports)]
pub use shared_5::*;
