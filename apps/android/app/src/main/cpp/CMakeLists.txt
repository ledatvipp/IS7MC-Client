cmake_minimum_required(VERSION 3.22.1)
project(is7mc_android_jni C)

set(RUST_LIB_PATH "${CMAKE_CURRENT_SOURCE_DIR}/../jniLibs/${ANDROID_ABI}/libandroid_jni.so")

if(EXISTS "${RUST_LIB_PATH}")
    add_library(android_jni SHARED IMPORTED)
    set_target_properties(android_jni PROPERTIES IMPORTED_LOCATION "${RUST_LIB_PATH}" IMPORTED_NO_SONAME TRUE)

    add_library(is7mc_android_jni SHARED is7mc_jni_bridge.c)
    target_link_libraries(is7mc_android_jni android_jni log)
else()
    message(STATUS "Skipping libis7mc_android_jni: ${RUST_LIB_PATH} not found. Build crates/android-jni with cargo-ndk first.")
endif()
