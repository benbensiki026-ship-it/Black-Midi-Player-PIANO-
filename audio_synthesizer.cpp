#include "audio_synthesizer.hpp"
#include <cmath>
#include <algorithm>

const float PI = 3.14159265358979323846f;
const float TWO_PI = 2.0f * PI;

// ============ OscillatorVoice Implementation ============

OscillatorVoice::OscillatorVoice(float freq, float sampleRate)
    : frequency(freq), phase(0.0f), amplitude(0.0f), targetAmplitude(0.0f),
      active(false), releaseCounter(0.0f) {}

OscillatorVoice::~OscillatorVoice() {}

void OscillatorVoice::setAmplitude(float amp) {
    targetAmplitude = amp;
    active = (amp > 0.001f);
}

void OscillatorVoice::release() {
    targetAmplitude = 0.0f;
}

bool OscillatorVoice::isActive() const {
    return active || amplitude > 0.001f;
}

void OscillatorVoice::process(float* output, size_t numSamples) {
    if (!isActive()) return;
    
    float phaseIncrement = (frequency * TWO_PI) / 44100.0f;
    float amplitudeStep = (targetAmplitude - amplitude) / static_cast<float>(numSamples);
    
    for (size_t i = 0; i < numSamples; ++i) {
        amplitude += amplitudeStep;
        
        // Simple sine oscillator
        float sample = std::sin(phase) * amplitude;
        output[i] += sample;
        
        phase += phaseIncrement;
        if (phase > TWO_PI) {
            phase -= TWO_PI;
        }
    }
    
    if (amplitude < 0.001f && targetAmplitude < 0.001f) {
        active = false;
    }
}

// ============ AudioSynthesizer Implementation ============

AudioSynthesizer::AudioSynthesizer(size_t sr, size_t mv)
    : sampleRate(sr), maxVoices(mv), masterVolume(0.5f),
      attackTime(10.0f), releaseTime(100.0f), waveformType(0) {
    
    for (size_t i = 0; i < maxVoices; ++i) {
        voices.push_back(std::make_unique<OscillatorVoice>(440.0f, sr));
    }
}

AudioSynthesizer::~AudioSynthesizer() {}

float AudioSynthesizer::noteToFrequency(uint8_t note) {
    // A4 (MIDI note 69) = 440 Hz
    return 440.0f * std::pow(2.0f, (static_cast<float>(note) - 69.0f) / 12.0f);
}

float AudioSynthesizer::veloctiyToAmplitude(uint8_t velocity) {
    return std::min(1.0f, static_cast<float>(velocity) / 127.0f);
}

void AudioSynthesizer::noteOn(uint8_t note, uint8_t velocity) {
    std::lock_guard<std::mutex> lock(voiceMutex);
    
    // Check if note is already playing
    auto it = activeNotes.find(note);
    if (it != activeNotes.end()) {
        return; // Note already active
    }
    
    float frequency = noteToFrequency(note);
    float amplitude = veloctiyToAmplitude(velocity);
    
    OscillatorVoice* voice = allocateVoice(frequency);
    if (voice) {
        voice->frequency = frequency;
        voice->setAmplitude(amplitude);
        activeNotes[note] = voice;
    }
}

void AudioSynthesizer::noteOff(uint8_t note) {
    std::lock_guard<std::mutex> lock(voiceMutex);
    
    auto it = activeNotes.find(note);
    if (it != activeNotes.end()) {
        it->second->release();
        activeNotes.erase(it);
    }
}

void AudioSynthesizer::allNotesOff() {
    std::lock_guard<std::mutex> lock(voiceMutex);
    
    for (auto& voice : voices) {
        voice->release();
    }
    activeNotes.clear();
}

OscillatorVoice* AudioSynthesizer::allocateVoice(float frequency) {
    // Find inactive voice
    for (auto& voice : voices) {
        if (!voice->isActive()) {
            return voice.get();
        }
    }
    
    // All voices active, use oldest (first in list)
    return voices[0].get();
}

void AudioSynthesizer::setMasterVolume(float volume) {
    masterVolume = std::max(0.0f, std::min(1.0f, volume));
}

void AudioSynthesizer::setAttackTime(float ms) {
    attackTime = ms;
}

void AudioSynthesizer::setReleaseTime(float ms) {
    releaseTime = ms;
}

void AudioSynthesizer::setWaveform(int type) {
    waveformType = type;
}

float AudioSynthesizer::generateWaveform(float phase, int type) {
    switch (type) {
        case 0: // Sine
            return std::sin(phase);
        case 1: // Square
            return (phase < PI) ? 1.0f : -1.0f;
        case 2: // Triangle
        {
            if (phase < PI) {
                return -1.0f + (phase / PI) * 2.0f;
            } else {
                return 3.0f - (phase / PI) * 2.0f;
            }
        }
        case 3: // Sawtooth
            return 2.0f * (phase / TWO_PI) - 1.0f;
        default:
            return std::sin(phase);
    }
}

void AudioSynthesizer::process(float* output, size_t numSamples) {
    std::lock_guard<std::mutex> lock(voiceMutex);
    
    // Clear output
    std::fill(output, output + numSamples, 0.0f);
    
    // Process all voices
    for (auto& voice : voices) {
        if (voice->isActive()) {
            voice->process(output, numSamples);
        }
    }
    
    // Apply master volume
    for (size_t i = 0; i < numSamples; ++i) {
        output[i] *= masterVolume;
        // Soft clipping to prevent distortion
        if (output[i] > 1.0f) output[i] = 1.0f;
        if (output[i] < -1.0f) output[i] = -1.0f;
    }
}
