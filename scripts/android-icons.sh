#!/usr/bin/env bash
# The launcher artwork under branding/mobile/android is generated from
# branding/logo.svg and reviewed there; tauri android init writes its own
# launcher icons from desktop/icons, so copy the brand set over the generated
# project. Run after `tauri android init`.
set -euo pipefail

res=src-tauri/gen/android/app/src/main/res
test -d "$res"

for name in mdpi hdpi xhdpi xxhdpi xxxhdpi; do
  src="branding/mobile/android/mipmap-$name"
  test -d "$src"
  mkdir -p "$res/mipmap-$name"
  cp -f "$src"/*.png "$res/mipmap-$name/"
done

# The adaptive-icon XML only references the mipmap folders above.
mkdir -p "$res/mipmap-anydpi-v26"
cp -f branding/mobile/android/mipmap-anydpi-v26/ic_launcher.xml \
  "$res/mipmap-anydpi-v26/ic_launcher.xml"

echo "launcher icons copied from branding/mobile/android"