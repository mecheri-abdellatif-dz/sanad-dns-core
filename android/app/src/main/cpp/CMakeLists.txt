cmake_minimum_required(VERSION 3.22.1)
project(sanad_android LANGUAGES CXX)

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Android NDK toolchain
if(ANDROID)
    set(CMAKE_ANDROID_NDK ${CMAKE_ANDROID_NDK})
    set(CMAKE_SYSTEM_NAME Android)
    set(CMAKE_SYSTEM_VERSION ${ANDROID_PLATFORM})
endif()

# Find JNI
find_package(JNI REQUIRED)

# Rust library path - prioritize jniLibs (where CI copies the prebuilt .so files)
# Fall back to cargo-ndk output path for local development
set(RUST_LIB_NAME sanad_android)

# Try jniLibs first (CI), then cargo-ndk output (local)
set(JNI_LIBS_DIR ${CMAKE_SOURCE_DIR}/../jniLibs/${CMAKE_ANDROID_ARCH_ABI})
set(RUST_LIB_JNI ${JNI_LIBS_DIR}/lib${RUST_LIB_NAME}.so)

# Architecture-specific cargo-ndk paths
if(CMAKE_ANDROID_ARCH_ABI STREQUAL "arm64-v8a")
    set(RUST_TARGET_DIR aarch64-linux-android)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "armeabi-v7a")
    set(RUST_TARGET_DIR armv7-linux-androideabi)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "x86_64")
    set(RUST_TARGET_DIR x86_64-linux-android)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "x86")
    set(RUST_TARGET_DIR i686-linux-android)
else()
    message(FATAL_ERROR "Unsupported ABI: ${CMAKE_ANDROID_ARCH_ABI}")
endif()

# Cargo-ndk path (local development)
set(RUST_LIB_DIR_CARGO ${CMAKE_SOURCE_DIR}/../../../../crates/sanad-android/target)
set(RUST_LIB_CARGO_RELEASE ${RUST_LIB_DIR_CARGO}/${RUST_TARGET_DIR}/release/lib${RUST_LIB_NAME}.so)

# Use jniLibs if exists, otherwise cargo-ndk path
if(EXISTS ${RUST_LIB_JNI})
    set(RUST_LIB_RELEASE ${RUST_LIB_JNI})
    message(STATUS "Using prebuilt library from jniLibs: ${RUST_LIB_JNI}")
else()
    set(RUST_LIB_RELEASE ${RUST_LIB_CARGO_RELEASE})
    message(STATUS "Using cargo-ndk library: ${RUST_LIB_CARGO_RELEASE}")
endif()

# Architecture-specific library paths
if(CMAKE_ANDROID_ARCH_ABI STREQUAL "arm64-v8a")
    set(RUST_TARGET_DIR aarch64-linux-android)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "armeabi-v7a")
    set(RUST_TARGET_DIR armv7-linux-androideabi)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "x86_64")
    set(RUST_TARGET_DIR x86_64-linux-android)
elseif(CMAKE_ANDROID_ARCH_ABI STREQUAL "x86")
    set(RUST_TARGET_DIR i686-linux-android)
else()
    message(FATAL_ERROR "Unsupported ABI: ${CMAKE_ANDROID_ARCH_ABI}")
endif()

# Rust library paths
set(RUST_LIB_RELEASE ${RUST_LIB_DIR}/${RUST_TARGET_DIR}/release/lib${RUST_LIB_NAME}.so)
set(RUST_LIB_DEBUG ${RUST_LIB_DIR}/${RUST_TARGET_DIR}/debug/lib${RUST_LIB_NAME}.so)

# Import Rust library as shared library
add_library(${RUST_LIB_NAME} SHARED IMPORTED)
set_target_properties(${RUST_LIB_NAME} PROPERTIES
    IMPORTED_LOCATION_RELEASE ${RUST_LIB_RELEASE}
    IMPORTED_LOCATION_DEBUG ${RUST_LIB_DEBUG}
    INTERFACE_INCLUDE_DIRECTORIES ${CMAKE_SOURCE_DIR}/../../../crates/sanad-android/src
)

# JNI bridge library
add_library(sanad_jni_bridge SHARED
    sanad_jni_bridge.cpp
)

target_include_directories(sanad_jni_bridge PRIVATE
    ${JNI_INCLUDE_DIRS}
    ${CMAKE_SOURCE_DIR}/../../../crates/sanad-android/src
)

target_link_libraries(sanad_jni_bridge
    ${RUST_LIB_NAME}
    ${JNI_LIBRARIES}
    android
    log
)

# Install to jniLibs
set(JNI_LIBS_DIR ${CMAKE_SOURCE_DIR}/../jniLibs/${CMAKE_ANDROID_ARCH_ABI})
add_custom_command(TARGET sanad_jni_bridge POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy_if_different
        $<TARGET_FILE:sanad_jni_bridge>
        ${JNI_LIBS_DIR}/libsanad_jni_bridge.so
    COMMAND ${CMAKE_COMMAND} -E copy_if_different
        $<TARGET_FILE:${RUST_LIB_NAME}>
        ${JNI_LIBS_DIR}/lib${RUST_LIB_NAME}.so
)