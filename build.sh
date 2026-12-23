#!/usr/bin/env bash
# Tests puis exécutable dans builds/v<version>/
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
mkdir -p "builds/v$ver"
cp target/release/solr-telemetrie "builds/v$ver/solr-telemetrie-$ver"
echo "builds/v$ver/solr-telemetrie-$ver"
