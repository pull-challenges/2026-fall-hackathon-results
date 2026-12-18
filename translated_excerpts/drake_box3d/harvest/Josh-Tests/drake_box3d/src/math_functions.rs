// SPDX-FileCopyrightText: 2025 Erin Catto
// SPDX-License-Identifier: MIT

use crate::types::{
    b3Vec3, b3Quat, b3Matrix3, b3AABB, b3Transform, b3Pos, b3WorldTransform,
    b3Cross, b3Dot, b3LengthSquared, b3Lerp, b3NormalizeQuat, b3AbsFloat,
    b3IsNormalizedQuat, b3IsNormalized, b3Sub, b3MulAdd, b3ClampFloat,
    b3CosSin, b3RayCastInput, b3SegmentDistanceResult, b3TrianglePoint,
    b3TriangleFeature
};

// ============================================================================
// COSINE AND SINE COMPUTATION
// ============================================================================

// ============================================================================
// VALIDATION FUNCTIONS
// ============================================================================

/// Is this a valid number? Not NaN or infinity.
#[no_mangle]
pub extern "C" fn b3IsValidFloat(a: f32) -> bool {
    !a.is_nan() && !a.is_infinite()
}

/// Is this a valid vector? Not NaN or infinity.
#[no_mangle]
pub extern "C" fn b3IsValidVec3(a: b3Vec3) -> bool {
    !a.x.is_nan() && !a.y.is_nan() && !a.z.is_nan() &&
    !a.x.is_infinite() && !a.y.is_infinite() && !a.z.is_infinite()
}

/// Is this a valid quaternion? Not NaN or infinity. Is normalized.
#[no_mangle]
pub extern "C" fn b3IsValidQuat(a: b3Quat) -> bool {
    if !a.v.x.is_nan() && !a.v.y.is_nan() && !a.v.z.is_nan() && !a.s.is_nan() {
        if !a.v.x.is_infinite() && !a.v.y.is_infinite() && !a.v.z.is_infinite() && !a.s.is_infinite() {
            return b3IsNormalizedQuat(a);
        }
    }
    false
}

/// Is this a valid transform? Not NaN or infinity. Is normalized.
#[no_mangle]
pub extern "C" fn b3IsValidTransform(a: b3Transform) -> bool {
    b3IsValidVec3(a.p) && b3IsValidQuat(a.q)
}

/// Is this a valid matrix? Not NaN or infinity.
#[no_mangle]
pub extern "C" fn b3IsValidMatrix3(a: b3Matrix3) -> bool {
    b3IsValidVec3(a.cx) && b3IsValidVec3(a.cy) && b3IsValidVec3(a.cz)
}

/// Is this a valid bounding box? Not NaN or infinity. Upper bound greater than or equal to lower bound.
#[no_mangle]
pub extern "C" fn b3IsValidAABB(a: b3AABB) -> bool {
    if !b3IsValidVec3(a.lowerBound) {
        return false;
    }

    if !b3IsValidVec3(a.upperBound) {
        return false;
    }

    if a.lowerBound.x > a.upperBound.x {
        return false;
    }

    if a.lowerBound.y > a.upperBound.y {
        return false;
    }

    if a.lowerBound.z > a.upperBound.z {
        return false;
    }

    true
}

/// Is this AABB reasonably close to the origin? See B3_HUGE.
#[no_mangle]
pub extern "C" fn b3IsBoundedAABB(a: b3AABB) -> bool {
    let huge = 1.0e5 * unsafe { crate::core::b3GetLengthUnitsPerMeter() };

    if a.lowerBound.x < -huge || a.lowerBound.y < -huge || a.lowerBound.z < -huge {
        return false;
    }

    if a.upperBound.x > huge || a.upperBound.y > huge || a.upperBound.z > huge {
        return false;
    }

    true
}

