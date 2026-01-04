#include "midi_parser.hpp"
#include "audio_synthesizer.hpp"
#include <iostream>
#include <chrono>
#include <thread>

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::cout << "Usage: piano_test <midi_file>" << std::endl;
        return 1;
    }

    std::string filename = argv[1];

    // Initialize parser
    MIDIParser parser;
    if (!parser.parse(filename)) {
        std::cerr << "Failed to parse MIDI file: " << filename << std::endl;
        return 1;
    }

    std::cout << "=== MIDI File Analysis ===" << std::endl;
    std::cout << "File: " << filename << std::endl;
    std::cout << "Tracks: " << parser.getTrackCount() << std::endl;
    std::cout << "Duration: " << parser.getTotalDuration() << " ms" << std::endl;
    std::cout << "BPM: " << parser.getBPM() << std::endl;
    std::cout << "Time Division: " << parser.getTimeDivision() << std::endl;

    // Count events
    for (size_t track = 0; track < parser.getTrackCount(); ++track) {
        const auto& events = parser.getTrackEvents(track);
        std::cout << "\nTrack " << track << ": " << events.size() << " events" << std::endl;

        // Show first 10 events
        for (size_t i = 0; i < std::min(size_t(10), events.size()); ++i) {
            const auto& event = events[i];
            std::string status_str;
            if (event.status == 0x90) status_str = "Note On";
            else if (event.status == 0x80) status_str = "Note Off";
            else status_str = "Other";

            std::cout << "  Event " << i << ": " << status_str 
                      << " Note=" << (int)event.note 
                      << " Velocity=" << (int)event.velocity 
                      << " Time=" << event.timestamp << "ms" << std::endl;
        }

        if (events.size() > 10) {
            std::cout << "  ... and " << (events.size() - 10) << " more events" << std::endl;
        }
    }

    // Test synthesizer
    std::cout << "\n=== Synthesizer Test ===" << std::endl;
    AudioSynthesizer synth(44100, 128);

    std::cout << "Playing notes..." << std::endl;
    synth.noteOn(60, 100);  // Middle C
    synth.noteOn(64, 100);  // E
    synth.noteOn(67, 100);  // G

    // Generate audio
    std::vector<float> buffer(44100);
    synth.process(buffer.data(), buffer.size());

    std::cout << "Generated " << buffer.size() << " samples" << std::endl;
    std::cout << "Peak amplitude: ";

    float peak = 0.0f;
    for (const auto& sample : buffer) {
        if (sample > peak) peak = sample;
    }
    std::cout << peak << std::endl;

    synth.allNotesOff();
    synth.process(buffer.data(), buffer.size());

    std::cout << "\n=== Test Complete ===" << std::endl;
    return 0;
}
