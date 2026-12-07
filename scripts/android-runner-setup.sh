#!/usr/bin/env bash
# Installs everything an Android build runner needs and registers it with
# GitHub Actions. Ubuntu / Debian, x86_64 or aarch64, run as a normal user with
# sudo. One argument: the runner registration token from the repository's
# Settings -> Actions -> Runners page.
set -euo pipefail

token="${1:?usage: runner-setup.sh <registration-token>}"
repo="https://github.com/Y-bota/mailx-android"
name="${RUNNER_NAME:-mailx-android}"
dir="${RUNNER_DIR:-$HOME/actions-runner}"
sdk="${ANDROID_HOME:-/opt/android-sdk}"
ndk_version="27.0.12077973"

say() { printf '\n== %s\n' "$*"; }

say "system packages"
sudo apt-get update -y
sudo apt-get install -y curl git unzip xz-utils zip build-essential pkg-config libssl-dev openjdk-21-jdk

say "android sdk"
sudo mkdir -p "$sdk"
sudo chown "$(id -u):$(id -g)" "$sdk"
if [ ! -x "$sdk/cmdline-tools/latest/bin/sdkmanager" ]; then
    curl -fsSL https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip -o /tmp/cmdline-tools.zip
    rm -rf /tmp/cmdline-tools && unzip -q /tmp/cmdline-tools.zip -d /tmp/cmdline-tools
    mkdir -p "$sdk/cmdline-tools"
    mv /tmp/cmdline-tools/cmdline-tools "$sdk/cmdline-tools/latest"
fi
yes | "$sdk/cmdline-tools/latest/bin/sdkmanager" --licenses > /dev/null 2>&1 || true
"$sdk/cmdline-tools/latest/bin/sdkmanager" --install \
    "platform-tools" "platforms;android-35" "build-tools;35.0.0" \
    "ndk;${ndk_version}" "cmake;3.22.1"

say "rust"
if ! command -v rustup > /dev/null; then
    curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.94.0
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env"
rustup toolchain install 1.94.0 --profile minimal
rustup target add aarch64-linux-android --toolchain 1.94.0

say "bun"
if ! command -v bun > /dev/null; then
    curl -fsSL https://bun.sh/install | bash
fi
export PATH="$HOME/.bun/bin:$PATH"

say "github actions runner"
mkdir -p "$dir"
cd "$dir"
if [ ! -x ./config.sh ]; then
    version="$(curl -fsSL https://api.github.com/repos/actions/runner/releases/latest \
        | grep -o '"tag_name": *"v[^"]*"' | head -1 | sed 's/.*v//;s/"//')"
    case "$(uname -m)" in
        x86_64) arch=x64 ;;
        aarch64) arch=arm64 ;;
        *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
    esac
    curl -fsSL -o runner.tar.gz \
        "https://github.com/actions/runner/releases/download/v${version}/actions-runner-linux-${arch}-${version}.tar.gz"
    tar xzf runner.tar.gz
fi

java_home="$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")"
cat > .env <<EOF
ANDROID_HOME=$sdk
ANDROID_SDK_ROOT=$sdk
NDK_HOME=$sdk/ndk/${ndk_version}
ANDROID_NDK_HOME=$sdk/ndk/${ndk_version}
JAVA_HOME=$java_home
PATH=$HOME/.bun/bin:$HOME/.cargo/bin:$sdk/cmdline-tools/latest/bin:$sdk/platform-tools:$sdk/build-tools/35.0.0:/usr/local/bin:/usr/bin:/bin
EOF

if [ ! -f .runner ]; then
    ./config.sh --url "$repo" --token "$token" --name "$name" \
        --labels self-hosted,linux,android,x64 --unattended --replace
fi
sudo ./svc.sh install "$USER"
sudo ./svc.sh start
sudo ./svc.sh status || true

say "done"
echo "The runner now appears under: $repo/settings/actions/runners"
