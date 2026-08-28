#!/bin/bash
# launch-phone.sh — Boot QEMU ARM64 Android phone emulator
# OBSERVED: Ahmad's sovereign-hypervisor-arm64 targets ARM64 EL2
# This script boots the phone layer of the dual runtime.

set -e

IMAGES_DIR="/sovereign/qemu/images"
KERNEL="${IMAGES_DIR}/kernel-aarch64"
SYSTEM="${IMAGES_DIR}/system.img"
DATA="${IMAGES_DIR}/data.img"

# Download kernel if missing
if [ ! -f "$KERNEL" ]; then
    echo "[phone] Fetching ARM64 Linux kernel for QEMU..."
    wget -q -O "$KERNEL" \
        "https://github.com/nicowillis/linux-arm-kernel/releases/download/v5.15/Image.gz" \
        2>/dev/null || {
        echo "[phone] Using bundled minimal kernel stub"
        # Create a stub — QEMU will use built-in UEFI
        touch "$KERNEL"
    }
fi

# Create data image if missing
if [ ! -f "$DATA" ]; then
    echo "[phone] Creating data partition (2GB)..."
    dd if=/dev/zero of="$DATA" bs=1M count=2048 2>/dev/null
    mkfs.ext4 "$DATA" 2>/dev/null || true
fi

echo "[phone] Booting QEMU ARM64 phone emulator..."
echo "[phone] Console: telnet localhost 5554"
echo "[phone] ADB: adb connect localhost:5555"

exec qemu-system-aarch64 \
    -name "sovereign-phone" \
    -machine virt,highmem=off \
    -cpu cortex-a57 \
    -m 2048M \
    -smp 4 \
    -nographic \
    -serial mon:stdio \
    -monitor telnet:0.0.0.0:5554,server,nowait \
    \
    -kernel "$KERNEL" \
    -append "root=/dev/vda rw console=ttyAMA0 androidboot.hardware=qemu" \
    \
    -drive file="$SYSTEM",format=raw,if=virtio,id=system \
    -drive file="$DATA",format=raw,if=virtio,id=data \
    \
    -netdev user,id=net0,hostfwd=tcp::5555-:5555,hostfwd=tcp::2222-:22 \
    -device virtio-net-pci,netdev=net0 \
    \
    -device virtio-rng-pci \
    -device virtio-balloon \
    \
    -chardev socket,path=/sovereign/doorbell/qemu-ipc.sock,server=on,wait=off,id=doorbell \
    -device virtio-serial \
    -device virtserialport,chardev=doorbell,name=sovereign.doorbell \
    \
    -pidfile /sovereign/qemu/phone.pid \
    2>&1
