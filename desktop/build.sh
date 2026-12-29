#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --offline --locked --release -p storage-cli
app="target/release/Mac Storage Watch.app"
stage=$(mktemp -d "$PWD/target/release/build-app.XXXXXXXX")
bundle="$stage/Mac Storage Watch.app"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
swiftc -target "$(uname -m)-apple-macosx13.0" -module-cache-path "$PWD/target/ModuleCache" \
    desktop/Details.swift desktop/main.swift -o "$bundle/Contents/MacOS/StorageWatch"
cp desktop/Info.plist "$bundle/Contents/Info.plist"
/usr/bin/install -m 755 target/release/storage-cli "$bundle/Contents/Resources/storage-cli"
/usr/bin/codesign --force --sign - "$bundle"
/usr/bin/codesign --verify --deep --strict "$bundle"
if [ -d "$app" ]; then mv "$app" "$stage/previous.app"; fi
mv "$bundle" "$app"
"$app/Contents/Resources/storage-cli" doctor
