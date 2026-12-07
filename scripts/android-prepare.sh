#!/usr/bin/env bash
# Prepares a Tauri project directory for the Android build.
#
# The desktop host lives in `desktop/`, but the Tauri CLI expects `src-tauri`
# next to the frontend when it is invoked without `--config`. This script makes
# a copy of the host as an extra workspace member under a different package
# name, with the Android config installed, leaving the desktop project intact.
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
    --exclude='tauri.android.conf.json' \
    . | tar -C src-tauri -xf -

# A distinct package name lets both hosts share one workspace.
sed -i 's/^name = "mailx-desktop"$/name = "mailx-android"/' src-tauri/Cargo.toml
sed -i 's/^members = \(\[.*\)\]$/members = \1, "src-tauri"]/' Cargo.toml

cp desktop/tauri.android.conf.json src-tauri/tauri.conf.json

# The Android Gradle plugin runs `node <app dir>/tauri android android-studio-script`.
# Point that at the real CLI installed by the package manager.
cli="$root/node_modules/@tauri-apps/cli/tauri.js"
[ -f "$cli" ] || cli="$root/frontend/node_modules/@tauri-apps/cli/tauri.js"
test -f "$cli" || { echo "Tauri CLI not found under node_modules" >&2; exit 1; }
ln -sf "$cli" src-tauri/tauri

echo "src-tauri prepared from desktop/ with tauri.android.conf.json"
