use libloading::{Library, Symbol};
use std::ffi::c_void;
use std::mem;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct b3Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct b3Matrix3 {
    pub cx: b3Vec3,
    pub cy: b3Vec3,
    pub cz: b3Vec3,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct b3CosSin {
    pub cos: f32,
    pub sin: f32,
}

#[test]
fn test_sphere_inertia() {
    unsafe {
        let c_lib = Library::new("./c_lib.so").expect("Failed to load C library");
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        let c_sphere_inertia: Symbol<unsafe extern "C" fn(mass: f32, radius: f32) -> b3Matrix3> =
            c_lib.get(b"b3SphereInertia").expect("Failed to find b3SphereInertia in C lib");

        let rust_sphere_inertia: Symbol<unsafe extern "C" fn(mass: f32, radius: f32) -> b3Matrix3> =
            rust_lib.get(b"b3SphereInertia").expect("Failed to find b3SphereInertia in Rust lib");

        // Test with specific values
        let mass = 5.0f32;
        let radius = 2.0f32;

        let c_result = c_sphere_inertia(mass, radius);
        let rust_result = rust_sphere_inertia(mass, radius);

        // Inertia matrices should be diagonal for a sphere
        // All diagonal elements should be 0.4 * mass * radius^2 = 0.4 * 5 * 4 = 8.0
        assert!((c_result.cx.x - rust_result.cx.x).abs() < 1e-5, "cx.x mismatch");
        assert!((c_result.cy.y - rust_result.cy.y).abs() < 1e-5, "cy.y mismatch");
        assert!((c_result.cz.z - rust_result.cz.z).abs() < 1e-5, "cz.z mismatch");

        println!("Test passed: b3SphereInertia matches between C and Rust");
    }
}

#[test]
fn test_box_inertia() {
    unsafe {
        let c_lib = Library::new("./c_lib.so").expect("Failed to load C library");
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        let c_box_inertia: Symbol<unsafe extern "C" fn(mass: f32, min: b3Vec3, max: b3Vec3) -> b3Matrix3> =
            c_lib.get(b"b3BoxInertia").expect("Failed to find b3BoxInertia in C lib");

        let rust_box_inertia: Symbol<unsafe extern "C" fn(mass: f32, min: b3Vec3, max: b3Vec3) -> b3Matrix3> =
            rust_lib.get(b"b3BoxInertia").expect("Failed to find b3BoxInertia in Rust lib");

        let mass = 10.0f32;
        let min = b3Vec3 { x: -1.0, y: -2.0, z: -3.0 };
        let max = b3Vec3 { x: 1.0, y: 2.0, z: 3.0 };

        let c_result = c_box_inertia(mass, min, max);
        let rust_result = rust_box_inertia(mass, min, max);

        assert!((c_result.cx.x - rust_result.cx.x).abs() < 1e-4, "cx.x mismatch");
        assert!((c_result.cy.y - rust_result.cy.y).abs() < 1e-4, "cy.y mismatch");
        assert!((c_result.cz.z - rust_result.cz.z).abs() < 1e-4, "cz.z mismatch");

        println!("Test passed: b3BoxInertia matches between C and Rust");
    }
}

#[test]
fn test_cylinder_inertia() {
    unsafe {
        let c_lib = Library::new("./c_lib.so").expect("Failed to load C library");
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        let c_cylinder_inertia: Symbol<unsafe extern "C" fn(mass: f32, radius: f32, height: f32) -> b3Matrix3> =
            c_lib.get(b"b3CylinderInertia").expect("Failed to find b3CylinderInertia in C lib");

        let rust_cylinder_inertia: Symbol<unsafe extern "C" fn(mass: f32, radius: f32, height: f32) -> b3Matrix3> =
            rust_lib.get(b"b3CylinderInertia").expect("Failed to find b3CylinderInertia in Rust lib");

        let mass = 8.0f32;
        let radius = 1.5f32;
        let height = 4.0f32;

        let c_result = c_cylinder_inertia(mass, radius, height);
        let rust_result = rust_cylinder_inertia(mass, radius, height);

        assert!((c_result.cx.x - rust_result.cx.x).abs() < 1e-4, "cx.x mismatch");
        assert!((c_result.cy.y - rust_result.cy.y).abs() < 1e-4, "cy.y mismatch");
        assert!((c_result.cz.z - rust_result.cz.z).abs() < 1e-4, "cz.z mismatch");

        println!("Test passed: b3CylinderInertia matches between C and Rust");
    }
}

#[test]
fn test_compute_cos_sin() {
    unsafe {
        let c_lib = Library::new("./c_lib.so").expect("Failed to load C library");
        let rust_lib = Library::new("./target/release/libtmpsnimecvv.so").expect("Failed to load Rust library");

        let c_cos_sin: Symbol<unsafe extern "C" fn(radians: f32) -> b3CosSin> =
            c_lib.get(b"b3ComputeCosSin").expect("Failed to find b3ComputeCosSin in C lib");

        let rust_cos_sin: Symbol<unsafe extern "C" fn(radians: f32) -> b3CosSin> =
            rust_lib.get(b"b3ComputeCosSin").expect("Failed to find b3ComputeCosSin in Rust lib");

        // Test with various angles
        let angles = [0.0, std::f32::consts::PI / 4.0, std::f32::consts::PI / 2.0, std::f32::consts::PI];
        for angle in angles.iter() {
            let c_result = c_cos_sin(*angle);
            let rust_result = rust_cos_sin(*angle);

            assert!((c_result.cos - rust_result.cos).abs() < 1e-5, "cos mismatch at angle {}", angle);
            assert!((c_result.sin - rust_result.sin).abs() < 1e-5, "sin mismatch at angle {}", angle);
        }

        println!("Test passed: b3ComputeCosSin matches between C and Rust");
    }
}
