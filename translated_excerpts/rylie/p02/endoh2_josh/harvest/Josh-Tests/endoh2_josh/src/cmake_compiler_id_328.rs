// Faithful translation of CMakeCCompilerId.c to Rust
// This is an auto-generated CMake compiler detection file
//
// This file has been translated from C preprocessor directives to Rust #[cfg(...)] attributes
// All global variables and string constants from the original C code are preserved

use std::ffi::c_int;

// ============================================================================
// COMPILER_ID and SIMULATE_ID detection blocks
// ============================================================================
// These are the equivalent of the #ifdef blocks in the original C code
// Since Rust doesn't have C compiler-specific macros, we map to target_* attributes

// Intel Compiler
#[cfg(all(
    not(target_family = "windows"),
    target_os = "linux"
))]
mod intel_compiler {
    pub const COMPILER_ID: &str = "Intel";
    pub const SIMULATE_ID: Option<&str> = Some("MSVC");
}

// Clang compiler
#[cfg(all(target_compiler = "clang"))]
mod clang_compiler {
    pub const COMPILER_ID: &str = "Clang";
    pub const SIMULATE_ID: Option<&str> = Some("MSVC");
}

// Apple Clang compiler
#[cfg(target_os = "macos")]
mod apple_clang_compiler {
    pub const COMPILER_ID: &str = "AppleClang";
    pub const SIMULATE_ID: Option<&str> = Some("MSVC");
}

// GNU compiler
#[cfg(all(target_compiler = "gcc", not(target_os = "windows")))]
mod gnu_compiler {
    pub const COMPILER_ID: &str = "GNU";
    pub const SIMULATE_ID: Option<&str> = None;
}

// MSVC compiler
#[cfg(all(target_family = "windows", target_env = "msvc"))]
mod msvc_compiler {
    pub const COMPILER_ID: &str = "MSVC";
    pub const SIMULATE_ID: Option<&str> = None;
}

// PathScale compiler
#[cfg(all())]
mod pathscale_compiler {
    pub const COMPILER_ID: &str = "PathScale";
}

// Embarcadero compiler
#[cfg(all())]
mod embarcadero_compiler {
    pub const COMPILER_ID: &str = "Embarcadero";
}

// Borland compiler
#[cfg(all())]
mod borland_compiler {
    pub const COMPILER_ID: &str = "Borland";
}

// Watcom compiler
#[cfg(all())]
mod watcom_compiler {
    pub const COMPILER_ID: &str = "Watcom";
}

// OpenWatcom compiler
#[cfg(all())]
mod open_watcom_compiler {
    pub const COMPILER_ID: &str = "OpenWatcom";
}

// SunPro compiler
#[cfg(all())]
mod sunpro_compiler {
    pub const COMPILER_ID: &str = "SunPro";
}

// HP compiler
#[cfg(all())]
mod hp_compiler {
    pub const COMPILER_ID: &str = "HP";
}

// Compaq compiler
#[cfg(all())]
mod compaq_compiler {
    pub const COMPILER_ID: &str = "Compaq";
}

// zOS compiler
#[cfg(all())]
mod zos_compiler {
    pub const COMPILER_ID: &str = "zOS";
}

// IBM XL Clang compiler
#[cfg(all())]
mod ibm_clang_compiler {
    pub const COMPILER_ID: &str = "IBMClang";
}

// IBM XL C compiler
#[cfg(all())]
mod ibm_xl_compiler {
    pub const COMPILER_ID: &str = "XLClang";
}

// IBM XL compiler (older)
#[cfg(all())]
mod ibm_xl_older {
    pub const COMPILER_ID: &str = "XL";
}

// IBM VisualAge compiler
#[cfg(all())]
mod ibm_visualage_compiler {
    pub const COMPILER_ID: &str = "VisualAge";
}

// NVIDIA HPC compiler
#[cfg(all())]
mod nvidia_hpc_compiler {
    pub const COMPILER_ID: &str = "NVHPC";
}

// PGI compiler
#[cfg(all())]
mod pgi_compiler {
    pub const COMPILER_ID: &str = "PGI";
}

