# 🎹 Piano Application - Complete Implementation Guide

## Executive Summary

A professional-grade, 128-key MIDI piano synthesizer with Black MIDI support built with:
- **Backend**: C++ (audio synthesis, MIDI parsing)
- **Frontend**: Rust + GTK4 (GUI, real-time controls)
- **Platform**: Linux x86_64
- **Features**: 128 polyphonic voices, 4 waveforms, file I/O, real-time keyboard input

**Total Code**: ~1,500 lines | **Documentation**: ~2,500 lines | **Time to build**: ~10 minutes

---

## 🚀 5-Minute Quick Start

### Prerequisites Check
```bash
# Check you have everything
which gcc g++ cmake rustc cargo
pkg-config --modversion gtk4 2>/dev/null || echo "GTK4 missing"
pkg-config --modversion cairo 2>/dev/null || echo "Cairo missing"
```

### One Command Setup (Ubuntu/Debian)
```bash
sudo apt-get update && \
sudo apt-get install -y build-essential cmake libgtk-4-dev libcairo2-dev rustc cargo libasound2-dev && \
cd piano/cpp && mkdir -p build && cd build && cmake .. && cmake --build . --config Release && cd ../../rust && \
cargo build --release && echo "✓ Build complete!" && ./target/release/piano
```

### Manual Build (Step-by-Step)

**1. Install Dependencies (Ubuntu/Debian)**
```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \      # gcc, g++, make
    cmake \               # Build system
    libgtk-4-dev \        # GTK4 library
    libcairo2-dev \       # Graphics
    pkg-config \          # Package finder
    rustc cargo \         # Rust compiler
    libasound2-dev        # Audio system
```

**2. Build C++ Backend**
```bash
cd piano/cpp
mkdir build
cd build
cmake ..
cmake --build . --config Release
cd ../..
echo "✓ C++ built successfully"
```

**3. Build Rust Frontend**
```bash
cd piano/rust
cargo build --release
cd ..
echo "✓ Rust built successfully"
```

**4. Run Application**
```bash
./piano/rust/target/release/piano
```

**Expected Output**:
- GTK window opens
- Piano keyboard visible
- Control buttons ready
- Status: "Ready"

---

## 📋 Detailed Installation by OS

### Ubuntu 20.04 LTS
```bash
# Update package list
sudo apt-get update

# Core dependencies
sudo apt-get install -y \
    build-essential cmake \
    libgtk-4-dev libcairo2-dev libglib2.0-dev \
    pkg-config \
    rustc cargo \
    libasound2-dev libpulse-dev

# Verify installation
g++ --version
cmake --version
rustc --version
pkg-config --modversion gtk4
```

### Ubuntu 22.04 LTS (Latest)
```bash
# Same as 20.04, GTK4 is default in 22.04
sudo apt-get update
sudo apt-get install -y build-essential cmake libgtk-4-dev libcairo2-dev rustc cargo libasound2-dev

# Build
cd piano/cpp && mkdir build && cd build && cmake .. && cmake --build . --config Release
cd ../../rust && cargo build --release
```

### Fedora 36+
```bash
# Install dependencies
sudo dnf install -y \
    gcc g++ cmake make \
    gtk4-devel cairo-devel glib2-devel \
    pkgconfig \
    rust cargo \
    alsa-lib-devel pulseaudio-devel

# Build (same commands as Ubuntu)
```

### Debian 12 (Bookworm)
```bash
# Install
sudo apt-get update
sudo apt-get install -y \
    build-essential cmake \
    libgtk-4-dev libcairo2-dev \
    rustc cargo \
    libasound2-dev

# Build (same commands as Ubuntu)
```

### openSUSE Leap 15
```bash
# Install
sudo zypper install -y \
    gcc g++ cmake \
    gtk4-devel cairo-devel glib2-devel \
    pkg-config \
    rust cargo \
    alsa-lib-devel

# Build (same commands as Ubuntu)
```

### Arch Linux
```bash
# Install (minimal, most in base)
sudo pacman -Sy base-devel cmake gtk4 cairo rustup

# Build (same commands as Ubuntu)
```

