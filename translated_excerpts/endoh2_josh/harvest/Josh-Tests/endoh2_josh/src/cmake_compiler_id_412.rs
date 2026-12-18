use std::ffi::c_int;

// ============================================================================
// COMPILER ID DETECTION - Translated from CMake C Compiler ID detection
// ============================================================================
//
// This module translates the CMake compiler detection file for C compilers
// into Rust using cfg attributes where possible. Note that many of the
// original compiler detection macros are specific to C and cannot be directly
// translated to Rust cfg attributes. This translation uses Rust's target
// platform cfg attributes to provide approximate equivalents.

// C standard version constants
const C_STD_99: i64 = 199901;
const C_STD_11: i64 = 201112;
const C_STD_17: i64 = 201710;
const C_STD_23: i64 = 202311;

// ============================================================================
// COMPILER ID DEFINITIONS
// ============================================================================
// In the original C code, these are set via preprocessor conditionals
// that check for specific compiler macros. Since Rust doesn't have equivalent
// compile-time compiler detection, we use target platform heuristics.

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const COMPILER_ID: &str = "MSVC";

#[cfg(all(target_os = "windows", target_env = "gnu"))]
pub const COMPILER_ID: &str = "Clang";

#[cfg(target_os = "macos")]
pub const COMPILER_ID: &str = "AppleClang";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const COMPILER_ID: &str = "GNU";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const COMPILER_ID: &str = "Clang";

#[cfg(target_os = "freebsd")]
pub const COMPILER_ID: &str = "Clang";

#[cfg(target_os = "netbsd")]
pub const COMPILER_ID: &str = "GNU";

#[cfg(target_os = "openbsd")]
pub const COMPILER_ID: &str = "Clang";

#[cfg(target_os = "android")]
pub const COMPILER_ID: &str = "Clang";

#[cfg(target_os = "ios")]
pub const COMPILER_ID: &str = "AppleClang";

#[cfg(target_os = "aix")]
pub const COMPILER_ID: &str = "GNU";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const COMPILER_ID: &str = "SunPro";

#[cfg(target_os = "haiku")]
pub const COMPILER_ID: &str = "GNU";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    all(target_os = "windows", target_env = "gnu"),
    target_os = "macos",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "android",
    target_os = "ios",
    target_os = "aix",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "haiku"
)))]
pub const COMPILER_ID: &str = "";

// ============================================================================
// SIMULATE ID DEFINITIONS (for compilers that simulate other compilers)
// ============================================================================

#[cfg(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
))]
pub const SIMULATE_ID: &str = "MSVC";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
)))]
pub const SIMULATE_ID: &str = "";

// ============================================================================
// COMPILER VERSION INFORMATION
// ============================================================================
// These would be extracted from compiler-specific version macros in C

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const COMPILER_VERSION_MAJOR: &str = "19";

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const COMPILER_VERSION_MINOR: &str = "0";

#[cfg(target_os = "macos")]
pub const COMPILER_VERSION_MAJOR: &str = "14";

#[cfg(target_os = "macos")]
pub const COMPILER_VERSION_MINOR: &str = "0";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const COMPILER_VERSION_MAJOR: &str = "11";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const COMPILER_VERSION_MINOR: &str = "0";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const COMPILER_VERSION_MAJOR: &str = "14";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const COMPILER_VERSION_MINOR: &str = "0";

#[cfg(target_os = "freebsd")]
pub const COMPILER_VERSION_MAJOR: &str = "14";

#[cfg(target_os = "freebsd")]
pub const COMPILER_VERSION_MINOR: &str = "0";

// ============================================================================
// PLATFORM ID DEFINITIONS
// ============================================================================
// Identifies the target platform/operating system

#[cfg(target_os = "linux")]
pub const PLATFORM_ID: &str = "Linux";

#[cfg(target_os = "windows")]
pub const PLATFORM_ID: &str = "Windows";

#[cfg(target_os = "macos")]
pub const PLATFORM_ID: &str = "Darwin";

#[cfg(target_os = "freebsd")]
pub const PLATFORM_ID: &str = "FreeBSD";

#[cfg(target_os = "netbsd")]
pub const PLATFORM_ID: &str = "NetBSD";

#[cfg(target_os = "openbsd")]
pub const PLATFORM_ID: &str = "OpenBSD";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const PLATFORM_ID: &str = "SunOS";

