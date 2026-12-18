cmake_minimum_required(VERSION 3.16)

project(main C)

set(CMAKE_C_STANDARD 17)
set(CMAKE_C_STANDARD_REQUIRED ON)

add_executable(driver
    main.c
    types.c
    core.c
    arena_allocator.c
    math_functions.c
)

target_link_libraries(driver PRIVATE m)
