#!/bin/sh
# Release builds of the extractor (command line and window) for macOS, to run ON a Mac from the repository root:
#   sh tools/build-extractor-macos.sh
# Needs Apple's command line tools (xcode-select --install) and rustup (brew install rustup && rustup default stable, or
# https://rustup.rs). The window links Apple's frameworks, so it cannot be built from another system
# (tools/build-extractor.ps1 builds the rest from Windows). Output, under the names the site lists:
#   dist/extractor/macos-arm64/{xivsim-extract,xivsim-extract-gui}
#   dist/extractor/macos-x86_64/{xivsim-extract,xivsim-extract-gui}
# The binaries are not signed: a downloaded copy is blocked by macOS at first launch until the user allows it
# (right-click > Open, or: xattr -d com.apple.quarantine <file>).
set -eu
cd "$(dirname "$0")/.."

if ! command -v rustup >/dev/null 2>&1; then
    echo "rustup not found: brew install rustup && rustup default stable (then, if cargo is still missing:" >&2
    echo '  export PATH="$(brew --prefix rustup)/bin:$PATH")' >&2
    exit 1
fi
rustup target add aarch64-apple-darwin x86_64-apple-darwin

for pair in aarch64-apple-darwin:arm64 x86_64-apple-darwin:x86_64; do
    target=${pair%%:*}
    out=dist/extractor/macos-${pair##*:}
    cargo build --release -p xivsim-extract -p xivsim-extract-gui --target "$target"
    mkdir -p "$out"
    cp "target/$target/release/xivsim-extract" "target/$target/release/xivsim-extract-gui" "$out/"
    echo "built $out"
done
ls -l dist/extractor/macos-*
