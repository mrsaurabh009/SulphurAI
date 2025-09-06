#!/bin/bash

# Sulphur AI Build Script
# This script handles building the application for development and production

set -e  # Exit on any error

# Default values
MODE="dev"
CLEAN=false
HELP=false

# Color codes
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
GRAY='\033[0;37m'
NC='\033[0m' # No Color

# Parse command line arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        -m|--mode)
            MODE="$2"
            shift 2
            ;;
        -c|--clean)
            CLEAN=true
            shift
            ;;
        -h|--help)
            HELP=true
            shift
            ;;
        *)
            echo -e "${RED}Unknown option: $1${NC}"
            exit 1
            ;;
    esac
done

if [ "$HELP" = true ]; then
    echo "Sulphur AI Build Script"
    echo ""
    echo "Usage: ./build.sh [options]"
    echo ""
    echo "Options:"
    echo "  -m, --mode <dev|prod>  Build mode (default: dev)"
    echo "  -c, --clean            Clean build directories before building"
    echo "  -h, --help             Show this help message"
    echo ""
    echo "Examples:"
    echo "  ./build.sh                     # Development build"
    echo "  ./build.sh --mode prod         # Production build"
    echo "  ./build.sh --mode dev --clean  # Clean development build"
    exit 0
fi

echo -e "${CYAN}🚀 Sulphur AI Build Script${NC}"
echo -e "${GREEN}Mode: $MODE${NC}"

# Change to project root directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
cd "$PROJECT_ROOT"

# Clean build directories if requested
if [ "$CLEAN" = true ]; then
    echo -e "${YELLOW}🧹 Cleaning build directories...${NC}"
    
    if [ -d "target" ]; then
        rm -rf "target"
        echo -e "${GRAY}   Removed: target/${NC}"
    fi
    
    if [ -d "src-tauri/target" ]; then
        rm -rf "src-tauri/target"
        echo -e "${GRAY}   Removed: src-tauri/target/${NC}"
    fi
    
    if [ -d "dist" ]; then
        rm -rf "dist"
        echo -e "${GRAY}   Removed: dist/${NC}"
    fi
    
    if [ -d "node_modules" ]; then
        rm -rf "node_modules"
        echo -e "${GRAY}   Removed: node_modules/${NC}"
    fi
fi

# Check prerequisites
echo -e "${YELLOW}🔍 Checking prerequisites...${NC}"

# Check if Rust is installed
if command -v cargo &> /dev/null; then
    RUST_VERSION=$(cargo --version)
    echo -e "${GREEN}   ✅ Rust: $RUST_VERSION${NC}"
else
    echo -e "${RED}   ❌ Rust not found. Please install Rust from https://rustup.rs/${NC}"
    exit 1
fi

# Check if Node.js is installed
if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version)
    echo -e "${GREEN}   ✅ Node.js: $NODE_VERSION${NC}"
else
    echo -e "${RED}   ❌ Node.js not found. Please install Node.js from https://nodejs.org/${NC}"
    exit 1
fi

# Check if Tauri CLI is installed
if cargo tauri --version &> /dev/null; then
    TAURI_VERSION=$(cargo tauri --version)
    echo -e "${GREEN}   ✅ Tauri CLI: $TAURI_VERSION${NC}"
else
    echo -e "${YELLOW}   ⚠️  Tauri CLI not found. Installing...${NC}"
    cargo install tauri-cli
fi

# Install npm dependencies
if [ ! -d "node_modules" ] || [ "$CLEAN" = true ]; then
    echo -e "${YELLOW}📦 Installing npm dependencies...${NC}"
    npm install
fi

# Build based on mode
if [ "$MODE" = "dev" ]; then
    echo -e "${YELLOW}🔨 Starting development build...${NC}"
    echo -e "${GRAY}   This will start the development server with hot reload${NC}"
    echo -e "${GRAY}   Press Ctrl+C to stop the development server${NC}"
    echo ""
    
    cargo tauri dev
elif [ "$MODE" = "prod" ]; then
    echo -e "${YELLOW}🔨 Starting production build...${NC}"
    echo -e "${GRAY}   This may take several minutes...${NC}"
    
    # Run tests first
    echo -e "${YELLOW}🧪 Running tests...${NC}"
    if ! cargo test; then
        echo -e "${RED}❌ Tests failed. Aborting build.${NC}"
        exit 1
    fi
    
    # Build for production
    if cargo tauri build; then
        echo -e "${GREEN}✅ Production build completed successfully!${NC}"
        echo -e "${CYAN}📁 Build artifacts are in:${NC}"
        echo -e "${GRAY}   - src-tauri/target/release/bundle/${NC}"
        
        # List the generated files
        if [ -d "src-tauri/target/release/bundle" ]; then
            echo -e "${CYAN}Generated files:${NC}"
            find src-tauri/target/release/bundle -type f -name "sulphur-ai*" | head -10 | while read file; do
                echo -e "${GRAY}   - $file${NC}"
            done
        fi
    else
        echo -e "${RED}❌ Production build failed${NC}"
        exit 1
    fi
else
    echo -e "${RED}❌ Invalid mode: $MODE. Use 'dev' or 'prod'${NC}"
    exit 1
fi

echo -e "${GREEN}✨ Build script completed!${NC}"
