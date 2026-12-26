# Annex

Annex is an original, single-player 3D city builder for desktop. Plan a river town, lay out roads, zone its frontages, then manage growth through services, land use, transport and taxes. The whole 10.24 km square region is buildable from the start, subject to water and slopes.

## Development

Install a stable Rust toolchain (1.95 or newer) with a platform linker and a graphics driver. Use the MSVC toolchain on Windows, Xcode command line tools on macOS, or a current Linux desktop with Vulkan, X11 or Wayland, and development headers for the native window system.

```sh
git clone https://github.com/Jdiller-86/annex.git
cd annex
cargo build --locked --release
cargo test --locked --release
cargo run --locked --release
```

This first commit establishes the build and design. See [Architecture](docs/architecture.md) for the implementation plan and performance criteria. No external art, audio packs, editor, asset store or hosted game service are required.
