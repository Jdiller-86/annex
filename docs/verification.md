# Verification on the target desktop

The tested [release source](https://github.com/Jdiller-86/annex/tree/c495e5521331b6a11365d96ccacd43b352738ca9) came from a clean GitHub clone. The machine ran Windows 11 Pro on an AMD Ryzen 9 9900X and a Radeon RX 9070 XT. All performance runs used a 2560 × 1440 render target, the regular interface, active simulation and the standard detail settings. The display advertised 165 Hz.

## What the player sees

- **Starting from an empty region.** The [rendered replay](results/playtest.json) used 4,170 frames and 105 map gestures. It laid out 71 street segments, connected utilities, painted 263 lots, adjusted taxes, placed services, expanded across several districts and built a river crossing, bend and farms. It recorded 839 residents after one completed month, 4,329 after five, 33,596 after 32 and 39,099 after 37. It used the regular game input and renderer with scripted events at 1366 × 768. This is an automated playtest.
- **Outages and maps.** The replay visited all 14 data modes, including the natural view. It sampled rendered parcel and terrain colours against the simulated values. Removing the water supply turned all 263 tested lots red. Undo turned all 263 green. In the night capture, 55,113 pixels darkened with the power off and 54,391 brightened on reconnection. The raw comparisons are in the replay report.
- **Saving.** A demolition was followed by a canceled load, a confirmed load and another simulated month. City, camera, speed, time of day and overlay survived the round trip. Save and quit wrote a second slot. Canceling an overwrite then preserved the bytes of both files.
- **Longer growth.** The [deterministic city replay](results/progression.txt) ran the construction tools and simulation without rendering. It paid for development out of the city budget. Milestones included 26,554 residents after 26 months, 71,101 after 44 and 347,180 after 110. At that point the 21 districts had 5,111 developed lots and 129,775 jobs. This final count includes redevelopment of earlier blocks.
- **Long sessions.** The normal test run passed 139 tests. The separately invoked [50-year test](results/soak.txt) advanced each of River town, Twin banks and Metropolis for another 600 months. It checked the monthly accounts, demand, capacity and occupancy, and continued operation with no player intervention.

### Fixes that change the simulation

These [independent interventions](results/remedies.txt) start from the same city within each exercise. A congested network can have several bottlenecks, so each action has a local and a citywide effect.

| Intervention | Measured effect |
| --- | --- |
| Widen the busiest street | Load on that segment fell from 336% to 157%. The busiest remaining link was at 317%. |
| Place metro entrances near homes and work | Peak load fell from 336% to 322%. Mean network load fell from 40.8% to 39.2%. |
| Expand power on the affected network | Lots with rationed electricity fell from 3,392 to zero. |
| Buffer homes from industry with commercial zoning | Exposed homes fell from 625 to 608. Air quality and land value both improved at 155 homes. |
| Set the starter town's three tax rates to 13% | The projected monthly balance moved from a $692 deficit to a $608 surplus. |

## Procedural scene checks

Visual inspection covered the residential, commercial, industrial and agricultural streets in the [80-lot gallery](results/gallery.json). The 20 lots of each use had 20 distinct combinations of width, depth and floor count. Housing and farms had 20 wall colours each, offices and industry had 19. Distinct part counts ranged from 14 to 20 per group. Material, silhouette and prop choices include pitched houses, setbacks and balconies, cylindrical glass towers, loading bays, tanks, cranes, crop rows and orchards.

The GPU checks compared the frames 2.5 cm on each side of 19 terrain and geometry boundaries and swept 17 detail fades in both directions, including foliage. All passed. They track local changes in rendered RGB values, including a zoom-compensated comparison. They cannot rule out every visible transition at arbitrary seeds or angles.

The test suite writes the actual frames under `artifacts/gallery` and `artifacts/playtest`. All 58 PNG captures and both reports matched the build before the final instance staging and presentation changes byte for byte on the same GPU.

## Throughput at 1440p

The native Vulkan tests covered **100,800 measured frames** in the compact and regional cities, the metropolis, mixed play and two 8× redevelopment runs. The slowest took 5.232 ms. None exceeded the 6.061 ms target. A separate offscreen nighttime test waited for GPU completion on each of 14,400 frames and peaked at 5.437 ms. Both totals exclude warm-up. No benchmark crashed.

### Valley towns

The main [full-region run](results/spread.json) began with **149,178 residents, 74,099 jobs, 4,750 developed lots, 1,556 road segments and 77,024 uncleared trees**. Its development spanned 8.488 × 8.701 km of the 10.24 km square map. Each view ran for 5,400 measured frames at normal speed. Construction included 180 edit frames.

| View | FPS | 1% low | Mean ms | Worst ms | GPU ms avg | Draws avg | Draws max | Over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Street | 583.56 | 309.20 | 1.714 | 3.470 | 1.302 | 36.03 | 54 | 0 |
| Overview | 1024.65 | 533.58 | 0.976 | 2.911 | 0.599 | 14.08 | 23 | 0 |
| Orbit | 500.24 | 260.85 | 1.999 | 4.319 | 1.573 | 28.02 | 44 | 0 |
| Construction | 854.98 | 465.27 | 1.170 | 2.582 | 0.779 | 23.56 | 32 | 0 |
| Zoom | 733.61 | 314.02 | 1.363 | 3.448 | 0.947 | 22.79 | 45 | 0 |
| River | 570.89 | 298.96 | 1.752 | 3.551 | 1.327 | 33.35 | 54 | 0 |

### Other loads

[Twin banks](results/compact.json) started with 116,433 residents in 3,373 developed lots. [Metropolis](results/metropolis.json) started with 347,180 in 5,111 lots. They ran the same six cameras for 5,400 and 2,700 frames per view respectively. The table shows their street and overview results. [Mixed play](results/play.json) used 5,400 frames in Valley towns. [Day](results/growth.json) and [night](results/growth-night.json) growth each used 7,200 frames at 8× speed with the camera moving as the population increased from 188,882 to about 347,180.

| View | FPS | 1% low | Mean ms | Worst ms | GPU ms avg | Draws avg | Draws max | Over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Twin banks · Street | 580.69 | 305.00 | 1.722 | 3.463 | 1.301 | 36.03 | 54 | 0 |
| Twin banks · Overview | 1099.40 | 593.71 | 0.910 | 2.005 | 0.532 | 14.04 | 23 | 0 |
| Metropolis · Street | 579.61 | 309.04 | 1.725 | 3.378 | 1.312 | 36.03 | 54 | 0 |
| Metropolis · Overview | 1012.86 | 546.60 | 0.987 | 1.950 | 0.607 | 14.06 | 23 | 0 |
| Mixed play | 513.34 | 259.04 | 1.948 | 4.048 | 1.514 | 25.68 | 44 | 0 |
| Day · 8× growth | 437.78 | 220.63 | 2.284 | 4.821 | 1.814 | 27.36 | 44 | 0 |
| Night · 8× growth | 423.03 | 215.62 | 2.364 | 5.232 | 1.851 | 24.25 | 42 | 0 |

The separate [night test](results/night.json) started at 20:36 and used the Valley towns city. It includes the cost of waiting for the GPU at the end of **every** frame.

| View | FPS | 1% low | Mean ms | Worst ms | GPU ms avg | Draws avg | Draws max | Over budget |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Street | 396.68 | 305.63 | 2.521 | 4.784 | 1.769 | 30.04 | 48 | 0 |
| Overview | 985.27 | 667.36 | 1.015 | 3.294 | 0.721 | 14.08 | 23 | 0 |
| Orbit | 372.86 | 226.24 | 2.682 | 5.437 | 1.784 | 23.95 | 40 | 0 |
| Construction | 793.95 | 345.27 | 1.260 | 3.384 | 0.836 | 18.44 | 27 | 0 |
| Zoom | 508.86 | 280.93 | 1.965 | 3.889 | 1.275 | 20.07 | 39 | 0 |
| River | 520.69 | 425.42 | 1.921 | 2.783 | 1.434 | 29.19 | 49 | 0 |

### What changed during testing

An [earlier build](https://github.com/Jdiller-86/annex/tree/9b64bfd3c1736edeadd3f7d2583e080173351c62) had a 305 ms wall-clock stall while the GPU measured 0.68 ms. It did not recur on an immediate rerun. Its cause remains unconfirmed. In a separate 8× growth run, six of 7,200 frames exceeded budget. Added CPU timing showed surface acquisition could block collection of visible geometry. The final build stages the instance groups directly, collects the scene before acquiring a swapchain image and keeps shadow and history changes after successful acquisition. One earlier mixed-play display run also recorded 48 slower refresh intervals at the start of the test, with no missing refresh IDs. Those slower intervals did not recur in the final capture. These results describe the measured runs. Desktop scheduling, display settings and the driver can affect other sessions.

### Display cadence

On the 165 Hz screen, a second pass used the DX12 backend (driver 32.0.32031.5009) with VSync in a borderless fullscreen window. The [regional cameras](results/display.json), [mixed play](results/display-play.json) and [8× growth](results/display-growth.json) each used 550 warm-up frames followed by 1,650 measured frames per view.

| View | Matched IDs | Measured Hz | Displayed 1% low | App FPS | App 1% low |
| --- | ---: | ---: | ---: | ---: | ---: |
| Street | 1650 / 1650 | 164.949 | 164.675 | 164.950 | 138.747 |
| Overview | 1650 / 1650 | 164.950 | 164.719 | 164.948 | 140.045 |
| Orbit | 1650 / 1650 | 164.950 | 164.683 | 164.951 | 137.031 |
| Construction | 1650 / 1650 | 164.950 | 164.687 | 164.950 | 140.372 |
| Zoom | 1650 / 1650 | 164.948 | 164.706 | 164.948 | 138.569 |
| River | 1650 / 1650 | 164.950 | 164.701 | 164.950 | 138.922 |
| Mixed play | 1650 / 1650 | 164.950 | 164.678 | 164.941 | 138.064 |
| 8× growth | 1650 / 1650 | 164.950 | 164.683 | 164.950 | 137.920 |

The logs matched all 13,200 measured submissions. All 13,192 adjacent frame pairs were one refresh apart within their respective tests. Refresh counters and timestamp measurements are separate checks. The screen runs at approximately 164.95 Hz in its nominal 165 Hz mode, or about 6.0625 ms per refresh. Use the uncapped figures above to assess a strict frame budget and the display measurements here to judge presentation.

### Reading the measurements

All results below use release builds. The Vulkan runs used AMD 26.12.1 (LLPC), with the actual surface mode recorded as Immediate. Each camera warmed up for 250 frames before measurement. Each row uses all measured frames for that camera, with no outlier removal. The simulation keeps advancing between views. The construction test places streets, a park and housing with the game input system and undoes those edits. Orbit and zoom move continuously. Mixed play opens the map, changes overlays, reviews the budget and toggles night lighting.

- FPS is 1,000 divided by the arithmetic mean of consecutive wall-clock frame intervals in milliseconds. The 1% low uses the mean of the slowest 1%, rounded up to a whole number of intervals. The threshold is 1,000 / 165 ms. The JSON includes frame quantiles, the final GPU drain, GPU timestamps, engine tick time and active scene counts.
- The native intervals include window events, CPU work, submission and presentation. With VSync, CPU calls can wait for earlier submissions or queue ahead. The time between application returns can vary even when the screen receives a steady series of frames. Offscreen runs wait for GPU completion after every frame and have no presentation stage.
- Draw counts include shadow, world, lighting, post-processing and interface draws. The overview sees all 1,600 chunks. It uses normal distance-based detail, with simpler terrain, thinned foliage and distant vehicles culled. Commuter flow still runs.
- The [DXGI frame statistics](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/ns-dxgi-dxgi_frame_statistics) pass used DirectX 12 fullscreen with FIFO presentation. It paired [submitted IDs](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getlastpresentcount) with observed refresh counters, including the last outstanding presents. The displayed low uses the slowest 1% of consecutive timestamp differences only if every frame has a matching refresh and clock reference. A 1,650-frame run gives 1,649 within-run intervals. These operating-system statistics measure display cadence. Panel response time is outside their scope.
- Run the [trace checker](../scripts/check_trace.py) against the saved CSVs and their companion JSON reports to verify the arithmetic. By default it checks the arithmetic, even if a frame missed the budget. Add `--require-budget` to fail on any uncapped app interval or measured GPU time above 1,000 / 165 ms, or on a VSync-limited run. Use `--require-refresh` separately to require a matching DXGI observation for every submission with exactly one refresh between successive frames. To also require the measured display rate to round to 165 Hz, use `--require-hz 165` instead. The latter requires a complete sequence of matching refresh timestamps.

## Reproduce

Use the [build prerequisites](../README.md#build-from-source). From the project root, these commands work in PowerShell. On Linux and macOS use `./target/release/annex` and set the optional environment variables with your shell. Display counters require Windows DX12.

```powershell
$env:ANNEX_REVISION = (git rev-parse HEAD)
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
& $game --benchmark --spread --hour 20.6 --camera all --trace --warmup 250 --frames 2400 --report artifacts/night.json
python scripts/check_trace.py --require-budget artifacts/spread.json artifacts/compact.json artifacts/play.json artifacts/growth.json artifacts/growth-night.json artifacts/metropolis.json artifacts/night.json
```

For the display run, set the monitor to its 165 Hz mode and keep the fullscreen window visible throughout the measurement. Choose the backend for these commands in a fresh PowerShell session.

```powershell
$game = ".\target\release\annex.exe"
$env:WGPU_BACKEND = "dx12"
& $game --benchmark --present --vsync --camera all --fullscreen --spread --trace --warmup 550 --frames 1650 --report artifacts/display.json
& $game --benchmark --present --vsync --camera play --fullscreen --spread --trace --warmup 550 --frames 1650 --report artifacts/display-play.json
& $game --benchmark --present --vsync --camera growth --fullscreen --trace --warmup 550 --frames 1650 --report artifacts/display-growth.json
python scripts/check_trace.py --require-hz 165 artifacts/display.json artifacts/display-play.json artifacts/display-growth.json
```

Use `--camera gallery` to orbit the test grid yourself. Other close views include `houses`, `shops`, `works`, `farms`, `porch` and `avenue`. Use `--hour 21` to start at night. A static capture needs no desktop window, for example `cargo run --release --locked -- --stress --camera skyline --capture artifacts/skyline.png`.

The optional walkthrough uses a separate build feature. With FFmpeg on the path and a new output filename, run `cargo run --release --locked --features tour -- --record-tour artifacts/Annex.mp4 --size 1920x1080`. The clip combines in-game construction and camera cuts to named sample cities. It renders offline at a fixed timestep and is unsuitable for benchmarking.

## Platform coverage

The [cross-platform run](https://github.com/Jdiller-86/annex/actions/runs/52003509756) compiled, tested, packaged and replayed the simulation from each native bundle on Windows x64, Linux x64 and macOS arm64. The full pixel comparisons and performance measurements used native Windows. The original hosted Linux build required glibc 2.43. For compatibility with glibc 2.39, [the packaging workflow](../.github/workflows/build.yml) now pins the Linux build to Ubuntu 24.04. The downloaded Ubuntu archive also ran under Ubuntu 24.04.4 on WSL, using Mesa llvmpipe. It completed the 21-district simulation, rendered Twin banks and opened a desktop window. Both Windows saves loaded at the original populations of 33,596 and 39,099. These are functional checks and provide no Linux GPU performance measurements.

The X11 launch check uses Xvfb and `libxkbcommon-x11-0`. On an isolated X11 desktop, synthetic key and pointer events reached the packaged game's native input handler. A drag created streets, F5 wrote a save, and F9 opened the unsaved-changes prompt after a lighting change. After confirming the load, the test placed all three utilities, zoned housing and shops and resumed time. The next F5 save contained 52 road segments, 124 lots and 1,941 residents. The count depends on the time between inputs.

The macOS application has an ad hoc signature for testing. These development packages are not notarized or distributed through an app store.