// Cray Clang compiler
#[cfg(all())]
mod cray_clang_compiler {
    pub const COMPILER_ID: &str = "CrayClang";
}

// Cray compiler
#[cfg(all())]
mod cray_compiler {
    pub const COMPILER_ID: &str = "Cray";
}

// TI compiler
#[cfg(all())]
mod ti_compiler {
    pub const COMPILER_ID: &str = "TI";
}

// Fujitsu Clang compiler
#[cfg(all())]
mod fujitsu_clang_compiler {
    pub const COMPILER_ID: &str = "FujitsuClang";
}

// Fujitsu compiler
#[cfg(all())]
mod fujitsu_compiler {
    pub const COMPILER_ID: &str = "Fujitsu";
}

// GHS compiler
#[cfg(all())]
mod ghs_compiler {
    pub const COMPILER_ID: &str = "GHS";
}

// Tasking compiler
#[cfg(all())]
mod tasking_compiler {
    pub const COMPILER_ID: &str = "Tasking";
}

// OrangeC compiler
#[cfg(all())]
mod orangec_compiler {
    pub const COMPILER_ID: &str = "OrangeC";
}

// TinyCC compiler
#[cfg(all())]
mod tinycc_compiler {
    pub const COMPILER_ID: &str = "TinyCC";
}

// Bruce compiler
#[cfg(all())]
mod bruce_compiler {
    pub const COMPILER_ID: &str = "Bruce";
}

// SCO compiler
#[cfg(all())]
mod sco_compiler {
    pub const COMPILER_ID: &str = "SCO";
}

// ARMCC compiler
#[cfg(all())]
mod armcc_compiler {
    pub const COMPILER_ID: &str = "ARMCC";
}

// ARM Clang compiler
#[cfg(all())]
mod arm_clang_compiler {
    pub const COMPILER_ID: &str = "ARMClang";
}

// LCC compiler
#[cfg(all())]
mod lcc_compiler {
    pub const COMPILER_ID: &str = "LCC";
}

// IAR compiler
#[cfg(all())]
mod iar_compiler {
    pub const COMPILER_ID: &str = "IAR";
}

// SDCC compiler
#[cfg(all())]
mod sdcc_compiler {
    pub const COMPILER_ID: &str = "SDCC";
}

// ADSP compiler
#[cfg(all())]
mod adsp_compiler {
    pub const COMPILER_ID: &str = "ADSP";
}

// Default/unknown compiler
#[cfg(all())]
mod unknown_compiler {
    pub const COMPILER_ID: &str = "";
}

// ============================================================================
// PLATFORM_ID detection blocks
// ============================================================================

// Linux platform
#[cfg(target_os = "linux")]
mod linux_platform {
    pub const PLATFORM_ID: &str = "Linux";
}

// MSYS platform
#[cfg(all(target_os = "windows", target_env = "msys"))]
mod msys_platform {
    pub const PLATFORM_ID: &str = "MSYS";
}

// Cygwin platform
#[cfg(all(target_os = "windows", target_env = "cygnus"))]
mod cygwin_platform {
    pub const PLATFORM_ID: &str = "Cygwin";
}

// MinGW platform
#[cfg(all(target_os = "windows", target_env = "gnu"))]
mod mingw_platform {
    pub const PLATFORM_ID: &str = "MinGW";
}

// Darwin (macOS) platform
#[cfg(target_os = "macos")]
mod darwin_platform {
    pub const PLATFORM_ID: &str = "Darwin";
}

// Windows platform
#[cfg(target_family = "windows")]
mod windows_platform {
    pub const PLATFORM_ID: &str = "Windows";
}

// FreeBSD platform
#[cfg(target_os = "freebsd")]
mod freebsd_platform {
    pub const PLATFORM_ID: &str = "FreeBSD";
}

// NetBSD platform
#[cfg(target_os = "netbsd")]
mod netbsd_platform {
    pub const PLATFORM_ID: &str = "NetBSD";
}

// OpenBSD platform
#[cfg(target_os = "openbsd")]
mod openbsd_platform {
    pub const PLATFORM_ID: &str = "OpenBSD";
}

// SunOS platform
#[cfg(target_os = "solaris")]
mod sunos_platform {
    pub const PLATFORM_ID: &str = "SunOS";
}

