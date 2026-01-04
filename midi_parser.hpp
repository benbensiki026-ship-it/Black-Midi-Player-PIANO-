#ifndef MIDI_PARSER_HPP
#define MIDI_PARSER_HPP

#include <vector>
#include <string>
#include <cstdint>
#include <map>

struct MIDIEvent {
    uint32_t timestamp;  // in milliseconds
    uint8_t status;      // status byte (0x90 = note on, 0x80 = note off)
    uint8_t note;        // note number (0-127)
    uint8_t velocity;    // velocity (0-127)
};

struct MIDITrack {
    std::vector<MIDIEvent> events;
    uint32_t duration;  // in milliseconds
};

class MIDIParser {
public:
    MIDIParser();
    ~MIDIParser();

    // Parse MIDI file
    bool parse(const std::string& filename);
    
    // Get track count
    size_t getTrackCount() const;
    
    // Get track events
    const std::vector<MIDIEvent>& getTrackEvents(size_t trackIndex) const;
    
    // Get total duration
    uint32_t getTotalDuration() const;
    
    // Get BPM
    uint16_t getBPM() const;
    
    // Get time division
    uint16_t getTimeDivision() const;

private:
    std::vector<MIDITrack> tracks;
    uint16_t timeDivision;
    uint16_t bpm;
    uint32_t totalDuration;
    
    // Helper functions
    uint32_t readVariableLength(const uint8_t*& data);
    uint16_t readBigEndian16(const uint8_t* data);
    uint32_t readBigEndian32(const uint8_t* data);
    bool parseHeader(const uint8_t* data, size_t length);
    bool parseTrack(const uint8_t* data, size_t length);
};

#endif // MIDI_PARSER_HPP
