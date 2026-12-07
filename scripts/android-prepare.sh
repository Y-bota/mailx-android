#!/usr/bin/env bash
# Prepares a Tauri project directory for the Android build.
#
# The desktop host lives in `desktop/`, but the Tauri CLI expects `src-tauri`
# next to the frontend when it is invoked without `--config`. This script makes
# a throwaway copy of the host with the Android config installed, leaving the
# desktop project untouched.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

rm -rf src-tauri
mkdir -p src-tauri
# Copy the host crate only; Cargo target dirs and generated projects stay out.
tar -C desktop -cf - \
    --exclude=target \
    --exclude=gen \
    --exclude=binaries \
    . | tar -C src-tauri -xf -
cp desktop/tauri.android.conf.json src-tauri/tauri.conf.json

echo "src-tauri prepared from desktop/ with tauri.android.conf.json"
