// SPDX-FileCopyrightText: 2025 Erin Catto
// SPDX-License-Identifier: MIT

#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_int, c_void};
use std::ptr;
use crate::core::b3GetLengthUnitsPerMeter;

// ============================================================================
// CONSTANTS
// ============================================================================

pub const B3_ARENA_ALIGNMENT: usize = 16;
pub const B3_MAX_STACK_ENTRIES: usize = 32;

// Re-export atomic types from core
pub use crate::core::{b3AtomicInt, b3AtomicU32, b3AtomicI64};

// MATH TYPES
// ============================================================================

/// A 2D vector.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Vec2 {
    pub x: f32,
    pub y: f32,
}

/// A 3D vector.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Cosine and sine pair. Uses custom implementation for cross-platform determinism.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3CosSin {
    pub cosine: f32,
    pub sine: f32,
}

/// A quaternion. Represents rotation as a vector-scalar pair.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Quat {
    pub v: b3Vec3,
    pub s: f32,
}

/// A rigid transform with float precision translation and rotation.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Transform {
    pub p: b3Vec3,
    pub q: b3Quat,
}

/// A 3x3 matrix stored in column-major order (cx, cy, cz are columns).
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Matrix3 {
    pub cx: b3Vec3,
    pub cy: b3Vec3,
    pub cz: b3Vec3,
}

/// Axis-aligned bounding box.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3AABB {
    pub lowerBound: b3Vec3,
    pub upperBound: b3Vec3,
}

/// A plane represented by a unit normal vector and an offset.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Plane {
    pub normal: b3Vec3,
    pub offset: f32,
}

/// Triangle feature classification for closest point queries.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum b3TriangleFeature {
    b3_featureNone = 0,
    b3_featureTriangleFace = 1,
    b3_featureHullFace = 2,
    /// v1-v2
    b3_featureEdge1 = 3,
    /// v2-v3
    b3_featureEdge2 = 4,
    /// v3-v1
    b3_featureEdge3 = 5,
    b3_featureVertex1 = 6,
    b3_featureVertex2 = 7,
    b3_featureVertex3 = 8,
}

/// Result of closest point on triangle query.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3TrianglePoint {
    pub point: b3Vec3,
    pub feature: b3TriangleFeature,
}

/// Input for a ray cast query.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3RayCastInput {
    /// Start point of the ray cast.
    pub origin: b3Vec3,
    /// Translation of the ray cast. end = origin + translation.
    pub translation: b3Vec3,
    /// The maximum fraction of the translation to consider, typically 1
    pub maxFraction: f32,
}

/// Result of closest point queries between line segments or lines.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3SegmentDistanceResult {
    pub point1: b3Vec3,
    pub fraction1: f32,
    pub point2: b3Vec3,
    pub fraction2: f32,
}

/// A world position. In double precision mode (BOX3D_DOUBLE_PRECISION), this uses
/// double precision for far-field accuracy. In single precision mode, it's identical to b3Vec3.
#[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Pos {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
pub type b3Pos = b3Vec3;

/// A world transform with double precision translation and float quaternion rotation.
/// In single precision mode, this is identical to b3Transform.
#[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3WorldTransform {
    pub p: b3Pos,
    pub q: b3Quat,
}

#[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
pub type b3WorldTransform = b3Transform;

// ============================================================================
// MATH CONSTANTS
// ============================================================================

pub const B3_PI: f32 = 3.14159265359;
pub const B3_DEG_TO_RAD: f32 = 0.01745329251;
pub const B3_RAD_TO_DEG: f32 = 57.2957795131;
pub const B3_MIN_SCALE: f32 = 0.01;

pub const b3Vec3_zero: b3Vec3 = b3Vec3 { x: 0.0, y: 0.0, z: 0.0 };
pub const b3Vec3_one: b3Vec3 = b3Vec3 { x: 1.0, y: 1.0, z: 1.0 };
pub const b3Vec3_axisX: b3Vec3 = b3Vec3 { x: 1.0, y: 0.0, z: 0.0 };
pub const b3Vec3_axisY: b3Vec3 = b3Vec3 { x: 0.0, y: 1.0, z: 0.0 };
pub const b3Vec3_axisZ: b3Vec3 = b3Vec3 { x: 0.0, y: 0.0, z: 1.0 };

pub const b3Quat_identity: b3Quat = b3Quat {
    v: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
    s: 1.0,
};

pub const b3Transform_identity: b3Transform = b3Transform {
    p: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
    q: b3Quat {
        v: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        s: 1.0,
    },
};

pub const b3Mat3_zero: b3Matrix3 = b3Matrix3 {
    cx: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
    cy: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
    cz: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
};

pub const b3Mat3_identity: b3Matrix3 = b3Matrix3 {
    cx: b3Vec3 { x: 1.0, y: 0.0, z: 0.0 },
    cy: b3Vec3 { x: 0.0, y: 1.0, z: 0.0 },
    cz: b3Vec3 { x: 0.0, y: 0.0, z: 1.0 },
};

#[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
pub const b3Pos_zero: b3Pos = b3Pos { x: 0.0, y: 0.0, z: 0.0 };

#[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
pub const b3Pos_zero: b3Vec3 = b3Vec3 { x: 0.0, y: 0.0, z: 0.0 };

#[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
pub const b3WorldTransform_identity: b3WorldTransform = b3WorldTransform {
    p: b3Pos { x: 0.0, y: 0.0, z: 0.0 },
    q: b3Quat {
        v: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        s: 1.0,
    },
};

#[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
pub const b3WorldTransform_identity: b3Transform = b3Transform {
    p: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
    q: b3Quat {
        v: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        s: 1.0,
    },
};

// ============================================================================
// INTEGER AND FLOAT OPERATIONS
// ============================================================================

