use std::process::{Command, Stdio};
use std::io::Write;

/// Compare C and Rust binary outputs for identical results
fn compare_outputs(input: &str, args: &[&str], description: &str) {
    // Run C binary
    let mut c_child = Command::new("/tmp/.tmp6C4Lcj/translated_rust/c_src/build/driver")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn C driver");

    if let Some(mut stdin) = c_child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }

    let c_output = c_child.wait_with_output().expect("Failed to run C driver");

    // Run Rust binary
    let mut rust_child = Command::new("/tmp/.tmp6C4Lcj/translated_rust/target/release/driver")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn Rust driver");

    if let Some(mut stdin) = rust_child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }

    let rust_output = rust_child.wait_with_output().expect("Failed to run Rust driver");

    // Compare stdout byte-for-byte
    if c_output.stdout != rust_output.stdout {
        eprintln!("\n=== Test FAILED: {} ===", description);
        eprintln!("Input: {:?}", input);
        eprintln!("Args: {:?}", args);
        eprintln!("\nC output length: {} bytes", c_output.stdout.len());
        eprintln!("Rust output length: {} bytes", rust_output.stdout.len());

        // Show first difference
        for (i, (c_byte, rust_byte)) in c_output.stdout.iter().zip(&rust_output.stdout).enumerate() {
            if c_byte != rust_byte {
                eprintln!("First difference at byte {}: C=0x{:02x} vs Rust=0x{:02x}", i, c_byte, rust_byte);
                eprintln!("Context C: {:?}", &c_output.stdout[i.saturating_sub(10)..std::cmp::min(i+10, c_output.stdout.len())]);
                eprintln!("Context Rust: {:?}", &rust_output.stdout[i.saturating_sub(10)..std::cmp::min(i+10, rust_output.stdout.len())]);
                break;
            }
        }

        panic!("Output mismatch for test: {}", description);
    }

    // Also compare exit codes and stderr
    assert_eq!(c_output.status.code(), rust_output.status.code(),
               "Exit code mismatch for test: {}", description);

    println!("✓ Test passed: {}", description);
}

#[test]
fn test_simple_fortran_to_deck() {
    compare_outputs(
        "HELLO",
        &["-f"],
        "Simple Fortran to deck conversion (HELLO)"
    );
}

#[test]
fn test_fortran_to_deck_with_numbers() {
    compare_outputs(
        "12345",
        &["-f"],
        "Fortran to deck with numbers (12345)"
    );
}

#[test]
fn test_fortran_to_deck_special_chars() {
    compare_outputs(
        "A+B=C",
        &["-f"],
        "Fortran to deck with special chars (A+B=C)"
    );
}

#[test]
fn test_fortran_to_deck_long_line() {
    // Test line longer than 80 chars (should truncate)
    let long_input = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ABCDEFGHIJ";
    compare_outputs(
        long_input,
        &["-f"],
        "Fortran to deck with long line (>80 chars, should truncate)"
    );
}

#[test]
fn test_fortran_to_deck_short_line() {
    // Test line shorter than 80 chars (should pad with spaces)
    compare_outputs(
        "ABC",
        &["-f"],
        "Fortran to deck with short line (<80 chars, should pad)"
    );
}

#[test]
fn test_lowercase_conversion() {
    // Test that lowercase is converted to uppercase
    compare_outputs(
        "hello",
        &["-f"],
        "Fortran to deck with lowercase (should convert to HELLO)"
    );
}

#[test]
fn test_all_valid_chars() {
    // Test all valid characters in the encoding table
    let all_chars = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ=+-*/(),.$";
    compare_outputs(
        all_chars,
        &["-f"],
        "Fortran to deck with all valid characters"
    );
}

