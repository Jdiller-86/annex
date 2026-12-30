# Annex 0.8.0-alpha.1 play and performance checks

[Play guide](households.md) · [Inspection and timed tasks](household-review.md) · [Previous city results](verification.md) · [Source used for this test](https://github.com/Jdiller-86/annex/tree/b57de14b31ced0eca1af6130c3db1c81608f671d)

## Scope

A clean Windows checkout built both editions from the lockfile. These results describe the extracted ZIPs at `b57de14`. The tagged desktop builds come from the merge commit. Their executable hashes and any reviewer decisions belong to those binaries.

The default build passed 579 Rust tests with 31 ignored. The separate city build passed 452 with 17 ignored. Both passed formatting and Clippy. Three workshop tests and 19 household review tests passed. Ignored tests include tools for generating and inspecting art.

The package test starts a city in **Annex City**, brings a copy into **City & Households**, saves a household and checks that the bytes in the original city file are unchanged. The city game must still open that city and decline the household save. The two editions use separate default folders. [Save details](save-format.md#household-saves)

## What a player can reach

The test drives the normal game controls offscreen using a dedicated save directory. It enters a home, changes residents, queues and cancels actions, edits a person, remodels the house, visits a neighbour and switches between the household and city. It checks what survives a reload, including the visitor, camera and in-progress activity.

One step starts from a known state. Clicking **Hunger** once should find food and give the selected resident an order. Opening the furniture catalogue, finding a sofa, placing it and applying the change is a sequence of steps. The input counts measure how far a control is from that starting state. Only first-time playtests measure how long it takes to discover it.

| Window | Rendered frames | Scenes | Control checks | One-input steps | Two-input steps |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1130 × 755 | 4,774 | 131 | 5,499 | 53 | 25 |
| 1920 × 1080 | 4,381 | 131 | 5,562 | 53 | 25 |
| 3840 × 2160 | 3,805 | 131 | 5,566 | 53 | 25 |

The replay measures rectangles and text at the actual UI scale. It checks named targets, overlap, clipping, isolation of each mode, 24-point minimum targets and 32-point targets for common live actions. In a separate six-person home, cancelling a first visit must return to the city. On re-entry the first playable frame must have every resident and every portrait. No game time may pass on the preparation screen.

## People, rooms and motion

The [recording summary](results/0.8/replay.json) covers 24 residents in 144 views. The mouth check looked for backdrop visible between the lips in 36 portraits and the three in-game editor views. It found zero gaps across 153,367 pixels. The room check found the window frame and an unobstructed view through the glass at all three sizes.

The motion run checked 18 activities in 56 views, with 6,048 pose samples at 32 Hz and 528 rendered frames for inspection. At least 88.2% of the head was visible in each tested view. See [the guide](households.md) for the front door, editor, wardrobe, furniture store, upstairs view, violin, gift exchange and painting.

The reflection check compares adjacent frames with simulation and weather held still. On an earlier build, steep wave slopes were being interpreted as character motion. That caused 108 of 90,312 river samples to jump by more than 24 colour levels in the worst frozen frame. The revised encoding puts character motion in a separate range. That count fell to one in both [Vulkan](results/0.8/water-vulkan.json) and [DirectX 12](results/0.8/water-dx12.json). With time running, a second of river motion changed the sampled colour by 16.46 levels on average. The checks also cover the pier, surf, storms and wakes.

## City continuity

- [Starting on an empty map](results/0.8/playtest.json), the game processed 105 map gestures across 4,114 rendered frames. The test checked 24 data views, a utility outage, recovery, cancelling an overwrite and resuming from disk. The final save had 40,768 residents and 1,132 buildings in month 38.
- In the [separate growth test](results/0.8/growth.txt), the two executables printed identical results at all 26 checkpoints. The town grew from 1,340 residents in one district to 356,434 residents, 105,704 jobs and 5,958 developed lots in 21 connected districts by month 116.
- Two [paired 4K views](results/0.8/city-pairs.json), a neighbourhood in daylight and a waterfront at dusk, were byte-identical between the editions. Each pair used the same camera, time and starting city.
- The [building gallery](results/0.8/gallery.json) tested 20 lots each for housing, retail, industry, farms and offices. Every group had 20 combinations of dimensions. It checked 25 detail boundaries and 23 changes in detail in both directions. Removing all 223 plot labels made no difference to the pixels in the three ordinary play views. The [camera test](results/0.8/steady.json) covers stationary views, the running clock, pans, orbits and zooms.
- In 3,166 frames the [council replay](results/0.8/council.json) covered milestones, advice, jobs, tax rates, service funding, debt, moving a school and restoring the city. The [district and region replay](results/0.8/expansion.json) checked district policies, trade, metro service, climate, photography and three restores across 1,304 frames.

## Frame times

These are **offscreen** Windows measurements on a Ryzen 9 9900X and Radeon RX 9070 XT at 2560 × 1440 with the game interface visible. Each frame includes waiting for the GPU. There is no monitor presentation or refresh measurement. A locked 165 FPS requires every frame to fit within 6.06 ms. **This run missed that target.**

The street, overview, play and switching runs started with 158,870 residents, 6,014 developed lots, 1,828 road segments and 186,705 trees. The developed area spanned 8.50 × 8.71 km. Street and overview run at normal speed. The play test opens the relief map, changes overlays and uses the budget while orbiting the city. Growth starts with a different city of 202,505 residents and 5,879 buildings, then runs the clock at top speed. It reached 316,573 residents during this test. The home, editor and shop cameras use a paused four-person house in a starter town. The separate switching run goes from the large city to two homes, runs household time and returns to the city.

Each result follows 420 warm-up frames. The 1% low converts the mean duration of the slowest 1% of frames to FPS. Draw calls are averages per frame. Select a view to read its report.

| Edition | API | View | FPS | 1% low | Draws | Worst ms | Over budget |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Both modes | Vulkan | [Street](results/0.8/full-street.json) | 257.2 | 175.3 | 83.8 | 7.46 | 2 / 3000 |
| Both modes | Vulkan | [Overview](results/0.8/full-overview.json) | 439.2 | 379.9 | 29.2 | 4.07 | 0 / 3000 |
| Both modes | Vulkan | [Home](results/0.8/full-home.json) | 428.5 | 401.6 | 147.0 | 2.65 | 0 / 3000 |
| Both modes | Vulkan | [Edit people](results/0.8/full-studio.json) | 381.4 | 328.4 | 173.5 | 3.38 | 0 / 3000 |
| Both modes | Vulkan | [Buy](results/0.8/full-shop.json) | 364.7 | 200.4 | 198.3 | 6.62 | 2 / 3000 |
| Both modes | Vulkan | [Switch modes](results/0.8/full-handoff.json) | 321.6 | 158.8 | 123.7 | 17.53 | 16 / 4800 |
| Both modes | Vulkan | [Play](results/0.8/full-play.json) | 238.7 | 138.1 | 50.1 | 10.07 | 73 / 3000 |
| Both modes | Vulkan | [Growth](results/0.8/full-growth.json) | 226.6 | 102.3 | 56.8 | 11.80 | 115 / 3000 |
| City only | Vulkan | [Street](results/0.8/city-street.json) | 356.3 | 228.9 | 83.3 | 5.32 | 0 / 3000 |
| City only | Vulkan | [Overview](results/0.8/city-overview.json) | 451.0 | 381.4 | 29.2 | 3.66 | 0 / 3000 |
| Both modes | DX12 | [Street](results/0.8/dx12-street.json) | 310.5 | 175.8 | 83.5 | 7.34 | 7 / 3000 |
| Both modes | DX12 | [Overview](results/0.8/dx12-overview.json) | 354.2 | 97.4 | 29.2 | 33.02 | 29 / 3000 |
| Both modes | DX12 | [Buy](results/0.8/dx12-shop.json) | 350.7 | 185.9 | 198.3 | 6.41 | 2 / 3000 |
| Both modes | DX12 | [Switch modes](results/0.8/dx12-handoff.json) | 327.5 | 188.5 | 123.6 | 17.55 | 5 / 4800 |

### What a switch feels like

The first visit has a short, cancellable preparation period. These times measure the wait until the first playable view, including that preparation. Both runs included ten changes of view. No playable frame was missing a resident or a portrait.

| API | First house | Second home | Resume | Revisit | Slowest page in Buy |
| --- | ---: | ---: | ---: | ---: | ---: |
| Vulkan | 506.9 ms | 521.0 ms | 11.1 ms | 11.2 ms | 81.6 ms |
| DX12 | 544.6 ms | 518.4 ms | 8.9 ms | 10.3 ms | 81.0 ms |

The Buy run opened 25 catalogue pages and measured how long the pictures took to become available. This is separate from the time to render a single frame.

These tests ran on a working desktop. The DirectX overview run coincided with a drop in available system commit to 1,756 MiB. Its 33 ms interval is included. On an earlier development build, DirectX 12 reported an out-of-memory error while creating a pipeline during a shop run. A repeat and this packaged test completed successfully. Running under severe memory pressure remains a risk.

### Repeat the checks

Run from the repository root with the packages extracted in the current directory. The examples use Windows PowerShell. Each recording writes to a separate directory. On other platforms, substitute the path to the expanded game.

```powershell
$game = ".\Annex-Windows-x64\Annex.exe"
$env:WGPU_BACKEND = 'vulkan'
New-Item -ItemType Directory -Force -Path artifacts/review08 | Out-Null
python scripts/review_households.py artifacts/review08/replay --record $game
& $game --benchmark --spread --camera street --size 2560x1440 --trace --warmup 420 --frames 3000 --report artifacts/review08/street.json --save-path artifacts/review08/test.annex | Out-Host
python scripts/check_trace.py artifacts/review08/street.json
```

Use `overview`, `growth` or `play` in place of `street`. Use 4,800 frames for `handoff`. For `home`, `studio` or `shop` replace `--spread` with `--town --household`. Change the report name for each run. Set `WGPU_BACKEND` to `dx12` for DirectX 12. For the city edition use `Annex-City-Windows-x64\Annex City.exe` and a city camera.

To recalculate published numbers, unpack the [frame traces](results/0.8/frame-traces.zip) beside the JSON reports. From the repository root run `python scripts/check_trace.py docs/results/0.8/full-street.json`. Add `--require-budget` to reject a run with even one application or GPU interval over budget. That stricter check fails on the published Vulkan street recording.

## What still needs people

**Independent review is open.** Automatic checks cannot certify how a face feels in motion or whether a new player will find the right command. The [review procedure](household-review.md) requires at least ten correct identifications in a blind twelve-expression test, at least four out of five in every art and navigation category, and no unresolved blockers. At least five different first-time players must complete eight timed tasks. At five testers, 36 of 40 attempts must succeed within the limit without help, with at least four successes on each task.

The review kit checks the executable and recordings by SHA-256. Missing answers, incomplete trials and a different executable prevent sign-off. The [practice mode](household-review.md#what-people-judge) resets the same starting situation for each player. No player scores were inferred from these replays.
