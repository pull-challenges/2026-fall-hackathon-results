// SPDX-License-Identifier: MIT
// Translation of Box3D from C to Rust

pub mod platform;
pub mod core;
pub mod arena_allocator;
pub mod math_functions;
pub mod types;

// Re-export commonly used items
pub use platform::*;
pub use core::*;

// Core constants
pub const B3_ALIGNMENT: usize = 32;
pub const B3_ARENA_ALIGNMENT: i32 = 16;
pub const B3_SECRET_COOKIE: i32 = 1152023;

// Math constants
pub const B3_PI: f32 = 3.14159265359f32;
pub const B3_MAX_MANIFOLD_POINTS: i32 = 4;
pub const B3_MAX_WORKERS: i32 = 32;
pub const B3_MAX_TASKS: i32 = 256;
pub const B3_GRAPH_COLOR_COUNT: i32 = 24;
pub const B3_MAX_WORLDS: i32 = 128;
pub const B3_MAX_ROTATION: f32 = 0.25f32 * B3_PI;
pub const B3_MAX_STACK_ENTRIES: i32 = 32;

// Validation constants
pub fn b3_huge() -> f32 {
    100000.0f32 * core::b3_get_length_units_per_meter()
}

pub const B3_LINEAR_SLOP_BASE: f32 = 0.005f32;
pub const B3_MIN_CAPSULE_LENGTH_BASE: f32 = B3_LINEAR_SLOP_BASE;
pub const B3_MIN_FRICTION_WEIGHT: f32 = 1e-10f32;
pub const B3_OVERLAP_SLOP_BASE: f32 = 0.1f32 * B3_LINEAR_SLOP_BASE;
pub const B3_SPECULATIVE_DISTANCE_BASE: f32 = 4.0f32 * B3_LINEAR_SLOP_BASE;
pub const B3_MESH_REST_OFFSET_BASE: f32 = 1.0f32 * B3_LINEAR_SLOP_BASE;
pub const B3_CONTACT_RECYCLE_DISTANCE_BASE: f32 = 10.0f32 * B3_LINEAR_SLOP_BASE;
pub const B3_CONTACT_RECYCLE_ANGULAR_DISTANCE: f32 = 0.99240388f32;
pub const B3_MAX_AABB_MARGIN_BASE: f32 = 0.05f32;
pub const B3_AABB_MARGIN_FRACTION: f32 = 0.125f32;
pub const B3_TIME_TO_SLEEP: f32 = 0.5f32;
pub const B3_MAX_RESTITUTION_ITERATIONS: i32 = 63;
pub const B3_MAX_MANIFOLDS: i32 = 8;
pub const B3_GYROSCOPIC_ITERATIONS: i32 = 1;
pub const B3_MAX_HULL_VERTICES: i32 = 128;
pub const B3_MAX_HULL_FACES: i32 = 128;
pub const B3_MAX_HULL_EDGES: i32 = 128;
pub const B3_PARALLEL_EDGE_TOL: f32 = 0.005f32;
pub const B3_MAX_SHAPE_CAST_POINTS: i32 = B3_MAX_HULL_VERTICES;
pub const B3_SHAPE_POWER: i32 = 22;
pub const B3_CHILD_POWER: i32 = 64 - 2 * B3_SHAPE_POWER;
pub const B3_MAX_SHAPES: i32 = 1 << B3_SHAPE_POWER;
pub const B3_MAX_CHILD_SHAPES: i32 = 1 << B3_CHILD_POWER;
