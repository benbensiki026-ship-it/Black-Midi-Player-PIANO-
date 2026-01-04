cmake_minimum_required(VERSION 3.10)
project(PianoAudioEngine)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# Main library
add_library(piano_audio
    src/midi_parser.cpp
    src/audio_synthesizer.cpp
)

target_include_directories(piano_audio PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/src)

# Optional: Build shared library for Rust FFI
add_library(piano_audio_shared SHARED
    src/midi_parser.cpp
    src/audio_synthesizer.cpp
)

target_include_directories(piano_audio_shared PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/src)
target_compile_options(piano_audio_shared PRIVATE -fPIC)

# Optional: Example executable
add_executable(piano_test examples/test_audio.cpp)
target_link_libraries(piano_test piano_audio)