/// Is this AABB valid and reasonable?
#[no_mangle]
pub extern "C" fn b3IsSaneAABB(a: b3AABB) -> bool {
    if !b3IsValidAABB(a) {
        return false;
    }

    let huge = 1.0e5 * unsafe { crate::core::b3GetLengthUnitsPerMeter() };

    if a.lowerBound.x < -huge || a.lowerBound.y < -huge || a.lowerBound.z < -huge {
        return false;
    }

    if a.upperBound.x > huge || a.upperBound.y > huge || a.upperBound.z > huge {
        return false;
    }

    true
}

/// Is this a valid plane? Normal is a unit vector. Not NaN or infinity.
#[no_mangle]
pub extern "C" fn b3IsValidPlane(a: crate::types::b3Plane) -> bool {
    if !b3IsValidVec3(a.normal) {
        return false;
    }

    if !b3IsNormalized(a.normal) {
        return false;
    }

    b3IsValidFloat(a.offset)
}

/// Is this a valid world position? Not NaN or infinity.
#[no_mangle]
pub extern "C" fn b3IsValidPosition(p: b3Pos) -> bool {
    #[cfg(feature = "BOX3D_DOUBLE_PRECISION")]
    {
        !p.x.is_nan() && !p.y.is_nan() && !p.z.is_nan() &&
        !p.x.is_infinite() && !p.y.is_infinite() && !p.z.is_infinite()
    }
    #[cfg(not(feature = "BOX3D_DOUBLE_PRECISION"))]
    {
        b3IsValidVec3(p)
    }
}

/// Is this a valid world transform? Not NaN or infinity. Rotation is normalized.
#[no_mangle]
pub extern "C" fn b3IsValidWorldTransform(t: b3WorldTransform) -> bool {
    b3IsValidPosition(t.p) && b3IsValidQuat(t.q)
}

// ============================================================================
// IMPLEMENTATION FUNCTIONS FROM math_functions.c
// ============================================================================

/// Make a quaternion from a rotation matrix.
#[no_mangle]
pub extern "C" fn b3MakeQuatFromMatrix(m: *const b3Matrix3) -> b3Quat {
    let m = unsafe { &*m };
    let c1 = m.cx;
    let c2 = m.cy;
    let c3 = m.cz;

    let trace = m.cx.x + m.cy.y + m.cz.z;
    let mut q = if trace >= 0.0 {
        b3Quat {
            v: b3Vec3 {
                x: c2.z - c3.y,
                y: c3.x - c1.z,
                z: c1.y - c2.x,
            },
            s: trace + 1.0,
        }
    } else if c1.x > c2.y && c1.x > c3.z {
        b3Quat {
            v: b3Vec3 {
                x: c1.x - c2.y - c3.z + 1.0,
                y: c2.x + c1.y,
                z: c3.x + c1.z,
            },
            s: c2.z - c3.y,
        }
    } else if c2.y > c3.z {
        b3Quat {
            v: b3Vec3 {
                x: c1.y + c2.x,
                y: c2.y - c3.z - c1.x + 1.0,
                z: c3.y + c2.z,
            },
            s: c3.x - c1.z,
        }
    } else {
        b3Quat {
            v: b3Vec3 {
                x: c1.z + c3.x,
                y: c2.z + c3.y,
                z: c3.z - c1.x - c2.y + 1.0,
            },
            s: c1.y - c2.x,
        }
    };

    q = b3NormalizeQuat(q);
    q
}

/// Find a quaternion that rotates one vector to another.
#[no_mangle]
pub extern "C" fn b3ComputeQuatBetweenUnitVectors(v1: b3Vec3, v2: b3Vec3) -> b3Quat {
    let m = b3Lerp(v1, v2, 0.5);
    let tolerance = 100.0 * f32::EPSILON;
    let out = if b3LengthSquared(m) > tolerance * tolerance {
        b3Quat {
            v: b3Cross(v1, m),
            s: b3Dot(v1, m),
        }
    } else {
        // Anti-parallel: Use a perpendicular vector
        if b3AbsFloat(v1.x) > 0.5 {
            b3Quat {
                v: b3Vec3 {
                    x: v1.y,
                    y: -v1.x,
                    z: 0.0,
                },
                s: 0.0,
            }
        } else {
            b3Quat {
                v: b3Vec3 {
                    x: 0.0,
                    y: v1.z,
                    z: -v1.y,
                },
                s: 0.0,
            }
        }
    };

    b3NormalizeQuat(out)
}

