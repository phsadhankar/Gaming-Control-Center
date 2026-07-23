#!/bin/bash
# Gaming Control Center - System Setup Script
# Run this script once to configure hardware access permissions

set -e

echo "============================================"
echo "  Gaming Control Center - System Setup"
echo "============================================"
echo ""

# Check if running as root
if [ "$EUID" -eq 0 ]; then
    echo "ERROR: Do not run this script as root."
    echo "It will ask for sudo when needed."
    exit 1
fi

# Check for required packages
echo "[1/8] Checking required packages..."
MISSING_PACKAGES=()

for pkg in lm_sensors; do
    if ! pacman -Qi "$pkg" &>/dev/null; then
        MISSING_PACKAGES+=("$pkg")
    fi
done

if [ ${#MISSING_PACKAGES[@]} -gt 0 ]; then
    echo "  Installing missing packages: ${MISSING_PACKAGES[*]}"
    sudo pacman -S --noconfirm "${MISSING_PACKAGES[@]}"
else
    echo "  All required packages installed."
fi

# Check for optional packages
echo ""
echo "[2/8] Checking optional packages..."
for pkg in openrgb lact; do
    if pacman -Qi "$pkg" &>/dev/null; then
        echo "  $pkg: installed"
    else
        echo "  $pkg: not installed (optional - install with: pacman -S $pkg)"
    fi
done

# Create groups
echo ""
echo "[3/8] Creating system groups..."

if ! getent group hwmon &>/dev/null; then
    sudo groupadd -r hwmon
    echo "  Created 'hwmon' group"
else
    echo "  'hwmon' group already exists"
fi

if ! getent group i2c &>/dev/null; then
    sudo groupadd -r i2c
    echo "  Created 'i2c' group"
else
    echo "  'i2c' group already exists"
fi

# Add user to groups
echo ""
echo "[4/8] Adding user to hardware groups..."
sudo usermod -aG hwmon "$USER"
sudo usermod -aG video "$USER"
sudo usermod -aG i2c "$USER"
echo "  Added $USER to: hwmon, video, i2c"

# Install udev rules
echo ""
echo "[5/8] Installing udev rules..."

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

sudo cp "$SCRIPT_DIR/60-hwmon.rules" /etc/udev/rules.d/
sudo cp "$SCRIPT_DIR/98-i2c.rules" /etc/udev/rules.d/
sudo cp "$SCRIPT_DIR/99-gpu-drm.rules" /etc/udev/rules.d/
echo "  Installed udev rules"

# Reload udev
echo ""
echo "[6/8] Reloading udev rules..."
sudo udevadm control --reload-rules
sudo udevadm trigger
echo "  Done"

# Setup OpenRGB user service
echo ""
echo "[7/8] Setting up OpenRGB systemd user service..."
mkdir -p ~/.config/systemd/user/

if [ -f "$SCRIPT_DIR/openrgb.service" ]; then
    cp "$SCRIPT_DIR/openrgb.service" ~/.config/systemd/user/
    systemctl --user daemon-reload
    systemctl --user enable openrgb.service 2>/dev/null || true
    echo "  OpenRGB user service configured"
else
    echo "  WARNING: openrgb.service file not found"
fi

# Enable LACT daemon if installed
echo ""
echo "[8/8] Checking LACT daemon..."
if pacman -Qi lact &>/dev/null; then
    sudo systemctl enable --now lactd 2>/dev/null || true
    echo "  LACT daemon enabled"
else
    echo "  LACT not installed, skipping"
fi

echo ""
echo "============================================"
echo "  Setup Complete!"
echo "============================================"
echo ""
echo "Groups configured: hwmon, video, i2c"
echo "udev rules installed: 60-hwmon, 98-i2c, 99-gpu-drm"
echo "OpenRGB service: ~/.config/systemd/user/openrgb.service"
echo ""
echo "IMPORTANT: You must LOG OUT AND BACK IN (or reboot)"
echo "for group changes to take effect."
echo ""
read -p "Press Enter to exit..."
