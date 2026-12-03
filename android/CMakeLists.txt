cmake_minimum_required(VERSION 3.22)
project(platform_native LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(platform_native SHARED
    ratchet.cpp
    crypto.cpp
    quic_client.cpp
    plugin_loader.cpp
    anti_debug.cpp
    memory_wipe.cpp
    jni_bridge.cpp
)

find_library(log-lib log)
target_link_libraries(platform_native ${log-lib} ssl crypto)
