// Include modules for each C file translation
mod prog;  // Translation of src/prog.c
mod debug_trace;  // Debug tracing module
mod test_maze;  // Test maze module
mod dump_values;  // Dump values module
mod trace_phase2;  // Trace phase 2 module
#[allow(non_upper_case_globals, dead_code)]
mod cmake_compiler_id_328;  // Translation of build-dir/.../CMakeCCompilerId.c
#[allow(non_upper_case_globals, dead_code)]
mod cmake_compiler_id_412;  // Translation of build/.../CMakeCCompilerId.c

fn main() {
    // Run debug trace if DEBUG_TRACE env var is set
    if std::env::var("DEBUG_TRACE").is_ok() {
        debug_trace::debug_trace();
    } else if std::env::var("TEST_MAZE").is_ok() {
        test_maze::test_maze();
    } else if std::env::var("DUMP_VALUES").is_ok() {
        dump_values::dump_values();
    } else if std::env::var("TRACE_PHASE2").is_ok() {
        trace_phase2::trace_phase2();
    } else {
        // Run the prog.c program
        prog::run_prog();
    }
}