/// Return the minimum of two integers.
#[inline]
pub fn b3MinInt(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

/// Return the maximum of two integers.
#[inline]
pub fn b3MaxInt(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

/// Return an integer clamped between a lower and upper bound.
#[inline]
pub fn b3ClampInt(a: i32, lower: i32, upper: i32) -> i32 {
    if a < lower { lower } else if a > upper { upper } else { a }
}

/// Return the absolute value of a float.
#[inline]
pub fn b3AbsFloat(a: f32) -> f32 {
    if a < 0.0 { -a } else { a }
}

/// Return the minimum of two floats.
#[inline]
pub fn b3MinFloat(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// Return the maximum of two floats.
#[inline]
pub fn b3MaxFloat(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// Return a float clamped between a lower and upper bound.
#[inline]
pub fn b3ClampFloat(a: f32, lower: f32, upper: f32) -> f32 {
    if a < lower { lower } else if a > upper { upper } else { a }
}

/// Interpolate a scalar.
#[inline]
pub fn b3LerpFloat(a: f32, b: f32, alpha: f32) -> f32 {
    (1.0 - alpha) * a + alpha * b
}

/// Compute an approximate arctangent in the range [-pi, pi].
/// Hand-coded for cross-platform determinism. Accurate to around 0.0023 degrees.
#[inline]
pub fn b3Atan2(y: f32, x: f32) -> f32 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }

    let ax = b3AbsFloat(x);
    let ay = b3AbsFloat(y);
    let mx = b3MaxFloat(ay, ax);
    let mn = b3MinFloat(ay, ax);
    let a = mn / mx;

    // Minimax polynomial approximation to atan(a) on [0,1]
    let s = a * a;
    let c = s * a;
    let q = s * s;
    let r = 0.024840285 * q + 0.18681418;
    let t = -0.094097948 * q - 0.33213072;
    let r = r * s + t;
    let r = r * c + a;

    // Map to full circle
    let r = if ay > ax { 1.57079637 - r } else { r };
    let r = if x < 0.0 { 3.14159274 - r } else { r };
    let r = if y < 0.0 { -r } else { r };

    r
}

/// Convert any angle into the range [-pi, pi].
#[inline]
pub fn b3UnwindAngle(radians: f32) -> f32 {
    // Use Rust's rem_euclid for deterministic remainder
    let remainder = radians % (2.0 * B3_PI);
    if remainder > B3_PI {
        remainder - 2.0 * B3_PI
    } else if remainder < -B3_PI {
        remainder + 2.0 * B3_PI
    } else {
        remainder
    }
}

/// Compute the cosine and sine of an angle in radians.
/// Implemented for cross-platform determinism using Bhaskara's approximation.
#[inline]
pub fn b3ComputeCosSin(radians: f32) -> b3CosSin {
    let x = b3UnwindAngle(radians);
    let pi2 = B3_PI * B3_PI;

    // Cosine needs angle in [-pi/2, pi/2]
    let c = if x < -0.5 * B3_PI {
        let y = x + B3_PI;
        let y2 = y * y;
        -(pi2 - 4.0 * y2) / (pi2 + y2)
    } else if x > 0.5 * B3_PI {
        let y = x - B3_PI;
        let y2 = y * y;
        -(pi2 - 4.0 * y2) / (pi2 + y2)
    } else {
        let y2 = x * x;
        (pi2 - 4.0 * y2) / (pi2 + y2)
    };

    // Sine needs angle in [0, pi]
    let s = if x < 0.0 {
        let y = x + B3_PI;
        -16.0 * y * (B3_PI - y) / (5.0 * pi2 - 4.0 * y * (B3_PI - y))
    } else {
        16.0 * x * (B3_PI - x) / (5.0 * pi2 - 4.0 * x * (B3_PI - x))
    };

    let mag = (s * s + c * c).sqrt();
    let invMag = if mag > 0.0 { 1.0 / mag } else { 0.0 };
    b3CosSin {
        cosine: c * invMag,
        sine: s * invMag,
    }
}

// ============================================================================
// VECTOR2 OPERATIONS
// ============================================================================

/// Minimum of two Vec2.
#[inline]
pub fn b3MinVec2(a: b3Vec2, b: b3Vec2) -> b3Vec2 {
    b3Vec2 {
        x: b3MinFloat(a.x, b.x),
        y: b3MinFloat(a.y, b.y),
    }
}

/// Maximum of two Vec2.
#[inline]
pub fn b3MaxVec2(a: b3Vec2, b: b3Vec2) -> b3Vec2 {
    b3Vec2 {
        x: b3MaxFloat(a.x, b.x),
        y: b3MaxFloat(a.y, b.y),
    }
}

/// Dot product of two 2D vectors.
#[inline]
pub fn b3Dot2(a: b3Vec2, b: b3Vec2) -> f32 {
    a.x * b.x + a.y * b.y
}

/// Length of a 2D vector.
#[inline]
pub fn b3Length2(v: b3Vec2) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

/// Squared length of a 2D vector.
#[inline]
pub fn b3LengthSquared2(v: b3Vec2) -> f32 {
    v.x * v.x + v.y * v.y
}

// ============================================================================
// VECTOR3 OPERATIONS
// ============================================================================

/// Vector addition.
#[inline]
pub fn b3Add(a: b3Vec3, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

/// Vector subtraction.
#[inline]
pub fn b3Sub(a: b3Vec3, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

/// Vector component-wise multiplication.
#[inline]
pub fn b3Mul(a: b3Vec3, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: a.x * b.x,
        y: a.y * b.y,
        z: a.z * b.z,
    }
}

/// Vector negation.
#[inline]
pub fn b3Neg(a: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: -a.x,
        y: -a.y,
        z: -a.z,
    }
}

/// Vector dot product.
#[inline]
pub fn b3Dot(a: b3Vec3, b: b3Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// Vector length.
#[inline]
pub fn b3Length(v: b3Vec3) -> f32 {
    b3Dot(v, v).sqrt()
}

/// Vector length squared.
#[inline]
pub fn b3LengthSquared(a: b3Vec3) -> f32 {
    a.x * a.x + a.y * a.y + a.z * a.z
}

/// Distance between two points.
#[inline]
pub fn b3Distance(a: b3Vec3, b: b3Vec3) -> f32 {
    let dv = b3Vec3 {
        x: b.x - a.x,
        y: b.y - a.y,
        z: b.z - a.z,
    };
    b3Length(dv)
}

/// Squared distance between two points.
#[inline]
pub fn b3DistanceSquared(a: b3Vec3, b: b3Vec3) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let dz = b.z - a.z;
    dx * dx + dy * dy + dz * dz
}

/// Normalize a vector. Returns a zero vector if the input vector is very small.
#[inline]
pub fn b3Normalize(a: b3Vec3) -> b3Vec3 {
    let lengthSquared = a.x * a.x + a.y * a.y + a.z * a.z;
    if lengthSquared > 1000.0 * f32::MIN {
        let s = 1.0 / lengthSquared.sqrt();
        b3Vec3 {
            x: s * a.x,
            y: s * a.y,
            z: s * a.z,
        }
    } else {
        b3Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    }
}

/// Normalize a vector and return the length. Returns a zero vector if the input is very small.
#[inline]
pub fn b3GetLengthAndNormalize(length: &mut f32, a: b3Vec3) -> b3Vec3 {
    let lengthSquared = a.x * a.x + a.y * a.y + a.z * a.z;
    if lengthSquared > 1000.0 * f32::MIN {
        *length = lengthSquared.sqrt();
        let s = 1.0 / *length;
        b3Vec3 {
            x: s * a.x,
            y: s * a.y,
            z: s * a.z,
        }
    } else {
        *length = 0.0;
        b3Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    }
}

/// Get a unit vector that is perpendicular to the supplied vector.
#[inline]
pub fn b3Perp(a: b3Vec3) -> b3Vec3 {
    let p = if a.x < -0.5 || 0.5 < a.x {
        b3Vec3 {
            x: a.y,
            y: -a.x,
            z: 0.0,
        }
    } else {
        b3Vec3 {
            x: 0.0,
            y: a.z,
            z: -a.y,
        }
    };

    b3Normalize(p)
}

/// Is a vector normalized? In other words, does it have unit length?
#[inline]
pub fn b3IsNormalized(a: b3Vec3) -> bool {
    let aa = b3Dot(a, a);
    b3AbsFloat(1.0 - aa) < 100.0 * f32::EPSILON
}

/// a + s * b
#[inline]
pub fn b3MulAdd(a: b3Vec3, s: f32, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: a.x + s * b.x,
        y: a.y + s * b.y,
        z: a.z + s * b.z,
    }
}

/// a - s * b
#[inline]
pub fn b3MulSub(a: b3Vec3, s: f32, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: a.x - s * b.x,
        y: a.y - s * b.y,
        z: a.z - s * b.z,
    }
}

/// s * a
#[inline]
pub fn b3MulSV(s: f32, a: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: s * a.x,
        y: s * a.y,
        z: s * a.z,
    }
}

/// Cross product of two vectors.
#[inline]
pub fn b3Cross(a: b3Vec3, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

/// Linearly interpolate between two vectors.
#[inline]
pub fn b3Lerp(a: b3Vec3, b: b3Vec3, alpha: f32) -> b3Vec3 {
    b3Vec3 {
        x: (1.0 - alpha) * a.x + alpha * b.x,
        y: (1.0 - alpha) * a.y + alpha * b.y,
        z: (1.0 - alpha) * a.z + alpha * b.z,
    }
}

/// Blend two vectors: s * a + t * b
#[inline]
pub fn b3Blend2(s: f32, a: b3Vec3, t: f32, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: s * a.x + t * b.x,
        y: s * a.y + t * b.y,
        z: s * a.z + t * b.z,
    }
}

/// Component-wise absolute value.
#[inline]
pub fn b3Abs(a: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: b3AbsFloat(a.x),
        y: b3AbsFloat(a.y),
        z: b3AbsFloat(a.z),
    }
}

/// Component-wise -1 or 1 (1 if zero).
#[inline]
pub fn b3Sign(a: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: if a.x >= 0.0 { 1.0 } else { -1.0 },
        y: if a.y >= 0.0 { 1.0 } else { -1.0 },
        z: if a.z >= 0.0 { 1.0 } else { -1.0 },
    }
}

/// Component-wise minimum value.
#[inline]
pub fn b3Min(a: b3Vec3, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: b3MinFloat(a.x, b.x),
        y: b3MinFloat(a.y, b.y),
        z: b3MinFloat(a.z, b.z),
    }
}

/// Component-wise maximum value.
#[inline]
pub fn b3Max(a: b3Vec3, b: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: b3MaxFloat(a.x, b.x),
        y: b3MaxFloat(a.y, b.y),
        z: b3MaxFloat(a.z, b.z),
    }
}

