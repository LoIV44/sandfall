# Sandfall

Drop thousands of grains onto one square and let them settle into an SVG. Each cell holds up to three grains. On the fourth, it sends one grain in each cardinal direction. Grains that reach past the edge are lost. No random seed or graphics library is involved.

![Four-color stabilized sandpile](examples/coral.svg)

## Try it

Requires Rust 1.70 or newer, as declared in the manifest. Run from this repository:

```sh
cargo run --release --locked --offline -- 61 5000 sand.svg
```

Open `sand.svg` in a browser. The program writes UTF-8 directly to the file, so there is no shell redirection. Choose a new filename for each run: it will not overwrite an existing file. The first argument is an odd board width and height (9–101); the second is the number of grains (1–100,000). The four colors show cells holding zero, one, two and three grains.

Try a small tray with `cargo run --release --locked --offline -- 21 5000 small-tray.svg` and compare how many grains escape. The program also prints the number of topples.

## How it works

Sandfall uses the Abelian sandpile rule on an open square grid. A queue visits unstable cells and batches repeated topples. The bundled image was rendered with the quick-start arguments. Tests check mass conservation, stability, symmetry, a single-topple reference, and the actual CLI's file behavior.

```sh
cargo test --locked --offline
```
