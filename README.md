# wasm-game-of-life

Conway's Game of Life implemented in Rust and compiled to WebAssembly with [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) and [wasm-pack](https://github.com/rustwasm/wasm-pack).

## About

This crate exposes a `Universe` type that can be driven from JavaScript:

- Step the simulation with `tick()`
- Read dimensions and a flat cell buffer for rendering
- Resize the grid with `set_width()` / `set_height()`

The core logic is covered by native Rust unit tests, and browser integration is verified with `wasm-bindgen-test`.

## Usage

### Build

```bash
wasm-pack build
```

The compiled package is written to `pkg/`.

### Test

Native unit tests:

```bash
cargo test
```

Headless browser tests:

```bash
wasm-pack test --headless --firefox
```

### Publish

```bash
wasm-pack publish
```

## Project layout

| Path | Purpose |
|------|---------|
| `src/lib.rs` | Game of Life rules and `Universe` API |
| `src/utils.rs` | wasm panic hook setup |
| `tests/web.rs` | Browser-based integration tests |

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
