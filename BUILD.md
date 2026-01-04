# Piano Application - Build Guide

## System Requirements

- **OS**: Linux (Ubuntu 20.04+, Fedora 33+, or equivalent)
- **Architecture**: x86_64
- **RAM**: 4GB minimum
- **Disk**: 500MB minimum

## Dependencies

### Ubuntu/Debian
```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    cmake \
    libgtk-4-dev \
    libcairo2-dev \
    libglib2.0-dev \
    pkg-config \
    rustc \
    cargo \
    libasound2-dev
```

### Fedora
```bash
sudo dnf install -y \
    gcc \
    g++ \
    cmake \
    gtk4-devel \
    cairo-devel \
    glib2-devel \
    pkgconfig \
    rust \
    cargo \
    alsa-lib-devel
```

## Building the C++ Backend

```bash
cd cpp
mkdir build
cd build
cmake ..
cmake --build . --config Release
cd ../..
```

This generates:
- `libpiano_audio.a` - Static library
- `libpiano_audio_shared.so` - Shared library for Rust FFI

## Building the Rust Frontend

```bash
cd rust
cargo build --release
```

Output binary: `target/release/piano`

## Running the Application

```bash
cd rust
cargo run --release
```

Or directly:
```bash
./rust/target/release/piano
```

## Keyboard Shortcuts

### Playing Notes
- **Z, X, C, V, B, N, M** - White keys (C, D, E, F, G, A, B)
- **A, S, D, F, G** - Black keys (C#, D#, F#, G#, A#)

### Mouse
- Click on piano keys to play
- Release to stop note

## Black MIDI Support

The application handles Black MIDI files (files with many simultaneous notes) by:
- Limiting simultaneous voices to 128 (default)
- Using voice stealing (oldest voice replaced when limit exceeded)
- Efficient event processing

## Troubleshooting

### Build Issues

**CMake not found**: Install cmake
```bash
sudo apt-get install cmake
```

**GTK4 not found**: 
```bash
pkg-config --modversion gtk4
```

**Rust compilation errors**: Update Rust
```bash
rustup update
```

### Runtime Issues

**No sound output**:
1. Check ALSA device: `aplay -l`
2. Check pulse audio: `pulseaudio --check`
3. Verify library permissions

**Slow MIDI playback**:
- Reduce number of simultaneous voices
- Close other audio applications
- Check CPU usage with `top`

## Performance Optimization

### For Black MIDI Files
1. Lower voice count if performance degrades
2. Use simpler waveforms (sine is fastest)
3. Reduce sample rate if needed

### Code Level
- Compile in Release mode (automatically done above)
- Enable LTO in Cargo.toml (enabled by default)
- Use optimized ALSA driver

## Development Notes

### Project Structure
```
piano/
├── cpp/
│   ├── src/
│   │   ├── midi_parser.hpp/cpp
│   │   ├── audio_synthesizer.hpp/cpp
│   │   └── audio_server.hpp
│   ├── examples/
│   │   └── test_audio.cpp
│   └── CMakeLists.txt
├── rust/
│   ├── src/
│   │   ├── ffi.rs (FFI bindings)
│   │   ├── keyboard.rs (Piano UI)
│   │   └── main.rs (Main application)
│   ├── Cargo.toml
│   └── Cargo.lock
└── README.md
```

### Adding New Features

1. **C++ Backend**: Modify `audio_synthesizer.cpp` for new synthesis techniques
2. **Rust Frontend**: Update `main.rs` for new UI elements
3. **FFI**: Update `ffi.rs` for new C++ functions

### Testing

Run individual components:
```bash
# Test MIDI parsing
./cpp/build/piano_test example.mid

# Debug audio output
strace -e trace=write ./rust/target/release/piano
```
