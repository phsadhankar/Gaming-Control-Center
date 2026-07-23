use std::process::Command;

pub fn check_hwmon_group() -> bool {
    let output = Command::new("getent")
        .args(["group", "hwmon"])
        .output();

    matches!(output, Ok(out) if out.status.success())
}

pub fn check_video_group() -> bool {
    let output = Command::new("getent")
        .args(["group", "video"])
        .output();

    matches!(output, Ok(out) if out.status.success())
}

pub fn check_command(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn check_user_service(service: &str) -> bool {
    let output = Command::new("systemctl")
        .args(["--user", "is-active", &format!("{}.service", service)])
        .output();

    matches!(output, Ok(out) if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "active")
}

pub fn check_system_service(service: &str) -> bool {
    let output = Command::new("systemctl")
        .args(["is-active", &format!("{}.service", service)])
        .output();

    matches!(output, Ok(out) if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "active")
}

pub fn install_package(package: &str) -> Result<String, String> {
    let output = Command::new("pkexec")
        .args(["pacman", "-S", "--noconfirm", package])
        .output()
        .map_err(|e| format!("Failed to run pkexec: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if output.status.success() {
        Ok(format!("{}{}", stdout, stderr))
    } else {
        Err(format!("Install failed (exit {}): {}", output.status.code().unwrap_or(-1), stderr))
    }
}

pub fn generate_setup_script() -> String {
    r#"#!/bin/bash
# Gaming Control Center - System Setup Script
# Run this script once to configure hardware access permissions

set -e

echo "=== Gaming Control Center Setup ==="
echo ""

# Check if running as root
if [ "$EUID" -eq 0 ]; then
    echo "ERROR: Do not run this script as root. It will ask for sudo when needed."
    exit 1
fi

# Create hwmon group if it doesn't exist
if ! getent group hwmon > /dev/null 2>&1; then
    echo "Creating 'hwmon' group..."
    sudo groupadd -r hwmon
fi

# Create i2c group if it doesn't exist
if ! getent group i2c > /dev/null 2>&1; then
    echo "Creating 'i2c' group..."
    sudo groupadd -r i2c
fi

# Add user to groups
echo "Adding user to hardware groups..."
sudo usermod -aG hwmon "$USER"
sudo usermod -aG video "$USER"
sudo usermod -aG i2c "$USER"

# Install udev rules
echo "Installing udev rules..."

sudo tee /etc/udev/rules.d/60-hwmon.rules > /dev/null << 'EOF'
# hwmon group access for fan control
SUBSYSTEM=="hwmon", KERNEL=="hwmon[0-9]*", ACTION=="add", GROUP="hwmon", MODE="0660"
EOF

sudo tee /etc/udev/rules.d/98-i2c.rules > /dev/null << 'EOF'
# I2C bus access for RGB controllers
KERNEL=="i2c-[0-9]*", GROUP="i2c", MODE="0660"
EOF

sudo tee /etc/udev/rules.d/99-gpu-drm.rules > /dev/null << 'EOF'
# DRM device access for GPU control
SUBSYSTEM=="drm", KERNEL=="card[0-9]*", GROUP="video", MODE="0660"
EOF

# Reload udev rules
echo "Reloading udev rules..."
sudo udevadm control --reload-rules
sudo udevadm trigger

# Setup OpenRGB user service
echo "Setting up OpenRGB systemd user service..."
mkdir -p ~/.config/systemd/user/

cat > ~/.config/systemd/user/openrgb.service << 'EOF'
[Unit]
Description=OpenRGB Server
After=graphical-session.target

[Service]
Type=simple
ExecStart=/usr/bin/openrgb --server --noautoconnect
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable openrgb.service 2>/dev/null || true

echo ""
echo "=== Setup Complete ==="
echo ""
echo "Groups added: hwmon, video, i2c"
echo "udev rules installed"
echo "OpenRGB user service configured"
echo ""
echo "IMPORTANT: You must log out and back in (or reboot) for group changes to take effect."
echo ""
read -p "Press Enter to exit..."
"#.to_string()
}
