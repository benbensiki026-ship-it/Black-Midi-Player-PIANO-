#!/bin/bash

# Piano Application - Installation Script
# Supports: Ubuntu, Debian, Fedora, openSUSE, Arch Linux
# Usage: ./install.sh

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Functions
print_header() {
    echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║        Piano Application - Installation Script             ║${NC}"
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

# Detect OS
detect_os() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        OS=$ID
        OS_VERSION=$VERSION_ID
    else
        print_error "Cannot detect operating system"
        exit 1
    fi
}

# Check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Install dependencies based on OS
install_dependencies() {
    print_info "Installing dependencies for $OS..."
    
    case "$OS" in
        ubuntu|debian)
            print_info "Running: apt-get update && apt-get install..."
            sudo apt-get update
            sudo apt-get install -y \
                build-essential \
                cmake \
                libgtk-4-dev \
                libcairo2-dev \
                libglib2.0-dev \
                pkg-config \
                rustc \
                cargo \
                libasound2-dev \
                libpulse-dev \
                git
            print_success "Dependencies installed"
            ;;
        
        fedora)
            print_info "Running: dnf install..."
            sudo dnf install -y \
                gcc \
                g++ \
                cmake \
                make \
                gtk4-devel \
                cairo-devel \
                glib2-devel \
                pkgconfig \
                rust \
                cargo \
                alsa-lib-devel \
                pulseaudio-devel \
                git
            print_success "Dependencies installed"
            ;;
        
        opensuse*)
            print_info "Running: zypper install..."
            sudo zypper install -y \
                gcc \
                gcc-c++ \
                cmake \
                make \
                gtk4-devel \
                cairo-devel \
                glib2-devel \
                pkg-config \
                rust \
                cargo \
                alsa-lib-devel \
                git
            print_success "Dependencies installed"
            ;;
        
        arch)
            print_info "Running: pacman install..."
            sudo pacman -Sy --noconfirm \
                base-devel \
                cmake \
                gtk4 \
                cairo \
                rustup \
                alsa-lib \
                git
            print_success "Dependencies installed"
            ;;
        
        *)
            print_error "Unsupported OS: $OS"
            echo "Please install the following manually:"
            echo "  - GCC/G++ (C++17 support)"
            echo "  - CMake 3.10+"
            echo "  - GTK4 development files"
            echo "  - Cairo development files"
            echo "  - Rust toolchain"
            echo "  - ALSA development files"
            exit 1
            ;;
    esac
}

# Verify dependencies
verify_dependencies() {
    print_info "Verifying dependencies..."
    
    local missing=0
    
    if ! command_exists gcc; then
        print_error "GCC not found"
        ((missing++))
    else
        print_success "GCC found"
    fi
    
    if ! command_exists g++; then
        print_error "G++ not found"
        ((missing++))
    else
        print_success "G++ found"
    fi
    
    if ! command_exists cmake; then
        print_error "CMake not found"
        ((missing++))
    else
        print_success "CMake found"
    fi
    
    if ! command_exists rustc; then
        print_error "Rust not found"
        ((missing++))
    else
        print_success "Rust found"
    fi
    
    if ! command_exists cargo; then
        print_error "Cargo not found"
        ((missing++))
    else
        print_success "Cargo found"
    fi
    
    if ! pkg-config --modversion gtk4 >/dev/null 2>&1; then
        print_error "GTK4 not found"
        ((missing++))
    else
        print_success "GTK4 found"
    fi
    
    if ! pkg-config --modversion cairo >/dev/null 2>&1; then
        print_error "Cairo not found"
        ((missing++))
    else
        print_success "Cairo found"
    fi
    
    if [ $missing -gt 0 ]; then
        print_error "$missing dependencies missing"
        return 1
    fi
    
    return 0
}

# Build C++ backend
build_cpp() {
    print_header
    print_info "Building C++ backend..."
    
    if [ ! -d "cpp/src" ]; then
        print_error "cpp/src directory not found. Are you in the piano directory?"
        exit 1
    fi
    
    cd cpp
    
    # Clean old build
    if [ -d "build" ]; then
        print_info "Cleaning old build..."
        rm -rf build
    fi
    
    # Create build directory
    mkdir -p build
    cd build
    
    # Configure with CMake
    print_info "Running CMake..."
    cmake .. -DCMAKE_BUILD_TYPE=Release
    
    # Compile
    print_info "Compiling C++ code..."
    cmake --build . --config Release --parallel $(nproc)
    
    if [ $? -eq 0 ]; then
        print_success "C++ backend built successfully"
        return 0
    else
        print_error "C++ build failed"
        return 1
    fi
    
    cd ../..
}

