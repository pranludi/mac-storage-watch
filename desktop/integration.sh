#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
./desktop/build.sh
stage=$(mktemp -d "$PWD/target/integration.XXXXXXXX")
app="$stage/Storage Watch Tests.app"
cp -R "target/release/Mac Storage Watch.app" "$app"
swiftc -target "$(uname -m)-apple-macosx13.0" -module-cache-path "$PWD/target/ModuleCache" \
    -D INTEGRATION desktop/Details.swift desktop/Integration.swift desktop/main.swift -o "$app/Contents/MacOS/StorageWatch"
plutil -replace CFBundleIdentifier -string org.pranludi.mac-storage-watch.integration "$app/Contents/Info.plist"
codesign --force --sign - "$app"
MSW_TEST_ROOT="$stage/fixture" "$app/Contents/MacOS/StorageWatch"
node desktop/check-details.mjs "$stage/fixture/Library/Application Support/MacStorageWatch-Rust/"[0-9]*-*
