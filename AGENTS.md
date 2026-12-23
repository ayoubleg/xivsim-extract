# Contributing to the extractor

Trace the shared extraction logic in `crates/extract` before changing the command line or `crates/extract-gui`. A public pack and a local game installation are inputs. Write to a separate destination and keep the original archive intact.

Use synthetic fixtures to check a valid entry, an absent file, a version mismatch and an existing destination. Verify the GUI and CLI report the same outcome. For format changes, link a companion [simulator PR](https://github.com/ayoubleg/xivsim/pulls).

Run `cargo test --locked --workspace` and `cargo build --locked --release --workspace`. Record the operating system and architectures actually tested. Never commit extracted files or local paths.

## Submit for review

Use a fork and a topic branch from `main`. Review the staged diff and follow the [project contribution guide](https://github.com/ayoubleg/xivsim/blob/main/CONTRIBUTING.md). Submit a pull request with reproduction steps, checks run, results and any gaps. Coding assistants should prepare the PR text and open it when authorized. Preserve unrelated edits, stop only processes you started by PID and remove your temporary files.