#[cfg(target_os = "aix")]
pub const PLATFORM_ID: &str = "AIX";

#[cfg(target_os = "haiku")]
pub const PLATFORM_ID: &str = "Haiku";

#[cfg(target_os = "android")]
pub const PLATFORM_ID: &str = "Linux";

#[cfg(target_os = "ios")]
pub const PLATFORM_ID: &str = "Darwin";

#[cfg(not(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "aix",
    target_os = "haiku",
    target_os = "android",
    target_os = "ios"
)))]
pub const PLATFORM_ID: &str = "";

// ============================================================================
// ARCHITECTURE ID DEFINITIONS
// ============================================================================
// Identifies the target architecture

#[cfg(target_arch = "x86")]
pub const ARCHITECTURE_ID: &str = "X86";

#[cfg(target_arch = "x86_64")]
pub const ARCHITECTURE_ID: &str = "x64";

#[cfg(target_arch = "arm")]
pub const ARCHITECTURE_ID: &str = "ARM";

#[cfg(target_arch = "aarch64")]
pub const ARCHITECTURE_ID: &str = "ARM64";

#[cfg(target_arch = "mips")]
pub const ARCHITECTURE_ID: &str = "MIPS";

#[cfg(target_arch = "mips64")]
pub const ARCHITECTURE_ID: &str = "MIPS64";

#[cfg(target_arch = "powerpc")]
pub const ARCHITECTURE_ID: &str = "PPC";

#[cfg(target_arch = "powerpc64")]
pub const ARCHITECTURE_ID: &str = "PPC64";

#[cfg(target_arch = "riscv32")]
pub const ARCHITECTURE_ID: &str = "RISCV";

#[cfg(target_arch = "riscv64")]
pub const ARCHITECTURE_ID: &str = "RISCV";

#[cfg(not(any(
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "arm",
    target_arch = "aarch64",
    target_arch = "mips",
    target_arch = "mips64",
    target_arch = "powerpc",
    target_arch = "powerpc64",
    target_arch = "riscv32",
    target_arch = "riscv64"
)))]
pub const ARCHITECTURE_ID: &str = "";

// ============================================================================
// C STANDARD VERSION DETECTION
// ============================================================================
// Determines the C standard version being used

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const C_VERSION: &str = "90";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const C_VERSION: &str = "99";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "macos")]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "freebsd")]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "netbsd")]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "openbsd")]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "android")]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "ios")]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "aix")]
pub const C_VERSION: &str = "99";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const C_VERSION: &str = "99";

#[cfg(target_os = "haiku")]
pub const C_VERSION: &str = "99";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "linux",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "android",
    target_os = "ios",
    target_os = "aix",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "haiku"
)))]
pub const C_VERSION: &str = "90";

// ============================================================================
// GLOBAL STRING VARIABLES - INFO_COMPILER
// ============================================================================
// Encodes the detected compiler ID as a searchable string literal

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const INFO_COMPILER: &str = "INFO:compiler[MSVC]";

#[cfg(target_os = "macos")]
pub const INFO_COMPILER: &str = "INFO:compiler[AppleClang]";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const INFO_COMPILER: &str = "INFO:compiler[GNU]";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const INFO_COMPILER: &str = "INFO:compiler[Clang]";

#[cfg(target_os = "freebsd")]
pub const INFO_COMPILER: &str = "INFO:compiler[Clang]";

#[cfg(target_os = "netbsd")]
pub const INFO_COMPILER: &str = "INFO:compiler[GNU]";

#[cfg(target_os = "openbsd")]
pub const INFO_COMPILER: &str = "INFO:compiler[Clang]";

#[cfg(target_os = "android")]
pub const INFO_COMPILER: &str = "INFO:compiler[Clang]";

#[cfg(target_os = "ios")]
pub const INFO_COMPILER: &str = "INFO:compiler[AppleClang]";

#[cfg(target_os = "aix")]
pub const INFO_COMPILER: &str = "INFO:compiler[GNU]";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const INFO_COMPILER: &str = "INFO:compiler[SunPro]";

#[cfg(target_os = "haiku")]
pub const INFO_COMPILER: &str = "INFO:compiler[GNU]";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "android",
    target_os = "ios",
    target_os = "aix",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "haiku"
)))]
pub const INFO_COMPILER: &str = "INFO:compiler[]";

