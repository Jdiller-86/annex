# Annex 0.4.0 verification

All measurements used a release build on the Ryzen 9 9900X and Radeon RX 9070 XT with Windows 11 at 2560 × 1440, with the interface visible and the simulation running. [Desktop builds](https://github.com/Jdiller-86/annex/actions/workflows/build.yml) also build and test Linux x64 and macOS arm64. The performance figures apply to this machine and these routes. The [0.3 reports](results/0.3) and [0.2 measurements](verification-0.2.md) are kept for comparison.

## Frame time

Each uncapped Vulkan run recorded 3,600 native application intervals after 250 warm-up frames. Every one of the 14,400 measurements fell within the 6.061 ms budget. Each linked report includes GPU timing and counts for visible chunks, instances and triangles. Draw counts include the HUD.

| Route | Average FPS | 1% low FPS | Average draws | Mean ms | Worst ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Valley towns, street](results/0.4/street.json) | 439.29 | 375.72 | 46.05 | 2.276 | 3.291 |
| [Valley towns, overview](results/0.4/overview.json) | 674.52 | 529.28 | 15.10 | 1.483 | 3.192 |
| [Crossroads, active planning](results/0.4/planning.json) | 475.74 | 340.97 | 23.86 | 2.102 | 4.380 |
| [Valley towns, orbiting the blocks](results/0.4/blocks.json) | 307.04 | 276.32 | 25.66 | 3.257 | 4.025 |

Valley towns started at 149,178 residents, 4,750 developed lots, 1,556 road segments and 77,024 trees. Crossroads started with 127,475 residents, 3,752 developed lots, 15 districts, 13 local programs, four interchanges, two regional gates and four named lines carrying 20,696 peak riders. The planning test accelerated to 8×, changed district styles and water policy, retimed transit, undid the changes, visited a trade route, switched autumn rain to winter snow, descended from the region view to street level and opened the budget and trends. The slowest of its six edit intervals was 2.718 ms.

### Display pacing

The [fullscreen Direct3D 12 run](results/0.4/display.json) measured 1,650 street frames after a 1,650-frame warm-up. DXGI observed all 1,650 presents at 164.95 Hz, with a displayed 1% low of 164.94 FPS, and every frame stayed up for exactly one refresh. Waiting for the screen affects application timing. The application reported a 155.66 FPS 1% low, a 6.766 ms maximum and 761 intervals above 1000/165 ms. The monitor's actual refresh period is about 6.063 ms.

### Cost of the new city detail

Paved blocks, rear yards, roof equipment and the longer planning lens add triangles. Street level went from 2.0 to 2.3 ms per frame, planning from 1.8 to 2.1 ms and the overview stayed at 1.4 to 1.5 ms. To pay for them, parts and vehicles are now culled one at a time and distant cars use a simpler body.

A stricter diagnostic waits for the GPU on every frame, so the processor and graphics card never overlap. In Twin banks, an orbit rose from about 3.1 to 4.4 ms on average and 20 to 36 of 500 frames passed 6.06 ms. Frames that place or remove a road took up to 8.9 ms, against 4.2 ms before. GPU time alone stayed under 6.06 ms throughout. Normal play overlaps the two, as in the table above.

These are finite runs. Desktop scheduling, warm-up, other applications and presentation mode can affect results. The [0.1 measurements](verification-0.1.md) retain the longer baseline and earlier outliers.

## Play and graphics

- **First city.** The [4,182-frame replay](results/0.4/playtest.json) made 105 map gestures, checked 14 data modes and reached 39,099 residents across 1,033 developed lots. All 263 affected lots changed to red on loss of water coverage and green after undo. The replay tested save, restore, continued growth and cancellation of an overwrite.
- **Built cities.** The [1,290-frame replay](results/0.4/expansion.json) checked the sample picker, style changes, district costs, monthly charts, view pins, screenshots, trade, transit, seasons and three save restores. Increasing Market Line frequency cost $2,050 up front. The queue fell from 2,058 to zero and overloaded streets fell from 129 to 64. The alternative interchange cost $8,839 and raised the count to 166.
- **Architecture.** The [rendered gallery](results/0.4/gallery.json) covered 20 lots each of residential, commercial, industrial and agricultural development, 19 detail boundaries and 17 bidirectional detail sweeps. See the [in-game showcase](../README.md#screenshot-showcase).
- **Career.** A scripted mayor starts from an empty map with only open tools and its own cash. At normal speed it reaches Hamlet in half a minute, City in about eight minutes and Megacity in about 25, without the council's rescue. A person also needs time to look and plan.
- **Sound.** Automated tests check that the synthesized output is audible, bounded and free of invalid samples. Playback was started on Windows but not judged by ear.
- **Persistence.** Version 1 remains readable. The [12-year replay](decade.md) grew Alder Bend from 65,349 to 103,027 residents and verified continued simulation after load. The local all-features suite passed 331 regular tests. Eleven opt-in tests are excluded from that count.

## Reproduce

Use a release build and an available hardware adapter. Run each benchmark separately. The following examples use PowerShell on Windows. Set `$env:WGPU_BACKEND` to the appropriate backend for your system.

```powershell
$env:ANNEX_REVISION = git rev-parse HEAD
cargo test --locked --all-features
cargo build --release --locked
$game = "target/release/annex.exe"
& $game --playtest
& $game --verify-play
& $game --verify-expansion
& $game --verify-gallery
$env:WGPU_BACKEND = "vulkan"
& $game --benchmark --present --spread --camera street --trace --warmup 250 --frames 3600 --report artifacts/street.json
& $game --benchmark --present --spread --camera overview --trace --warmup 250 --frames 3600 --report artifacts/overview.json
& $game --benchmark --present --spread --camera orbit --trace --warmup 250 --frames 3600 --report artifacts/blocks.json
& $game --benchmark --present --crossroads --camera planning --weather rain --season autumn --trace --warmup 250 --frames 3600 --report artifacts/planning.json
python scripts/check_trace.py artifacts/street.json artifacts/overview.json artifacts/planning.json artifacts/blocks.json
$env:WGPU_BACKEND = "dx12"
& $game --benchmark --present --spread --camera street --fullscreen --vsync --trace --warmup 1650 --frames 1650 --report artifacts/display.json
python scripts/check_trace.py artifacts/display.json --require-hz 165
```
