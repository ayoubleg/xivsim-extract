# Release builds of the extractor, all made from Windows, into dist/extractor/<system>/ (docs/tech/extract.md).
# Windows: window and command line. Linux: command line (static, musl) and window (glibc 2.31 and later, built by
# cargo-zigbuild with zig from winget; skipped with a message when zig.exe is not found). macOS: command line only,
# linked by rust-lld, no other tool. The macOS window does not link from Windows (Apple frameworks): see below.
#   rustup target add x86_64-unknown-linux-musl x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$td = 'target-extract'
$extra = @{} # system -> files built on top of the list below, copied only when they exist

cargo build --release -p xivsim-extract -p xivsim-extract-gui --target-dir $td
if ($LASTEXITCODE) { exit $LASTEXITCODE }

# Linux: static (musl)
$env:CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = 'rust-lld'
cargo build --release -p xivsim-extract --target x86_64-unknown-linux-musl --target-dir $td
if ($LASTEXITCODE) { exit $LASTEXITCODE }

# Linux: window (dynamic, glibc 2.31 or later), linked by zig through cargo-zigbuild
$zig = (Get-Command zig.exe -ErrorAction SilentlyContinue).Source
if (-not $zig) {
    $zig = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Recurse -Filter zig.exe -ErrorAction SilentlyContinue |
        Select-Object -First 1 -ExpandProperty FullName
}
if ($zig) {
    $env:PATH = "$(Split-Path $zig);$env:PATH"
    cargo zigbuild --release -p xivsim-extract-gui --target x86_64-unknown-linux-gnu.2.31 --target-dir $td
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $extra['linux-x86_64'] = "$td/x86_64-unknown-linux-gnu/release/xivsim-extract-gui"
} else {
    Write-Host 'zig.exe not found (winget install zig.zig): the Linux window is not built, the Linux command line is.' -ForegroundColor Yellow
}

# macOS: tools/macos-stub stands for Apple's SDK (names of the libSystem functions). Full LTO keeps the link command
# short: with a response file, rust-lld loses the backslashes of Windows paths.
# The macOS window is NOT built here: it links Apple's frameworks, which Windows cannot provide. On a Mac, run
# instead `sh tools/build-extractor-macos.sh`: it builds both programs for both architectures into
# dist/extractor/macos-arm64/ and dist/extractor/macos-x86_64/.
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
    $files = @($out[$system])
    if ($extra.ContainsKey($system)) { $files += $extra[$system] }
    Copy-Item $files "dist/extractor/$system" -Force
}
Get-ChildItem dist/extractor -Recurse -File | ForEach-Object { '{0,12:N0}  {1}' -f $_.Length, $_.FullName }