// ============================================================================
// COSINE AND SINE COMPUTATION
// ============================================================================

/// Compute the cosine and sine of an angle using deterministic approximation.
#[no_mangle]
pub extern "C" fn b3ComputeCosSin(radians: f32) -> b3CosSin {
    crate::types::b3ComputeCosSin(radians)
}

// ============================================================================
// DISTANCE FUNCTIONS
// ============================================================================

/// Compute the closest points on two lines defined by point and direction.
/// Lines extend infinitely in both directions.
#[no_mangle]
pub extern "C" fn b3LineDistance(p1: b3Vec3, d1: b3Vec3, p2: b3Vec3, d2: b3Vec3) -> b3SegmentDistanceResult {
    let mut result = b3SegmentDistanceResult {
        point1: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        fraction1: 0.0,
        point2: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        fraction2: 0.0,
    };

    // Solve A*x = b
    let a11 = b3Dot(d1, d1);
    let a12 = -b3Dot(d1, d2);
    let a21 = b3Dot(d2, d1);
    let a22 = -b3Dot(d2, d2);

    let w = b3Sub(p1, p2);
    let b1 = -b3Dot(d1, w);
    let b2 = -b3Dot(d2, w);

    let det = a11 * a22 - a12 * a21;
    if det * det < 1000.0 * f32::MIN {
        // Lines are parallel - project p2 onto line L1: x1 = p1 + s1 * d1
        let s1 = b3Dot(b3Sub(p2, p1), d1) / b3Dot(d1, d1);
        let s2 = 0.0;

        result.point1 = b3MulAdd(p1, s1, d1);
        result.fraction1 = s1;
        result.point2 = b3MulAdd(p2, s2, d2);
        result.fraction2 = s2;

        return result;
    }

    let s1 = (a22 * b1 - a12 * b2) / det;
    let s2 = (a11 * b2 - a21 * b1) / det;

    result.point1 = b3MulAdd(p1, s1, d1);
    result.fraction1 = s1;
    result.point2 = b3MulAdd(p2, s2, d2);
    result.fraction2 = s2;
    result
}

/// Compute the closest points on two line segments.
#[no_mangle]
pub extern "C" fn b3SegmentDistance(p1: b3Vec3, q1: b3Vec3, p2: b3Vec3, q2: b3Vec3) -> b3SegmentDistanceResult {
    let mut result = b3SegmentDistanceResult {
        point1: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        fraction1: 0.0,
        point2: b3Vec3 { x: 0.0, y: 0.0, z: 0.0 },
        fraction2: 0.0,
    };

    let d1 = b3Sub(q1, p1);
    let d2 = b3Sub(q2, p2);
    let r = b3Sub(p1, p2);

    let a = b3Dot(d1, d1);
    let b = b3Dot(d1, d2);
    let c = b3Dot(d1, r);
    let e = b3Dot(d2, d2);
    let f = b3Dot(d2, r);

    // Check if one of the segments degenerates into a point
    if a < 100.0 * f32::MIN && e < 100.0 * f32::MIN {
        // Both segments degenerate into points
        result.point1 = p1;
        result.fraction1 = 0.0;
        result.point2 = p2;
        result.fraction2 = 0.0;
        return result;
    }

    if a < 100.0 * f32::MIN {
        // First segment degenerates into a point
        let s2 = b3ClampFloat(f / e, 0.0, 1.0);

        result.point1 = p1;
        result.fraction1 = 0.0;
        result.point2 = b3MulAdd(p2, s2, d2);
        result.fraction2 = s2;

        return result;
    }

    if e < 100.0 * f32::MIN {
        // Second segment degenerates into a point
        let s1 = b3ClampFloat(-c / a, 0.0, 1.0);

        result.point1 = b3MulAdd(p1, s1, d1);
        result.fraction1 = s1;
        result.point2 = p2;
        result.fraction2 = 0.0;

        return result;
    }

    // Non-degenerate case
    let denom = a * e - b * b;
    let s1 = if denom > 1000.0 * f32::MIN {
        b3ClampFloat((b * f - c * e) / denom, 0.0, 1.0)
    } else {
        0.0
    };
    let mut s2 = (b * s1 + f) / e;

    // Clamp s2 and recompute s1 if necessary
    let s1 = if s2 < 0.0 {
        s2 = 0.0;
        b3ClampFloat(-c / a, 0.0, 1.0)
    } else if s2 > 1.0 {
        s2 = 1.0;
        b3ClampFloat((b - c) / a, 0.0, 1.0)
    } else {
        s1
    };

    result.point1 = b3MulAdd(p1, s1, d1);
    result.fraction1 = s1;
    result.point2 = b3MulAdd(p2, s2, d2);
    result.fraction2 = s2;

    result
}