/// Component-wise clamped value.
#[inline]
pub fn b3Clamp(a: b3Vec3, lower: b3Vec3, upper: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: b3ClampFloat(a.x, lower.x, upper.x),
        y: b3ClampFloat(a.y, lower.y, upper.y),
        z: b3ClampFloat(a.z, lower.z, upper.z),
    }
}

/// Create a safe scaling value for scaling collision. This allows negative scale,
/// but keeps scale sufficiently far from zero.
#[inline]
pub fn b3SafeScale(a: b3Vec3) -> b3Vec3 {
    let absScale = b3Abs(a);
    let minScale = b3Vec3 {
        x: B3_MIN_SCALE,
        y: B3_MIN_SCALE,
        z: B3_MIN_SCALE,
    };
    b3Mul(b3Sign(a), b3Max(absScale, minScale))
}

// ============================================================================
// QUATERNION OPERATIONS
// ============================================================================

/// Does the supplied quaternion have unit length?
#[inline]
pub fn b3IsNormalizedQuat(q: b3Quat) -> bool {
    let qq = q.v.x * q.v.x + q.v.y * q.v.y + q.v.z * q.v.z + q.s * q.s;
    1.0 - 20.0 * f32::EPSILON < qq && qq < 1.0 + 20.0 * f32::EPSILON
}

/// Rotate a vector.
#[inline]
pub fn b3RotateVector(q: b3Quat, v: b3Vec3) -> b3Vec3 {
    // v + 2 * cross(q.v, cross(q.v, v) + q.s * v)
    let t1 = b3Cross(q.v, v);
    let t2 = b3MulAdd(t1, q.s, v);
    let t3 = b3Cross(q.v, t2);
    b3MulAdd(v, 2.0, t3)
}

/// Inverse rotate a vector.
#[inline]
pub fn b3InvRotateVector(q: b3Quat, v: b3Vec3) -> b3Vec3 {
    // v + 2 * cross(q.v, cross(q.v, v) - q.s * v)
    let t1 = b3Cross(q.v, v);
    let t2 = b3MulSub(t1, q.s, v);
    let t3 = b3Cross(q.v, t2);
    b3MulAdd(v, 2.0, t3)
}

/// Compute dot product of two quaternions. Useful for polarity tests.
#[inline]
pub fn b3DotQuat(a: b3Quat, b: b3Quat) -> f32 {
    a.v.x * b.v.x + a.v.y * b.v.y + a.v.z * b.v.z + a.s * b.s
}

/// Multiply two quaternions.
#[inline]
pub fn b3MulQuat(q1: b3Quat, q2: b3Quat) -> b3Quat {
    let t1 = b3Cross(q1.v, q2.v);
    let t2 = b3MulAdd(t1, q1.s, q2.v);
    let t3 = b3MulAdd(t2, q2.s, q1.v);
    b3Quat {
        v: t3,
        s: q1.s * q2.s - b3Dot(q1.v, q2.v),
    }
}

/// Compute a relative quaternion. inv(q1) * q2
#[inline]
pub fn b3InvMulQuat(q1: b3Quat, q2: b3Quat) -> b3Quat {
    let t1 = b3Cross(q2.v, q1.v);
    let t2 = b3MulAdd(t1, q1.s, q2.v);
    let t3 = b3MulSub(t2, q2.s, q1.v);
    b3Quat {
        v: t3,
        s: q1.s * q2.s + b3Dot(q1.v, q2.v),
    }
}

/// Quaternion conjugate (cheap inverse).
#[inline]
pub fn b3Conjugate(q: b3Quat) -> b3Quat {
    b3Quat {
        v: b3Vec3 {
            x: -q.v.x,
            y: -q.v.y,
            z: -q.v.z,
        },
        s: q.s,
    }
}

/// Component-wise quaternion negation.
#[inline]
pub fn b3NegateQuat(q: b3Quat) -> b3Quat {
    b3Quat {
        v: b3Vec3 {
            x: -q.v.x,
            y: -q.v.y,
            z: -q.v.z,
        },
        s: -q.s,
    }
}

/// Normalize a quaternion.
#[inline]
pub fn b3NormalizeQuat(q: b3Quat) -> b3Quat {
    let lengthSq = b3DotQuat(q, q);
    if lengthSq > 1000.0 * f32::MIN {
        let s = 1.0 / lengthSq.sqrt();
        b3Quat {
            v: b3Vec3 {
                x: s * q.v.x,
                y: s * q.v.y,
                z: s * q.v.z,
            },
            s: s * q.s,
        }
    } else {
        b3Quat_identity
    }
}


/// Make a quaternion that is equivalent to rotating around an axis by a specified angle.
#[inline]
pub fn b3MakeQuatFromAxisAngle(axis: b3Vec3, radians: f32) -> b3Quat {
    let cs = b3ComputeCosSin(0.5 * radians);
    b3Quat {
        v: b3Vec3 {
            x: cs.sine * axis.x,
            y: cs.sine * axis.y,
            z: cs.sine * axis.z,
        },
        s: cs.cosine,
    }
}

/// Get the axis and angle from a quaternion. Assumes the quaternion is normalized.
#[inline]
pub fn b3GetAxisAngle(radians: &mut f32, q: b3Quat) -> b3Vec3 {
    let length = (q.v.x * q.v.x + q.v.y * q.v.y + q.v.z * q.v.z).sqrt();
    *radians = 2.0 * b3Atan2(length, q.s);
    if length > 0.0 {
        let invLength = 1.0 / length;
        b3Vec3 {
            x: invLength * q.v.x,
            y: invLength * q.v.y,
            z: invLength * q.v.z,
        }
    } else {
        b3Vec3_zero
    }
}

/// Get the angle for a quaternion in radians.
#[inline]
pub fn b3GetQuatAngle(q: b3Quat) -> f32 {
    let length = (q.v.x * q.v.x + q.v.y * q.v.y + q.v.z * q.v.z).sqrt();
    2.0 * b3Atan2(length, q.s)
}

/// Twist angle around the z-axis, used for twist limit and revolute angle limit.
#[inline]
pub fn b3GetTwistAngle(q: b3Quat) -> f32 {
    let twist = if q.s < 0.0 {
        b3Atan2(-q.v.z, -q.s)
    } else {
        b3Atan2(q.v.z, q.s)
    };
    twist * 2.0
}

/// Swing angle used for cone limit.
#[inline]
pub fn b3GetSwingAngle(q: b3Quat) -> f32 {
    let x = (q.v.z * q.v.z + q.s * q.s).sqrt();
    let y = (q.v.x * q.v.x + q.v.y * q.v.y).sqrt();
    2.0 * b3Atan2(y, x)
}

/// Linearly interpolate and normalize between two quaternions.
#[inline]
pub fn b3NLerp(q1: b3Quat, q2: b3Quat, alpha: f32) -> b3Quat {
    let mut q1 = q1;
    if b3DotQuat(q1, q2) < 0.0 {
        q1 = b3NegateQuat(q1);
    }

    let q = b3Quat {
        v: b3Lerp(q1.v, q2.v, alpha),
        s: (1.0 - alpha) * q1.s + alpha * q2.s,
    };

    b3NormalizeQuat(q)
}

// ============================================================================
// MATRIX OPERATIONS
// ============================================================================

/// Compute the determinant of a 3-by-3 matrix.
#[inline]
pub fn b3Det(m: b3Matrix3) -> f32 {
    b3Dot(m.cx, b3Cross(m.cy, m.cz))
}

/// Multiply a matrix times a column vector.
#[inline]
pub fn b3MulMV(m: b3Matrix3, a: b3Vec3) -> b3Vec3 {
    b3Vec3 {
        x: m.cx.x * a.x + m.cy.x * a.y + m.cz.x * a.z,
        y: m.cx.y * a.x + m.cy.y * a.y + m.cz.y * a.z,
        z: m.cx.z * a.x + m.cy.z * a.y + m.cz.z * a.z,
    }
}

