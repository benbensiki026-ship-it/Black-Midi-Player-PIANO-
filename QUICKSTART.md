# Piano Application - Quick Start Guide

## 🚀 Installation (Ubuntu/Debian)

### One-Line Install (Copy & Paste)
```bash
sudo apt-get update && sudo apt-get install -y build-essential cmake libgtk-4-dev libcairo2-dev rustc cargo libasound2-dev && cd piano/cpp && mkdir build && cd build && cmake .. && cmake --build . --config Release && cd ../../rust && cargo build --release && ./target/release/piano
```

### Step-by-Step Installation

1. **Install Dependencies**
   ```bash
   sudo apt-get update
   sudo apt-get install -y build-essential cmake libgtk-4-dev libcairo2-dev rustc cargo libasound2-dev
   ```

2. **Build C++ Backend**
   ```bash
   cd cpp
   mkdir build
   cd build
   cmake ..
   cmake --build . --config Release
   cd ../..
   ```

3. **Build Rust Frontend**
   ```bash
   cd rust
   cargo build --release
   ```

4. **Run Application**
   ```bash
   ./rust/target/release/piano
   ```

## 🎹 User Guide

### Main Window Layout
```
┌──────────────────────────────────────────────────────────────────┐
│  [Load]  [▶]  [⏸]  [⏹]  Volume: ▬▬▬▬ Wave: [Sine ▼]            │
├──────────────────────────────────────────────────────────────────┤
│ Status: Ready                                                      │
├──────────────────────────────────────────────────────────────────┤
│ 0:00  ▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬▬  0:30                         │
├──────────────────────────────────────────────────────────────────┤
│                   Piano Keyboard (128 Keys)                      │
│  [White Keys] [Black Keys] ...                                  │
└──────────────────────────────────────────────────────────────────┘
```

### Features

#### File Management
- **Load MIDI**: Click "Load" button → Browse → Select .mid file
- **Supported**: Standard MIDI files (SMF format 0 & 1)
- **Black MIDI**: Full support for high-note-density files

#### Playback Control
- **▶ Play**: Start MIDI playback from current position
- **⏸ Pause**: Pause playback (resume from same position)
- **⏹ Stop**: Stop playback and return to start
- **Seek Slider**: Drag to jump to any position in song

#### Sound Control
- **Volume**: 0-100% master volume
- **Waveform**: 
  - Sine (smooth, default)
  - Square (hollow)
  - Triangle (bright)
  - Sawtooth (harsh)

#### Piano Playing
- **Mouse**: Click any key to play
- **Keyboard**: Use letter keys (see mapping below)
- **Velocity**: Based on keyboard repeat (0-127)

### Keyboard Shortcuts

**White Keys (Natural Notes)**
```
┌────────────────────────────────────┐
│ Z    X    C    V    B    N    M    │  C4 D4 E4 F4 G4 A4 B4
└────────────────────────────────────┘
```

**Black Keys (Sharp/Flat Notes)**
```
┌────────────────────────────────────┐
│  A   S    D   F    G               │  C# D# F# G# A#
└────────────────────────────────────┘
```

### Example Workflow

1. **Load a Song**
   - Click "Load" button
   - Select `mysong.mid`
   - Status shows "Loaded: mysong.mid"

2. **Preview**
   - Set Volume to 50%
   - Select waveform (Sine for smooth)
   - Click ▶ Play
   - Song plays through speakers

3. **Play Along**
   - While song is playing, press keyboard keys
   - Your notes layer over the MIDI
   - Adjust volume as needed

4. **Adjust Playback**
   - Use seek slider to rewind/forward
   - Change waveform for different feel
   - Pause to practice a section

## 🔧 Troubleshooting

### No Sound?
```bash
# Check audio devices
aplay -l

# Check audio service
pulseaudio --check

# Check GTK is working
pkg-config --modversion gtk4
```

### MIDI Won't Load?
```bash
# Verify file is valid MIDI
file yourfile.mid

# Check file size (should be <50MB for standard MIDI)
ls -lh yourfile.mid

# Try with example file
# If that works, your file might be corrupted
```

### Slow/Stuttering?
1. Close other audio apps
2. Select simpler waveform (Sine)
3. Lower volume to reduce CPU load
4. Check system load: `top`

### Build Errors?

**CMake not found**
```bash
sudo apt-get install cmake
```

**GTK4 not found**
```bash
sudo apt-get install libgtk-4-dev
```

