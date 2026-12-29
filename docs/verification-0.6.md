# Annex 0.6.0-alpha.1 verification

All measurements used a release build on the Ryzen 9 9900X and Radeon RX 9070 XT with Windows 11 at 2560 × 1440, with the interface visible and the simulation running. [Desktop builds](https://github.com/Jdiller-86/annex/actions/workflows/build.yml) also build and test Linux x64 and macOS arm64. The performance figures apply to this machine and these routes. The [0.5 reports](results/0.5), [0.4 reports](results/0.4), [0.3 reports](results/0.3) and [0.2 measurements](verification-0.2.md) are kept for comparison.

## Frame time

Each uncapped Vulkan run recorded 3,600 native application intervals after 250 warm-up frames. Street, overview and planning stayed within the 6.061 ms budget on every frame. **The orbit did not: 637 of its 3,600 frames took longer.** Each linked report includes GPU timing and counts for visible chunks, instances and triangles. Draw counts include the HUD.

| Route | Average FPS | 1% low FPS | Average draws | Mean ms | Worst ms | Frames over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Valley towns, street](results/0.6/street.json) | 376.43 | 196.82 | 48.06 | 2.657 | 5.251 | 0 |
| [Valley towns, overview](results/0.6/overview.json) | 526.96 | 272.78 | 14.09 | 1.898 | 3.896 | 0 |
| [Crossroads, active planning](results/0.6/planning.json) | 408.90 | 190.28 | 24.46 | 2.446 | 5.460 | 0 |
| [Valley towns, orbiting the blocks](results/0.6/blocks.json) | 277.88 | 142.37 | 26.11 | 3.599 | 7.735 | 637 |

Valley towns started at 150,383 residents, 5,131 built plots, 1,828 road segments and 160,387 trees. Crossroads started with 144,664 residents, 4,214 built plots, 15 districts, four interchanges, two regional gates and four named lines. The planning test accelerated to 8×, changed district styles and water policy, retimed transit, undid the changes, visited a trade route, switched autumn rain to winter snow, descended from the region view to street level and opened the budget and trends. Its slowest edit interval was 5.329 ms.

### Uneven frames in the orbit

The graphics card never took longer than 3.7 ms on a frame of the orbit, so the long intervals come from the processor or the desktop. To see whether 0.6 caused them, 0.5.0-alpha.2 was built again and both versions ran twice in turn on the same day, for 1,800 frames each.

| Route | 0.5 average FPS | 0.6 average FPS | 0.5 frames over budget | 0.6 frames over budget |
| --- | ---: | ---: | ---: | ---: |
| Orbit | 284, 281 | 278, 276 | 264 to 265 | 273 to 354 |
| Street | 398, 400 | 367, 367 | not compared | not compared |

Version 0.5 showed the same uneven frames that day, although its [published run](results/0.5/blocks.json) had none. Most of the difference is therefore the state of the machine. Version 0.6 itself costs about 2% in the orbit and 8% at street level, because blocks now hold more buildings.

The fullscreen display test was not repeated for 0.6. The [0.5 result](results/0.5/display.json) showed every frame for exactly one 165 Hz refresh.

### Cost of the building grid

The grid and plots are surveyed in 640 m squares, two per frame. In Metropolis the first frame after picking a tool took 3.5 to 4.8 ms of processor time and the median frame 1.6 ms or less.

These are finite runs. Desktop scheduling, warm-up, other applications and presentation mode can affect results. The [0.1 measurements](verification-0.1.md) retain the longer baseline and earlier outliers.

## Play and graphics

- **Tutorial.** A test follows all ten lessons using only their own advice, and reaches 200 residents with the career budget. It also checks that steps stay done, that lessons survive a save and that the card fits beside the tools in small windows.
- **Blocks.** Tests lay out each block size with streets and avenues and check that plots fill both sides with no space for another.
- **First city.** The [3,890-frame replay](results/0.6/playtest.json) made 105 map gestures, checked 14 data modes and reached 39,484 residents across 1,135 built plots. All 285 affected plots changed to red on loss of water coverage and green after undo. The replay tested save, restore, continued growth and cancellation of an overwrite.
- **Built cities.** The [1,286-frame replay](results/0.6/expansion.json) checked the sample picker, style changes, district costs, monthly charts, view pins, screenshots, trade, transit, seasons and three save restores. Increasing Market Line frequency cost $2,050 up front. The queue fell from 2,710 to zero and overloaded streets fell from 153 to 80. The alternative interchange cost $8,839 and raised the count to 184.
- **Architecture.** The [rendered gallery](results/0.6/gallery.json) covered 20 plots each of residential, commercial, industrial and agricultural development, 19 detail boundaries and 17 bidirectional detail sweeps. See the [in-game showcase](../README.md#screenshot-showcase).
- **Career.** A scripted mayor starts from an empty map with only open tools and its own cash. At normal speed it reaches Hamlet in half a minute, City in about eight minutes and Megacity in about 25, without the council's rescue. A person also needs time to look and plan.
- **Sound.** Automated tests check that the synthesized output is audible, bounded and free of invalid samples. Playback was started on Windows but not judged by ear.
- **Persistence.** Version 1 remains readable. The [12-year replay](decade.md) grew Alder Bend from 74,771 to 111,875 residents and verified continued simulation after load. The local suite passed 355 regular tests. Opt-in tests are excluded from that count.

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
