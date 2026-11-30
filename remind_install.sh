#!/usr/bin/env bash

set -Eeuo pipefail
ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="$HOME/.local/bin"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"

SERVICE_DIR="$CONFIG_DIR/systemd/user"
HYPR_SCRIPT_DIR="$CONFIG_DIR/hypr/scripts"
ROFI_DIR="$CONFIG_DIR/rofi"

# --------------------------------------------------
# Check dependencies
# --------------------------------------------------

echo "[1/6] Checking dependencies..."

for cmd in cargo systemctl install find; do
  if ! command -v "$cmd" &>/dev/null; then
    echo "Error: $cmd is not installed."
    exit 1
  fi
done

# --------------------------------------------------
# Locate Rofi script
# --------------------------------------------------

echo "[2/6] Locating Rofi script..."

SCRIPT_DIR="$(find "$ROOT_DIR/crates/remind/scripts" \
  -type f \
  -name "remind-rofi.sh" \
  -printf '%h\n' \
  -quit)"

if [[ -z "$SCRIPT_DIR" || ! -f "$SCRIPT_DIR/remind-rofi.sh" ]]; then
  echo "Error: remind-rofi.sh not found."
  exit 1
fi

THEME_SOURCE="$ROOT_DIR/crates/remind/assets/remind.rasi"

if [[ ! -f "$THEME_SOURCE" ]]; then
  echo "Error: remind.rasi not found."
  exit 1
fi

# --------------------------------------------------
# Build
# --------------------------------------------------

echo "[3/6] Building binaries..."

cargo build \
  --release \
  --manifest-path "$ROOT_DIR/Cargo.toml" \
  -p remind \
  --bins

# --------------------------------------------------
# Install binaries
# --------------------------------------------------

echo "[4/6] Installing binaries..."

install -Dm755 \
  "$ROOT_DIR/target/release/remind" \
  "$BIN_DIR/remind"

install -Dm755 \
  "$ROOT_DIR/target/release/remind-daemon" \
  "$BIN_DIR/remind-daemon"

# --------------------------------------------------
# Install Rofi interface
# --------------------------------------------------

echo "[5/6] Installing Rofi interface..."

install -Dm755 \
  "$SCRIPT_DIR/remind-rofi.sh" \
  "$HYPR_SCRIPT_DIR/remind-rofi.sh"

install -Dm644 \
  "$THEME_SOURCE" \
  "$ROFI_DIR/remind.rasi"

# --------------------------------------------------
# Setup systemd service
# --------------------------------------------------

echo "[6/6] Setting up systemd service..."

install -d "$SERVICE_DIR"

cat >"$SERVICE_DIR/remind.service" <<'EOF'
[Unit]
Description=Remind Notification Daemon
After=graphical-session.target

[Service]
Type=simple
ExecStart=%h/.local/bin/remind-daemon
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable --now remind.service

# --------------------------------------------------
# Finished
# --------------------------------------------------

echo
echo "Remind installed successfully!"
echo
echo "Installed files:"
echo "  $BIN_DIR/remind"
echo "  $BIN_DIR/remind-daemon"
echo "  $HYPR_SCRIPT_DIR/remind-rofi.sh"
echo "  $ROFI_DIR/remind.rasi"
echo
echo "Service status:"

systemctl --user status remind.service --no-pager || true
