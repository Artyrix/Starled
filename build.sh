#!/usr/bin/env bash
# Tests puis exécutable et application (AppImage) dans builds/v<version>/
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
V=37.1
if [ ! -x outils/protoc/bin/protoc ]; then
    mkdir -p outils/protoc
    curl -sfL -o outils/protoc.zip "https://github.com/protocolbuffers/protobuf/releases/download/v$V/protoc-$V-linux-x86_64.zip"
    unzip -q -o outils/protoc.zip -d outils/protoc && rm outils/protoc.zip
fi
export PROTOC="$PWD/outils/protoc/bin/protoc"
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
nice -n 19 cargo test -j4 --release
nice -n 19 cargo build -j4 --release
node --test tests/maj.test.js tests/langues.test.js
# Windows, depuis Linux (mingw64-gcc et `rustup target add x86_64-pc-windows-gnu`)
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc nice -n 19 cargo build -j4 --release --target x86_64-pc-windows-gnu --target-dir target/win
mkdir -p "builds/v$ver"
cp target/release/starled "builds/v$ver/starled-$ver"

# Application du bureau, avec la licence et les avis que le SDK de CIG demande de joindre.
sdk=$(dirname "$(cargo metadata --format-version 1 --locked | grep -o '"manifest_path":"[^"]*sc-telemetry-client/Cargo.toml"' | head -1 | cut -d'"' -f4)")/../..
rm -rf target/licences-sdk && mkdir -p target/licences-sdk
cp -r "$sdk"/{LICENSE,LICENSES,NOTICE,THIRD_PARTY_LICENSES.md,THIRD_PARTY_NOTICES.txt} target/licences-sdk/
cd app
[ -x node_modules/.bin/electron-builder ] || npm ci --no-audit --no-fund
npm pkg set version="$ver"
# L'installateur Windows se fabrique avec Wine, dans un dossier à part (jamais ~/.wine).
# STARLED_WINE : dossier bin d'un autre Wine que celui du système.
export WINEPREFIX="$PWD/../target/wine" WINEDLLOVERRIDES="mscoree,mshtml=;winemenubuilder.exe=d" WINEDEBUG=-all
nice -n 19 env -u WAYLAND_DISPLAY PATH="${STARLED_WINE:+$STARLED_WINE:}$PATH" xvfb-run -a npx --no-install electron-builder --linux --win --publish never
cd ..
cp "builds/app/Starled-$ver-x86_64.AppImage" "builds/app/Starled-Setup-$ver.exe" "builds/v$ver/"
rm -rf builds/app
ls -lh "builds/v$ver"
