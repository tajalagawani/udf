#!/bin/bash

# Urban Optimizer Build Script
# Builds both Rust WASM core and TypeScript API

set -e

# Source cargo environment if available
if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
fi

echo "================================================"
echo "Urban Optimizer Build Script"
echo "================================================"

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$PROJECT_ROOT"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_step() {
    echo -e "${GREEN}[STEP]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check prerequisites
check_prerequisites() {
    print_step "Checking prerequisites..."

    if ! command -v node &> /dev/null; then
        print_error "Node.js not found. Please install Node.js >= 18"
        exit 1
    fi

    echo "Prerequisites check passed."
}

# Check Rust prerequisites
check_rust_prerequisites() {
    if ! command -v cargo &> /dev/null; then
        print_error "Rust/Cargo not found. Please install Rust: https://rustup.rs/"
        exit 1
    fi

    if ! command -v wasm-pack &> /dev/null; then
        print_warning "wasm-pack not found. Installing..."
        cargo install wasm-pack
    fi
}

# Build Rust WASM
build_wasm() {
    check_rust_prerequisites
    print_step "Building Rust WASM module..."

    cd "$PROJECT_ROOT/rust-core"

    # Build for NodeJS target
    wasm-pack build --target nodejs --out-dir ../api/wasm

    echo "WASM build complete."
}

# Build TypeScript API
build_api() {
    print_step "Building TypeScript API..."

    cd "$PROJECT_ROOT/api"

    # Install dependencies if needed
    if [ ! -d "node_modules" ]; then
        print_step "Installing npm dependencies..."
        npm install
    fi

    # Build TypeScript
    npm run build

    echo "TypeScript API build complete."
}

# Run tests
run_tests() {
    print_step "Running tests..."

    # Rust tests
    cd "$PROJECT_ROOT/rust-core"
    cargo test

    # TypeScript tests
    cd "$PROJECT_ROOT/api"
    npm test

    echo "All tests passed."
}

# Main build
main() {
    check_prerequisites

    case "${1:-all}" in
        wasm)
            build_wasm
            ;;
        api)
            build_api
            ;;
        test)
            run_tests
            ;;
        all)
            build_wasm
            build_api
            ;;
        *)
            echo "Usage: $0 {wasm|api|test|all}"
            exit 1
            ;;
    esac

    echo ""
    echo "================================================"
    echo -e "${GREEN}Build completed successfully!${NC}"
    echo "================================================"
}

main "$@"
