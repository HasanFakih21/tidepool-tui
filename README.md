# Tidepool TUI

An ambient terminal aquarium built with Rust and Ratatui. Tidepool TUI gives you a tiny living reef in your terminal, with animated fish, bubbles, plants, gentle ecosystem stats, keyboard controls, autosave, and safe recovery for unreadable save files.

## Features

- Animated fish with simple personalities and movement.
- Plants, bubbles, food, water clarity, care score, and an event log.
- Keyboard-first TUI built with Ratatui and Crossterm.
- Autosave by default, with an explicit `--no-save` mode.
- Corrupt or unreadable saves are moved aside before a new save is written.
- Deterministic demo runs with `--seed`.

## Quick Start

```bash
cargo run
```

Useful variants:

```bash
cargo run -- --seed 42 --speed fast
cargo run -- --no-save
cargo run -- --smoke-test --seed 42
```

## Installation

For local use from this repository:

```bash
cargo install --path .
tidepool
```

For development without installing:

```bash
cargo run
```

When Tidepool TUI is published to crates.io or a public Git repository, this section can be updated with `cargo install tidepool-tui` or `cargo install --git <repo-url>`.

## Demo

Tidepool is designed to look best in a terminal that is at least `80x24`.

![Tidepool TUI showing animated fish, plants, gauges, and event log](assets/tidepool-screenshot.png)

## Controls

| Key | Action |
| --- | --- |
| `q` or `Esc` | Quit |
| `?` | Toggle help |
| `f` | Feed the fish |
| `p` | Add sea grass |
| `b` | Release bubbles |
| `n` | Add a fish |
| `c` | Cycle color theme |
| `Space` | Pause or resume |
| `s` | Save now |

## Command Line Options

```text
tidepool [--seed <u64>] [--speed <slow|normal|fast>] [--no-save] [--smoke-test]
```

- `--seed <u64>` starts from a deterministic seed, useful for demos and repeatable smoke tests.
- `--speed <slow|normal|fast>` changes the animation tick rate.
- `--no-save` starts an ephemeral session and does not read or write persistence.
- `--smoke-test` renders one non-interactive frame for automated checks.

## Save Behavior

Tidepool autosaves to the operating-system data directory by default. If that directory cannot be resolved, it falls back to `.tidepool-save.json` in the project directory.

If an existing save cannot be read or parsed, Tidepool will try to preserve it by renaming it to a sibling file such as:

```text
aquarium.json.invalid-1770000000
```

If the app cannot move the unreadable save aside, saving is disabled for that run so the existing file is not overwritten.

## Development

Run the standard checks before submitting changes:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo run -- --smoke-test --seed 42
```

To inspect package metadata:

```bash
cargo metadata --no-deps --format-version 1
```

To verify package contents before publishing:

```bash
cargo package --allow-dirty
```

## License

Licensed under either of:

- Apache License, Version 2.0
- MIT license

at your option.