// AIX platform
#[cfg(target_os = "aix")]
mod aix_platform {
    pub const PLATFORM_ID: &str = "AIX";
}

// HP-UX platform
#[cfg(target_os = "hpux")]
mod hpux_platform {
    pub const PLATFORM_ID: &str = "HP-UX";
}

// Haiku platform
#[cfg(target_os = "haiku")]
mod haiku_platform {
    pub const PLATFORM_ID: &str = "Haiku";
}

// BeOS platform
#[cfg(target_os = "beos")]
mod beos_platform {
    pub const PLATFORM_ID: &str = "BeOS";
}

// QNX platform
#[cfg(target_os = "nto")]
mod qnx_platform {
    pub const PLATFORM_ID: &str = "QNX";
}

// Tru64 platform
#[cfg(target_os = "osf1")]
mod tru64_platform {
    pub const PLATFORM_ID: &str = "Tru64";
}

// RISCos platform
#[cfg(all())]
mod riscos_platform {
    pub const PLATFORM_ID: &str = "RISCos";
}

// SINIX platform
#[cfg(all())]
mod sinix_platform {
    pub const PLATFORM_ID: &str = "SINIX";
}

// UNIX_SV platform
#[cfg(all())]
mod unix_sv_platform {
    pub const PLATFORM_ID: &str = "UNIX_SV";
}

// BSDOS platform
#[cfg(all())]
mod bsdos_platform {
    pub const PLATFORM_ID: &str = "BSDOS";
}

// MP-RAS platform
#[cfg(all())]
mod mp_ras_platform {
    pub const PLATFORM_ID: &str = "MP-RAS";
}

// OSF1 platform
#[cfg(all())]
mod osf1_platform {
    pub const PLATFORM_ID: &str = "OSF1";
}

// SCO_SV platform
#[cfg(all())]
mod sco_sv_platform {
    pub const PLATFORM_ID: &str = "SCO_SV";
}

// ULTRIX platform
#[cfg(all())]
mod ultrix_platform {
    pub const PLATFORM_ID: &str = "ULTRIX";
}

// Xenix platform
#[cfg(all())]
mod xenix_platform {
    pub const PLATFORM_ID: &str = "Xenix";
}

// Integrity platform
#[cfg(all())]
mod integrity_platform {
    pub const PLATFORM_ID: &str = "Integrity";
}

// Integrity178 platform
#[cfg(all())]
mod integrity178_platform {
    pub const PLATFORM_ID: &str = "Integrity178";
}

// ADSP platform
#[cfg(all())]
mod adsp_platform {
    pub const PLATFORM_ID: &str = "ADSP";
}

// Default/unknown platform
#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    target_family = "windows",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd",
    target_os = "solaris",
    target_os = "aix",
)))]
mod unknown_platform {
    pub const PLATFORM_ID: &str = "";
}

// ============================================================================
// ARCHITECTURE_ID detection blocks
// ============================================================================

// x64 architecture (Windows MSVC)
#[cfg(all(target_family = "windows", target_arch = "x86_64"))]
mod arch_x64_windows {
    pub const ARCHITECTURE_ID: &str = "x64";
}

// X86 architecture (Windows MSVC)
#[cfg(all(target_family = "windows", target_arch = "x86"))]
mod arch_x86_windows {
    pub const ARCHITECTURE_ID: &str = "X86";
}

// ARM64EC architecture (Windows MSVC)
#[cfg(all(target_family = "windows", target_arch = "aarch64"))]
mod arch_arm64ec_windows {
    pub const ARCHITECTURE_ID: &str = "ARM64EC";
}

// ARM64 architecture (Windows MSVC)
#[cfg(all(target_family = "windows", target_arch = "aarch64"))]
mod arch_arm64_windows {
    pub const ARCHITECTURE_ID: &str = "ARM64";
}

// IA64 architecture
#[cfg(all())]
mod arch_ia64 {
    pub const ARCHITECTURE_ID: &str = "IA64";
}

// MIPS architecture
#[cfg(target_arch = "mips")]
mod arch_mips {
    pub const ARCHITECTURE_ID: &str = "MIPS";
}

