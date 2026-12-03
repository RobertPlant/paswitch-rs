# paswitch-rs

Swap all pulse output to a sink matched by name, description or any other
`pactl list` attribute, instead of by its id.

## Prerequisites

- Rust 2021
- `pactl`

## Installation

### Via git

```bash
cargo install --git https://github.com/RobertPlant/paswitch-rs --branch master
```

### Via crates.io

```bash
cargo install paswitch-rs
```

### Via Nix

```bash
nix run github:RobertPlant/paswitch-rs -- --list
```

Or add `github:RobertPlant/paswitch-rs` as a flake input and use
`packages.<system>.default`.

## Examples

Swap all output to a named device:

```bash
paswitch-rs Fiio
```

Match on any other field or property from `pactl list`:

```bash
paswitch-rs --search-key device.description Fiio
```

List available devices:

```bash
paswitch-rs --list
```

Interactively select an output device:

```bash
paswitch-rs --interactive
```
