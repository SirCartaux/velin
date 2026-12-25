cmake_minimum_required(VERSION 3.28)

if(APPLE AND NOT DEFINED CMAKE_OSX_DEPLOYMENT_TARGET)
    set(CMAKE_OSX_DEPLOYMENT_TARGET "14.0" CACHE STRING "Minimum macOS deployment target")
endif()

project(Velin VERSION 0.1.0 LANGUAGES CXX)
if(APPLE)
    enable_language(OBJCXX)
    set(CMAKE_OBJCXX_STANDARD 20)
endif()

include(CTest)

if(BUILD_TESTING)
    find_package(Python3 REQUIRED COMPONENTS Interpreter)
endif()

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

if(NOT CMAKE_CONFIGURATION_TYPES AND NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE "Debug" CACHE STRING "CMake build type" FORCE)
endif()

option(VELIN_WARNINGS_AS_ERRORS "C++ warnings are errors" ON)
option(VELIN_ENABLE_CLANG_TIDY "Use clang-tidy when it is available" OFF)

set(_velin_default_qt_root "")
if(DEFINED ENV{QT_ROOT} AND NOT "$ENV{QT_ROOT}" STREQUAL "")
    set(_velin_default_qt_root "$ENV{QT_ROOT}")
elseif(EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/.tools/Qt/6.8.3/macos")
    set(_velin_default_qt_root "${CMAKE_CURRENT_SOURCE_DIR}/.tools/Qt/6.8.3/macos")
endif()
set(VELIN_QT_ROOT "${_velin_default_qt_root}" CACHE PATH "Qt-6.8.x-Installation")
unset(_velin_default_qt_root)

if(NOT VELIN_QT_ROOT STREQUAL "")
    list(PREPEND CMAKE_PREFIX_PATH "${VELIN_QT_ROOT}")
endif()

set(_velin_qt_components Core Gui Qml Quick Svg)
if(BUILD_TESTING)
    list(APPEND _velin_qt_components QuickTest Test)
endif()
find_package(Qt6 6.8 REQUIRED COMPONENTS ${_velin_qt_components})
unset(_velin_qt_components)

if(Qt6_VERSION VERSION_LESS 6.8 OR Qt6_VERSION VERSION_GREATER_EQUAL 6.9)
    message(FATAL_ERROR "Vélin benötigt Qt 6.8.x; gefunden wurde Qt ${Qt6_VERSION}.")
endif()

# Qt 6.8 links apps against the deprecated AGL framework through WrapOpenGL.
# macOS 27 ships AGL only in the dynamic loader cache and no longer provides a
# linkable SDK stub. QtGui still declares AGL as a runtime dependency, so the
# app does not need to repeat that link flag. Remove only this stale interface
# if the SDK cannot provide it.
if(APPLE AND TARGET WrapOpenGL::WrapOpenGL)
    get_target_property(_velin_wrap_open_gl_libs WrapOpenGL::WrapOpenGL INTERFACE_LINK_LIBRARIES)
    if(_velin_wrap_open_gl_libs)
        list(FILTER _velin_wrap_open_gl_libs EXCLUDE REGEX "AGL\\.framework$")
        set_target_properties(WrapOpenGL::WrapOpenGL PROPERTIES
            INTERFACE_LINK_LIBRARIES "${_velin_wrap_open_gl_libs}"
        )
    endif()
    unset(_velin_wrap_open_gl_libs)
endif()

qt_standard_project_setup(REQUIRES 6.8)

if(VELIN_ENABLE_CLANG_TIDY)
    find_program(VELIN_CLANG_TIDY_EXECUTABLE NAMES clang-tidy REQUIRED)
    set(CMAKE_CXX_CLANG_TIDY "${VELIN_CLANG_TIDY_EXECUTABLE}")
endif()

function(velin_enable_warnings target)
    if(MSVC)
        target_compile_options(${target} PRIVATE /W4 /permissive- /utf-8)
        if(VELIN_WARNINGS_AS_ERRORS)
            target_compile_options(${target} PRIVATE /WX)
        endif()
    else()
        target_compile_options(
            ${target}
            PRIVATE
                -Wall
                -Wextra
                -Wpedantic
                -Wconversion
                -Wsign-conversion
                -Wshadow
                -Wnon-virtual-dtor
        )
        if(VELIN_WARNINGS_AS_ERRORS)
            target_compile_options(${target} PRIVATE -Werror)
        endif()
    endif()
endfunction()

include(cmake/VelinRust.cmake)

message(STATUS "Vélin Qt: ${Qt6_VERSION} (${VELIN_QT_ROOT})")
message(STATUS "Vélin C++: ${CMAKE_CXX_COMPILER_ID} ${CMAKE_CXX_COMPILER_VERSION}")
message(STATUS "Vélin CMake-Buildtyp: ${CMAKE_BUILD_TYPE}")

add_subdirectory(apps/velin-desktop)

if(BUILD_TESTING)
    add_subdirectory(tests)
endif()