/// Negate a matrix.
#[inline]
pub fn b3NegateMat3(a: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Vec3 {
            x: -a.cx.x,
            y: -a.cx.y,
            z: -a.cx.z,
        },
        cy: b3Vec3 {
            x: -a.cy.x,
            y: -a.cy.y,
            z: -a.cy.z,
        },
        cz: b3Vec3 {
            x: -a.cz.x,
            y: -a.cz.y,
            z: -a.cz.z,
        },
    }
}

/// Matrix addition: a + b
#[inline]
pub fn b3AddMM(a: b3Matrix3, b: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Vec3 {
            x: a.cx.x + b.cx.x,
            y: a.cx.y + b.cx.y,
            z: a.cx.z + b.cx.z,
        },
        cy: b3Vec3 {
            x: a.cy.x + b.cy.x,
            y: a.cy.y + b.cy.y,
            z: a.cy.z + b.cy.z,
        },
        cz: b3Vec3 {
            x: a.cz.x + b.cz.x,
            y: a.cz.y + b.cz.y,
            z: a.cz.z + b.cz.z,
        },
    }
}

/// Matrix subtraction: a - b
#[inline]
pub fn b3SubMM(a: b3Matrix3, b: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Vec3 {
            x: a.cx.x - b.cx.x,
            y: a.cx.y - b.cx.y,
            z: a.cx.z - b.cx.z,
        },
        cy: b3Vec3 {
            x: a.cy.x - b.cy.x,
            y: a.cy.y - b.cy.y,
            z: a.cy.z - b.cy.z,
        },
        cz: b3Vec3 {
            x: a.cz.x - b.cz.x,
            y: a.cz.y - b.cz.y,
            z: a.cz.z - b.cz.z,
        },
    }
}

/// Multiply a matrix by a scalar, component-wise.
#[inline]
pub fn b3MulSM(s: f32, a: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Vec3 {
            x: s * a.cx.x,
            y: s * a.cx.y,
            z: s * a.cx.z,
        },
        cy: b3Vec3 {
            x: s * a.cy.x,
            y: s * a.cy.y,
            z: s * a.cy.z,
        },
        cz: b3Vec3 {
            x: s * a.cz.x,
            y: s * a.cz.y,
            z: s * a.cz.z,
        },
    }
}

/// Matrix multiplication: a * b
#[inline]
pub fn b3MulMM(a: b3Matrix3, b: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3MulMV(a, b.cx),
        cy: b3MulMV(a, b.cy),
        cz: b3MulMV(a, b.cz),
    }
}

/// Matrix transpose.
#[inline]
pub fn b3Transpose(m: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Vec3 {
            x: m.cx.x,
            y: m.cy.x,
            z: m.cz.x,
        },
        cy: b3Vec3 {
            x: m.cx.y,
            y: m.cy.y,
            z: m.cz.y,
        },
        cz: b3Vec3 {
            x: m.cx.z,
            y: m.cy.z,
            z: m.cz.z,
        },
    }
}

/// General matrix inverse.
#[inline]
pub fn b3InvertMatrix(m: b3Matrix3) -> b3Matrix3 {
    let det = b3Det(m);
    if b3AbsFloat(det) > 1000.0 * f32::MIN {
        let invDet = 1.0 / det;
        let mut out = b3Matrix3 {
            cx: b3MulSV(invDet, b3Cross(m.cy, m.cz)),
            cy: b3MulSV(invDet, b3Cross(m.cz, m.cx)),
            cz: b3MulSV(invDet, b3Cross(m.cx, m.cy)),
        };
        out = b3Transpose(out);
        out
    } else {
        b3Mat3_zero
    }
}

/// Solve a matrix equation: inv(m) * a
#[inline]
pub fn b3Solve3(m: b3Matrix3, a: b3Vec3) -> b3Vec3 {
    let det = b3Det(m);
    if b3AbsFloat(det) > 1000.0 * f32::MIN {
        let invDet = 1.0 / det;
        let s = b3Matrix3 {
            cx: b3Cross(m.cy, m.cz),
            cy: b3Cross(m.cz, m.cx),
            cz: b3Cross(m.cx, m.cy),
        };

        b3Vec3 {
            x: invDet * b3Dot(s.cx, a),
            y: invDet * b3Dot(s.cy, a),
            z: invDet * b3Dot(s.cz, a),
        }
    } else {
        b3Vec3_zero
    }
}

/// Invert a matrix (transposed version).
#[inline]
pub fn b3InvertT(m: b3Matrix3) -> b3Matrix3 {
    let det = b3Det(m);
    if b3AbsFloat(det) > 1000.0 * f32::MIN {
        let invDet = 1.0 / det;
        b3Matrix3 {
            cx: b3MulSV(invDet, b3Cross(m.cy, m.cz)),
            cy: b3MulSV(invDet, b3Cross(m.cz, m.cx)),
            cz: b3MulSV(invDet, b3Cross(m.cx, m.cy)),
        }
    } else {
        b3Mat3_zero
    }
}

/// Get the component-wise absolute value of a matrix.
#[inline]
pub fn b3AbsMatrix3(m: b3Matrix3) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Abs(m.cx),
        cy: b3Abs(m.cy),
        cz: b3Abs(m.cz),
    }
}

/// Make a matrix from a quaternion. Useful if you need to rotate many vectors.
#[inline]
pub fn b3MakeMatrixFromQuat(q: b3Quat) -> b3Matrix3 {
    let xx = q.v.x * q.v.x;
    let yy = q.v.y * q.v.y;
    let zz = q.v.z * q.v.z;
    let xy = q.v.x * q.v.y;
    let xz = q.v.x * q.v.z;
    let xw = q.v.x * q.s;
    let yz = q.v.y * q.v.z;
    let yw = q.v.y * q.s;
    let zw = q.v.z * q.s;

    b3Matrix3 {
        cx: b3Vec3 {
            x: 1.0 - 2.0 * (yy + zz),
            y: 2.0 * (xy + zw),
            z: 2.0 * (xz - yw),
        },
        cy: b3Vec3 {
            x: 2.0 * (xy - zw),
            y: 1.0 - 2.0 * (xx + zz),
            z: 2.0 * (yz + xw),
        },
        cz: b3Vec3 {
            x: 2.0 * (xz + yw),
            y: 2.0 * (yz - xw),
            z: 1.0 - 2.0 * (xx + yy),
        },
    }
}

// ============================================================================
// TRANSFORM OPERATIONS
// ============================================================================

/// Multiply two transforms. If the result is applied to a point p local to frame B,
/// the transform would first convert p to a point local to frame A, then into a point
/// in the world frame. This is useful if frame B is a child of frame A.
#[inline]
pub fn b3MulTransforms(a: b3Transform, b: b3Transform) -> b3Transform {
    b3Transform {
        p: b3Add(b3RotateVector(a.q, b.p), a.p),
        q: b3MulQuat(a.q, b.q),
    }
}

/// Creates a transform that converts a local point in frame B to a local point in frame A.
/// This is useful for transforming points between the local spaces of two frames that are
/// in world space.
#[inline]
pub fn b3InvMulTransforms(a: b3Transform, b: b3Transform) -> b3Transform {
    b3Transform {
        p: b3InvRotateVector(a.q, b3Sub(b.p, a.p)),
        q: b3InvMulQuat(a.q, b.q),
    }
}

/// Get the inverse of a transform.
#[inline]
pub fn b3InvertTransform(t: b3Transform) -> b3Transform {
    b3Transform {
        p: b3InvRotateVector(t.q, b3Neg(t.p)),
        q: b3Conjugate(t.q),
    }
}

/// Transform a point.
#[inline]
pub fn b3TransformPoint(t: b3Transform, v: b3Vec3) -> b3Vec3 {
    let rv = b3RotateVector(t.q, v);
    b3Add(rv, t.p)
}

/// Inverse transform a point.
#[inline]
pub fn b3InvTransformPoint(t: b3Transform, v: b3Vec3) -> b3Vec3 {
    b3InvRotateVector(t.q, b3Sub(v, t.p))
}

// ============================================================================
// WORLD POSITION / PRECISION BOUNDARY OPERATIONS
// ============================================================================

/// Convert a vector to a world position.
#[inline]
pub fn b3ToPos(v: b3Vec3) -> b3Pos {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Pos {
            x: v.x as f64,
            y: v.y as f64,
            z: v.z as f64,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        v
    }
}

