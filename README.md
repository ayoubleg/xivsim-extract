# xivsim-extract

Completes a public [xivsim](https://github.com/ayoubleg/xivsim) pack with the game files of **your own** FINAL FANTASY XIV
installation. A public pack contains no game file, only the list of the files it needs (path, size, SHA-256); the extractor
reads them from your `sqpack` folder and writes them next to the pack. The pack itself is never modified.

- `crates/extract` : the library and the command line (`xivsim-extract`).
- `crates/extract-gui` : a small window (egui) on top of it (`xivsim-extract-gui`).
- `docs/tech/extract.md` : how it works (French).

## Build

Depends on the `xivsim-pack` and `xivsim-sim-core` crates of the xivsim repository (fetched from GitHub by Cargo).

```sh
cargo build --release -p xivsim-extract -p xivsim-extract-gui
```

`tools/build-extractor.ps1` builds the release binaries for Windows, Linux (static) and macOS from a Windows machine.

## Related repositories

[xivsim](https://github.com/ayoubleg/xivsim), [xivsim-site](https://github.com/ayoubleg/xivsim-site),
[xivsim-server](https://github.com/ayoubleg/xivsim-server).

## Licence

GPL-3.0-only (`LICENSE`, `NOTICE.md`; the main notice is in the xivsim repository). The window embeds Noto Sans JP (SIL OFL 1.1,
`crates/extract-gui/assets/OFL-notosansjp.txt`).

This repository contains no file from the game. FINAL FANTASY is a registered trademark of Square Enix Holdings Co., Ltd.; this
project is not affiliated with or endorsed by SQUARE ENIX.
