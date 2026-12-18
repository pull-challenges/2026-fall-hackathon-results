# These two lines are required for all CMake projects!
cmake_minimum_required(VERSION 3.12)
project(endoh2_josh)

add_executable(driver src/prog.c)

set(TERM_COLS "$ENV{COLUMNS}" CACHE STRING "Terminal width macro (w)")
set(TERM_ROWS "$ENV{LINES}" CACHE STRING "Terminal height macro (h)")

if(NOT TERM_COLS)
    set(TERM_COLS 80)
endif()
if(NOT TERM_ROWS)
    set(TERM_ROWS 24)
endif()

target_compile_definitions(driver PRIVATE
    w=${TERM_COLS}
    h=${TERM_ROWS}
)