/// Lossy conversion of a world position to a float vector.
#[inline]
pub fn b3ToVec3(p: b3Pos) -> b3Vec3 {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Vec3 {
            x: p.x as f32,
            y: p.y as f32,
            z: p.z as f32,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        p
    }
}

/// Narrow a world coordinate to float, rounding toward negative infinity.
/// Use with b3RoundUpFloat to build a conservative float box that always contains the double bounds.
/// With large world mode off this is a plain conversion.
#[inline]
pub fn b3RoundDownFloat(x: f64) -> f32 {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        let f = x as f32;
        if (f as f64) > x {
            // Need to round down: use nextafter toward -infinity
            // In Rust, we can use bit manipulation for this
            let bits = f.to_bits();
            if f > 0.0 {
                f32::from_bits(bits - 1)
            } else if f < 0.0 {
                f32::from_bits(bits + 1)
            } else {
                f
            }
        } else {
            f
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        x as f32
    }
}

/// Narrow a world coordinate to float, rounding toward positive infinity.
#[inline]
pub fn b3RoundUpFloat(x: f64) -> f32 {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        let f = x as f32;
        if (f as f64) < x {
            // Need to round up: use nextafter toward +infinity
            let bits = f.to_bits();
            if f >= 0.0 {
                f32::from_bits(bits + 1)
            } else {
                f32::from_bits(bits - 1)
            }
        } else {
            f
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        x as f32
    }
}

/// a - b, demoted to float. The primary precision boundary operation.
#[inline]
pub fn b3SubPos(a: b3Pos, b: b3Pos) -> b3Vec3 {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Vec3 {
            x: (a.x - b.x) as f32,
            y: (a.y - b.y) as f32,
            z: (a.z - b.z) as f32,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3Sub(a, b)
    }
}

/// p + d
#[inline]
pub fn b3OffsetPos(p: b3Pos, d: b3Vec3) -> b3Pos {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Pos {
            x: p.x + d.x as f64,
            y: p.y + d.y as f64,
            z: p.z + d.z as f64,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3Add(p, d)
    }
}

/// World position interpolation for sweeps and sampling.
#[inline]
pub fn b3LerpPosition(a: b3Pos, b: b3Pos, t: f32) -> b3Pos {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Pos {
            x: (1.0 - t as f64) * a.x + (t as f64) * b.x,
            y: (1.0 - t as f64) * a.y + (t as f64) * b.y,
            z: (1.0 - t as f64) * a.z + (t as f64) * b.z,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3Lerp(a, b, t)
    }
}

/// Transform a local point to a world position. Rotation in float, translation in double.
#[inline]
pub fn b3TransformWorldPoint(t: b3WorldTransform, p: b3Vec3) -> b3Pos {
    let r = b3RotateVector(t.q, p);
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Pos {
            x: t.p.x + r.x as f64,
            y: t.p.y + r.y as f64,
            z: t.p.z + r.z as f64,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3Add(t.p, r)
    }
}

/// Transform a world position to a local point. One double subtraction, then float.
#[inline]
pub fn b3InvTransformWorldPoint(t: b3WorldTransform, p: b3Pos) -> b3Vec3 {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        let d = b3Vec3 {
            x: (p.x - t.p.x) as f32,
            y: (p.y - t.p.y) as f32,
            z: (p.z - t.p.z) as f32,
        };
        b3InvRotateVector(t.q, d)
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3InvTransformPoint(t, p)
    }
}

/// Compose a world transform with a local transform.
#[inline]
pub fn b3MulWorldTransforms(A: b3WorldTransform, B: b3Transform) -> b3WorldTransform {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        let r = b3RotateVector(A.q, B.p);
        b3WorldTransform {
            q: b3MulQuat(A.q, B.q),
            p: b3Pos {
                x: A.p.x + r.x as f64,
                y: A.p.y + r.y as f64,
                z: A.p.z + r.z as f64,
            },
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3MulTransforms(A, B)
    }
}

/// Relative transform of frame B in frame A. The narrow phase boundary.
#[inline]
pub fn b3InvMulWorldTransforms(A: b3WorldTransform, B: b3WorldTransform) -> b3Transform {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        let d = b3Vec3 {
            x: (B.p.x - A.p.x) as f32,
            y: (B.p.y - A.p.y) as f32,
            z: (B.p.z - A.p.z) as f32,
        };
        b3Transform {
            q: b3InvMulQuat(A.q, B.q),
            p: b3InvRotateVector(A.q, d),
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3InvMulTransforms(A, B)
    }
}

/// Shift a world transform into the frame of a base position.
#[inline]
pub fn b3ToRelativeTransform(t: b3WorldTransform, base: b3Pos) -> b3Transform {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3Transform {
            q: t.q,
            p: b3Vec3 {
                x: (t.p.x - base.x) as f32,
                y: (t.p.y - base.y) as f32,
                z: (t.p.z - base.z) as f32,
            },
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3Transform {
            q: t.q,
            p: b3Sub(t.p, b3ToVec3(base)),
        }
    }
}

/// Promote a float transform to a world transform. Lossless.
#[inline]
pub fn b3MakeWorldTransform(t: b3Transform) -> b3WorldTransform {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3WorldTransform {
            p: b3Pos {
                x: t.p.x as f64,
                y: t.p.y as f64,
                z: t.p.z as f64,
            },
            q: t.q,
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        t
    }
}

/// Translate a local AABB by a world position, rounding outward so the single precision box
/// encloses the double precision box. Far from the origin a plain conversion could clip a
/// shape out of its own box. In single precision mode the rounding is a no-op.
#[inline]
pub fn b3OffsetAABB(localBox: b3AABB, origin: b3Pos) -> b3AABB {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        b3AABB {
            lowerBound: b3Vec3 {
                x: b3RoundDownFloat(origin.x + localBox.lowerBound.x as f64),
                y: b3RoundDownFloat(origin.y + localBox.lowerBound.y as f64),
                z: b3RoundDownFloat(origin.z + localBox.lowerBound.z as f64),
            },
            upperBound: b3Vec3 {
                x: b3RoundUpFloat(origin.x + localBox.upperBound.x as f64),
                y: b3RoundUpFloat(origin.y + localBox.upperBound.y as f64),
                z: b3RoundUpFloat(origin.z + localBox.upperBound.z as f64),
            },
        }
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3AABB {
            lowerBound: b3Add(localBox.lowerBound, b3ToVec3(origin)),
            upperBound: b3Add(localBox.upperBound, b3ToVec3(origin)),
        }
    }
}

// ============================================================================
// AABB OPERATIONS
// ============================================================================

/// Get the AABB of a point cloud.
#[inline]
pub fn b3MakeAABB(points: &[b3Vec3], radius: f32) -> b3AABB {
    let mut a = b3AABB {
        lowerBound: points[0],
        upperBound: points[0],
    };

    for i in 1..points.len() {
        a.lowerBound = b3Min(a.lowerBound, points[i]);
        a.upperBound = b3Max(a.upperBound, points[i]);
    }

    let r = b3Vec3 {
        x: radius,
        y: radius,
        z: radius,
    };
    a.lowerBound = b3Sub(a.lowerBound, r);
    a.upperBound = b3Add(a.upperBound, r);

    a
}

/// Does a fully contain b?
#[inline]
pub fn b3AABB_Contains(a: b3AABB, b: b3AABB) -> bool {
    if a.lowerBound.x > b.lowerBound.x || b.upperBound.x > a.upperBound.x {
        return false;
    }
    if a.lowerBound.y > b.lowerBound.y || b.upperBound.y > a.upperBound.y {
        return false;
    }
    if a.lowerBound.z > b.lowerBound.z || b.upperBound.z > a.upperBound.z {
        return false;
    }
    true
}

/// Get the surface area of an axis-aligned bounding box.
#[inline]
pub fn b3AABB_Area(a: b3AABB) -> f32 {
    let delta = b3Sub(a.upperBound, a.lowerBound);
    2.0 * (delta.x * delta.y + delta.y * delta.z + delta.z * delta.x)
}

/// Get the center of an axis-aligned bounding box.
#[inline]
pub fn b3AABB_Center(a: b3AABB) -> b3Vec3 {
    b3MulSV(0.5, b3Add(a.upperBound, a.lowerBound))
}

