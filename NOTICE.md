# NOTICE

This repository is licensed under the GNU General Public License, version 3 only (`GPL-3.0-only`, see `LICENSE`). The complete
notice of the project is `NOTICE.md` in https://github.com/ayoubleg/xivsim ; the parts that concern the extractor are listed here.

| Origin | Licence | What the extractor took | Where |
|---|---|---|---|
| Lumina (NotAdam and contributors) | WTFPL v2 (text in `licenses/WTFPL-Lumina.txt`) | The layout of the `sqpack` container (index, `.dat` entries, blocks, model entries), field names and offsets. Re-written in Rust, no source copied | `crates/extract/src/sqpack.rs` |
| Noto Sans JP (font, embedded in the window) | SIL Open Font License 1.1 (text in `crates/extract-gui/assets/OFL-notosansjp.txt`) | The face itself | `crates/extract-gui/assets/` |
| Rust dependencies (`sha2`, `crc32fast`, `miniz_oxide`, `eframe` / `egui`, `rfd`, `serde`, `toml`) | MIT, Apache-2.0 or both | Linked through Cargo | `Cargo.toml` of each crate |

The extractor contains no file from the game: it reads the files of the user's own installation and writes them next to a
pack, on the user's machine. FINAL FANTASY is a registered trademark of Square Enix Holdings Co., Ltd. This project is not
affiliated with or endorsed by SQUARE ENIX.
