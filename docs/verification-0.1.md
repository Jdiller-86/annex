# Annex 0.1 verification archive

[Current release measurements](verification.md)

The tested [release source](https://github.com/Jdiller-86/annex/tree/f4204861264731e78e1f453b2b44bc22db0ebde7) came from a clean GitHub clone. The machine ran Windows 11 Pro on an AMD Ryzen 9 9900X and a Radeon RX 9070 XT. All performance runs used a 2560 × 1440 render target, the regular interface, active simulation and the standard detail settings. The display advertised 165 Hz.

## What the player sees

- **Starting from an empty region.** The [rendered replay](results/playtest.json) used 4,170 frames and 105 map gestures. It laid out 71 street segments, connected utilities, painted 263 lots, adjusted taxes, placed services, expanded across several districts and built a river crossing, bend and farms. It recorded 839 residents after one completed month, 4,329 after five, 33,596 after 32 and 39,099 after 37. A script drove the regular game input and renderer at 1366 × 768.
- **Outages and maps.** The replay visited all 14 data modes, including the natural view. It sampled rendered parcel and terrain colours against the simulated values. Removing the water supply turned all 263 tested lots red. Undo turned all 263 green. In the night capture, 59,649 pixels darkened with the power off and 58,892 brightened on reconnection. Across 13 overlays, 12,614 of 12,646 lot centres and road midpoints matched the expected colours. The checks allow for roof edges and antialiasing. The lowest match rate was 99.42% on the parks map, above the 97% per-map threshold. All 458 additional terrain samples matched. The report includes each comparison.
- **Saving.** A demolition was followed by a canceled load, a confirmed load and another simulated month. City, camera, speed, time of day and overlay survived the round trip. Save and quit wrote a second slot. Canceling an overwrite then preserved the bytes of both files.
- **Longer growth.** The [deterministic city replay](results/progression.txt) ran the construction tools and simulation without rendering. It paid for development out of the city budget. Milestones included 26,554 residents after 26 months, 71,101 after 44 and 347,180 after 110. At that point the 21 districts had 5,111 developed lots and 129,775 jobs. This final count includes redevelopment of earlier blocks.
- **Long sessions.** The normal test run passed 197 tests. Two additional long tests also passed. The [tax sweep](results/taxes.txt) checked every whole percentage from 0 to 20 for each of three markets in all four sample cities. All 252 scenarios ran for six months and reconciled every monthly balance. The separately invoked [50-year test](results/soak.txt) advanced each of River town, Twin banks and Metropolis for another 600 months. It checked the monthly accounts, demand, capacity and occupancy, and continued operation with no player intervention.

### How players can address problems

These [independent interventions](results/remedies.txt) start from the same city within each exercise. A congested network can have several bottlenecks, so each action has a local and a citywide effect.

| Intervention | Measured effect |
| --- | --- |
| Widen the busiest street | Load on that segment fell from 336% to 157%. The busiest remaining link was at 317%. |
| Place metro entrances near homes and work | Peak load fell from 336% to 322%. Mean network load fell from 40.8% to 39.2%. |
| Expand power on the affected network | Lots with rationed electricity fell from 3,392 to zero. |
| Buffer homes from industry with commercial zoning | Exposed homes fell from 625 to 608. Air quality and land value both improved at 155 homes. |
| Set the starter town's three tax rates to 13% | The projected monthly balance moved from a $692 deficit to a $608 surplus. |

## Procedural scene checks

Visual inspection covered the residential, commercial, industrial and agricultural streets in the [80-lot gallery](results/gallery.json). The 20 lots of each use had 20 distinct combinations of width, depth and floor count. Housing and farms had 20 wall colours each, offices and industry had 19. Distinct part counts ranged from 13 to 17 per group. Material, silhouette and prop choices include pitched houses, setbacks and balconies, cylindrical glass towers, loading bays, tanks, cranes, crop rows and orchards.

The GPU checks compared the frames 2.5 cm on each side of 19 terrain and geometry boundaries and swept 17 detail fades in both directions, including foliage. All passed. They track local changes in rendered RGB values, including a zoom-compensated comparison. They cannot rule out every visible transition at arbitrary seeds or angles.

The test suite writes the actual frames under `artifacts/gallery` and `artifacts/playtest`. The extracted Windows package reproduced all 58 PNG captures, both JSON reports and both save files from the clean source build byte for byte on the same GPU.

## Throughput at 1440p

Across **122,400 uncapped Vulkan frames**, one exceeded the 6.061 ms target. It occurred during accelerated redevelopment at 8× speed. The compact and regional cities, the metropolis, mixed play and six night views all stayed under budget. The [offscreen night run](results/night.json) waited for GPU completion after every frame. Its slowest frame in 14,400 took 5.972 ms. All totals exclude warm-up. No benchmark crashed.

The [first daytime growth test](results/other-runs/initial-growth/growth.json) had one late frame in 7,200. It took 6.190 ms, including 2.832 ms in the update and 1.375 ms preparing the scene. The GPU recorded 1.817 ms. The table uses the complete repeat of that test, which peaked at 5.541 ms. The seven runs used for the tables covered 115,200 frames. No individual frames were removed.

The [packaged Windows run](results/packaged-windows.json) also covered all six regional views for 2,700 measured frames each. All 16,200 frames stayed within budget. Its slowest frame took 4.871 ms.

### Valley towns

The main [full-region run](results/spread.json) began with **149,178 residents, 74,099 jobs, 4,750 developed lots, 1,556 road segments and 77,024 uncleared trees**. Its development spanned 8.488 × 8.701 km of the 10.24 km square map. Each view ran for 5,400 measured frames at normal speed. Construction included 180 edit frames.

| View | FPS | 1% low | Mean ms | Worst ms | GPU ms avg | Draws avg | Draws max | Over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Street | 579.35 | 297.11 | 1.726 | 3.505 | 1.297 | 36.03 | 54 | 0 |
| Overview | 903.46 | 469.23 | 1.107 | 2.834 | 0.722 | 15.08 | 25 | 0 |
| Orbit | 468.68 | 239.33 | 2.134 | 4.418 | 1.678 | 28.63 | 44 | 0 |
| Construction | 785.45 | 416.57 | 1.273 | 2.849 | 0.867 | 24.59 | 34 | 0 |
| Zoom | 680.07 | 283.18 | 1.470 | 4.374 | 1.037 | 23.69 | 47 | 0 |
| River | 558.32 | 289.29 | 1.791 | 3.542 | 1.363 | 34.35 | 56 | 0 |

### Other loads

[Twin banks](results/compact.json) started with 116,433 residents in 3,373 developed lots. [Metropolis](results/metropolis.json) started with 347,180 in 5,111 lots. They ran the same six cameras for 5,400 and 2,700 frames per view respectively. The table shows their street and overview results. [Mixed play](results/play.json) used 5,400 frames in Valley towns. [Day](results/growth.json) and [night](results/growth-night.json) growth each used 7,200 frames at 8× speed with the camera moving as the population increased from 188,882 to about 347,180.

| View | FPS | 1% low | Mean ms | Worst ms | GPU ms avg | Draws avg | Draws max | Over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Twin banks · Street | 581.10 | 309.04 | 1.721 | 3.493 | 1.301 | 36.03 | 54 | 0 |
| Twin banks · Overview | 953.36 | 500.99 | 1.049 | 2.131 | 0.663 | 15.05 | 25 | 0 |
| Metropolis · Street | 574.93 | 308.82 | 1.739 | 3.465 | 1.320 | 36.03 | 54 | 0 |
| Metropolis · Overview | 890.40 | 472.49 | 1.123 | 2.205 | 0.734 | 15.06 | 25 | 0 |
| Mixed play | 481.08 | 244.84 | 2.079 | 4.388 | 1.623 | 26.24 | 46 | 0 |
| Day · 8× growth | 408.36 | 205.34 | 2.449 | 5.541 | 1.934 | 28.12 | 46 | 0 |
| Night · 8× growth | 402.12 | 203.01 | 2.487 | 5.232 | 1.976 | 25.25 | 42 | 0 |

The [native night test](results/night-native.json) started at 20:36 in Valley towns. It ran each view for 2,400 measured frames with the normal game window and VSync off.

| View | FPS | 1% low | Mean ms | Worst ms | GPU ms avg | Draws avg | Draws max | Over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Street | 424.03 | 221.76 | 2.358 | 4.771 | 1.829 | 30.04 | 48 | 0 |
| Overview | 815.00 | 416.01 | 1.227 | 3.004 | 0.835 | 15.08 | 25 | 0 |
| Orbit | 430.96 | 229.53 | 2.320 | 4.483 | 1.815 | 24.57 | 40 | 0 |
| Construction | 748.02 | 399.33 | 1.337 | 2.898 | 0.934 | 19.48 | 29 | 0 |
| Zoom | 608.91 | 280.12 | 1.642 | 3.846 | 1.193 | 21.07 | 41 | 0 |
| River | 517.09 | 269.94 | 1.934 | 4.123 | 1.478 | 30.19 | 51 | 0 |

### Holding a frame rate

F4 cycles through VSync, a software 165 FPS cap and uncapped presentation. The [six cameras](results/limited-all.json), [mixed play](results/limited-play.json) and [8× growth](results/limited-growth.json) used the Vulkan surface with the game limiter set to 165 FPS. Each measured view contains 1,650 frames after 250 warm-up frames. The CPU submits work before waiting until the scheduled present. The CSV includes this wait in the total interval. The cap can use more CPU than VSync. This driver used Immediate presentation, which can tear.

| View | Average FPS | 1% low | Mean ms | Slowest ms | Worst GPU ms | Over 9.09 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Street | 165.000 | 161.26 | 6.061 | 6.349 | 2.978 | 0 |
| Overview | 165.001 | 162.12 | 6.061 | 6.280 | 1.887 | 0 |
| Orbit | 165.000 | 162.13 | 6.061 | 6.213 | 3.732 | 0 |
| Construction | 165.001 | 161.64 | 6.061 | 6.301 | 1.839 | 0 |
| Zoom | 165.000 | 160.68 | 6.061 | 6.383 | 3.120 | 0 |
| River | 164.998 | 158.99 | 6.061 | 6.356 | 3.318 | 0 |
| Mixed play | 164.999 | 157.13 | 6.061 | 6.558 | 3.477 | 0 |
| 8× growth | 165.000 | 154.12 | 6.061 | 7.153 | 4.001 | 0 |

One frame at 165 FPS lasts 6.060606… ms. A paced application normally has intervals on both sides of this value. The last column counts intervals longer than one and a half target periods. Use the uncapped test to check the work budget. The independent Windows display test below measures presentation cadence.

### What changed during testing

An [earlier build](https://github.com/Jdiller-86/annex/tree/9b64bfd3c1736edeadd3f7d2583e080173351c62) had a 305 ms wall-clock stall while the GPU measured 0.68 ms. It did not recur on an immediate rerun. Its cause remains unconfirmed. In a separate 8× growth run on that build, six of 7,200 frames exceeded budget. Added CPU timing showed surface acquisition could block collection of visible geometry. The renderer now stages the instance groups directly, collects the scene before acquiring a swapchain image and keeps shadow and history changes after successful acquisition. One earlier mixed-play display run also recorded 48 slower refresh intervals at the start of the test, with no missing refresh IDs. The steady-state result below used a longer warm-up. Desktop scheduling, display settings and the driver can affect other sessions.

The [build before the frame limiter](https://github.com/Jdiller-86/annex/tree/7ed89fff89805801f24f2577e92c51dc5d932ec8) completed 115,200 uncapped gameplay intervals under budget. Its four additional offscreen runs recorded 68, 30, 7 and 0 late frames in 14,400 intervals each. The worst interval took 57.716 ms, with 54.049 ms in the update phase and 1.992 ms of GPU work. The cause remains unconfirmed. Some fullscreen trials on that build also reported consecutive refresh IDs with an actual rate near 82 Hz. A complete ID sequence alone cannot establish a 165 Hz result. The checker now supports an explicit rate requirement.

### Display cadence

On the 165 Hz screen, the fullscreen tests used the DX12 backend (driver 32.0.32031.5009) with VSync in a borderless fullscreen window. The [regional cameras](results/display.json), [mixed play](results/display-play.json) and [8× growth](results/display-growth.json) each used 1,650 warm-up frames followed by 1,650 measured frames per view. The observed rates ranged from 164.949 to 164.950 Hz.

| View | Matched IDs | Measured Hz | Displayed 1% low | App FPS | App 1% low |
| --- | ---: | ---: | ---: | ---: | ---: |
| Street | 1650 / 1650 | 164.950 | 164.916 | 164.955 | 153.030 |
| Overview | 1650 / 1650 | 164.949 | 164.923 | 164.947 | 156.541 |
| Orbit | 1650 / 1650 | 164.949 | 164.922 | 164.949 | 156.191 |
| Construction | 1650 / 1650 | 164.950 | 164.921 | 164.951 | 156.120 |
| Zoom | 1650 / 1650 | 164.950 | 164.922 | 164.949 | 156.532 |
| River | 1650 / 1650 | 164.950 | 164.604 | 164.945 | 138.286 |
| Mixed play | 1650 / 1650 | 164.949 | 164.782 | 164.951 | 143.752 |
| 8× growth | 1650 / 1650 | 164.949 | 164.737 | 164.955 | 151.939 |

In the steady-state test the logs matched all 13,200 measured submissions. All 13,192 adjacent frame pairs were one refresh apart within their respective tests. Refresh counters and timestamp measurements are separate checks. The screen runs at approximately 164.95 Hz in its nominal 165 Hz mode, or about 6.0625 ms per refresh. Use the uncapped figures above to assess a strict frame budget and the display measurements here to judge presentation.

#### Startup and repeatability

With 550 warm-up frames, the [first street run](results/other-runs/initial-display/display.json) missed one refresh, and [mixed play](results/other-runs/initial-display/display-play.json) measured 139.608 Hz despite consecutive IDs. On a second pass, [street](results/other-runs/display-recheck/display.json) measured 163.264 Hz, [mixed play](results/other-runs/display-recheck/display-play.json) recovered to 164.952 Hz, and [growth](results/other-runs/display-recheck/display-growth.json) measured 124.947 Hz. The slower intervals clustered near the beginning, with 519 of the first 520 frame intervals in the second growth test exceeding 7.14 ms. The longest application interval in that test lasted 24.331 ms, including 23.259 ms waiting for a display buffer. GPU work reached 8.407 ms during the transition. The [first growth test](results/other-runs/initial-display/display-growth.json) measured 164.950 Hz.

The steady-state test gives the display 1,650 warm-up frames per view. Growth starts when measurement begins, regardless of the warm-up length. The recorded counters provide evidence of stable presentation during that test. They cannot guarantee the same cadence immediately after launch, on every driver, or through desktop interruptions. The [earlier runs](results/other-runs/) are included to make the startup behaviour visible.

### Reading the measurements

All tests used release builds. The Vulkan runs used AMD 26.12.1 (LLPC), Immediate mode for on-screen presentation and 250 warm-up frames per camera. Each row uses all measured frames for that camera, with no outlier removal. The simulation keeps advancing between views. The construction test places streets, a park and housing with the game input system and undoes those edits. Orbit and zoom move continuously. Mixed play opens the map, changes overlays, reviews the budget and toggles night lighting.

- FPS is 1,000 divided by the arithmetic mean of consecutive wall-clock frame intervals in milliseconds. The 1% low uses the mean of the slowest 1%, rounded up to a whole number of intervals. The threshold is 1,000 / 165 ms. The JSON includes frame quantiles, the final GPU drain, GPU timestamps, engine tick time and active scene counts.
- The native intervals include window events, CPU work, submission and presentation. With VSync, CPU calls can wait for earlier submissions or queue ahead. The time between application returns can vary even when the screen receives a steady series of frames. Offscreen runs wait for GPU completion after every frame and have no presentation stage.
- Draw counts include shadow, world, lighting, post-processing and interface draws. The overview sees all 1,600 chunks. It uses normal distance-based detail, with simpler terrain, thinned foliage and distant vehicles culled. Commuter flow still runs.
- The [DXGI frame statistics](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/ns-dxgi-dxgi_frame_statistics) pass used DirectX 12 fullscreen with FIFO presentation. It paired [submitted IDs](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getlastpresentcount) with observed refresh counters, including the last outstanding presents. The displayed low uses the slowest 1% of consecutive timestamp differences only if every frame has a matching refresh and clock reference. A 1,650-frame run gives 1,649 within-run intervals. These operating-system statistics measure display cadence. Panel response time is outside their scope.
- Run the [trace checker](../scripts/check_trace.py) against the saved CSVs and their companion JSON reports to verify the arithmetic. By default it checks the arithmetic, even if a frame missed the budget. Add `--require-budget` to fail on any uncapped app interval or measured GPU time above 1,000 / 165 ms, or on a VSync-limited run. Use `--require-refresh` separately to require a matching DXGI observation for every submission with exactly one refresh between successive frames. To also require the measured display rate to round to 165 Hz, use `--require-hz 165` instead. The latter requires a complete sequence of matching refresh timestamps.

## Reproduce

Use the [build prerequisites](../README.md#build-from-source). From the project root, these commands work in PowerShell. On Linux and macOS use `./target/release/annex` and set the optional environment variables with your shell. Omit `WGPU_BACKEND` on macOS to use Metal. Display counters require Windows DX12.

```powershell
$env:ANNEX_REVISION = (git rev-parse HEAD)
$env:WGPU_BACKEND = "vulkan"
$env:ANNEX_BENCH_CPU = (Get-CimInstance Win32_Processor).Name.Trim()
cargo build --locked --release
cargo fmt --all -- --check
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo test --locked --release --all-features
cargo test --locked --release simulation::tests::soak -- --ignored --nocapture
cargo test --locked --release tax_rate_sweep -- --ignored --nocapture
cargo test --locked --release remedies -- --nocapture

$game = ".\target\release\annex.exe"
& $game --playtest
& $game --verify-play
& $game --verify-gallery --size 1600x900
& $game --benchmark --spread --present --camera all --trace --warmup 250 --frames 5400 --report artifacts/spread.json
& $game --benchmark --present --camera all --trace --warmup 250 --frames 5400 --report artifacts/compact.json
& $game --benchmark --spread --present --camera play --trace --warmup 250 --frames 5400 --report artifacts/play.json
& $game --benchmark --present --camera growth --trace --warmup 250 --frames 7200 --report artifacts/growth.json
& $game --benchmark --hour 20 --present --camera growth --trace --warmup 250 --frames 7200 --report artifacts/growth-night.json
& $game --benchmark --metropolis --present --camera all --trace --warmup 250 --frames 2700 --report artifacts/metropolis.json
& $game --benchmark --present --spread --hour 20.6 --camera all --trace --warmup 250 --frames 2400 --report artifacts/night-native.json
& $game --benchmark --spread --hour 20.6 --camera all --trace --warmup 250 --frames 2400 --report artifacts/night.json
python scripts/check_trace.py --require-budget artifacts/spread.json artifacts/compact.json artifacts/play.json artifacts/growth.json artifacts/growth-night.json artifacts/metropolis.json artifacts/night-native.json
python scripts/check_trace.py --require-budget artifacts/night.json

& $game --benchmark --spread --present --fullscreen --fps 165 --camera all --trace --warmup 250 --frames 1650 --report artifacts/limited-all.json
& $game --benchmark --spread --present --fullscreen --fps 165 --camera play --trace --warmup 250 --frames 1650 --report artifacts/limited-play.json
& $game --benchmark --present --fullscreen --fps 165 --camera growth --trace --warmup 250 --frames 1650 --report artifacts/limited-growth.json
python scripts/check_trace.py artifacts/limited-all.json artifacts/limited-play.json artifacts/limited-growth.json
```

For the display run, set the monitor to its 165 Hz mode and keep the fullscreen window visible throughout the measurement. In the same PowerShell session, switch to DX12. To repeat the shorter startup tests, use `--warmup 550` and distinct report paths.

```powershell
$game = ".\target\release\annex.exe"
$env:WGPU_BACKEND = "dx12"
& $game --benchmark --present --vsync --camera all --fullscreen --spread --trace --warmup 1650 --frames 1650 --report artifacts/display.json
& $game --benchmark --present --vsync --camera play --fullscreen --spread --trace --warmup 1650 --frames 1650 --report artifacts/display-play.json
& $game --benchmark --present --vsync --camera growth --fullscreen --trace --warmup 1650 --frames 1650 --report artifacts/display-growth.json
python scripts/check_trace.py --require-hz 165 artifacts/display.json artifacts/display-play.json artifacts/display-growth.json
```

Use `--camera gallery` to orbit the test grid yourself. Other close views include `houses`, `shops`, `works`, `farms`, `porch` and `avenue`. Use `--hour 21` to start at night. A static capture needs no desktop window, for example `cargo run --release --locked -- --stress --camera skyline --capture artifacts/skyline.png`.

The optional walkthrough uses a separate build feature. With FFmpeg on the path and a new output filename, run `cargo run --release --locked --features tour -- --record-tour artifacts/Annex.mp4 --size 1920x1080`. The clip combines in-game construction and camera cuts to named sample cities. It renders offline at a fixed timestep and is unsuitable for benchmarking.

## Platform coverage

The [cross-platform run](https://github.com/Jdiller-86/annex/actions/runs/52011433167) compiled, tested, packaged and replayed the simulation from each native bundle on Windows x64, Linux x64 and macOS arm64. The full pixel comparisons and performance measurements used native Windows. The original hosted Linux build required glibc 2.43. For compatibility with glibc 2.39, [the packaging workflow](../.github/workflows/build.yml) now pins the Linux build to Ubuntu 24.04. The downloaded Ubuntu archive also ran under Ubuntu 24.04.4 on WSL, using Mesa llvmpipe. It completed the 21-district simulation, rendered Twin banks and opened a desktop window. Both Windows saves loaded at the original populations of 33,596 and 39,099. These are functional checks and provide no Linux GPU performance measurements.

The X11 launch check uses Xvfb and `libxkbcommon-x11-0`. On an isolated X11 desktop, synthetic key and pointer events reached the packaged game's native input handler. A drag created streets, F5 wrote a save, and F9 opened the unsaved-changes prompt after a lighting change. After confirming the load, the test placed all three utilities, zoned housing, shops and industry, set all three taxes to 10% and resumed time. The next F5 save contained 52 road segments, 141 lots and 2,540 residents. The Windows package opened the Linux save without modifying it. The population depends on the time between inputs. The F3 display confirmed all three frame modes when cycling with F4 in the Linux window.

The macOS application has an ad hoc signature for testing. Its CI job ran the bundled simulation without opening a Metal window. These development packages are not notarized or distributed through an app store.
