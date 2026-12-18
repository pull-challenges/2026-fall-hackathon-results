// SPDX-License-Identifier: MIT
// Math validation functions

/// Minimal math functions - can be extended as needed
pub fn b3_is_valid_float(x: f32) -> bool {
    !x.is_nan() && !x.is_infinite()
}