/// Get the extents (half-widths) of an axis-aligned bounding box.
#[inline]
pub fn b3AABB_Extents(a: b3AABB) -> b3Vec3 {
    b3MulSV(0.5, b3Sub(a.upperBound, a.lowerBound))
}

/// Get the union of two axis-aligned bounding boxes.
#[inline]
pub fn b3AABB_Union(a: b3AABB, b: b3AABB) -> b3AABB {
    b3AABB {
        lowerBound: b3Min(a.lowerBound, b.lowerBound),
        upperBound: b3Max(a.upperBound, b.upperBound),
    }
}

/// Add uniform padding to an axis-aligned bounding box.
#[inline]
pub fn b3AABB_Inflate(a: b3AABB, extension: f32) -> b3AABB {
    let radius = b3Vec3 {
        x: extension,
        y: extension,
        z: extension,
    };

    b3AABB {
        lowerBound: b3Sub(a.lowerBound, radius),
        upperBound: b3Add(a.upperBound, radius),
    }
}

/// Do two axis-aligned boxes overlap?
#[inline]
pub fn b3AABB_Overlaps(a: b3AABB, b: b3AABB) -> bool {
    if a.upperBound.x < b.lowerBound.x || a.lowerBound.x > b.upperBound.x {
        return false;
    }
    if a.upperBound.y < b.lowerBound.y || a.lowerBound.y > b.upperBound.y {
        return false;
    }
    if a.upperBound.z < b.lowerBound.z || a.lowerBound.z > b.upperBound.z {
        return false;
    }
    true
}

/// Transform an axis-aligned bounding box. This can create a larger box
/// than if you recomputed the AABB of the original shape with the transform applied.
#[inline]
pub fn b3AABB_Transform(transform: b3Transform, a: b3AABB) -> b3AABB {
    let center = b3TransformPoint(transform, b3AABB_Center(a));
    let m = b3MakeMatrixFromQuat(transform.q);
    let extent = b3MulMV(b3AbsMatrix3(m), b3AABB_Extents(a));
    b3AABB {
        lowerBound: b3Sub(center, extent),
        upperBound: b3Add(center, extent),
    }
}

/// Get the closest point on an axis-aligned bounding box.
#[inline]
pub fn b3ClosestPointToAABB(point: b3Vec3, a: b3AABB) -> b3Vec3 {
    b3Clamp(point, a.lowerBound, a.upperBound)
}

/// One-dimensional mass-spring-damper simulation. Returns the new velocity given the position and
/// time step. You can then compute the new position using: position += timeStep * newVelocity
#[inline]
pub fn b3SpringDamper(hertz: f32, dampingRatio: f32, position: f32, velocity: f32, timeStep: f32) -> f32 {
    let omega = 2.0 * B3_PI * hertz;
    let omegaH = omega * timeStep;
    (velocity - omega * omegaH * position) / (1.0 + 2.0 * dampingRatio * omegaH + omegaH * omegaH)
}

// ============================================================================
// ID TYPES (from id.h)
// ============================================================================

/// World id references a world instance. This should be treated as an opaque handle.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3WorldId {
    pub index1: u16,
    pub generation: u16,
}

/// Body id references a body instance. This should be treated as an opaque handle.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3BodyId {
    pub index1: i32,
    pub world0: u16,
    pub generation: u16,
}

/// Shape id references a shape instance. This should be treated as an opaque handle.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3ShapeId {
    pub index1: i32,
    pub world0: u16,
    pub generation: u16,
}

/// Joint id references a joint instance. This should be treated as an opaque handle.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3JointId {
    pub index1: i32,
    pub world0: u16,
    pub generation: u16,
}

/// Contact id references a contact instance. This should be treated as an opaque handle.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3ContactId {
    pub index1: i32,
    pub world0: u16,
    pub padding: i16,
    pub generation: u32,
}

// ============================================================================
// ID NULL CONSTANTS
// ============================================================================

pub const b3_nullWorldId: b3WorldId = b3WorldId {
    index1: 0,
    generation: 0,
};

pub const b3_nullBodyId: b3BodyId = b3BodyId {
    index1: 0,
    world0: 0,
    generation: 0,
};

pub const b3_nullShapeId: b3ShapeId = b3ShapeId {
    index1: 0,
    world0: 0,
    generation: 0,
};

pub const b3_nullJointId: b3JointId = b3JointId {
    index1: 0,
    world0: 0,
    generation: 0,
};

pub const b3_nullContactId: b3ContactId = b3ContactId {
    index1: 0,
    world0: 0,
    padding: 0,
    generation: 0,
};

// ============================================================================
// ID HELPER FUNCTIONS
// ============================================================================

/// Determine if any id is null.
pub fn b3IsNull<T: HasIndex>(id: T) -> bool {
    id.get_index1() == 0
}

/// Determine if any id is non-null.
pub fn b3IsNonNull<T: HasIndex>(id: T) -> bool {
    id.get_index1() != 0
}

/// Trait for types that have index1 field for null checking
pub trait HasIndex {
    fn get_index1(&self) -> i32;
}

impl HasIndex for b3WorldId {
    fn get_index1(&self) -> i32 {
        self.index1 as i32
    }
}

impl HasIndex for b3BodyId {
    fn get_index1(&self) -> i32 {
        self.index1
    }
}

impl HasIndex for b3ShapeId {
    fn get_index1(&self) -> i32 {
        self.index1
    }
}

impl HasIndex for b3JointId {
    fn get_index1(&self) -> i32 {
        self.index1
    }
}

impl HasIndex for b3ContactId {
    fn get_index1(&self) -> i32 {
        self.index1
    }
}

/// Store a world id into a uint32_t.
#[no_mangle]
pub extern "C" fn b3StoreWorldId(id: b3WorldId) -> u32 {
    ((id.index1 as u32) << 16) | (id.generation as u32)
}

/// Load a uint32_t into a world id.
#[no_mangle]
pub extern "C" fn b3LoadWorldId(x: u32) -> b3WorldId {
    b3WorldId {
        index1: (x >> 16) as u16,
        generation: x as u16,
    }
}

/// Store a body id into a uint64_t.
#[no_mangle]
pub extern "C" fn b3StoreBodyId(id: b3BodyId) -> u64 {
    ((id.index1 as u64) << 32) | ((id.world0 as u64) << 16) | (id.generation as u64)
}

/// Load a uint64_t into a body id.
#[no_mangle]
pub extern "C" fn b3LoadBodyId(x: u64) -> b3BodyId {
    b3BodyId {
        index1: (x >> 32) as i32,
        world0: (x >> 16) as u16,
        generation: x as u16,
    }
}

/// Store a shape id into a uint64_t.
#[no_mangle]
pub extern "C" fn b3StoreShapeId(id: b3ShapeId) -> u64 {
    ((id.index1 as u64) << 32) | ((id.world0 as u64) << 16) | (id.generation as u64)
}

/// Load a uint64_t into a shape id.
#[no_mangle]
pub extern "C" fn b3LoadShapeId(x: u64) -> b3ShapeId {
    b3ShapeId {
        index1: (x >> 32) as i32,
        world0: (x >> 16) as u16,
        generation: x as u16,
    }
}

/// Store a joint id into a uint64_t.
#[no_mangle]
pub extern "C" fn b3StoreJointId(id: b3JointId) -> u64 {
    ((id.index1 as u64) << 32) | ((id.world0 as u64) << 16) | (id.generation as u64)
}

/// Load a uint64_t into a joint id.
#[no_mangle]
pub extern "C" fn b3LoadJointId(x: u64) -> b3JointId {
    b3JointId {
        index1: (x >> 32) as i32,
        world0: (x >> 16) as u16,
        generation: x as u16,
    }
}

/// Store a contact id into three uint32 values
#[no_mangle]
pub extern "C" fn b3StoreContactId(id: b3ContactId, values: *mut u32) {
    unsafe {
        *values = id.index1 as u32;
        *values.add(1) = id.world0 as u32;
        *values.add(2) = id.generation;
    }
}

/// Load a contact id from three uint32 values.
#[no_mangle]
pub extern "C" fn b3LoadContactId(values: *const u32) -> b3ContactId {
    unsafe {
        b3ContactId {
            index1: *values as i32,
            world0: *values.add(1) as u16,
            padding: 0,
            generation: *values.add(2),
        }
    }
}