# Build Rust frontend
build_rust() {
    print_header
    print_info "Building Rust frontend..."
    
    if [ ! -d "rust/src" ]; then
        print_error "rust/src directory not found. Are you in the piano directory?"
        exit 1
    fi
    
    cd rust
    
    # Build release binary
    print_info "Downloading dependencies (first time only, may take a while)..."
    cargo build --release
    
    if [ $? -eq 0 ]; then
        print_success "Rust frontend built successfully"
        
        if [ -f "target/release/piano" ]; then
            print_success "Executable created: rust/target/release/piano"
            return 0
        else
            print_error "Executable not found"
            return 1
        fi
    else
        print_error "Rust build failed"
        return 1
    fi
    
    cd ..
}

# Create launch script
create_launch_script() {
    print_info "Creating launch script..."
    
    cat > piano.sh << 'EOF'
#!/bin/bash
# Piano Application Launch Script

SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
BINARY="$SCRIPT_DIR/rust/target/release/piano"

if [ ! -f "$BINARY" ]; then
    echo "Error: Binary not found at $BINARY"
    echo "Please run ./install.sh first"
    exit 1
fi

# Run the application
"$BINARY" "$@"
EOF
    
    chmod +x piano.sh
    print_success "Launch script created: ./piano.sh"
}

# Create desktop entry
create_desktop_entry() {
    print_info "Creating desktop entry..."
    
    local desktop_dir="$HOME/.local/share/applications"
    mkdir -p "$desktop_dir"
    
    local app_path="$(cd "$(dirname "$0")" && pwd)"
    
    cat > "$desktop_dir/piano.desktop" << EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=Piano
Comment=MIDI Player & Synthesizer
Exec=$app_path/piano.sh
Icon=multimedia-player
Categories=Audio;AudioVideo;Multimedia;
Terminal=false
StartupNotify=true
EOF
    
    print_success "Desktop entry created"
    echo "Piano now appears in your applications menu!"
}

# Main installation
main() {
    print_header
    
    # Detect OS
    detect_os
    print_info "Detected OS: $OS $OS_VERSION"
    echo ""
    
    # Check if we're in the right directory
    if [ ! -f "README.md" ] || [ ! -d "cpp" ] || [ ! -d "rust" ]; then
        print_error "Please run this script from the piano directory"
        exit 1
    fi
    
    # Ask user what to do
    echo ""
    echo "What would you like to do?"
    echo "1) Full installation (dependencies + build + setup)"
    echo "2) Skip dependency installation (already installed)"
    echo "3) Build only (skip dependencies)"
    echo "4) Verify dependencies only"
    echo "5) Exit"
    echo ""
    read -p "Enter choice (1-5): " choice
    
    case $choice in
        1)
            print_info "Starting full installation..."
            install_dependencies
            echo ""
            verify_dependencies || {
                print_error "Dependency verification failed"
                exit 1
            }
            echo ""
            build_cpp || exit 1
            echo ""
            build_rust || exit 1
            echo ""
            create_launch_script
            create_desktop_entry
            
            echo ""
            print_header
            print_success "Installation complete!"
            echo ""
            echo "To run the piano application:"
            echo "  ./piano.sh"
            echo ""
            echo "Or use:"
            echo "  ./rust/target/release/piano"
            echo ""
            ;;
        
        2)
            print_info "Skipping dependency installation..."
            echo ""
            verify_dependencies || {
                print_error "Dependency verification failed"
                exit 1
            }
            echo ""
            build_cpp || exit 1
            echo ""
            build_rust || exit 1
            echo ""
            create_launch_script
            create_desktop_entry
            
            echo ""
            print_header
            print_success "Build complete!"
            echo ""
            echo "To run the piano application:"
            echo "  ./piano.sh"
            echo ""
            ;;
        
        3)
            print_info "Building without dependency check..."
            echo ""
            build_cpp || exit 1
            echo ""
            build_rust || exit 1
            echo ""
            create_launch_script
            
            echo ""
            print_header
            print_success "Build complete!"
            echo ""
            ;;
        
        4)
            verify_dependencies || {
                print_error "Some dependencies are missing"
                echo ""
                echo "Run './install.sh' and select option 1 to install them"
                exit 1
            }
            print_success "All dependencies are installed!"
            ;;
        
        5)
            print_info "Exiting..."
            exit 0
            ;;
        
        *)
            print_error "Invalid choice"
            exit 1
            ;;
    esac
}

# Run main function
main