/// Compute the closest point on segment a-b to point q.
#[no_mangle]
pub extern "C" fn b3PointToSegmentDistance(a: b3Vec3, b: b3Vec3, q: b3Vec3) -> b3Vec3 {
    let ab = b3Sub(b, a);
    let aq = b3Sub(q, a);

    let alpha = b3Dot(ab, aq);

    if alpha <= 0.0 {
        // q projects outside interval [a, b] on the side of a
        a
    } else {
        let denominator = b3Dot(ab, ab);
        if alpha > denominator {
            // q projects outside interval [a, b] on the side of b
            b
        } else {
            // q projects inside interval [a, b]
            let alpha = alpha / denominator;
            b3MulAdd(a, alpha, ab)
        }
    }
}

// ============================================================================
// TRIANGLE OPERATIONS
// ============================================================================

/// Compute the closest point on a triangle to a given point.
#[no_mangle]
pub extern "C" fn b3ClosestPointOnTriangle(a: b3Vec3, b: b3Vec3, c: b3Vec3, q: b3Vec3) -> b3TrianglePoint {
    // Check if P lies in vertex region of A
    let ab = b3Sub(b, a);
    let ac = b3Sub(c, a);
    let aq = b3Sub(q, a);

    let d1 = b3Dot(ab, aq);
    let d2 = b3Dot(ac, aq);
    if d1 <= 0.0 && d2 <= 0.0 {
        return b3TrianglePoint {
            point: a,
            feature: b3TriangleFeature::b3_featureVertex1,
        };
    }

    // Check if P lies in vertex region of B
    let bq = b3Sub(q, b);

    let d3 = b3Dot(ab, bq);
    let d4 = b3Dot(ac, bq);
    if d3 > 0.0 && d4 <= d3 {
        return b3TrianglePoint {
            point: b,
            feature: b3TriangleFeature::b3_featureVertex2,
        };
    }

    // Check if P lies in edge region AB
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return b3TrianglePoint {
            point: b3MulAdd(a, t, ab),
            feature: b3TriangleFeature::b3_featureEdge1,
        };
    }

    // Check if P lies in vertex region of C
    let cq = b3Sub(q, c);

    let d5 = b3Dot(ab, cq);
    let d6 = b3Dot(ac, cq);
    if d6 >= 0.0 && d5 <= d6 {
        return b3TrianglePoint {
            point: c,
            feature: b3TriangleFeature::b3_featureVertex3,
        };
    }

    // Check if P lies in edge region AC
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return b3TrianglePoint {
            point: b3MulAdd(a, t, ac),
            feature: b3TriangleFeature::b3_featureEdge3,
        };
    }

    // Check if P lies in edge region of BC
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 >= d3 && d5 >= d6 {
        let bc = b3Sub(c, b);
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return b3TrianglePoint {
            point: b3MulAdd(b, t, bc),
            feature: b3TriangleFeature::b3_featureEdge2,
        };
    }

    // P inside face region ABC
    let t1 = vb / (va + vb + vc);
    let t2 = vc / (va + vb + vc);

    let mut p = b3MulAdd(a, t1, ab);
    p = b3MulAdd(p, t2, ac);
    b3TrianglePoint {
        point: p,
        feature: b3TriangleFeature::b3_featureTriangleFace,
    }
}

