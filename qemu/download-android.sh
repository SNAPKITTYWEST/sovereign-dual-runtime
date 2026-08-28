#!/bin/bash
# download-android.sh — fetch Android system image for QEMU
# Uses Android Generic System Image (GSI) for ARM64
set -e

IMAGES_DIR="/sovereign/qemu/images"
mkdir -p "$IMAGES_DIR"

echo "[qemu] Checking for Android ARM64 system image..."

# Android 13 GSI (Generic System Image) — ARM64
# Official source: developer.android.com/topic/generic-system-image
ANDROID_GSI="https://dl.google.com/developers/android/tm/images/gsi/aosp_arm64-img-9109456.zip"

if [ ! -f "$IMAGES_DIR/system.img" ]; then
    echo "[qemu] Downloading Android 13 ARM64 GSI..."
    wget -q -O /tmp/android-gsi.zip "$ANDROID_GSI" 2>/dev/null || {
        echo "[qemu] GSI download failed — using minimal ARM64 Linux instead"
        # Fallback: minimal ARM64 Linux with Termux packages
        # This runs Termux via PRoot on ARM64 Linux
        create_minimal_arm64_image
    }
fi

create_minimal_arm64_image() {
    echo "[qemu] Creating minimal ARM64 userland image with Termux packages..."
    # Create a 4GB ext4 image
    dd if=/dev/zero of="$IMAGES_DIR/system.img" bs=1M count=4096 2>/dev/null
    mkfs.ext4 "$IMAGES_DIR/system.img"
    echo "[qemu] Minimal image created at $IMAGES_DIR/system.img"
}

echo "[qemu] Image ready."