---

## 📁 File Placement Instructions

### Create Project Structure
```bash
# Create directory
mkdir -p ~/projects/piano
cd ~/projects/piano

# Create subdirectories
mkdir -p cpp/src cpp/examples cpp/build
mkdir -p rust/src

# Verify structure
tree .
```

### Expected Structure
```
~/projects/piano/
├── README.md
├── QUICKSTART.md
├── BUILD.md
├── ARCHITECTURE.md
├── PROJECT_SUMMARY.md
├── SOURCES.md
│
├── cpp/
│   ├── CMakeLists.txt
│   ├── src/
│   │   ├── midi_parser.hpp
│   │   ├── midi_parser.cpp
│   │   ├── audio_synthesizer.hpp
│   │   ├── audio_synthesizer.cpp
│   │   └── audio_server.hpp
│   ├── examples/
│   │   └── test_audio.cpp
│   └── build/                     [created by cmake]
│
└── rust/
    ├── Cargo.toml
    ├── Cargo.lock                 [auto-generated]
    └── src/
        ├── main.rs
        ├── keyboard.rs
        └── ffi.rs
```

### Copy Command for All Files
```bash
# If you have files in current directory:
cp -v README.md QUICKSTART.md BUILD.md ARCHITECTURE.md PROJECT_SUMMARY.md SOURCES.md ~/projects/piano/

# C++ files
cp -v cpp/CMakeLists.txt ~/projects/piano/cpp/
cp -v cpp/src/*.{hpp,cpp} ~/projects/piano/cpp/src/
cp -v cpp/examples/*.cpp ~/projects/piano/cpp/examples/

# Rust files
cp -v rust/Cargo.toml ~/projects/piano/rust/
cp -v rust/src/*.rs ~/projects/piano/rust/src/
```

---

## 🔧 Building Process Explained

### Understanding CMake (C++)
```bash
cd cpp
mkdir build           # Separate build directory (best practice)
cd build

cmake ..              # Run CMake with parent directory
                      # Reads CMakeLists.txt
                      # Generates Makefile
                      
make                  # Compile (or use cmake --build .)
                      # Creates libpiano_audio.a (static)
                      # Creates libpiano_audio_shared.so (shared, for Rust)

cmake --build . --config Release   # Alternative (cross-platform)
```

### Understanding Cargo (Rust)
```bash
cd rust

cargo build --release    # Read Cargo.toml
                         # Download dependencies (GTK4, Cairo, etc.)
                         # Compile Rust code
                         # Link with FFI to C++ library
                         # Output: target/release/piano (binary)
```

### Build Outputs
```
cpp/build/
├── CMakeFiles/
├── libpiano_audio.a          (static lib)
└── libpiano_audio_shared.so  (shared lib for Rust)

rust/target/release/
├── piano                     (final executable)
├── libpiano_gui.rlib         (Rust lib)
├── deps/                     (dependencies)
└── build/                    (build artifacts)
```

---

## ✅ Verification Checklist

After installation, verify everything works:

### Compiler Check
```bash
✓ Test C++:   echo '#include <iostream>' > test.cpp && g++ -std=c++17 test.cpp -o test && ./test && rm test test.cpp
✓ Test Rust:  echo 'fn main() {}' > test.rs && rustc test.rs && ./test && rm test test.rs
```

### Library Check
```bash
# GTK4
pkg-config --modversion gtk4
# Output: 4.x.x

# Cairo
pkg-config --modversion cairo
# Output: 1.x.x

# ALSA
pkg-config --modversion alsa
# Output: 1.x.x
```

### Build Success Check
```bash
# After C++ build
ls -la cpp/build/libpiano_audio_shared.so
# Should show file size > 100KB

# After Rust build
ls -la rust/target/release/piano
file rust/target/release/piano
# Should show: ELF 64-bit executable
```

### Runtime Check
```bash
# Run application
./rust/target/release/piano

# Expected:
# - Window opens
# - Piano keyboard visible
# - Control buttons present
# - No console errors
```

---

