cmake_minimum_required(VERSION 3.16)
project(aurora LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 REQUIRED COMPONENTS Quick Qml Gui Core)

add_executable(aurora main.cpp)
target_include_directories(aurora PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(aurora PRIVATE
    Qt6::Quick Qt6::Qml Qt6::Gui Qt6::Core
    ${CMAKE_CURRENT_SOURCE_DIR}/libaurora.a
    dl pthread m)

set_target_properties(aurora PROPERTIES
    RUNTIME_OUTPUT_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR})
