# Screen Capture

> High-performance screen capture library written in Rust for Windows.

## Overview

A Rust-based screen capture utility using Windows DXGI (DirectX Graphics Infrastructure) for efficient GPU-accelerated screen capturing.

## Features

- Hardware-accelerated screen capture via DXGI
- Direct3D 11 integration
- Media Foundation support
- Cross-platform library support (cdylib + rlib)

## Tech Stack

- Rust 2021 Edition
- Windows API (Win32)
- DXGI / Direct3D 11
- Media Foundation

## Building

```bash
# Build the library
cargo build --release

# Run the demo
cargo run --bin screen-capture-demo
```

## Project Structure

```
screen_capture/
├── src/           # Source code
│   ├── lib.rs     # Library entry point
│   └── main.rs    # Demo application
├── tests/         # Test suite
├── Cargo.toml     # Package manifest
└── README.md      # This file
```

## Dependencies

- `windows` - Win32 API bindings
- `windows-core` - Core Windows types

## Windows APIs Used

- Win32_Graphics_Dxgi
- Win32_Graphics_Direct3D11
- Win32_Media_MediaFoundation
- Win32_System_Com

## Usage

```rust
use screen_capture::Capture;

fn main() {
    // Initialize capture
    let capture = Capture::new().unwrap();
    // ... capture frame
}
```

## License

MIT
