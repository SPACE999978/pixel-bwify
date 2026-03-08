# Pixel BWify

A small Rust desktop app for converting fuzzy black-and-white images into true crisp pixel art.

## What it does

- Opens PNG / JPG / WEBP images
- Shrinks them to a real pixel grid
- Converts them to strict black-and-white output
- Supports:
  - plain thresholding
  - Bayer 4x4 dithering
  - Floyd-Steinberg dithering
- Exports clean pixel-art PNG files

This is especially useful for AI-generated images that *try* to look 8-bit but still have soft edges, fake texture, or mushy dithering.

## Tech

- Rust
- `eframe` / `egui`
- `image`
- `rfd`

## Run

```bash
cargo run
```

## Build release

```bash
cargo build --release
```

## Usage

1. Open or drag in an image
2. Set a target pixel width
3. Adjust threshold
4. Pick a dither mode
5. Save the output PNG

## Notes

The app is intentionally focused on black-and-white conversion first.
A future version could add:

- custom palettes
- sprite-sheet export
- edge cleanup
- nearest-neighbor upscale export presets
- batch processing
