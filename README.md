# Dragon Game

A simple 2D game where you fly a dragon through a scrolling background with fireflies.

![Game Demo](game-demo.gif)

## What is this?

This is a game made with Rust. You control a dragon that flies through different background layers. Fireflies appear randomly and move across the screen. The game shows how to draw graphics directly to the screen, pixel by pixel.


## Controls

- **Space**: Make the dragon fly upward
- **L**: Turn speed limit on/off
- **Escape**: Exit the game

## What You Need

- Rust programming language installed
- Cargo (comes with Rust)

## Libraries Used

```toml
minifb = "0.25"   # Creates the game window
lodepng = "3.2"   # Loads PNG images
rgb = "0.8"       # Handles colors
rand = "0.8"      # Random numbers for fireflies
```

## How to Run

1. Download or clone this project
2. Make sure these files are in the main folder:
   - `bg1.png` to `bg7.png` - Background images
   - `dragon-1.png` to `dragon-20.png` - Dragon animation images
   - `firefly.png` - Firefly image
   - `font14.bin` - Font file for showing FPS

3. Open a terminal and type:
```bash
cargo build
cargo run
```

## Files in This Project

```
Dragon game/
├── src/
│   └── main.rs          # All the game code
├── Cargo.toml           # List of libraries needed
├── bg1.png - bg7.png    # Background images
├── dragon-1.png - dragon-20.png  # Dragon animation
├── firefly.png          # Firefly image
├── reddragonfly.png     # Extra image
└── font14.bin           # Font for text
```

## How It Works

### Drawing Images
- Loads PNG files and converts them to pixels
- Blends transparent images together
- Backgrounds wrap around for endless scrolling

### Game Loop
- Updates all objects (dragon, fireflies, backgrounds)
- Draws everything to the screen
- Repeats about 30 times per second
