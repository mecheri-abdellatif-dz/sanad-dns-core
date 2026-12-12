cmake_minimum_required(VERSION 3.22.1)
project(sanad_jni_bridge LANGUAGES CXX)

# The Rust JNI library is built by Cargo and supplied through src/main/jniLibs.
# This small bridge only owns JNI_OnLoad/JNI_OnUnload; all JNI methods remain in
# libsanad_android.so, so it must not relink or resolve a second Rust library.
add_library(sanad_jni_bridge SHARED
    sanad_jni_bridge.cpp
)

target_compile_features(sanad_jni_bridge PRIVATE cxx_std_17)
target_link_libraries(sanad_jni_bridge
    android
    log
)
