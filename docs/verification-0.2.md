# Annex 0.2.0 verification

The Windows package was built from a [fresh clone of the release source](https://github.com/Jdiller-86/annex/tree/5eaf4642915ee82ce19690fad1b356b7c5ac56ca) and extracted for the benchmark. All measurements below used the Ryzen 9 9900X and Radeon RX 9070 XT on Windows 11 at 2560 × 1440, with the interface visible and simulation running. [Desktop builds](https://github.com/Jdiller-86/annex/actions/runs/52030406901) also build and test Linux x64 and macOS arm64. The Windows performance figures apply to this machine and these routes.

## Frame time

Each uncapped Vulkan run recorded 3,600 native application intervals after 250 warm-up frames. Every one of the 10,800 measurements fell within the 6.061 ms budget. Each linked report includes GPU timing and counts for visible chunks, instances and triangles. Draw counts include the HUD.

| Route | Average FPS | 1% low FPS | Average draws | Mean ms | Worst ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Valley towns, street](results/0.2/street.json) | 519.26 | 426.31 | 37.04 | 1.926 | 2.889 |
| [Valley towns, overview](results/0.2/overview.json) | 825.91 | 622.40 | 15.08 | 1.211 | 2.901 |
| [Crossroads, active planning](results/0.2/planning.json) | 583.15 | 367.17 | 24.72 | 1.715 | 4.672 |

Valley towns started at 149,178 residents, 4,750 developed lots, 1,556 road segments and 77,024 trees. Crossroads started with 127,475 residents, 3,752 developed lots, 15 districts, 13 local programs, four interchanges, two regional gates and four named lines carrying 20,696 peak riders. The planning test accelerated to 8×, changed district styles and water policy, retimed transit, undid the changes, visited a trade route, switched autumn rain to winter snow, descended from the region view to street level and opened the budget and trends. The slowest of its six edit intervals was 2.467 ms.

### Display pacing

The [fullscreen Direct3D 12 run](results/0.2/display.json) measured 1,650 street frames after a 1,650-frame warm-up. DXGI observed **1,650 presents on consecutive refreshes**, with no missing or extra refreshes, at 164.95 Hz and a displayed 1% low of 164.90 FPS. Waiting for the screen affects application timing. The application reported a 152.33 FPS 1% low, a 7.245 ms maximum and 798 intervals above 1000/165 ms. The monitor's actual refresh period is about 6.063 ms.

These are finite runs. An earlier development diagnostic forced a GPU wait on every frame of a Valley towns planning test. Eight of its 3,600 intervals exceeded the budget, with a 17.682 ms maximum. Desktop scheduling, warm-up, other applications and presentation mode can affect results. The [0.1 measurements](verification-0.1.md) retain the longer baseline and earlier outliers.

## Play and graphics

- **First city.** The [4,170-frame replay](results/0.2/playtest.json) made 105 map gestures, checked 14 data modes and reached 39,099 residents across 1,033 developed lots. All 263 affected lots changed to red on loss of water coverage and green after undo. The replay tested save, restore, continued growth and cancellation of an overwrite.
- **Built cities.** The [1,290-frame replay](results/0.2/expansion.json) checked the sample picker, style changes, district costs, monthly charts, view pins, screenshots, trade, transit, seasons and three save restores. Increasing Market Line frequency cost $2,050 up front. The queue fell from 2,058 to zero and overloaded streets fell from 129 to 64. The alternative interchange cost $8,839 and raised the count to 166.
- **Architecture.** The [rendered gallery](results/0.2/gallery.json) covered 20 lots each of residential, commercial, industrial and agricultural development, 19 detail boundaries and 17 bidirectional detail sweeps. See the [in-game showcase](../README.md#screenshot-showcase).
- **Persistence.** Version 1 remains readable. The [12-year replay](decade.md) grew Alder Bend from 65,349 to 103,027 residents and verified continued simulation after load. The local all-features suite passed 314 regular tests. Eleven opt-in tests are excluded from that count.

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
& $game --benchmark --present --crossroads --camera planning --weather rain --season autumn --trace --warmup 250 --frames 3600 --report artifacts/planning.json
python scripts/check_trace.py artifacts/street.json artifacts/overview.json artifacts/planning.json
$env:WGPU_BACKEND = "dx12"
& $game --benchmark --present --spread --camera street --fullscreen --vsync --trace --warmup 1650 --frames 1650 --report artifacts/display.json
python scripts/check_trace.py artifacts/display.json --require-hz 165
```
