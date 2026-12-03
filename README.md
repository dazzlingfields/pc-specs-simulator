# PC Specs & Performance Simulator (Rust)

Zero-dependency interactive CLI simulator for current 2026 desktop PC components with rough NZD (incl. 15% GST) pricing estimates.

## Run
```bash
cargo run --release
```

Or compile the standalone file directly:
```bash
rustc src/main.rs -O -o pc_specs_simulator && ./pc_specs_simulator
```

## Run Tests
```bash
cargo test
```