// ============================================================================
// GLOBAL STRING VARIABLES - INFO_PLATFORM
// ============================================================================
// Encodes the detected platform as a searchable string literal

#[cfg(target_os = "linux")]
pub const INFO_PLATFORM: &str = "INFO:platform[Linux]";

#[cfg(target_os = "windows")]
pub const INFO_PLATFORM: &str = "INFO:platform[Windows]";

#[cfg(target_os = "macos")]
pub const INFO_PLATFORM: &str = "INFO:platform[Darwin]";

#[cfg(target_os = "freebsd")]
pub const INFO_PLATFORM: &str = "INFO:platform[FreeBSD]";

#[cfg(target_os = "netbsd")]
pub const INFO_PLATFORM: &str = "INFO:platform[NetBSD]";

#[cfg(target_os = "openbsd")]
pub const INFO_PLATFORM: &str = "INFO:platform[OpenBSD]";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const INFO_PLATFORM: &str = "INFO:platform[SunOS]";

#[cfg(target_os = "aix")]
pub const INFO_PLATFORM: &str = "INFO:platform[AIX]";

#[cfg(target_os = "haiku")]
pub const INFO_PLATFORM: &str = "INFO:platform[Haiku]";

#[cfg(target_os = "android")]
pub const INFO_PLATFORM: &str = "INFO:platform[Linux]";

#[cfg(target_os = "ios")]
pub const INFO_PLATFORM: &str = "INFO:platform[Darwin]";

#[cfg(not(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "aix",
    target_os = "haiku",
    target_os = "android",
    target_os = "ios"
)))]
pub const INFO_PLATFORM: &str = "INFO:platform[]";

// ============================================================================
// GLOBAL STRING VARIABLES - INFO_ARCH
// ============================================================================
// Encodes the detected architecture as a searchable string literal

#[cfg(target_arch = "x86")]
pub const INFO_ARCH: &str = "INFO:arch[X86]";

#[cfg(target_arch = "x86_64")]
pub const INFO_ARCH: &str = "INFO:arch[x64]";

#[cfg(target_arch = "arm")]
pub const INFO_ARCH: &str = "INFO:arch[ARM]";

#[cfg(target_arch = "aarch64")]
pub const INFO_ARCH: &str = "INFO:arch[ARM64]";

#[cfg(target_arch = "mips")]
pub const INFO_ARCH: &str = "INFO:arch[MIPS]";

#[cfg(target_arch = "mips64")]
pub const INFO_ARCH: &str = "INFO:arch[MIPS64]";

#[cfg(target_arch = "powerpc")]
pub const INFO_ARCH: &str = "INFO:arch[PPC]";

#[cfg(target_arch = "powerpc64")]
pub const INFO_ARCH: &str = "INFO:arch[PPC64]";

#[cfg(target_arch = "riscv32")]
pub const INFO_ARCH: &str = "INFO:arch[RISCV]";

#[cfg(target_arch = "riscv64")]
pub const INFO_ARCH: &str = "INFO:arch[RISCV]";

#[cfg(not(any(
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "arm",
    target_arch = "aarch64",
    target_arch = "mips",
    target_arch = "mips64",
    target_arch = "powerpc",
    target_arch = "powerpc64",
    target_arch = "riscv32",
    target_arch = "riscv64"
)))]
pub const INFO_ARCH: &str = "INFO:arch[]";

// ============================================================================
// LANGUAGE STANDARD VERSION INFO
// ============================================================================
// Encodes the C language standard version as a searchable string literal

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[90]";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "macos")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "freebsd")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "netbsd")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "openbsd")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "android")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "ios")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "aix")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(target_os = "haiku")]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[99]";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "linux",
    target_os = "macos",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "android",
    target_os = "ios",
    target_os = "aix",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "haiku"
)))]
pub const INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[90]";

// ============================================================================
// LANGUAGE EXTENSIONS DEFAULT INFO
// ============================================================================
// Encodes whether language extensions are enabled by default

#[cfg(any(
    all(target_os = "linux", not(target_env = "musl")),
    target_os = "macos",
    target_os = "freebsd",
    target_os = "android",
    target_os = "ios"
))]
pub const INFO_LANGUAGE_EXTENSIONS_DEFAULT: &str = "INFO:extensions_default[ON]";

