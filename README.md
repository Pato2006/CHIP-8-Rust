# CHIP-8 Emulator in Rust

## Introduction

An interpreter for the famous CHIP-8, written in Rust, which currently **does not support SUPER-CHIP**.

## Features

- Runs classic CHIP-8 ROMs.
- 64×32 monochrome display, scaled to 1024×512.
- 4 KB of RAM, 16 registers and a 16-level stack.
- 16-key hexadecimal keypad.
- Delay and sound timers, with a 440 Hz beep.
- Window and keyboard handled by `minifb`, sound by `rodio`.

## Installation

### Requirements

- [Rust and Cargo](https://rustup.rs/)
- On Linux (Debian / Ubuntu):

```bash
sudo apt install build-essential pkg-config libasound2-dev libx11-dev libxcursor-dev libxkbcommon-dev libwayland-dev
```

- On Windows: Visual Studio Build Tools (C++).
- On macOS: `xcode-select --install`.

### Running

1. Clone the repository and enter the folder.
2. Place your ROM in `test/` and replace `NOMBRE_ROM` in `src/main.rs` with the file name.
3. Build and run with Cargo:

```bash
cargo run --release
```

## Controls

```
  PC keyboard           CHIP-8 keypad
 ┌───┬───┬───┬───┐     ┌───┬───┬───┬───┐
 │ 1 │ 2 │ 3 │ 4 │     │ 1 │ 2 │ 3 │ C │
 ├───┼───┼───┼───┤     ├───┼───┼───┼───┤
 │ Q │ W │ E │ R │     │ 4 │ 5 │ 6 │ D │
 ├───┼───┼───┼───┤  →  ├───┼───┼───┼───┤
 │ A │ S │ D │ F │     │ 7 │ 8 │ 9 │ E │
 ├───┼───┼───┼───┤     ├───┼───┼───┼───┤
 │ Z │ X │ C │ V │     │ A │ 0 │ B │ F │
 └───┴───┴───┴───┘     └───┴───┴───┴───┘
```

`Esc` closes the emulator.
