#ifndef AUDIO_SERVER_HPP
#define AUDIO_SERVER_HPP

#include "audio_synthesizer.hpp"
#include "midi_parser.hpp"
#include <string>
#include <thread>
#include <atomic>
#include <queue>
#include <memory>

struct AudioCommand {
    enum Type {
        NOTE_ON,
        NOTE_OFF,
        LOAD_MIDI,
        PLAY,
        PAUSE,
        STOP,
        SEEK,
        SET_VOLUME,
        SET_WAVEFORM
    };
    
    Type type;
    uint8_t note;
    uint8_t velocity;
    std::string midiFile;
    float value;
    uint32_t seekPos;
};

class AudioServer {
public:
    AudioServer();
    ~AudioServer();
    
    // Server control
    void start();
    void stop();
    bool isRunning() const;
    
    // MIDI loading
    void loadMIDI(const std::string& filename);
    const MIDIParser& getMIDIParser() const;
    
    // Playback control
    void play();
    void pause();
    void stopPlayback();
    void seek(uint32_t milliseconds);
    
    // Real-time note control
    void noteOn(uint8_t note, uint8_t velocity);
    void noteOff(uint8_t note);
    void allNotesOff();
    
    // Parameter control
    void setMasterVolume(float volume);
    void setWaveform(int type);
    
    // Audio generation
    void processAudio(float* buffer, size_t numFrames);
    
    // State queries
    uint32_t getCurrentPlaybackTime() const;
    bool isPlaying() const;
    uint32_t getTotalDuration() const;

private:
    std::unique_ptr<AudioSynthesizer> synthesizer;
    std::unique_ptr<MIDIParser> midiParser;
    
    std::atomic<bool> running;
    std::atomic<bool> playing;
    std::atomic<uint32_t> playbackTime;
    std::atomic<float> masterVolume;
    
    std::queue<AudioCommand> commandQueue;
    std::mutex commandMutex;
    
    size_t sampleRate;
    uint32_t totalDuration;
    
    // Playback thread
    std::thread playbackThread;
    void playbackLoop();
    
    // Event playback
    size_t currentEventIndex;
    uint32_t lastEventTime;
    bool midiLoaded;
};

#endif // AUDIO_SERVER_HPP
