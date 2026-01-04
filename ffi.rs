// Rust FFI bindings for C++ audio engine

#[repr(C)]
pub struct MIDIEvent {
    pub timestamp: u32,
    pub status: u8,
    pub note: u8,
    pub velocity: u8,
}

#[repr(C)]
pub struct AudioServerHandle {
    _private: [u8; 0],
}

extern "C" {
    // MIDI Parser functions
    pub fn midi_parser_new() -> *mut std::ffi::c_void;
    pub fn midi_parser_delete(parser: *mut std::ffi::c_void);
    pub fn midi_parser_load(parser: *mut std::ffi::c_void, filename: *const u8, len: usize) -> bool;
    pub fn midi_parser_get_track_count(parser: *const std::ffi::c_void) -> usize;
    pub fn midi_parser_get_duration(parser: *const std::ffi::c_void) -> u32;
    pub fn midi_parser_get_bpm(parser: *const std::ffi::c_void) -> u16;
    pub fn midi_parser_get_events(
        parser: *const std::ffi::c_void,
        track: usize,
        out_count: *mut usize,
    ) -> *const MIDIEvent;

    // Audio Synthesizer functions
    pub fn synthesizer_new(sample_rate: usize, max_voices: usize) -> *mut std::ffi::c_void;
    pub fn synthesizer_delete(synth: *mut std::ffi::c_void);
    pub fn synthesizer_note_on(synth: *mut std::ffi::c_void, note: u8, velocity: u8);
    pub fn synthesizer_note_off(synth: *mut std::ffi::c_void, note: u8);
    pub fn synthesizer_all_notes_off(synth: *mut std::ffi::c_void);
    pub fn synthesizer_process(synth: *mut std::ffi::c_void, output: *mut f32, num_samples: usize);
    pub fn synthesizer_set_volume(synth: *mut std::ffi::c_void, volume: f32);
    pub fn synthesizer_set_waveform(synth: *mut std::ffi::c_void, waveform: i32);
    pub fn synthesizer_note_to_frequency(note: u8) -> f32;

    // Audio Server functions
    pub fn audio_server_new() -> *mut AudioServerHandle;
    pub fn audio_server_delete(server: *mut AudioServerHandle);
    pub fn audio_server_start(server: *mut AudioServerHandle);
    pub fn audio_server_stop(server: *mut AudioServerHandle);
    pub fn audio_server_load_midi(server: *mut AudioServerHandle, filename: *const u8, len: usize);
    pub fn audio_server_play(server: *mut AudioServerHandle);
    pub fn audio_server_pause(server: *mut AudioServerHandle);
    pub fn audio_server_stop_playback(server: *mut AudioServerHandle);
    pub fn audio_server_seek(server: *mut AudioServerHandle, ms: u32);
    pub fn audio_server_note_on(server: *mut AudioServerHandle, note: u8, velocity: u8);
    pub fn audio_server_note_off(server: *mut AudioServerHandle, note: u8);
    pub fn audio_server_all_notes_off(server: *mut AudioServerHandle);
    pub fn audio_server_is_playing(server: *const AudioServerHandle) -> bool;
    pub fn audio_server_get_current_time(server: *const AudioServerHandle) -> u32;
    pub fn audio_server_get_duration(server: *const AudioServerHandle) -> u32;
    pub fn audio_server_set_volume(server: *mut AudioServerHandle, volume: f32);
}

// Safe Rust wrappers
pub struct MIDIParser {
    handle: *mut std::ffi::c_void,
}

impl MIDIParser {
    pub fn new() -> Self {
        unsafe {
            MIDIParser {
                handle: midi_parser_new(),
            }
        }
    }

    pub fn load(&mut self, filename: &str) -> bool {
        unsafe {
            midi_parser_load(self.handle, filename.as_ptr(), filename.len())
        }
    }

    pub fn get_track_count(&self) -> usize {
        unsafe { midi_parser_get_track_count(self.handle) }
    }

    pub fn get_duration(&self) -> u32 {
        unsafe { midi_parser_get_duration(self.handle) }
    }

    pub fn get_bpm(&self) -> u16 {
        unsafe { midi_parser_get_bpm(self.handle) }
    }
}

impl Drop for MIDIParser {
    fn drop(&mut self) {
        unsafe {
            midi_parser_delete(self.handle);
        }
    }
}

pub struct AudioSynthesizer {
    handle: *mut std::ffi::c_void,
}

impl AudioSynthesizer {
    pub fn new(sample_rate: usize, max_voices: usize) -> Self {
        unsafe {
            AudioSynthesizer {
                handle: synthesizer_new(sample_rate, max_voices),
            }
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        unsafe {
            synthesizer_note_on(self.handle, note, velocity);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        unsafe {
            synthesizer_note_off(self.handle, note);
        }
    }

    pub fn all_notes_off(&mut self) {
        unsafe {
            synthesizer_all_notes_off(self.handle);
        }
    }

    pub fn process(&mut self, output: &mut [f32]) {
        unsafe {
            synthesizer_process(self.handle, output.as_mut_ptr(), output.len());
        }
    }

    pub fn set_volume(&mut self, volume: f32) {
        unsafe {
            synthesizer_set_volume(self.handle, volume);
        }
    }

    pub fn set_waveform(&mut self, waveform: i32) {
        unsafe {
            synthesizer_set_waveform(self.handle, waveform);
        }
    }
}

impl Drop for AudioSynthesizer {
    fn drop(&mut self) {
        unsafe {
            synthesizer_delete(self.handle);
        }
    }
}

pub struct AudioServer {
    handle: *mut AudioServerHandle,
}

impl AudioServer {
    pub fn new() -> Self {
        unsafe {
            AudioServer {
                handle: audio_server_new(),
            }
        }
    }

    pub fn start(&mut self) {
        unsafe {
            audio_server_start(self.handle);
        }
    }

    pub fn stop(&mut self) {
        unsafe {
            audio_server_stop(self.handle);
        }
    }

    pub fn load_midi(&mut self, filename: &str) {
        unsafe {
            audio_server_load_midi(self.handle, filename.as_ptr(), filename.len());
        }
    }

    pub fn play(&mut self) {
        unsafe {
            audio_server_play(self.handle);
        }
    }

    pub fn pause(&mut self) {
        unsafe {
            audio_server_pause(self.handle);
        }
    }

    pub fn stop_playback(&mut self) {
        unsafe {
            audio_server_stop_playback(self.handle);
        }
    }

    pub fn seek(&mut self, ms: u32) {
        unsafe {
            audio_server_seek(self.handle, ms);
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        unsafe {
            audio_server_note_on(self.handle, note, velocity);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        unsafe {
            audio_server_note_off(self.handle, note);
        }
    }

    pub fn all_notes_off(&mut self) {
        unsafe {
            audio_server_all_notes_off(self.handle);
        }
    }

    pub fn is_playing(&self) -> bool {
        unsafe { audio_server_is_playing(self.handle) }
    }

    pub fn get_current_time(&self) -> u32 {
        unsafe { audio_server_get_current_time(self.handle) }
    }

    pub fn get_duration(&self) -> u32 {
        unsafe { audio_server_get_duration(self.handle) }
    }

    pub fn set_volume(&mut self, volume: f32) {
        unsafe {
            audio_server_set_volume(self.handle, volume);
        }
    }
}

impl Drop for AudioServer {
    fn drop(&mut self) {
        unsafe {
            audio_server_delete(self.handle);
        }
    }
}