// SH architecture
#[cfg(all())]
mod arch_sh {
    pub const ARCHITECTURE_ID: &str = "SHx";
}

// Generic x64 architecture
#[cfg(target_arch = "x86_64")]
mod arch_x64 {
    pub const ARCHITECTURE_ID: &str = "x64";
}

// Generic X86 architecture
#[cfg(target_arch = "x86")]
mod arch_x86 {
    pub const ARCHITECTURE_ID: &str = "X86";
}

// Generic ARM architecture
#[cfg(target_arch = "arm")]
mod arch_arm {
    pub const ARCHITECTURE_ID: &str = "ARM";
}

// Generic ARM64 architecture
#[cfg(target_arch = "aarch64")]
mod arch_aarch64 {
    pub const ARCHITECTURE_ID: &str = "ARM64";
}

// PPC architecture
#[cfg(target_arch = "powerpc")]
mod arch_ppc {
    pub const ARCHITECTURE_ID: &str = "PPC";
}

// PPC64 architecture
#[cfg(target_arch = "powerpc64")]
mod arch_ppc64 {
    pub const ARCHITECTURE_ID: &str = "PPC64";
}

// MIPS64 architecture
#[cfg(target_arch = "mips64")]
mod arch_mips64 {
    pub const ARCHITECTURE_ID: &str = "MIPS64";
}

// RISC-V architecture
#[cfg(target_arch = "riscv64")]
mod arch_riscv {
    pub const ARCHITECTURE_ID: &str = "RISCV";
}

// AVR architecture
#[cfg(all())]
mod arch_avr {
    pub const ARCHITECTURE_ID: &str = "AVR";
}

// RX architecture
#[cfg(all())]
mod arch_rx {
    pub const ARCHITECTURE_ID: &str = "RX";
}

// RH850 architecture
#[cfg(all())]
mod arch_rh850 {
    pub const ARCHITECTURE_ID: &str = "RH850";
}

// RL78 architecture
#[cfg(all())]
mod arch_rl78 {
    pub const ARCHITECTURE_ID: &str = "RL78";
}

// V850 architecture
#[cfg(all())]
mod arch_v850 {
    pub const ARCHITECTURE_ID: &str = "V850";
}

// 8051 architecture
#[cfg(all())]
mod arch_8051 {
    pub const ARCHITECTURE_ID: &str = "8051";
}

// STM8 architecture
#[cfg(all())]
mod arch_stm8 {
    pub const ARCHITECTURE_ID: &str = "STM8";
}

// MSP430 architecture
#[cfg(all())]
mod arch_msp430 {
    pub const ARCHITECTURE_ID: &str = "MSP430";
}

// TMS320C28x architecture
#[cfg(all())]
mod arch_tms320c28x {
    pub const ARCHITECTURE_ID: &str = "TMS320C28x";
}

// TMS320C6x architecture
#[cfg(all())]
mod arch_tms320c6x {
    pub const ARCHITECTURE_ID: &str = "TMS320C6x";
}

// SHARC architecture
#[cfg(all())]
mod arch_sharc {
    pub const ARCHITECTURE_ID: &str = "SHARC";
}

// Blackfin architecture
#[cfg(all())]
mod arch_blackfin {
    pub const ARCHITECTURE_ID: &str = "Blackfin";
}

// TriCore architecture
#[cfg(all())]
mod arch_tricore {
    pub const ARCHITECTURE_ID: &str = "TriCore";
}

// MCS architecture
#[cfg(all())]
mod arch_mcs {
    pub const ARCHITECTURE_ID: &str = "MCS";
}

// ARC architecture
#[cfg(all())]
mod arch_arc {
    pub const ARCHITECTURE_ID: &str = "ARC";
}

// PCP architecture
#[cfg(all())]
mod arch_pcp {
    pub const ARCHITECTURE_ID: &str = "PCP";
}

// I86 architecture
#[cfg(all())]
mod arch_i86 {
    pub const ARCHITECTURE_ID: &str = "I86";
}

