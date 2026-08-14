# Conway's Game of Life in Rust and WebAssembly

[![CI](https://github.com/masaimahapa/game-of-life/actions/workflows/ci.yml/badge.svg)](https://github.com/masaimahapa/game-of-life/actions/workflows/ci.yml)

A compact implementation of Conway's Game of Life. Rust owns the universe state and transition rules, while `wasm-bindgen` exposes the simulation to JavaScript-compatible WebAssembly environments.

## What it demonstrates

- Conway's four transition rules on a wrapping (toroidal) grid
- Rust-to-WebAssembly bindings with `wasm-bindgen`
- Direct access to the cell buffer for efficient rendering
- Native and browser-oriented tests for known patterns
- Optional panic hooks and a size-optimized release profile

## Run the tests

Install a current stable Rust toolchain, then run:

```bash
cargo test
```

To execute the browser-oriented WebAssembly tests, install `wasm-pack` and run:

```bash
wasm-pack test --headless --firefox
```

## Build the WebAssembly package

```bash
cargo install wasm-pack
wasm-pack build
```

The generated package can then be imported by a JavaScript or TypeScript frontend.

## Core API

- `Universe::new()` creates a 64 × 64 seeded universe.
- `Universe::tick()` advances the simulation by one generation.
- `Universe::set_width()` and `set_height()` resize and clear the grid.
- `Universe::set_cells()` seeds specific cells for tests or custom patterns.
- `Universe::cells()` exposes the contiguous cell buffer to WebAssembly consumers.

## License

Dual-licensed under the [MIT License](LICENSE_MIT) or [Apache License 2.0](LICENSE_APACHE).
