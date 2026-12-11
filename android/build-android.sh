#!/bin/bash
# SANAD-DNS Android Build Script
# Cross-compiles Rust library for Android and builds APK

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_PROJECT="$PROJECT_ROOT/android"
RUST_CRATE="$PROJECT_ROOT/crates/sanad-android"
TARGETS=("aarch64-linux-android" "armv7-linux-androideabi" "x86_64-linux-android" "i686-linux-android")

# NDK path (adjust as needed)
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/opt/android-ndk}"
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}"

echo -e "${GREEN}=====================================${NC}"
echo -e "${GREEN}SANAD-DNS Android Build${NC}"
echo -e "${GREEN}=====================================${NC}"
echo "Project root: $PROJECT_ROOT"
echo "Android project: $ANDROID_PROJECT"
echo "Rust crate: $RUST_CRATE"
echo "NDK: $ANDROID_NDK_HOME"
echo ""

# Check prerequisites
check_prerequisites() {
    echo -e "${YELLOW}Checking prerequisites...${NC}"
    
    # Check Rust
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}Error: cargo not found. Install Rust from https://rustup.rs${NC}"
        exit 1
    fi
    echo "  ✓ Rust: $(cargo --version)"
    
    # Check cargo-ndk
    if ! cargo install --list | grep -q cargo-ndk; then
        echo -e "${YELLOW}Installing cargo-ndk...${NC}"
        cargo install cargo-ndk
    fi
    echo "  ✓ cargo-ndk installed"
    
    # Check NDK
    if [ ! -d "$ANDROID_NDK_HOME" ]; then
        echo -e "${RED}Error: Android NDK not found at $ANDROID_NDK_HOME${NC}"
        echo "Set ANDROID_NDK_HOME environment variable"
        exit 1
    fi
    echo "  ✓ NDK: $ANDROID_NDK_HOME"
    
    # Check SDK
    if [ ! -d "$ANDROID_SDK_ROOT" ]; then
        echo -e "${RED}Error: Android SDK not found at $ANDROID_SDK_ROOT${NC}"
        echo "Set ANDROID_SDK_ROOT environment variable"
        exit 1
    fi
    echo "  ✓ SDK: $ANDROID_SDK_ROOT"
    
    # Check Gradle wrapper
    if [ ! -f "$ANDROID_PROJECT/gradlew" ]; then
        echo -e "${RED}Error: Gradle wrapper not found${NC}"
        exit 1
    fi
    echo "  ✓ Gradle wrapper found"
    
    echo ""
}

# Add Rust targets
add_rust_targets() {
    echo -e "${YELLOW}Adding Rust targets...${NC}"
    for target in "${TARGETS[@]}"; do
        rustup target add "$target" 2>/dev/null || true
    done
    echo "  ✓ Targets added"
    echo ""
}

# Build Rust library for Android
build_rust() {
    echo -e "${YELLOW}Building Rust library for Android...${NC}"
    
    cd "$RUST_CRATE"
    
    # Build for all targets
    cargo ndk build --release \
        --target aarch64-linux-android \
        --target armv7-linux-androideabi \
        --target x86_64-linux-android \
        --target i686-linux-android \
        --manifest-path Cargo.toml \
        -p sanad-android
    
    if [ $? -ne 0 ]; then
        echo -e "${RED}Error: Rust build failed${NC}"
        exit 1
    fi
    
    echo -e "${GREEN}✓ Rust library built successfully${NC}"
    echo ""
}

# Copy Rust libraries to Android project
copy_libraries() {
    echo -e "${YELLOW}Copying libraries to Android project...${NC}"
    
    # The cargo-ndk places libraries in the correct location automatically
    # But we verify they exist
    for target in "${TARGETS[@]}"; do
        LIB_PATH="$RUST_CRATE/target/$target/release/libsanad_android.so"
        if [ ! -f "$LIB_PATH" ]; then
            echo -e "${RED}Error: Library not found at $LIB_PATH${NC}"
            exit 1
        fi
        echo "  ✓ $target: libsanad_android.so"
    done
    
    echo -e "${GREEN}✓ All libraries verified${NC}"
    echo ""
}

# Build Android APK/AAB
build_android() {
    echo -e "${YELLOW}Building Android APK...${NC}"
    
    cd "$ANDROID_PROJECT"
    
    # Make gradlew executable
    chmod +x gradlew
    
    # Build debug APK
    ./gradlew assembleDebug --no-daemon
    
    if [ $? -ne 0 ]; then
        echo -e "${RED}Error: Android build failed${NC}"
        exit 1
    fi
    
    # Build release AAB (for Play Store)
    # ./gradlew bundleRelease --no-daemon
    
    echo -e "${GREEN}✓ Android APK built successfully${NC}"
    echo ""
    
    # Show output location
    APK_PATH="$ANDROID_PROJECT/app/build/outputs/apk/debug/app-debug.apk"
    if [ -f "$APK_PATH" ]; then
        echo -e "${BLUE}Debug APK: $APK_PATH${NC}"
        echo -e "${BLUE}Size: $(du -h "$APK_PATH" | cut -f1)${NC}"
    fi
    
    AAB_PATH="$ANDROID_PROJECT/app/build/outputs/bundle/release/app-release.aab"
    if [ -f "$AAB_PATH" ]; then
        echo -e "${BLUE}Release AAB: $AAB_PATH${NC}"
        echo -e "${BLUE}Size: $(du -h "$AAB_PATH" | cut -f1)${NC}"
    fi
}

# Run tests
run_tests() {
    echo -e "${YELLOW}Running tests...${NC}"
    
    cd "$RUST_CRATE"
    cargo test --target aarch64-linux-android --no-run 2>/dev/null || true
    
    cd "$ANDROID_PROJECT"
    ./gradlew testDebugUnitTest --no-daemon
    
    echo -e "${GREEN}✓ Tests completed${NC}"
    echo ""
}

# Clean build artifacts
clean_build() {
    echo -e "${YELLOW}Cleaning build artifacts...${NC}"
    
    cd "$RUST_CRATE"
    cargo clean
    
    cd "$ANDROID_PROJECT"
    ./gradlew clean --no-daemon
    
    echo -e "${GREEN}✓ Clean completed${NC}"
    echo ""
}

# Main build flow
main() {
    local COMMAND="${1:-build}"
    
    case "$COMMAND" in
        build)
            check_prerequisites
            add_rust_targets
            build_rust
            copy_libraries
            build_android
            ;;
        rust-only)
            check_prerequisites
            add_rust_targets
            build_rust
            copy_libraries
            ;;
        android-only)
            check_prerequisites
            build_android
            ;;
        test)
            check_prerequisites
            run_tests
            ;;
        clean)
            clean_build
            ;;
        *)
            echo "Usage: $0 {build|rust-only|android-only|test|clean}"
            echo ""
            echo "Commands:"
            echo "  build        - Full build (Rust + Android) [default]"
            echo "  rust-only    - Build only Rust library"
            echo "  android-only - Build only Android APK (requires Rust libs)"
            echo "  test         - Run tests"
            echo "  clean        - Clean all build artifacts"
            exit 1
            ;;
    esac
    
    echo -e "${GREEN}=====================================${NC}"
    echo -e "${GREEN}Build completed successfully!${NC}"
    echo -e "${GREEN}=====================================${NC}"
}

main "$@"