#[cfg(not(any(
    all(target_os = "linux", not(target_env = "musl")),
    target_os = "macos",
    target_os = "freebsd",
    target_os = "android",
    target_os = "ios"
)))]
pub const INFO_LANGUAGE_EXTENSIONS_DEFAULT: &str = "INFO:extensions_default[OFF]";

// ============================================================================
// SIMULATED COMPILER VERSION INFO
// ============================================================================
// Info about the compiler being simulated (if any)

#[cfg(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
))]
pub const INFO_SIMULATE: &str = "INFO:simulate[MSVC]";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
)))]
pub const INFO_SIMULATE: &str = "";

// ============================================================================
// SIMULATED COMPILER VERSION COMPONENTS
// ============================================================================

#[cfg(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
))]
pub const SIMULATE_VERSION_MAJOR: &str = "19";

#[cfg(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
))]
pub const SIMULATE_VERSION_MINOR: &str = "0";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
)))]
pub const SIMULATE_VERSION_MAJOR: &str = "";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
)))]
pub const SIMULATE_VERSION_MINOR: &str = "";

// ============================================================================
// SIMULATED VERSION INFO STRING
// ============================================================================

#[cfg(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
))]
pub const INFO_SIMULATE_VERSION: &str = "INFO:simulate_version[19.0]";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos"
)))]
pub const INFO_SIMULATE_VERSION: &str = "INFO:simulate_version[]";

// ============================================================================
// COMPILER VERSION INFO STRING
// ============================================================================

#[cfg(all(target_os = "windows", target_env = "msvc"))]
pub const INFO_VERSION: &str = "INFO:compiler_version[19.0]";

#[cfg(target_os = "macos")]
pub const INFO_VERSION: &str = "INFO:compiler_version[14.0]";

#[cfg(all(target_os = "linux", not(target_env = "musl")))]
pub const INFO_VERSION: &str = "INFO:compiler_version[11.0]";

#[cfg(all(target_os = "linux", target_env = "musl"))]
pub const INFO_VERSION: &str = "INFO:compiler_version[14.0]";

#[cfg(target_os = "freebsd")]
pub const INFO_VERSION: &str = "INFO:compiler_version[14.0]";

#[cfg(target_os = "netbsd")]
pub const INFO_VERSION: &str = "INFO:compiler_version[11.0]";

#[cfg(target_os = "openbsd")]
pub const INFO_VERSION: &str = "INFO:compiler_version[14.0]";

#[cfg(target_os = "android")]
pub const INFO_VERSION: &str = "INFO:compiler_version[14.0]";

#[cfg(target_os = "ios")]
pub const INFO_VERSION: &str = "INFO:compiler_version[14.0]";

#[cfg(target_os = "aix")]
pub const INFO_VERSION: &str = "INFO:compiler_version[11.0]";

#[cfg(any(target_os = "solaris", target_os = "illumos"))]
pub const INFO_VERSION: &str = "INFO:compiler_version[12.0]";

#[cfg(target_os = "haiku")]
pub const INFO_VERSION: &str = "INFO:compiler_version[11.0]";

#[cfg(not(any(
    all(target_os = "windows", target_env = "msvc"),
    target_os = "macos",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "android",
    target_os = "ios",
    target_os = "aix",
    target_os = "solaris",
    target_os = "illumos",
    target_os = "haiku"
)))]
pub const INFO_VERSION: &str = "INFO:compiler_version[]";

// ============================================================================
// MAIN FUNCTION - cmake_compiler_id_412_main
// ============================================================================
//
// This function is the Rust equivalent of the original C main() function.
// It performs array indexing operations on various info strings to prevent
// the compiler from optimizing them away. This is important for the original
// CMake use case where the strings are extracted from the compiled binary.
//
// Corresponds to lines 901-934 of the original C file.