## 🎮 Testing the Application

### Test 1: Verify GUI
1. Click "Load" button → File dialog appears ✓
2. Click close → Dialog closes ✓
3. Volume slider moves → Updates ✓
4. Waveform dropdown works ✓

### Test 2: Play Keyboard
1. Click on a white key → Visual feedback (color change) ✓
2. Click on black key → Highlights ✓
3. Press 'Z' key → C4 note highlights ✓
4. Release key → Highlight disappears ✓

### Test 3: Load MIDI File
```bash
# Create test MIDI (or download one)
# Click "Load" → Select file
# Status bar shows: "Loaded: filename.mid" ✓
# Duration shows in progress bar ✓
```

### Test 4: Play MIDI
1. Click ▶ button → Music plays ✓
2. Click ⏸ button → Pauses ✓
3. Click ▶ again → Resumes from pause ✓
4. Click ⏹ button → Stops and resets ✓

### Test 5: Black MIDI
1. Download Black MIDI file (1000+ notes)
2. Load file (should load in <1 second)
3. Play (should handle without stuttering)
4. Monitor CPU: `top -p $(pidof piano)`
   - Should stay under 40% CPU

---

## 🐛 Troubleshooting Guide

### Issue: "GTK4 not found"
```bash
# Solution 1: Install GTK4
sudo apt-get install libgtk-4-dev

# Solution 2: Check pkg-config
pkg-config --list-all | grep gtk

# Solution 3: Set environment variable
export PKG_CONFIG_PATH=/usr/lib/x86_64-linux-gnu/pkgconfig:$PKG_CONFIG_PATH
cmake ..
```

### Issue: "CMake not found"
```bash
# Solution
sudo apt-get install cmake

# Verify
cmake --version
```

### Issue: "rust: command not found"
```bash
# Solution 1: Install from apt
sudo apt-get install rustc cargo

# Solution 2: Install from official source
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Issue: "No sound output"
```bash
# Step 1: Check ALSA
aplay -l
# Should list audio devices

# Step 2: Check PulseAudio
pulseaudio --check
echo $?
# Should output: 0 (running)

# Step 3: Check permissions
groups $USER | grep audio
# If no "audio" group, add user:
sudo usermod -aG audio $USER
# Logout and login

# Step 4: Test audio separately
speaker-test -t sine -f 1000 -l 1
# Should produce a 1kHz tone

# Step 5: Check volume levels
alsamixer
# Check if Master/Playback not muted (MM = muted, OO = unmuted)
```

### Issue: Compilation errors
```bash
# Solution 1: Update compilers
sudo apt-get update && sudo apt-get upgrade

# Solution 2: Clean and rebuild
cd cpp/build && rm -rf * && cmake .. && make -j4
cd ../../rust && cargo clean && cargo build --release

# Solution 3: Check dependencies
ldd ./rust/target/release/piano
# Should show all libraries resolved
```

### Issue: Application crashes on startup
```bash
# Debug output
./rust/target/release/piano 2>&1 | head -20

# Try with strace
strace -e trace=open,openat ./rust/target/release/piano 2>&1 | grep -E "(cannot|error)"

# Check library versions
pkg-config --modversion gtk4
pkg-config --modversion cairo
rustc --version
```

### Issue: MIDI file won't load
```bash
# Check file format
file yourfile.mid
# Should show: "SMF (Standard MIDI File)"

# Check file size
ls -lh yourfile.mid
# Should be reasonable (< 50MB for typical MIDI)

# Try with hex dump (first 4 bytes should be "MThd")
hexdump -C yourfile.mid | head -2

# Validate with external tool
timidity -c /dev/null -LS yourfile.mid 2>&1 | head -10
```

---

## 🎯 Performance Optimization

### For Development
```bash
# Fast debug builds (faster compile)
cd rust
cargo build          # Debug build
./target/debug/piano

# Smaller binary, slower execution
```

### For Release
```bash
# Optimized release (slower compile, faster execution)
cd rust
cargo build --release    # Optimized build
./target/release/piano

