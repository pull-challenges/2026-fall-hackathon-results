# These two lines are required for all CMake projects!
cmake_minimum_required(VERSION 3.12)
project(cesmoak_prog_josh)

add_executable(driver src/prog.c)

# Needed on POSIX/glibc systems for drand48()
target_compile_definitions(driver PRIVATE _XOPEN_SOURCE=500)

# Link libm for sin, cos, log, pow, fmod, sqrt, cabs, cexp, cpow
target_link_libraries(driver PRIVATE m)

#target_compile_options(driver PRIVATE
#    $<$<COMPILE_LANGUAGE:C>:-include;stdio.h;-include;stdlib.h;-include;string.h;-include;math.h;-include;complex.h>
#)