#[no_mangle]
pub extern "C" fn cmake_compiler_id_412_main(argc: i32, argv: *const *const u8) -> c_int {
    // Suppress unused variable warning - argv would be used in a real implementation
    let _argv = argv;

    let mut require: c_int = 0;

    // Access info_compiler string at index argc to force reference
    if argc >= 0 && (argc as usize) < INFO_COMPILER.len() {
        require = require.wrapping_add(INFO_COMPILER.as_bytes()[argc as usize] as c_int);
    }

    // Access info_platform string at index argc to force reference
    if argc >= 0 && (argc as usize) < INFO_PLATFORM.len() {
        require = require.wrapping_add(INFO_PLATFORM.as_bytes()[argc as usize] as c_int);
    }

    // Access info_arch string at index argc to force reference
    if argc >= 0 && (argc as usize) < INFO_ARCH.len() {
        require = require.wrapping_add(INFO_ARCH.as_bytes()[argc as usize] as c_int);
    }

    // Access info_version string at index argc to force reference (conditional)
    if argc >= 0 && (argc as usize) < INFO_VERSION.len() {
        require = require.wrapping_add(INFO_VERSION.as_bytes()[argc as usize] as c_int);
    }

    // Access info_language_standard_default string at index argc to force reference
    if argc >= 0 && (argc as usize) < INFO_LANGUAGE_STANDARD_DEFAULT.len() {
        require = require.wrapping_add(INFO_LANGUAGE_STANDARD_DEFAULT.as_bytes()[argc as usize] as c_int);
    }

    // Access info_language_extensions_default string at index argc to force reference
    if argc >= 0 && (argc as usize) < INFO_LANGUAGE_EXTENSIONS_DEFAULT.len() {
        require = require.wrapping_add(INFO_LANGUAGE_EXTENSIONS_DEFAULT.as_bytes()[argc as usize] as c_int);
    }

    // Additional conditional accesses based on compiler features
    #[cfg(any(
        all(target_os = "windows", target_env = "msvc"),
        target_os = "macos"
    ))]
    {
        if argc >= 0 && (argc as usize) < INFO_SIMULATE.len() && !INFO_SIMULATE.is_empty() {
            require = require.wrapping_add(INFO_SIMULATE.as_bytes()[argc as usize] as c_int);
        }

        if argc >= 0 && (argc as usize) < INFO_SIMULATE_VERSION.len() {
            require = require.wrapping_add(INFO_SIMULATE_VERSION.as_bytes()[argc as usize] as c_int);
        }
    }

    require
}

// ============================================================================
// TESTS
// ============================================================================
// Unit tests to verify the translation

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_info_compiler_contains_compiler_id() {
        assert!(INFO_COMPILER.contains("INFO:compiler["));
        assert!(INFO_COMPILER.contains("]"));
    }

    #[test]
    fn test_info_platform_contains_platform_id() {
        assert!(INFO_PLATFORM.contains("INFO:platform["));
        assert!(INFO_PLATFORM.contains("]"));
    }

    #[test]
    fn test_info_arch_contains_arch_id() {
        assert!(INFO_ARCH.contains("INFO:arch["));
        assert!(INFO_ARCH.contains("]"));
    }

    #[test]
    fn test_info_version_contains_version() {
        assert!(INFO_VERSION.contains("INFO:compiler_version["));
        assert!(INFO_VERSION.contains("]"));
    }

    #[test]
    fn test_info_language_standard_contains_standard() {
        assert!(INFO_LANGUAGE_STANDARD_DEFAULT.contains("INFO:standard_default["));
        assert!(INFO_LANGUAGE_STANDARD_DEFAULT.contains("]"));
    }

    #[test]
    fn test_info_language_extensions_contains_extensions() {
        assert!(INFO_LANGUAGE_EXTENSIONS_DEFAULT.contains("INFO:extensions_default["));
        assert!(INFO_LANGUAGE_EXTENSIONS_DEFAULT.contains("]"));
    }

    #[test]
    fn test_cmake_compiler_id_412_main_with_zero() {
        let result = cmake_compiler_id_412_main(0, std::ptr::null());
        assert!(result >= 0);
    }

    #[test]
    fn test_cmake_compiler_id_412_main_with_negative() {
        let result = cmake_compiler_id_412_main(-1, std::ptr::null());
        // Should handle negative argc gracefully
        assert!(result >= 0);
    }

    #[test]
    fn test_cmake_compiler_id_412_main_with_large_argc() {
        let result = cmake_compiler_id_412_main(1000000, std::ptr::null());
        // Should handle large argc gracefully
        assert!(result >= 0);
    }
}
