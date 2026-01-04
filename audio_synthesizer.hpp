#ifndef AUDIO_SYNTHESIZER_HPP
#define AUDIO_SYNTHESIZER_HPP

#include <vector>
#include <cstdint>
#include <map>
#include <mutex>
#include <memory>

struct AudioBuffer {
    std::vector<float> left;
    std::vector<float> right;
    size_t sampleRate;
};

class OscillatorVoice {
public:
    OscillatorVoice(float frequency, float sampleRate);
    ~OscillatorVoice();
    
    void setAmplitude(float amp);
    void process(float* output, size_t numSamples);
    bool isActive() const;
    void release();
    
    float frequency;
    float phase;
    float amplitude;
    float targetAmplitude;
    bool active;
    float releaseCounter;
};

class AudioSynthesizer {
public:
    AudioSynthesizer(size_t sampleRate = 44100, size_t maxVoices = 128);
    ~AudioSynthesizer();
    
    // Note control
    void noteOn(uint8_t note, uint8_t velocity);
    void noteOff(uint8_t note);
    void allNotesOff();
    
    // Synthesis parameters
    void setMasterVolume(float volume);
    void setAttackTime(float ms);
    void setReleaseTime(float ms);
    void setWaveform(int type); // 0=sine, 1=square, 2=triangle, 3=sawtooth
    
    // Audio generation
    void process(float* output, size_t numSamples);
    
    // Utility
    static float noteToFrequency(uint8_t note);
    static float veloctiyToAmplitude(uint8_t velocity);
    
private:
    size_t sampleRate;
    size_t maxVoices;
    float masterVolume;
    float attackTime;
    float releaseTime;
    int waveformType;
    
    std::vector<std::unique_ptr<OscillatorVoice>> voices;
    std::map<uint8_t, OscillatorVoice*> activeNotes;
    std::mutex voiceMutex;
    
    float generateWaveform(float phase, int type);
    OscillatorVoice* allocateVoice(float frequency);
};

#endif // AUDIO_SYNTHESIZER_HPP
