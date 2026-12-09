#!/bin/bash
# SANAD-DNS Android Build Script
# Cross-compiles Rust library for Android and builds APK

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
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
    
    if ! command -v cargo &> /dev/null; then
        echo -e "${RED}Error: cargo not found${NC}"
        exit 1
    fi
    
    if ! command -v rustup &> /dev/null; then
        echo -e "${RED}Error: rustup not found${NC}"
        exit 1
    fi
    
    if [ ! -d "$ANDROID_NDK_HOME" ]; then
        echo -e "${RED}Error: Android NDK not found at $ANDROID_NDK_HOME${NC}"
        echo "Set ANDROID_NDK_HOME environment variable"
        exit 1
    fi
    
    # Check for cargo-ndk
    if ! cargo install --list | grep -q "cargo-ndk"; then
        echo -e "${YELLOW}Installing cargo-ndk...${NC}"
        cargo install cargo-ndk
    fi
    
    # Add Android targets
    for target in "${TARGETS[@]}"; do
        rustup target add "$target" 2>/dev/null || true
    done
    
    echo -e "${GREEN}Prerequisites OK${NC}"
}

# Build Rust library for all Android targets
build_rust() {
    echo -e "${YELLOW}Building Rust library for Android targets...${NC}"
    
    cd "$RUST_CRATE"
    
    for target in "${TARGETS[@]}"; do
        echo -e "${YELLOW}Building for $target...${NC}"
        
        # Set up environment for cross-compilation
        export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang"
        export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/armv7a-linux-androideabi24-clang"
        export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/x86_64-linux-android24-clang"
        export CARGO_TARGET_I686_LINUX_ANDROID_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/i686-linux-android24-clang"
        
        # Build with cargo-ndk
        cargo ndk \
            --target "$target" \
            --platform 24 \
            --build \
            --release \
            -- -Z build-std=std,panic_abort -Z build-std-features=panic_immediate_abort
        
        # Copy .so to jniLibs
        local arch_dir
        case "$target" in
            aarch64-linux-android) arch_dir="arm64-v8a" ;;
            armv7-linux-androideabi) arch_dir="armeabi-v7a" ;;
            x86_64-linux-android) arch_dir="x86_64" ;;
            i686-linux-android) arch_dir="x86" ;;
        esac
        
        local jni_libs_dir="$ANDROID_PROJECT/app/src/main/jniLibs/$arch_dir"
        mkdir -p "$jni_libs_dir"
        
        cp "target/$target/release/libsanad_android.so" "$jni_libs_dir/"
        echo -e "${GREEN}  Copied to $jni_libs_dir${NC}"
    done
    
    echo -e "${GREEN}Rust build complete${NC}"
}

# Build Android APK
build_apk() {
    echo -e "${YELLOW}Building Android APK...${NC}"
    
    cd "$ANDROID_PROJECT"
    
    # Make gradlew executable
    chmod +x gradlew
    
    # Build debug APK
    ./gradlew assembleDebug
    
    # Build release APK (requires signing config)
    # ./gradlew assembleRelease
    
    echo -e "${GREEN}APK build complete${NC}"
    echo "Debug APK: $ANDROID_PROJECT/app/build/outputs/apk/debug/app-debug.apk"
}

# Main
main() {
    check_prerequisites
    build_rust
    build_apk
    
    echo -e "${GREEN}=====================================${NC}"
    echo -e "${GREEN}Build successful!${NC}"
    echo -e "${GREEN}=====================================${NC}"
}

# Run main
main "$@"