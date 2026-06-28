# CHIP-8 Emulator

A [CHIP-8](https://en.wikipedia.org/wiki/CHIP-8) emulator written in Rust. The
emulation core is platform-agnostic and is driven by a browser build (WebAssembly).

This project follows the excellent
**[An Introduction to Chip-8 Emulation using the Rust Programming Language](https://github.com/aquova/chip8-book/)**
by aquova — refer to it for a detailed, chapter-by-chapter walkthrough of the
design.

## Project layout

```
chip8-emulator/
├── chip8_core/   # Platform-independent emulator (CPU, memory, opcodes, display buffer)
├── desktop/      # Native frontend using SDL2
├── wasm/         # WebAssembly bindings (wasm-bindgen) over chip8_core
└── web/          # Static web frontend (HTML/JS) that loads the wasm build
```

`chip8_core` is the heart of the emulator and has no knowledge of how it is
rendered or how input is collected. Both `desktop` and `wasm` depend on it.

## Getting ROMs

This repo does not ship any games. Download a free CHIP-8 games pack from:

- **[Zophar's Domain — CHIP-8 Games Pack](https://www.zophar.net/pdroms/chip8/chip-8-games-pack.html)**

Extract the archive somewhere on disk and point the emulator at an individual
game file (the files have no extension, e.g. `BRIX`, `PONG`, `TETRIS`).

## Running the desktop emulator

Requires the Rust toolchain and the SDL2 development libraries.

```sh
cd desktop
cargo run /path/to/game
```

Example:

```sh
cargo run C:\Users\you\Downloads\c8games\BRIX
```

> **SDL2 note (Windows):** the `sdl2` crate needs `SDL2.dll` / `SDL2.lib`
> available at build and run time. The simplest setup is to drop `SDL2.dll`
> next to the built executable (and the `.lib` where the linker can find it).
> See the [Rust-SDL2 setup guide](https://github.com/Rust-SDL2/rust-sdl2#windows-msvc)
> for details.

## Controls

The original CHIP-8 used a 16-key hex keypad. It is mapped onto the left side of
a QWERTY keyboard:

```
 CHIP-8 Keypad        Keyboard
 ┌─┬─┬─┬─┐           ┌─┬─┬─┬─┐
 │1│2│3│C│           │1│2│3│4│
 ├─┼─┼─┼─┤           ├─┼─┼─┼─┤
 │4│5│6│D│   ───>    │Q│W│E│R│
 ├─┼─┼─┼─┤           ├─┼─┼─┼─┤
 │7│8│9│E│           │A│S│D│F│
 ├─┼─┼─┼─┤           ├─┼─┼─┼─┤
 │A│0│B│F│           │Z│X│C│V│
 └─┴─┴─┴─┘           └─┴─┴─┴─┘
```

Press **Esc** (or close the window) to quit.

## Running the web emulator

Build the WebAssembly module with [`wasm-pack`](https://rustwasm.github.io/wasm-pack/),
then serve the `web/` directory.

```sh
cd wasm
wasm-pack build --target web --out-dir ../web

cd ../web
# serve over HTTP (wasm cannot be loaded from file://)
python -m http.server 8080
```

Then open <http://localhost:8080> and load a ROM through the page's file picker.

## Credits

- Guidance and reference implementation:
  [aquova/chip8-book](https://github.com/aquova/chip8-book/)
- Test ROMs:
  [Zophar's Domain CHIP-8 Games Pack](https://www.zophar.net/pdroms/chip8/chip-8-games-pack.html)