// ============================================================================
// ENUMS (from types.h)
// ============================================================================

/// The task type for the pull model.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum b3TaskType {
    b3_taskPairs = 0,         // Finding pairs of potentially colliding shapes. The broad-phase.
    b3_taskCollide = 1,       // Computing contact manifolds. The narrow-phase.
    b3_taskTreeRebuild = 2,   // Rebuilding the bounding volume hierarchy. A long running side task.
    b3_taskIslandSplit = 3,   // Splitting an island in order to let an island sleep.
    b3_taskSolver = 4,        // Solving constraints.
    b3_taskFinalize = 5,      // Updating body transforms and shape bounding boxes.
    b3_taskContinuous = 6,    // Continuous collision detection.
    b3_taskSensors = 7,       // Sensor overlaps and events.
    b3_taskTypeCount = 8,     // The type count.
}

/// The body simulation type.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum b3BodyType {
    b3_staticBody = 0,     // zero mass, zero velocity, may be manually moved
    b3_kinematicBody = 1,  // zero mass, velocity set by user, moved by solver
    b3_dynamicBody = 2,    // positive mass, velocity determined by forces, moved by solver
    b3_bodyTypeCount = 3,  // number of body types
}

/// Shape type
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum b3ShapeType {
    b3_capsuleShape = 0,   // A capsule is an extruded sphere
    b3_compoundShape = 1,  // A baked compound shape composed of spheres, capsules, hulls, and meshes
    b3_heightShape = 2,    // A height field useful for terrain
    b3_hullShape = 3,      // A convex hull
    b3_meshShape = 4,      // A triangle soup
    b3_sphereShape = 5,    // A sphere with an offset
    b3_shapeTypeCount = 6, // The number of shape types
}

/// Joint type enumeration.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum b3JointType {
    b3_parallelJoint = 0,
    b3_distanceJoint = 1,
    b3_filterJoint = 2,
    b3_motorJoint = 3,
    b3_prismaticJoint = 4,
    b3_revoluteJoint = 5,
    b3_sphericalJoint = 6,
    b3_weldJoint = 7,
    b3_wheelJoint = 8,
    b3_moverJoint = 9,
    b3_pogoJoint = 10,
    b3_motionLockJoint = 11,
}

/// Describes the TOI output state
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum b3TOIState {
    b3_toiStateUnknown = 0,    // Unknown state
    b3_toiStateFailed = 1,     // Failed to compute TOI
    b3_toiStateOverlapped = 2, // Shapes are overlapped
    b3_toiStateHit = 3,        // Shapes hit
    b3_toiStateSeparated = 4,  // Shapes are separated
}

// ============================================================================
// BASIC STRUCT TYPES (from types.h)
// ============================================================================

/// This is used to filter collision on shapes.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Filter {
    pub categoryBits: u64,
    pub maskBits: u64,
    pub groupIndex: i32,
}

/// Material properties supported per triangle on meshes and height fields
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3SurfaceMaterial {
    pub friction: f32,
    pub restitution: f32,
    pub rollingResistance: f32,
    pub tangentVelocity: b3Vec3,
    pub userMaterialId: u64,
    pub customColor: u32,
    pub padding: u32,
}

/// Used to create a shape
#[repr(C)]
#[derive(Clone)]
pub struct b3ShapeDef {
    pub name: *const c_char,
    pub userData: *mut c_void,
    pub materials: *mut b3SurfaceMaterial,
    pub materialCount: c_int,
    pub baseMaterial: b3SurfaceMaterial,
    pub density: f32,
    pub explosionScale: f32,
    pub filter: b3Filter,
    pub enableCustomFiltering: bool,
    pub isSensor: bool,
    pub enableSensorEvents: bool,
    pub enableContactEvents: bool,
    pub enableHitEvents: bool,
    pub enablePreSolveEvents: bool,
    pub invokeContactCreation: bool,
    pub updateBodyMass: bool,
    pub enableSpeculativeContact: bool,
    pub internalValue: c_int,
}

/// A body definition holds all the data needed to construct a rigid body.
#[repr(C)]
#[derive(Clone)]
pub struct b3BodyDef {
    pub body_type: b3BodyType,
    pub position: b3Vec3,
    pub rotation: b3Quat,
    pub linearVelocity: b3Vec3,
    pub angularVelocity: b3Vec3,
    pub linearDamping: f32,
    pub angularDamping: f32,
    pub gravityScale: f32,
    pub sleepThreshold: f32,
    pub safetyFactor: f32,
    pub name: *const c_char,
    pub userData: *mut c_void,
    pub fixedRotation: bool,
    pub enableSleep: bool,
    pub isAwake: bool,
    pub isBullet: bool,
    pub isEnabled: bool,
    pub allowFastRotation: bool,
    pub enableContactRecycling: bool,
    pub internalValue: c_int,
}

/// World definition used to create a simulation world.
#[repr(C)]
#[derive(Clone)]
pub struct b3WorldDef {
    pub gravity: b3Vec3,
    pub restitutionThreshold: f32,
    pub restitutionIterations: c_int,
    pub enableRestitutionPropagation: bool,
    pub hitEventThreshold: f32,
    pub contactHertz: f32,
    pub contactDampingRatio: f32,
    pub contactSpeed: f32,
    pub maximumLinearSpeed: f32,
    pub isotropicInertiaTolerance: f32,
    pub frictionCallback: *mut c_void,
    pub restitutionCallback: *mut c_void,
    pub enableSleep: bool,
    pub enableContinuous: bool,
    pub workerCount: u32,
    pub enqueueTask: *mut c_void,
    pub finishTask: *mut c_void,
    pub userTaskContext: *mut c_void,
    pub userData: *mut c_void,
    pub createDebugShape: *mut c_void,
    pub destroyDebugShape: *mut c_void,
    pub userDebugShapeContext: *mut c_void,
    pub capacity: b3Capacity,
    pub internalValue: c_int,
}

/// Optional world capacities that can be used to avoid run-time allocations.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3Capacity {
    pub staticShapeCount: c_int,
    pub dynamicShapeCount: c_int,
    pub staticBodyCount: c_int,
    pub dynamicBodyCount: c_int,
    pub contactCount: c_int,
}

/// The query filter is used to filter collisions between queries and shapes.
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct b3QueryFilter {
    pub categoryBits: u64,
    pub maskBits: u64,
    pub id: u64,
    pub name: *const c_char,
}

/// Debug draw structure for rendering shapes and other debug information
#[repr(C)]
pub struct b3DebugDraw {
    pub DrawShapeFcn: unsafe extern "C" fn(*mut c_void, b3WorldTransform, u32, *mut c_void),
    pub DrawSegmentFcn: unsafe extern "C" fn(b3Pos, b3Pos, u32, *mut c_void),
    pub DrawTransformFcn: unsafe extern "C" fn(b3WorldTransform, *mut c_void),
    pub DrawPointFcn: unsafe extern "C" fn(b3Pos, f32, u32, *mut c_void),
    pub DrawSphereFcn: unsafe extern "C" fn(b3Pos, f32, u32, f32, *mut c_void),
    pub DrawCapsuleFcn: unsafe extern "C" fn(b3Pos, b3Pos, f32, u32, f32, *mut c_void),
    pub DrawBoundsFcn: unsafe extern "C" fn(b3AABB, u32, *mut c_void),
    pub DrawBoxFcn: unsafe extern "C" fn(b3Vec3, b3WorldTransform, u32, *mut c_void),
    pub DrawStringFcn: unsafe extern "C" fn(b3Pos, *const c_char, u32, *mut c_void),
    pub drawingBounds: b3AABB,
    pub forceScale: f32,
    pub jointScale: f32,
    pub drawShapes: bool,
    pub drawJoints: bool,
    pub drawJointExtras: bool,
    pub drawBounds: bool,
    pub drawMass: bool,
    pub drawSleep: bool,
    pub drawBodyNames: bool,
    pub drawContacts: bool,
    pub drawAnchorA: bool,
    pub drawGraphColors: bool,
    pub drawContactFeatures: bool,
    pub drawContactNormals: bool,
    pub drawContactForces: bool,
    pub drawIslands: bool,
    pub context: *mut c_void,
}

