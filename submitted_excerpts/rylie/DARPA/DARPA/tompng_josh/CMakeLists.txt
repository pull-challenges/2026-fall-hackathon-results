# These two lines are required for all CMake projects!
cmake_minimum_required(VERSION 3.12)
project(tompng_josh)

add_executable(driver src/prog.c)
target_link_libraries(driver PRIVATE m)