# Larger binary, much faster
# LTO (Link Time Optimization) enabled
```

### System-Level Optimization
```bash
# Increase priority for audio
sudo nice -n -10 ./rust/target/release/piano

# Or from within running app:
sudo renice -10 $(pidof piano)

# Monitor performance
watch -n 0.5 'ps aux | grep piano'
```

### Audio Optimization
```bash
# Reduce background processes
sudo systemctl stop bluetooth.service
sudo systemctl stop cups.service

# Monitor real-time performance
perf record -g ./rust/target/release/piano
perf report
```

---

## 📚 Learning Resources

### Understanding the Code
1. **MIDI Format**: Read cpp/src/midi_parser.cpp
2. **Synthesis**: Read cpp/src/audio_synthesizer.cpp
3. **UI**: Read rust/src/main.rs
4. **FFI**: Read rust/src/ffi.rs

### Modification Examples

**To add a new waveform**:
```cpp
// audio_synthesizer.cpp, generateWaveform()
case 4: // My new wave
    return myWaveformFunction(phase);
```

**To change default volume**:
```rust
// main.rs, build_ui()
volume_scale.set_value(0.7);  // 70% instead of 50%
```

**To change default waveform**:
```rust
// main.rs, build_ui()
waveform_combo.set_active(Some(1));  // Square instead of Sine
```

### Building Your Own Features
1. Design feature (add docs)
2. Implement in C++ or Rust
3. Add FFI binding if needed
4. Test thoroughly
5. Update documentation

---

## 🚀 Deployment

### Create Distribution Package
```bash
# Create distribution directory
mkdir -p piano-dist/bin
mkdir -p piano-dist/docs
mkdir -p piano-dist/lib

# Copy files
cp rust/target/release/piano piano-dist/bin/
cp cpp/build/libpiano_audio_shared.so piano-dist/lib/
cp README.md QUICKSTART.md piano-dist/docs/

# Create tarball
tar czf piano-1.0.tar.gz piano-dist/
```

### Install on Another System
```bash
# Extract
tar xzf piano-1.0.tar.gz
cd piano-dist

# Run (may need to install GTK4 dependencies)
./bin/piano
```

### Create Desktop Shortcut
```bash
# Create .desktop file
cat > ~/.local/share/applications/piano.desktop << EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=Piano
Comment=MIDI Player & Synthesizer
Exec=/path/to/piano/rust/target/release/piano
Icon=multimedia-player
Categories=Audio;AudioVideo;
Terminal=false
EOF

# Make executable
chmod +x ~/.local/share/applications/piano.desktop

# Piano now appears in application menu!
```

---

## 🎓 Next Steps

After successful installation:

1. **Play with it**: Load different MIDI files
2. **Explore code**: Read ARCHITECTURE.md
3. **Modify it**: Try adding features (see examples)
4. **Optimize it**: Profile with `perf`
5. **Extend it**: Add effects or advanced synthesis
6. **Share it**: Package and distribute

---

## 📞 Support Summary

| Issue | Reference |
|-------|-----------|
| How to install? | This document (Installation section) |
| How to use? | QUICKSTART.md |
| How to build? | BUILD.md |
| How it works? | ARCHITECTURE.md |
| File structure? | PROJECT_SUMMARY.md |
| Source code? | SOURCES.md |

---

## ✨ What You Now Have

```
✓ Fully functional 128-key piano
✓ MIDI file support (standard & Black MIDI)
✓ Real-time synthesis (4 waveforms)
✓ GTK4 GUI with keyboard/mouse input
✓ Multi-threaded audio engine
✓ ~1,500 lines of production-quality code
✓ Comprehensive documentation
✓ Ready-to-extend architecture
```

**Enjoy your Piano! 🎹**

---

## Version Info
- **Application**: Piano v1.0
- **C++ Standard**: C++17
- **Rust Edition**: 2021
- **Target OS**: Linux (x86_64)
- **GTK Version**: 4.x
- **Build Time**: ~5-10 minutes
- **Disk Space**: ~500MB (including dependencies)

---

**Last Updated**: 2026  
**Status**: Production Ready ✓
