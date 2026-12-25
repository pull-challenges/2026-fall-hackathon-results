//! Shared declarations for `driver_core` — slice `shared_4`.
//! THE single definition of each item it owns. A type declared in
//! another slice's headers belongs to that slice: import it from
//! that slice (`use crate::<slice>::<Name>;`, as the type map
//! lists it) and never re-declare it — two declarations are two
//! incompatible Rust types whose values cannot be passed between
//! modules. There is no crate-wide glob.