// ============================================================================
// FACTORY FUNCTIONS (from types.c)
// ============================================================================

const B3_SECRET_COOKIE: i32 = 1152023;
const B3_DEFAULT_CATEGORY_BITS: u64 = u64::MAX;
const B3_DEFAULT_MASK_BITS: u64 = u64::MAX;

/// Helper function to get a string name for a task type.
#[no_mangle]
pub extern "C" fn b3GetTaskTypeName(task_type: b3TaskType) -> *const c_char {
    match task_type {
        b3TaskType::b3_taskPairs => b"pairs\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskCollide => b"collide\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskTreeRebuild => b"tree\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskIslandSplit => b"split\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskSolver => b"solve\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskFinalize => b"finalize\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskContinuous => b"continuous\0".as_ptr() as *const c_char,
        b3TaskType::b3_taskSensors => b"sensors\0".as_ptr() as *const c_char,
        _ => b"\0".as_ptr() as *const c_char,
    }
}

/// Get default world definition
#[no_mangle]
pub extern "C" fn b3DefaultWorldDef() -> b3WorldDef {
    let lengthUnits = unsafe { b3GetLengthUnitsPerMeter() };

    b3WorldDef {
        gravity: b3Vec3 {
            x: 0.0,
            y: -10.0,
            z: 0.0,
        },
        hitEventThreshold: 1.0 * lengthUnits,
        restitutionThreshold: 1.0 * lengthUnits,
        restitutionIterations: 2,
        enableRestitutionPropagation: false,
        contactSpeed: 3.0 * lengthUnits,
        contactHertz: 30.0,
        contactDampingRatio: 10.0,
        maximumLinearSpeed: 400.0 * lengthUnits,
        isotropicInertiaTolerance: 0.2,
        frictionCallback: ptr::null_mut(),
        restitutionCallback: ptr::null_mut(),
        enableSleep: true,
        enableContinuous: true,
        workerCount: 0,
        enqueueTask: ptr::null_mut(),
        finishTask: ptr::null_mut(),
        userTaskContext: ptr::null_mut(),
        userData: ptr::null_mut(),
        createDebugShape: ptr::null_mut(),
        destroyDebugShape: ptr::null_mut(),
        userDebugShapeContext: ptr::null_mut(),
        capacity: b3Capacity {
            staticShapeCount: 0,
            dynamicShapeCount: 0,
            staticBodyCount: 0,
            dynamicBodyCount: 0,
            contactCount: 0,
        },
        internalValue: B3_SECRET_COOKIE,
    }
}

/// Get default body definition
#[no_mangle]
pub extern "C" fn b3DefaultBodyDef() -> b3BodyDef {
    let lengthUnits = unsafe { b3GetLengthUnitsPerMeter() };

    b3BodyDef {
        body_type: b3BodyType::b3_staticBody,
        position: b3Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        rotation: b3Quat_identity,
        linearVelocity: b3Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        angularVelocity: b3Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        linearDamping: 0.0,
        angularDamping: 0.0,
        gravityScale: 1.0,
        sleepThreshold: 0.05 * lengthUnits,
        safetyFactor: 0.5,
        name: ptr::null(),
        userData: ptr::null_mut(),
        fixedRotation: false,
        enableSleep: true,
        isAwake: true,
        isBullet: false,
        isEnabled: true,
        allowFastRotation: false,
        enableContactRecycling: true,
        internalValue: B3_SECRET_COOKIE,
    }
}

/// Get default filter
#[no_mangle]
pub extern "C" fn b3DefaultFilter() -> b3Filter {
    b3Filter {
        categoryBits: B3_DEFAULT_CATEGORY_BITS,
        maskBits: B3_DEFAULT_MASK_BITS,
        groupIndex: 0,
    }
}

/// Get default query filter
#[no_mangle]
pub extern "C" fn b3DefaultQueryFilter() -> b3QueryFilter {
    b3QueryFilter {
        categoryBits: B3_DEFAULT_CATEGORY_BITS,
        maskBits: B3_DEFAULT_MASK_BITS,
        id: 0,
        name: ptr::null(),
    }
}

/// Get default surface material
#[no_mangle]
pub extern "C" fn b3DefaultSurfaceMaterial() -> b3SurfaceMaterial {
    b3SurfaceMaterial {
        friction: 0.6,
        restitution: 0.0,
        rollingResistance: 0.0,
        tangentVelocity: b3Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        userMaterialId: 0,
        customColor: 0,
        padding: 0,
    }
}

/// Get default shape definition
#[no_mangle]
pub extern "C" fn b3DefaultShapeDef() -> b3ShapeDef {
    let lengthUnits = unsafe { b3GetLengthUnitsPerMeter() };

    b3ShapeDef {
        name: ptr::null(),
        userData: ptr::null_mut(),
        materials: ptr::null_mut(),
        materialCount: 0,
        baseMaterial: b3DefaultSurfaceMaterial(),
        // density of water: 1000.0 kg/m^3
        density: 1000.0 / (lengthUnits * lengthUnits * lengthUnits),
        explosionScale: 1.0,
        filter: b3DefaultFilter(),
        enableCustomFiltering: false,
        isSensor: false,
        enableSensorEvents: false,
        enableContactEvents: false,
        enableHitEvents: false,
        enablePreSolveEvents: false,
        invokeContactCreation: true,
        updateBodyMass: true,
        enableSpeculativeContact: true,
        internalValue: B3_SECRET_COOKIE,
    }
}

/// Empty callback functions for debug draw
unsafe extern "C" fn b3EmptyDrawShape(
    _shape: *mut c_void,
    _transform: b3WorldTransform,
    _color: u32,
    _context: *mut c_void,
) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawSegment(
    _p1: b3Pos,
    _p2: b3Pos,
    _color: u32,
    _context: *mut c_void,
) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawTransform(_transform: b3WorldTransform, _context: *mut c_void) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawPoint(
    _p: b3Pos,
    _size: f32,
    _color: u32,
    _context: *mut c_void,
) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawSphere(
    _p: b3Pos,
    _radius: f32,
    _color: u32,
    _alpha: f32,
    _context: *mut c_void,
) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawCapsule(
    _p1: b3Pos,
    _p2: b3Pos,
    _radius: f32,
    _color: u32,
    _alpha: f32,
    _context: *mut c_void,
) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawBounds(_aabb: b3AABB, _color: u32, _context: *mut c_void) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawBox(
    _extents: b3Vec3,
    _transform: b3WorldTransform,
    _color: u32,
    _context: *mut c_void,
) {
    // Do nothing
}

unsafe extern "C" fn b3EmptyDrawString(
    _p: b3Pos,
    _s: *const c_char,
    _color: u32,
    _context: *mut c_void,
) {
    // Do nothing
}

/// Get default debug draw
#[no_mangle]
pub extern "C" fn b3DefaultDebugDraw() -> b3DebugDraw {
    let lengthUnits = unsafe { b3GetLengthUnitsPerMeter() };
    let h = 100.0 * lengthUnits;

    b3DebugDraw {
        DrawShapeFcn: b3EmptyDrawShape,
        DrawSegmentFcn: b3EmptyDrawSegment,
        DrawTransformFcn: b3EmptyDrawTransform,
        DrawPointFcn: b3EmptyDrawPoint,
        DrawSphereFcn: b3EmptyDrawSphere,
        DrawCapsuleFcn: b3EmptyDrawCapsule,
        DrawBoundsFcn: b3EmptyDrawBounds,
        DrawBoxFcn: b3EmptyDrawBox,
        DrawStringFcn: b3EmptyDrawString,
        drawingBounds: b3AABB {
            lowerBound: b3Vec3 {
                x: -h,
                y: -h,
                z: -h,
            },
            upperBound: b3Vec3 {
                x: h,
                y: h,
                z: h,
            },
        },
        jointScale: 1.0,
        forceScale: 0.001,
        drawShapes: false,
        drawJoints: false,
        drawJointExtras: false,
        drawBounds: false,
        drawMass: false,
        drawSleep: false,
        drawBodyNames: false,
        drawContacts: false,
        drawAnchorA: false,
        drawGraphColors: false,
        drawContactFeatures: false,
        drawContactNormals: false,
        drawContactForces: false,
        drawIslands: false,
        context: ptr::null_mut(),
    }
}
