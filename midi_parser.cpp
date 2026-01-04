#include "midi_parser.hpp"
#include <fstream>
#include <cstring>
#include <stdexcept>

MIDIParser::MIDIParser() : timeDivision(480), bpm(120), totalDuration(0) {}

MIDIParser::~MIDIParser() {}

bool MIDIParser::parse(const std::string& filename) {
    std::ifstream file(filename, std::ios::binary);
    if (!file.is_open()) {
        return false;
    }
    
    file.seekg(0, std::ios::end);
    size_t fileSize = file.tellg();
    file.seekg(0, std::ios::beg);
    
    std::vector<uint8_t> data(fileSize);
    file.read(reinterpret_cast<char*>(data.data()), fileSize);
    file.close();
    
    // Check header
    if (fileSize < 14 || std::string(reinterpret_cast<char*>(data.data()), 4) != "MThd") {
        return false;
    }
    
    if (!parseHeader(data.data(), fileSize)) {
        return false;
    }
    
    // Parse tracks
    size_t pos = 14;
    tracks.clear();
    
    while (pos < fileSize && std::string(reinterpret_cast<char*>(data.data() + pos), 4) == "MTrk") {
        uint32_t trackLength = readBigEndian32(data.data() + pos + 4);
        parseTrack(data.data() + pos + 8, trackLength);
        pos += 8 + trackLength;
    }
    
    // Calculate total duration
    totalDuration = 0;
    for (const auto& track : tracks) {
        if (track.duration > totalDuration) {
            totalDuration = track.duration;
        }
    }
    
    return true;
}

bool MIDIParser::parseHeader(const uint8_t* data, size_t length) {
    if (length < 14) return false;
    
    uint16_t headerLength = readBigEndian16(data + 4);
    uint16_t format = readBigEndian16(data + 8);
    uint16_t trackCount = readBigEndian16(data + 10);
    timeDivision = readBigEndian16(data + 12);
    
    return true;
}

bool MIDIParser::parseTrack(const uint8_t* data, size_t length) {
    MIDITrack track;
    const uint8_t* pos = data;
    const uint8_t* end = data + length;
    
    uint32_t currentTime = 0;
    uint8_t lastStatus = 0;
    
    while (pos < end) {
        // Read delta time
        uint32_t deltaTime = readVariableLength(pos);
        currentTime += deltaTime;
        
        uint8_t status = *pos;
        
        // Handle running status
        if ((status & 0x80) == 0) {
            status = lastStatus;
        } else {
            lastStatus = status;
            pos++;
        }
        
        uint8_t command = status & 0xF0;
        
        switch (command) {
            case 0x90: // Note On
            {
                uint8_t note = *pos++;
                uint8_t velocity = *pos++;
                
                if (velocity > 0) {
                    MIDIEvent event;
                    event.timestamp = currentTime;
                    event.status = 0x90;
                    event.note = note;
                    event.velocity = velocity;
                    track.events.push_back(event);
                } else {
                    // Note on with velocity 0 = note off
                    MIDIEvent event;
                    event.timestamp = currentTime;
                    event.status = 0x80;
                    event.note = note;
                    event.velocity = 0;
                    track.events.push_back(event);
                }
                break;
            }
            case 0x80: // Note Off
            {
                uint8_t note = *pos++;
                uint8_t velocity = *pos++;
                
                MIDIEvent event;
                event.timestamp = currentTime;
                event.status = 0x80;
                event.note = note;
                event.velocity = velocity;
                track.events.push_back(event);
                break;
            }
            case 0xB0: // Control Change
                pos += 2;
                break;
            case 0xC0: // Program Change
                pos += 1;
                break;
            case 0xD0: // Channel Pressure
                pos += 1;
                break;
            case 0xE0: // Pitch Bend
                pos += 2;
                break;
            case 0xF0: // System Exclusive / Meta Event
            {
                if (status == 0xFF) { // Meta Event
                    uint8_t metaType = *pos++;
                    uint32_t dataLength = readVariableLength(pos);
                    
                    if (metaType == 0x51) { // Set Tempo
                        if (dataLength == 3) {
                            bpm = (pos[0] << 16) | (pos[1] << 8) | pos[2];
                        }
                    }
                    
                    pos += dataLength;
                } else if (status == 0xF0) { // Sysex
                    uint32_t dataLength = readVariableLength(pos);
                    pos += dataLength;
                }
                break;
            }
            default:
                break;
        }
    }
    
    track.duration = currentTime;
    tracks.push_back(track);
    return true;
}

uint32_t MIDIParser::readVariableLength(const uint8_t*& data) {
    uint32_t value = 0;
    uint8_t byte;
    
    do {
        byte = *data++;
        value = (value << 7) | (byte & 0x7F);
    } while (byte & 0x80);
    
    return value;
}

uint16_t MIDIParser::readBigEndian16(const uint8_t* data) {
    return (data[0] << 8) | data[1];
}

uint32_t MIDIParser::readBigEndian32(const uint8_t* data) {
    return (data[0] << 24) | (data[1] << 16) | (data[2] << 8) | data[3];
}

size_t MIDIParser::getTrackCount() const {
    return tracks.size();
}

const std::vector<MIDIEvent>& MIDIParser::getTrackEvents(size_t trackIndex) const {
    if (trackIndex >= tracks.size()) {
        static std::vector<MIDIEvent> empty;
        return empty;
    }
    return tracks[trackIndex].events;
}

uint32_t MIDIParser::getTotalDuration() const {
    return totalDuration;
}

uint16_t MIDIParser::getBPM() const {
    return bpm;
}

uint16_t MIDIParser::getTimeDivision() const {
    return timeDivision;
}
