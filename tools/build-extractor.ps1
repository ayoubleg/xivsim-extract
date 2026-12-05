# Release builds of the extractor, all made from Windows, into dist/extractor/<system>/ (docs/tech/extract.md).
# Windows: window and command line. Linux and macOS: command line only, linked by rust-lld, no other tool.
#   rustup target add x86_64-unknown-linux-musl aarch64-apple-darwin x86_64-apple-darwin
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$td = 'target-extract'

cargo build --release -p xivsim-extract -p xivsim-extract-gui --target-dir $td
if ($LASTEXITCODE) { exit $LASTEXITCODE }

# Linux: static (musl)
$env:CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = 'rust-lld'
cargo build --release -p xivsim-extract --target x86_64-unknown-linux-musl --target-dir $td
if ($LASTEXITCODE) { exit $LASTEXITCODE }

# macOS: tools/macos-stub stands for Apple's SDK (names of the libSystem functions). Full LTO keeps the link command
# short: with a response file, rust-lld loses the backslashes of Windows paths.
$env:SDKROOT = (Resolve-Path tools/macos-stub).Path
$env:CARGO_PROFILE_RELEASE_LTO = 'fat'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '1'
$env:CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER = 'rust-lld'
$env:CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS = '-C linker-flavor=ld64.lld'
$env:CARGO_TARGET_X86_64_APPLE_DARWIN_LINKER = 'rust-lld'
$env:CARGO_TARGET_X86_64_APPLE_DARWIN_RUSTFLAGS = '-C linker-flavor=ld64.lld'
cargo build --release -p xivsim-extract --target aarch64-apple-darwin --target x86_64-apple-darwin --target-dir $td
$failed = $LASTEXITCODE
Remove-Item Env:SDKROOT, Env:CARGO_PROFILE_RELEASE_LTO, Env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS
if ($failed) { exit $failed }

$out = @{
    'windows'      = "$td/release/xivsim-extract.exe", "$td/release/xivsim-extract-gui.exe", 'crates/extract-gui/assets/OFL-notosansjp.txt' # licence of the face embedded in the window
    'linux-x86_64' = "$td/x86_64-unknown-linux-musl/release/xivsim-extract"
    'macos-arm64'  = "$td/aarch64-apple-darwin/release/xivsim-extract"
    'macos-x86_64' = "$td/x86_64-apple-darwin/release/xivsim-extract"
}
foreach ($system in $out.Keys) {
    New-Item -ItemType Directory -Force "dist/extractor/$system" | Out-Null
    Copy-Item $out[$system] "dist/extractor/$system" -Force
}
Get-ChildItem dist/extractor -Recurse -File | ForEach-Object { '{0,12:N0}  {1}' -f $_.Length, $_.FullName }
