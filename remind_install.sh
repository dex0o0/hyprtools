#!/usr/bin/env bash

set -Eeuo pipefail

APP_NAME="remind"
BIN_DIR="${HOME}/.local/bin"
SERVICE_DIR="${HOME}/.config/systemd/user"

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

# Check dependencies
for cmd in cargo systemctl install; do
  if ! command -v "$cmd" &>/dev/null; then
    echo "Error: $cmd is not installed."
    exit 1
  fi
done

echo "[1/5] Building binaries..."

cargo build \
  --release \
  --manifest-path "$ROOT_DIR/Cargo.toml" \
  -p remind \
  --bins

echo "[2/5] Installing binaries..."

mkdir -p "$BIN_DIR"

install -Dm755 \
  "$ROOT_DIR/target/release/remind" \
  "$BIN_DIR/remind"

install -Dm755 \
  "$ROOT_DIR/target/release/remind-daemon" \
  "$BIN_DIR/remind-daemon"

echo "[3/5] Creating systemd service..."

mkdir -p "$SERVICE_DIR"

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

echo "[4/5] Reloading systemd..."

systemctl --user daemon-reload

echo "[5/5] Enabling and starting daemon..."

systemctl --user enable --now remind.service
systemctl --user restart remind.service

echo
echo "Remind installed successfully!"
echo
echo "Binaries:"
echo "  remind"
echo "  remind-daemon"
echo
echo "Service status:"
systemctl --user status remind.service --no-pager