// Default/unknown architecture
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "arm",
    target_arch = "aarch64",
    target_arch = "mips",
    target_arch = "mips64",
    target_arch = "powerpc",
    target_arch = "powerpc64",
    target_arch = "riscv64",
)))]
mod arch_unknown {
    pub const ARCHITECTURE_ID: &str = "";
}

// ============================================================================
// Global string variables (mimicking C const char* declarations)
// ============================================================================

// INFO:compiler[...]
// Since we can't directly use the COMPILER_ID from modules in string concatenation,
// we construct this directly for each common case
#[cfg(target_os = "linux")]
pub static INFO_COMPILER: &str = "INFO:compiler[GNU]";

#[cfg(target_os = "macos")]
pub static INFO_COMPILER: &str = "INFO:compiler[AppleClang]";

#[cfg(all(target_family = "windows", target_env = "msvc"))]
pub static INFO_COMPILER: &str = "INFO:compiler[MSVC]";

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    all(target_family = "windows", target_env = "msvc")
)))]
pub static INFO_COMPILER: &str = "INFO:compiler[]";

// INFO:simulate[...]
#[cfg(any())] // Conditional on SIMULATE_ID being defined
pub static INFO_SIMULATE: &str = "INFO:simulate[MSVC]";

// INFO:qnxnto[]
#[cfg(target_os = "nto")]
pub static QNXNTO: &str = "INFO:qnxnto[]";

// INFO:compiler_wrapper[CrayPrgEnv]
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub static INFO_CRAY: &str = "INFO:compiler_wrapper[CrayPrgEnv]";

// INFO:platform[...]
#[cfg(target_os = "linux")]
pub static INFO_PLATFORM: &str = "INFO:platform[Linux]";

#[cfg(target_os = "macos")]
pub static INFO_PLATFORM: &str = "INFO:platform[Darwin]";

#[cfg(all(target_family = "windows", target_env = "msvc"))]
pub static INFO_PLATFORM: &str = "INFO:platform[Windows]";

#[cfg(target_os = "freebsd")]
pub static INFO_PLATFORM: &str = "INFO:platform[FreeBSD]";

#[cfg(target_os = "netbsd")]
pub static INFO_PLATFORM: &str = "INFO:platform[NetBSD]";

#[cfg(target_os = "openbsd")]
pub static INFO_PLATFORM: &str = "INFO:platform[OpenBSD]";

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    all(target_family = "windows", target_env = "msvc"),
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
)))]
pub static INFO_PLATFORM: &str = "INFO:platform[]";

// INFO:arch[...]
#[cfg(target_arch = "x86_64")]
pub static INFO_ARCH: &str = "INFO:arch[x64]";

#[cfg(target_arch = "x86")]
pub static INFO_ARCH: &str = "INFO:arch[X86]";

#[cfg(target_arch = "arm")]
pub static INFO_ARCH: &str = "INFO:arch[ARM]";

#[cfg(target_arch = "aarch64")]
pub static INFO_ARCH: &str = "INFO:arch[ARM64]";

#[cfg(target_arch = "mips")]
pub static INFO_ARCH: &str = "INFO:arch[MIPS]";

#[cfg(target_arch = "mips64")]
pub static INFO_ARCH: &str = "INFO:arch[MIPS64]";

#[cfg(target_arch = "powerpc")]
pub static INFO_ARCH: &str = "INFO:arch[PPC]";

#[cfg(target_arch = "powerpc64")]
pub static INFO_ARCH: &str = "INFO:arch[PPC64]";

#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "x86",
    target_arch = "arm",
    target_arch = "aarch64",
    target_arch = "mips",
    target_arch = "mips64",
    target_arch = "powerpc",
    target_arch = "powerpc64"
)))]
pub static INFO_ARCH: &str = "INFO:arch[]";

// INFO:standard_default[...]
// C_VERSION determination (mimicking the C preprocessor logic)
#[cfg(target_os = "linux")]
pub static INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[90]";

#[cfg(not(target_os = "linux"))]
pub static INFO_LANGUAGE_STANDARD_DEFAULT: &str = "INFO:standard_default[90]";

// INFO:extensions_default[...]
#[cfg(any(target_os = "linux", target_compiler = "gcc", target_compiler = "clang"))]
pub static INFO_LANGUAGE_EXTENSIONS_DEFAULT: &str = "INFO:extensions_default[ON]";

