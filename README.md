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

Drag to build a road. Select Curve to set the bend after drawing endpoints, or Blocks to fill a rectangular grid. G toggles 16 m grid snapping. Select Zones, choose a density and paint road frontage with a click or drag. Esc returns to inspection. Ctrl+Z restores the previous edit. Drag with the middle mouse button to pan, right-drag to orbit, scroll to zoom, or use WASD and Q/E. M opens the region view and Home returns to the starting area. N changes between day and night. F2 hides the interface, F3 shows performance and F11 toggles fullscreen. Pass `-- --seed 4920` to `cargo run --release` to explore a different landscape.

Build a connected street grid, then place power, water and waste facilities beside roads. Paint housing, shops and employment along remaining frontages. Add parks and civic coverage to encourage redevelopment. Click a warning to see its data map, and check the Budget panel before raising taxes. Space pauses and 1, 2, 3 select 1×, 3× and 8× speed.

Choose one of three slots in City. F5 saves, F9 loads and Shift+F9 restores the previous backup. New map creates another terrain seed after a second click. [Save locations and format](docs/save-format.md).

Start a populated city with `cargo run --locked --release -- --town`, `--stress` or `--metropolis`. The sample plans use the default seed. Run `cargo run --locked --release -- --playtest` for a headless, deterministic replay of the same mayor tools and simulation from a blank map through a population of 300,000.

Use `cargo run --release -- --capture artifacts/map.png --camera map --size 1920x1080` to render a reproducible snapshot on the GPU without opening a window.

To inspect the design gallery, run `cargo run --release -- --camera gallery`. Replace `gallery` with `houses`, `shops`, `farms`, `works`, `avenue` or `porch` to start at a closer view. The gallery is paused. Use `--hour 21` to inspect it at night.

See [Architecture](docs/architecture.md) for the implementation plan and performance criteria. No external art, audio packs, editor, asset store or hosted game service are required.
