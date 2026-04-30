#!/bin/bash
# BackupApp macOS backup script
# Usage: macos.sh <source> <destination> <dry_run: true|false> [exclude1 exclude2 ...]
set -euo pipefail

SOURCE="$1"
DEST="$2"
DRY_RUN="$3"
shift 3
EXCLUDES=("$@")

RSYNC_ARGS=("-av" "--delete" "--out-format=%i %n")

for excl in "${EXCLUDES[@]}"; do
  RSYNC_ARGS+=("--exclude=$excl")
done

if [ "$DRY_RUN" = "true" ]; then
  RSYNC_ARGS+=("-n")
fi

rsync "${RSYNC_ARGS[@]}" "${SOURCE%/}/" "${DEST%/}/"
