#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --offline --locked --release -p storage-cli
app="target/release/Mac Storage Watch.app"
/usr/bin/osacompile -o "$app" desktop/launcher.applescript
/usr/bin/plutil -replace CFBundleIdentifier -string org.pranludi.mac-storage-watch "$app/Contents/Info.plist"
/usr/bin/install -m 755 target/release/storage-cli "$app/Contents/Resources/storage-cli"
/usr/bin/codesign --force --sign - "$app"
/usr/bin/codesign --verify --strict "$app"
"$app/Contents/Resources/storage-cli" doctor
