#!/bin/bash
# BackupApp launcher — handles snap/glibc libpthread conflict on Ubuntu
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP=$(find "$SCRIPT_DIR" -maxdepth 1 -name "BackupApp*.AppImage" | head -1)

if [ -z "$APP" ]; then
  echo "Error: BackupApp AppImage not found in $SCRIPT_DIR"
  exit 1
fi

chmod +x "$APP"

# On Ubuntu systems with snap, libpthread from snap conflicts with glibc.
# Preload the system pthread if snap is present.
PTHREAD="/lib/x86_64-linux-gnu/libpthread.so.0"
if [ -f "$PTHREAD" ] && command -v snap >/dev/null 2>&1; then
  exec env LD_PRELOAD="$PTHREAD" "$APP" "$@"
else
  exec "$APP" "$@"
fi