// ============================================================================
// INERTIA CALCULATIONS
// ============================================================================

/// Helper function to create a diagonal matrix.
#[allow(non_snake_case)]
fn b3MakeDiagonalMatrix(a: f32, b: f32, c: f32) -> b3Matrix3 {
    b3Matrix3 {
        cx: b3Vec3 { x: a, y: 0.0, z: 0.0 },
        cy: b3Vec3 { x: 0.0, y: b, z: 0.0 },
        cz: b3Vec3 { x: 0.0, y: 0.0, z: c },
    }
}

/// Compute the inertia tensor for a sphere.
#[no_mangle]
pub extern "C" fn b3SphereInertia(mass: f32, radius: f32) -> b3Matrix3 {
    let i = 0.4 * mass * radius * radius;
    b3MakeDiagonalMatrix(i, i, i)
}

/// Compute the inertia tensor for a cylinder about its center.
/// The cylinder axis is aligned with the y-axis.
#[no_mangle]
pub extern "C" fn b3CylinderInertia(mass: f32, radius: f32, height: f32) -> b3Matrix3 {
    let ixx = mass * (3.0 * radius * radius + height * height) / 12.0;
    let iyy = 0.5 * mass * radius * radius;
    b3MakeDiagonalMatrix(ixx, iyy, ixx)
}

/// Compute the inertia tensor for a box.
#[no_mangle]
pub extern "C" fn b3BoxInertia(mass: f32, min: b3Vec3, max: b3Vec3) -> b3Matrix3 {
    let delta = b3Sub(max, min);
    let ixx = mass * (delta.y * delta.y + delta.z * delta.z) / 12.0;
    let iyy = mass * (delta.x * delta.x + delta.z * delta.z) / 12.0;
    let izz = mass * (delta.x * delta.x + delta.y * delta.y) / 12.0;

    b3MakeDiagonalMatrix(ixx, iyy, izz)
}

/// Compute the Steiner term for the parallel axis theorem.
/// Usage: Io = Ic + Is and Ic = Io - Is
#[no_mangle]
pub extern "C" fn b3Steiner(mass: f32, origin: b3Vec3) -> b3Matrix3 {
    let ixx = mass * (origin.y * origin.y + origin.z * origin.z);
    let iyy = mass * (origin.x * origin.x + origin.z * origin.z);
    let izz = mass * (origin.x * origin.x + origin.y * origin.y);
    let ixy = -mass * origin.x * origin.y;
    let ixz = -mass * origin.x * origin.z;
    let iyz = -mass * origin.y * origin.z;

    // Write in column-major order
    b3Matrix3 {
        cx: b3Vec3 {
            x: ixx,
            y: ixy,
            z: ixz,
        },
        cy: b3Vec3 {
            x: ixy,
            y: iyy,
            z: iyz,
        },
        cz: b3Vec3 {
            x: ixz,
            y: iyz,
            z: izz,
        },
    }
}

// ============================================================================
// RAY CAST VALIDATION
// ============================================================================

/// Validate a ray cast input.
#[no_mangle]
pub extern "C" fn b3IsValidRay(input: *const b3RayCastInput) -> bool {
    let input = unsafe { &*input };
    let huge = 1.0e5 * unsafe { crate::core::b3GetLengthUnitsPerMeter() };

    b3IsValidVec3(input.origin) && b3IsValidVec3(input.translation) &&
    b3IsValidFloat(input.maxFraction) && 0.0 <= input.maxFraction && input.maxFraction < huge
}