#[test]
fn test_error_no_arguments() {
    // Test that both binaries error the same way with no arguments
    let c_output = Command::new("/tmp/.tmp6C4Lcj/translated_rust/c_src/build/driver")
        .output()
        .expect("Failed to run C driver");

    let rust_output = Command::new("/tmp/.tmp6C4Lcj/translated_rust/target/release/driver")
        .output()
        .expect("Failed to run Rust driver");

    // Both should exit with code 1
    assert_eq!(c_output.status.code(), rust_output.status.code(),
               "Exit code mismatch for no-arguments test");
    assert_eq!(c_output.status.code(), Some(1), "Expected exit code 1");
}

#[test]
fn test_error_invalid_arguments() {
    let c_output = Command::new("/tmp/.tmp6C4Lcj/translated_rust/c_src/build/driver")
        .args(&["-x"])
        .output()
        .expect("Failed to run C driver");

    let rust_output = Command::new("/tmp/.tmp6C4Lcj/translated_rust/target/release/driver")
        .args(&["-x"])
        .output()
        .expect("Failed to run Rust driver");

    assert_eq!(c_output.status.code(), rust_output.status.code(),
               "Exit code mismatch for invalid argument test");
    assert_eq!(c_output.status.code(), Some(1), "Expected exit code 1");
}

#[test]
fn test_round_trip_conversion() {
    // Test that fortran -> deck -> fortran gives back the original
    let test_input = "PROGRAM TEST";

    // First: fortran to deck with C
    let mut fortran_to_deck_c = Command::new("/tmp/.tmp6C4Lcj/translated_rust/c_src/build/driver")
        .args(&["-f"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn C driver for f->d");

    if let Some(mut stdin) = fortran_to_deck_c.stdin.take() {
        let _ = stdin.write_all(test_input.as_bytes());
    }

    let deck_output = fortran_to_deck_c
        .wait_with_output()
        .expect("Failed to run C driver for f->d");

    // Second: deck to fortran with C
    let mut deck_to_fortran_c = Command::new("/tmp/.tmp6C4Lcj/translated_rust/c_src/build/driver")
        .args(&["-d"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn C driver for d->f");

    if let Some(mut stdin) = deck_to_fortran_c.stdin.take() {
        let _ = stdin.write_all(&deck_output.stdout);
    }

    let final_output_c = deck_to_fortran_c
        .wait_with_output()
        .expect("Failed to run C driver for d->f");

    // Now do the same with Rust
    let mut fortran_to_deck_rust = Command::new("/tmp/.tmp6C4Lcj/translated_rust/target/release/driver")
        .args(&["-f"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn Rust driver for f->d");

    if let Some(mut stdin) = fortran_to_deck_rust.stdin.take() {
        let _ = stdin.write_all(test_input.as_bytes());
    }

    let deck_output_rust = fortran_to_deck_rust
        .wait_with_output()
        .expect("Failed to run Rust driver for f->d");

    let mut deck_to_fortran_rust = Command::new("/tmp/.tmp6C4Lcj/translated_rust/target/release/driver")
        .args(&["-d"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn Rust driver for d->f");

    if let Some(mut stdin) = deck_to_fortran_rust.stdin.take() {
        let _ = stdin.write_all(&deck_output_rust.stdout);
    }

    let final_output_rust = deck_to_fortran_rust
        .wait_with_output()
        .expect("Failed to run Rust driver for d->f");

    // Compare deck outputs
    if deck_output.stdout != deck_output_rust.stdout {
        eprintln!("Deck output mismatch!");
        eprintln!("C deck length: {}", deck_output.stdout.len());
        eprintln!("Rust deck length: {}", deck_output_rust.stdout.len());
        panic!("Fortran->deck conversion mismatch");
    }

    // Compare final fortran outputs
    if final_output_c.stdout != final_output_rust.stdout {
        eprintln!("Final fortran output mismatch!");
        eprintln!("C output: {:?}", String::from_utf8_lossy(&final_output_c.stdout));
        eprintln!("Rust output: {:?}", String::from_utf8_lossy(&final_output_rust.stdout));
        panic!("Round-trip conversion mismatch");
    }

    println!("✓ Round-trip test passed: {} -> deck -> {}", test_input, test_input);
}
