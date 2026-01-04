#!/bin/bash

# Piano Application - macOS Installation Script
# Note: Piano is primarily for Linux. This enables it on macOS via PortAudio.
# Usage: ./install-macos.sh

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

print_header() {
    echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║        Piano Application - macOS Installation               ║${NC}"
    echo -e "${BLUE}║                                                            ║${NC}"
    echo -e "${BLUE}║  Note: Audio backend requires PortAudio (not ALSA)        ║${NC}"
    echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
    echo ""
}

print_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

print_error() {
    echo -e "${RED}✗ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠ $1${NC}"
}

print_info() {
    echo -e "${BLUE}ℹ $1${NC}"
}

# Check for Homebrew
check_homebrew() {
    if ! command -v brew &> /dev/null; then
        print_warning "Homebrew not found"
        echo ""
        echo "Installing Homebrew..."
        /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
        return $?
    else
        print_success "Homebrew found"
        return 0
    fi
}

# Install dependencies
install_dependencies() {
    print_info "Installing dependencies via Homebrew..."
    
    local packages=(
        "cmake"
        "gtk+4"
        "cairo"
        "glib"
        "pkg-config"
        "rust"
        "portaudio"
    )
    
    for package in "${packages[@]}"; do
        if brew list "$package" &>/dev/null; then
            print_success "$package already installed"
        else
            print_info "Installing $package..."
            brew install "$package"
            print_success "$package installed"
        fi
    done
}

# Note about audio backend
note_audio_backend() {
    print_warning "Audio Backend Note"
    echo ""
    echo "Piano uses ALSA for audio on Linux, but macOS uses CoreAudio."
    echo "The C++ backend needs modification to use PortAudio."
    echo ""
    echo "Current status: EXPERIMENTAL"
    echo ""
    echo "To complete macOS support, you would need to:"
    echo "1. Install PortAudio: brew install portaudio"
    echo "2. Modify audio_synthesizer.cpp to use PortAudio instead of ALSA"
    echo "3. Update CMakeLists.txt to link PortAudio"
    echo ""
    read -p "Continue anyway? (y/n) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        print_info "Installation cancelled"
        exit 0
    fi
}

# Build C++ backend
build_cpp() {
    print_info "Building C++ backend..."
    
    if [ ! -d "cpp/src" ]; then
        print_error "cpp/src directory not found"
        exit 1
    fi
    
    cd cpp
    rm -rf build
    mkdir -p build
    cd build
    
    print_info "Running CMake..."
    cmake .. -DCMAKE_BUILD_TYPE=Release
    
    print_info "Compiling..."
    cmake --build . --config Release --parallel $(sysctl -n hw.ncpu)
    
    if [ $? -eq 0 ]; then
        print_success "C++ backend built"
        return 0
    else
        print_error "C++ build failed"
        return 1
    fi
    
    cd ../..
}

# Build Rust frontend
build_rust() {
    print_info "Building Rust frontend..."
    
    if [ ! -d "rust/src" ]; then
        print_error "rust/src directory not found"
        exit 1
    fi
    
    cd rust
    cargo build --release
    
    if [ $? -eq 0 ]; then
        print_success "Rust frontend built"
        cd ..
        return 0
    else
        print_error "Rust build failed"
        return 1
    fi
}

# Create launch script
create_launch_script() {
    print_info "Creating launch script..."
    
    cat > piano.sh << 'EOF'
#!/bin/bash
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
BINARY="$SCRIPT_DIR/rust/target/release/piano"

if [ ! -f "$BINARY" ]; then
    echo "Error: Binary not found"
    exit 1
fi

"$BINARY" "$@"
EOF
    
    chmod +x piano.sh
    print_success "Launch script created"
}

# Main
main() {
    print_header
    
    if [ ! -f "README.md" ] || [ ! -d "cpp" ] || [ ! -d "rust" ]; then
        print_error "Please run from piano directory"
        exit 1
    fi
    
    print_warning "macOS Support Status: EXPERIMENTAL"
    echo ""
    echo "Piano is primarily designed for Linux with ALSA."
    echo "macOS requires PortAudio integration (not yet complete)."
    echo ""
    read -p "Continue installation? (y/n) " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        exit 0
    fi
    
    echo ""
    check_homebrew || {
        print_error "Failed to install Homebrew"
        exit 1
    }
    
    echo ""
    install_dependencies
    
    echo ""
    note_audio_backend
    
    echo ""
    build_cpp || exit 1
    
    echo ""
    build_rust || exit 1
    
    echo ""
    create_launch_script
    
    echo ""
    print_header
    print_success "Installation complete!"
    echo ""
    echo "To run Piano:"
    echo "  ./piano.sh"
    echo ""
    print_warning "Audio may not work correctly on macOS without PortAudio integration"
    echo ""
}

main