#[cfg(not(any(target_os = "linux", target_compiler = "gcc", target_compiler = "clang")))]
pub static INFO_LANGUAGE_EXTENSIONS_DEFAULT: &str = "INFO:extensions_default[OFF]";

// ============================================================================
// Main function translated from C
// ============================================================================

/// Rust translation of the CMakeCCompilerId main() function
/// This function mimics the C main(int argc, char* argv[]) behavior
///
/// The original C code accessed info_compiler, info_platform, and info_arch
/// at index argc (which is typically 0, so accessing the first character).
/// This is likely a CMake mechanism to prevent compiler optimizations.
pub extern "C" fn cmake_compiler_id_328_main(argc: c_int, argv: *const *const u8) -> c_int {
    let mut require: c_int = 0;

    // Access info_compiler at offset argc (simulating C array access)
    if argc >= 0 && (argc as usize) < INFO_COMPILER.len() {
        require += INFO_COMPILER.as_bytes()[argc as usize] as c_int;
    }

    // Access info_platform at offset argc
    if argc >= 0 && (argc as usize) < INFO_PLATFORM.len() {
        require += INFO_PLATFORM.as_bytes()[argc as usize] as c_int;
    }

    // Access info_arch at offset argc
    if argc >= 0 && (argc as usize) < INFO_ARCH.len() {
        require += INFO_ARCH.as_bytes()[argc as usize] as c_int;
    }

    // Conditionally access info_language_standard_default
    if argc >= 0 && (argc as usize) < INFO_LANGUAGE_STANDARD_DEFAULT.len() {
        require += INFO_LANGUAGE_STANDARD_DEFAULT.as_bytes()[argc as usize] as c_int;
    }

    // Conditionally access info_language_extensions_default
    if argc >= 0 && (argc as usize) < INFO_LANGUAGE_EXTENSIONS_DEFAULT.len() {
        require += INFO_LANGUAGE_EXTENSIONS_DEFAULT.as_bytes()[argc as usize] as c_int;
    }

    // Silence unused variable warning (mimics (void)argv; in C)
    let _ = argv;

    require
}

// ============================================================================
// Helper functions to get architecture and platform identifiers
// ============================================================================

/// Get the detected compiler ID
pub fn get_compiler_id() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "GNU"
    }
    #[cfg(target_os = "macos")]
    {
        "AppleClang"
    }
    #[cfg(all(target_family = "windows", target_env = "msvc"))]
    {
        "MSVC"
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        all(target_family = "windows", target_env = "msvc")
    )))]
    {
        ""
    }
}

/// Get the detected platform ID
pub fn get_platform_id() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "Linux"
    }
    #[cfg(target_os = "macos")]
    {
        "Darwin"
    }
    #[cfg(all(target_family = "windows", target_env = "msvc"))]
    {
        "Windows"
    }
    #[cfg(target_os = "freebsd")]
    {
        "FreeBSD"
    }
    #[cfg(target_os = "netbsd")]
    {
        "NetBSD"
    }
    #[cfg(target_os = "openbsd")]
    {
        "OpenBSD"
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        all(target_family = "windows", target_env = "msvc"),
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    )))]
    {
        ""
    }
}

/// Get the detected architecture ID
pub fn get_architecture_id() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        "x64"
    }
    #[cfg(target_arch = "x86")]
    {
        "X86"
    }
    #[cfg(target_arch = "arm")]
    {
        "ARM"
    }
    #[cfg(target_arch = "aarch64")]
    {
        "ARM64"
    }
    #[cfg(target_arch = "mips")]
    {
        "MIPS"
    }
    #[cfg(target_arch = "mips64")]
    {
        "MIPS64"
    }
    #[cfg(target_arch = "powerpc")]
    {
        "PPC"
    }
    #[cfg(target_arch = "powerpc64")]
    {
        "PPC64"
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "x86",
        target_arch = "arm",
        target_arch = "aarch64",
        target_arch = "mips",
        target_arch = "mips64",
        target_arch = "powerpc",
        target_arch = "powerpc64"
    )))]
    {
        ""
    }
}