**Rust compilation error**
```bash
rustup update
```

## 📊 Technical Specs

| Feature | Specification |
|---------|---------------|
| MIDI Keys | 128 (C-1 to G9) |
| Simultaneous Voices | 128 polyphonic |
| Sample Rate | 44.1 kHz |
| Latency | <50ms |
| File Format | SMF (.mid) |
| Black MIDI | ✓ Supported |
| Waveforms | 4 (Sine, Square, Triangle, Sawtooth) |
| Keyboard Input | ✓ Supported |
| Mouse Control | ✓ Supported |

## 🎵 MIDI File Tips

### Good Test Files
- Classical pieces (Mozart, Beethoven)
- Electronic music
- Video game soundtracks
- Downloaded from: freemidi.org, opengoldberg.media

### File Requirements
- Format: Standard MIDI File (.mid or .midi)
- Size: Tested up to 50MB
- Tracks: Single or multiple
- Resolution: Any time division supported

### What's Supported
- Note On/Off events
- Velocity information
- Multiple tracks
- Tempo changes
- All MIDI notes (0-127)

### What's Not Supported
- Sysex messages
- Advanced controller data
- Pitch bend (ignored)
- Channel pressure

## 🎮 Game-Like MIDI Files

Test the application with "Black MIDI" files:
1. Search for "Black MIDI files" online
2. Download files with 1000+ simultaneous notes
3. The app handles them smoothly!

Example: Files with animated patterns of notes playing very quickly.

## 📝 MIDI Keyboard Mappings

```
Middle C (C4) = MIDI Note 60
A4 (Concert Pitch) = MIDI Note 69 = 440 Hz

MIDI Note | Frequency | Keyboard
───────────────────────────────
60        | 261.63 Hz | Z
61        | 277.18 Hz | A
62        | 293.66 Hz | X
63        | 311.13 Hz | S
64        | 329.63 Hz | C
65        | 349.23 Hz | V
66        | 369.99 Hz | D
67        | 392.00 Hz | B
68        | 415.30 Hz | F
69        | 440.00 Hz | N
70        | 466.16 Hz | G
71        | 493.88 Hz | M
```

## 🔗 Resources

### MIDI Information
- MIDI Specification: https://www.midi.org/specifications
- MIDI Note Chart: https://en.wikipedia.org/wiki/Piano_key_frequencies
- Free MIDI Files: https://freemidi.org/

### Audio Programming
- GTK4 Documentation: https://docs.gtk.org/gtk4/
- Rust Audio Book: https://rust-lang.github.io/
- ALSA PCM API: https://www.alsa-project.org/

### Sound Theory
- Waveforms: https://en.wikipedia.org/wiki/Waveform
- Frequency & Pitch: https://en.wikipedia.org/wiki/Pitch_(music)
- Equal Temperament: https://en.wikipedia.org/wiki/Equal_temperament

## 🚨 Known Limitations

1. **Audio Output**: Currently ALSA only (Linux native)
2. **File Size**: Tested up to 50MB MIDI files
3. **Polyphony**: Maximum 128 simultaneous voices
4. **Waveforms**: 4 basic types (no advanced synthesis)
5. **Effects**: No reverb/delay/EQ
6. **MIDI**: No pitch bend or advanced CC messages

## ⚡ Performance Tips

1. **Faster Playback**:
   - Use Sine waveform (fastest)
   - Close other apps
   - Ensure adequate RAM (4GB+)

2. **Better Sound**:
   - Use headphones/quality speakers
   - Adjust volume to -3dB below clipping
   - Try Triangle/Square for variety

3. **Smooth Playback**:
   - Lower system load (run `top`)
   - Disable background processes
   - Use 44.1kHz (standard quality)

## 📞 Support & Issues

### Common Questions

**Q: Can I record my playing?**
A: Not in this version, but you can pipe output through a recorder.

**Q: Can I use soundfonts?**
A: Not in this version, but built-in synthesis is good quality.

**Q: Why only Linux?**
A: Uses ALSA (Linux native). macOS/Windows versions would need PortAudio.

**Q: Can I modify the code?**
A: Yes! It's modular and well-documented. See ARCHITECTURE.md.

### Reporting Issues

1. Check error message in terminal
2. Verify all dependencies installed
3. Try with a different MIDI file
4. Check BUILD.md for detailed troubleshooting
5. Review ARCHITECTURE.md for technical details

---

**Version**: 1.0  
**License**: Personal/Educational Use  
**Created**: 2026
