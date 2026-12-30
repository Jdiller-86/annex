# Annex 0.7.0-alpha.1 verification

For the two editions of Annex 0.8, see [household and city verification](household-verification.md). The results below describe the previous city release.

## Release candidate

The [tested game code](https://github.com/Jdiller-86/annex/tree/814c3df3731af56c4565d4b6959b438722124412) includes the [new building plans](designs.md), the skyline and the hillside entrances. [Inspect 11 native 4K views](rooftops.md). The following results supersede the measurements from earlier in development.

### A city from the first block

A new checkout built with the lockfile. The extracted Windows game grew the first district from 1,340 residents and 249 developed lots in month 1 to **356,434 residents, 105,704 jobs and 5,958 developed lots** in month 116. All 21 districts shared one connected road network. The school, debt, tax and supply checks below used smaller cities to make individual changes easy to see.

| Replay | DirectX 12 | Vulkan | What was checked |
| --- | --- | --- | --- |
| Build, zone, restore | [4,114 frames](results/0.7/rooftops/play-dx12.json) | [4,114 frames](results/0.7/rooftops/play-vulkan.json) | 105 map gestures, 24 views, utility outage, recovery, two save slots and continued play |
| Council | [3,157 frames](results/0.7/rooftops/council-dx12.json) | [3,166 frames](results/0.7/rooftops/council-vulkan.json) | One school alert for 48 homes. Moving a school cost $1,375 and exposed a loss of coverage for 371 residents. The advisor projected a balanced result that matched settlement. |
| Expansion | [1,304 frames](results/0.7/rooftops/expansion-dx12.json) | [1,304 frames](results/0.7/rooftops/expansion-vulkan.json) | District programmes, lines, trade, weather and three restores. A clean 3840 × 2160 photograph matched the native render with a data view open. |
| Water | [River, pier and coast](results/0.7/rooftops/water-dx12.json) | [River, pier and coast](results/0.7/rooftops/water-vulkan.json) | Movement across one second exceeded adjacent-frame changes in each view. Removing the pier disturbance visibly changed the water. Water level stays fixed. |

Both renderers agreed on the city checkpoints. The council waits for background work at several points. On 237 m of street the frontage previews offered 17 narrow lots, 14 mixed or eight wide. On newly developed streets the mean widths of the houses were 9.19 m and 14.70 m for narrow and wide zoning respectively.

**Persistence and long runs.** All 450 regular tests and 17 opt-in tests passed, including 50 years each for a town, a city and a metropolis. Three plan workshop tests passed and the workshop checked all 28 base designs. A separate local readback test opened and round-tripped 167 older files containing 236,236 lots, restored 17 distinct snapshots, advanced them 12 steps and validated the results. No change to [save version 1](save-format.md) was needed.

### From the skyline to a doorstep

- **Plot edges.** At every tested resolution, removing all 223 plot labels changed zero pixels across three normal gameplay views. That check isolates the zoning graphics. Real fences, footings, retaining walls and changes in land use can remain visible.
- **Slopes.** The [street connection test](../src/construction/kerb/tests.rs) checked 19,141 panels across River town, Alder Bend, Valley and Metropolis, including 1,495 across chunk boundaries, 4,425 angled connections and 6,242 treads. All fitted. The largest measured mismatch was 6.01 mm and the shallowest tread measured 307 mm front to back. Some vehicle ramps still reach a 45% grade on extreme terrain.
- **Variety and distance.** Each gallery contained 20 homes, 20 shops, 20 industrial lots, 20 farms and 20 offices. All five groups had 20 combinations of dimensions. The tests exercised 25 detail boundaries and 23 fades both ways. See DirectX 12 at [720p](results/0.7/rooftops/gallery-dx12-1280x720.json), [1080p](results/0.7/rooftops/gallery-dx12-1920x1080.json) and [4K](results/0.7/rooftops/gallery-dx12-3840x2160.json), and Vulkan at [1080p](results/0.7/rooftops/gallery-vulkan-1920x1080.json) and [1440p](results/0.7/rooftops/gallery-vulkan-2560x1440.json).
- **Stability.** At 14 camera positions, [DirectX 12](results/0.7/rooftops/steady-dx12.json) and [Vulkan](results/0.7/rooftops/steady-vulkan.json) each ran a 16-frame hold, 40 lighting steps, pans, orbits and zooms at 1280 × 720. At most 0.087% of pixels changed by more than 24 levels out of 255 during the hold or lighting test. For motion, [the test](../src/gallery/steady.rs) maps each pixel back to the previous frame and measures colour changes that the surrounding pixels cannot explain. The largest average residual was 0.888 on the ground estimate during the street zoom and 0.290 using surface depth during the meadow pan, rounded up. Both passed their limits of 0.9 and 0.5. Fine detail can still shimmer, particularly at street level.

### The populated map at 1440p

These runs used the extracted Windows x64 release package, Ryzen 9 9900X, Radeon RX 9070 XT, DirectX 12 and a 165 Hz display at 2560 × 1440 in borderless fullscreen. The HUD, simulation, foliage, shadows and picking stayed on. The Valley map began with **158,870 residents, 6,014 developed lots, 1,828 road segments and 186,705 trees**, spread over 8.50 × 8.71 km within the open 10.24 km square. Planning used Crossroads in autumn rain. Growth ran at 8×, starting with 202,505 residents and 5,879 buildings.

**Uncapped.** Each camera ran 600 warmup frames followed by 2,400 timed frames. All 28,800 application intervals and their GPU samples passed the 1,000/165 ms limit in this session. Woodland had the longest application interval at 5.898 ms and GPU time at 5.351 ms. The construction replay edited the city on 80 frames. The 1% low is 1,000 divided by the mean duration in milliseconds of the slowest 1% of frames. Draws include the HUD and are averaged over the route.

| Camera | Mean FPS | 1% low | Draws | Mean ms | Slowest ms | GPU max ms | Over 6.061 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Street level](results/0.7/rooftops/uncapped-street.json) | 444.9 | 372.9 | 89.0 | 2.247 | 2.826 | 2.488 | 0 |
| [Overview](results/0.7/rooftops/uncapped-overview.json) | 486.0 | 412.6 | 29.2 | 2.057 | 2.533 | 2.221 | 0 |
| [Orbit](results/0.7/rooftops/uncapped-orbit.json) | 297.9 | 248.1 | 52.1 | 3.356 | 4.159 | 3.919 | 0 |
| [Zoom](results/0.7/rooftops/uncapped-zoom.json) | 452.0 | 307.1 | 52.7 | 2.213 | 3.48 | 3.235 | 0 |
| [River](results/0.7/rooftops/uncapped-river.json) | 335.0 | 275.9 | 62.6 | 2.985 | 3.878 | 3.413 | 0 |
| [Construction](results/0.7/rooftops/uncapped-construction.json) | 567.2 | 215.7 | 56.2 | 1.763 | 5.803 | 1.833 | 0 |
| [Play](results/0.7/rooftops/uncapped-play.json) | 310.4 | 246.8 | 48.7 | 3.222 | 4.538 | 3.994 | 0 |
| [Neighbourhood](results/0.7/rooftops/uncapped-neighbourhood.json) | 504.2 | 359.0 | 76.0 | 1.983 | 3.273 | 2.77 | 0 |
| [Meadow](results/0.7/rooftops/uncapped-meadow.json) | 318.9 | 203.0 | 35.4 | 3.136 | 5.425 | 4.962 | 0 |
| [Woodland](results/0.7/rooftops/uncapped-woodland.json) | 345.5 | 190.0 | 26.2 | 2.895 | 5.898 | 5.351 | 0 |
| [Planning](results/0.7/rooftops/uncapped-planning.json) | 417.0 | 274.3 | 52.8 | 2.398 | 4.038 | 3.362 | 0 |
| [Growth](results/0.7/rooftops/uncapped-growth.json) | 287.3 | 214.5 | 54.9 | 3.481 | 5.622 | 4.053 | 0 |

**VSync.** Each window ran 825 warmup frames followed by 3,300 timed frames on the 165 Hz monitor. DXGI observed all 13,200 submitted frames and 13,196 intervals between consecutive frames. Every observed interval advanced by one refresh at about 164.95 Hz. The displayed 1% low was at least 164.90 FPS. During 8× growth, 47 GPU samples exceeded 6.061 ms, with a peak of 6.828 ms. The display remained on cadence through those spikes. The measured cadence applies to these runs on this system. Application time here includes the wait for refresh. Display statistics use the refresh IDs and timestamps reported by DXGI.

| Camera | Frames | Display Hz | Display 1% low | App 1% low | Single refresh intervals | Extra refreshes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Street level](results/0.7/rooftops/vsync-street.json) | 3300 | 164.949 | 164.931 | 152.376 | 3299 | 0 |
| [Overview](results/0.7/rooftops/vsync-overview.json) | 3300 | 164.949 | 164.911 | 153.507 | 3299 | 0 |
| [Neighbourhood](results/0.7/rooftops/vsync-neighbourhood.json) | 3300 | 164.95 | 164.927 | 154.556 | 3299 | 0 |
| [Growth](results/0.7/rooftops/vsync-growth.json) | 3300 | 164.949 | 164.903 | 148.254 | 3299 | 0 |

[Download the frame traces](results/0.7/rooftops/frame-traces.zip) to recheck the numbers. From a checkout, run the following in PowerShell.

```powershell
Expand-Archive docs/results/0.7/rooftops/frame-traces.zip -DestinationPath artifacts/traces
$uncapped = (Get-ChildItem artifacts/traces -Filter "uncapped-*.json").FullName
$vsync = (Get-ChildItem artifacts/traces -Filter "vsync-*.json").FullName
python scripts/check_trace.py --require-budget @uncapped
python scripts/check_trace.py --require-hz 165 @vsync
```

For new runs, use the [reproduction commands](#reproduce-on-windows). For the close neighbourhood, meadow and woodland routes, use the same `--spread` city as street and overview. A busy desktop, a different driver or a different city can change the result. See the earlier [GPU contention measurements](#when-the-gpu-is-shared).

---

## Earlier development measurements

The following records cover previous 0.7 builds, including intermediate camera, terrain, gameplay and frame pacing changes. They preserve the original test conditions and runs that missed budget.

### What changed in play

The native city replays used seed 1764 on the river basin. The [council guide](council.md) explains how to try the decisions on your own map. The linked reports give the observations, including the cases where an intervention left a problem unsolved.

- **Starting empty.** [The input replay](results/0.7/playtest.json) made 105 map gestures across 4,114 rendered frames, checked all 24 info modes and reached 40,768 residents, 16,807 jobs and 1,132 developed plots. It checked water colours during an outage and after Undo, dark and relit windows, successful saves and restores, and cancellation of an overwrite. [A separate simulation](results/0.7/headless.txt) grew from empty to 21 districts, 356,434 residents, 105,704 jobs and 5,958 developed plots by month 116. Its busiest road still ran at 525% of capacity.
- **Where people work.** The [council replay](results/0.7/council.json) branched a save and built a $960 link in one copy. Four months later the isolated city had 650 residents and 393 jobs. The connected one had 4,662 residents and 2,227 jobs. The new street ran at 395% of capacity. Widening reduced it to 116%. Building a second avenue split the load to 77% and 38%. The two upgrades cost $4,608.
- **Paying for services.** The same replay applied a plan for a $1,054 operating deficit. The advisor's three forecasts matched the actual monthly results of +$536, +$1,098 and +$1,109. The $35,000 grant was accounted for separately. The replay also checked a predicted power shortage and restored service to 258 plots for $15 a month. Moving a school cost $1,375, left 48 affected homes under one school marker and could be reversed.
- **Tax rates.** The [six-month comparison](results/0.7/taxes.json) checked the housing, shop and industry rates individually from 0% through 20% in four cities. At 9% residential tax, River town grew to 4,298 residents. At 20%, it reached 2,680. The rate with the highest housing receipts after six months was 17% in River town and 14% in Metropolis.
- **Housing.** A 237 m frontage produced 17 narrow, 14 mixed or 8 wide plots. In a separate growth check, occupied narrow homes averaged 9.2 m across and wide ones 14.7 m. [The gallery](results/0.7/gallery.json) covers 20 examples each of homes, shops, industry, farms and offices, 23 detail boundaries and 21 transitions in both directions. [See the neighbourhood](showcase/council/block.webp).
- **Policy and transport.** [The 1,286-frame expansion replay](results/0.7/expansion.json) exercised district styles, trade, lines, weather, historic charts, view pins and saves. More frequent departures on Market Line cost $2,050 up front, cleared a queue of 3,120 and reduced overloaded roads from 183 to 85. An $8,839 interchange instead increased the count to 219.
- **Long-term growth.** The [12-year Alder Bend replay](decade.md) finished with 107,160 residents and 65,152 jobs. Replaying 132 monthly settlements after loading produced the same results. The regular suite passed 387 tests. All 16 Windows opt-in tests also passed, including the [50-year run](results/0.7/soak.txt). A local compatibility check read 167 older cities with 236,236 plots and no load errors. The save format remains [version 1](save-format.md).

The [simulation timing test](results/0.7/simulation.json) took 480 measurements for each city. Each measurement includes a ten-tick cycle with one growth and traffic update. In the city with 14 named transit lines and 369,078 residents the mean was 0.485 ms and the 95th percentile was 0.524 ms. This isolates the simulation. Rebuilding geometry, uploading it and drawing the city add time to a live frame.

### Earlier image stability and moving water

The [stability check](results/0.7/steady.json) holds six cameras over the town, road plan, towers, skyline, street and river at 1280 × 720. It measures the range of each colour channel across 16 static frames and the largest one-frame change over 40 lighting steps. The worst view was street level. With a fixed clock, 0.104% of pixels varied by more than 24 of 255 levels. With moving sunlight, 0.257% exceeded the same threshold. Pan, orbit and zoom checks follow the projected ground and test for both sudden changes and loss of detail. All six views passed on [DirectX 12](results/0.7/dx12-steady.json) and Vulkan.

The [water check](results/0.7/water.json) samples water separately from the banks and passing vehicles. Of 90,312 samples on the river, 0.0011% crossed the 24-level threshold with time frozen, 0.0022% in one animation frame and 23.92% over one second. The test also isolates the pier wake and the change from calm to storm conditions. The water surface responds to the channel, wind, weather, banks and bridge piers. Its mean water level remains fixed. There is no flood simulation. DirectX 12 also passed the [water](results/0.7/dx12-water.json), [gallery](results/0.7/dx12-gallery.json), [council](results/0.7/dx12-council.json), [expansion](results/0.7/dx12-expansion.json) and [playthrough](results/0.7/dx12-playtest.json) checks. DirectX 12 and Vulkan agreed on all council checkpoints, housing sizes, labour outcomes, financial decisions, save data and school coverage. The council replay took 3,151 frames on DirectX 12 and 3,166 on Vulkan because some views wait for background work.

### Earlier performance testing

Tested on Windows 11 with a Ryzen 9 9900X, a Radeon RX 9070 XT and a 2560 × 1440 monitor set to 165 Hz. The [Windows package source](https://github.com/Jdiller-86/annex/tree/c63acf9815826ac6040a0e53bd7c958dab495609) came from a clean checkout of the feature branch. The extracted executable chose DirectX 12 automatically. The HUD, foliage, picking, shadows and simulation stayed on.

The standard Valley test began with **158,870 residents, 6,014 developed lots, 1,828 road segments and 160,387 trees**. The settlements span 8.50 × 8.71 km of the open 10.24 km square. **Planning** uses Crossroads in autumn rain with 153,373 residents, 4,544 buildings and live district and transit edits. **Growth** starts at 202,505 residents and 5,879 buildings and runs at 8×.

### Uncapped package, borderless fullscreen

Each row links to the full report from 3,600 measured frames after 330 warm-up frames. FPS is the inverse of the average interval. The 1% low uses the average of the slowest 36 intervals. Draws include the interface. GPU time is the mean from device timestamps. The app interval includes input, simulation, graphics, presentation and waits for the next surface image.

| View | FPS | 1% low | Draws | GPU ms | Worst app ms | Over 6.061 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Street](results/0.7/build-street.json) | 382.3 | 310.6 | 49.5 | 2.47 | 3.57 | 0 |
| [Overview](results/0.7/build-overview.json) | 487.1 | 370.1 | 16.1 | 1.92 | 2.95 | 0 |
| [Orbit](results/0.7/build-orbit.json) | 257.0 | 216.0 | 28.1 | 3.72 | 5.08 | 0 |
| [Zoom](results/0.7/build-zoom.json) | 409.2 | 270.5 | 28.0 | 2.28 | 4.11 | 0 |
| [River](results/0.7/build-river.json) | 304.0 | 227.3 | 39.4 | 3.14 | 11.35 | 4 |
| [Construction](results/0.7/build-construction.json) | 333.6 | 78.3 | 33.4 | 2.37 | 13.33 | 380 |
| [Play](results/0.7/build-play.json) | 196.8 | 70.6 | 25.4 | 4.23 | 15.16 | 814 |
| [Planning](results/0.7/build-planning.json) | 350.6 | 100.5 | 28.3 | 2.57 | 10.65 | 164 |
| [Growth](results/0.7/build-growth.json) | 244.9 | 105.8 | 29.8 | 3.88 | 16.02 | 39 |

**30,999 of 32,400** application intervals met the budget of 1,000 / 165 ms. 757 GPU intervals exceeded the same budget. In active play the 1% low dipped to 70.6 FPS. The 8× run reached 319,160 residents and 5,949 buildings.

### What reached the display with VSync

Out of 26,400 submitted frames, DXGI observed 26,400. DXGI recorded 26,387 consecutive one-refresh intervals and 4 extra refreshes across the runs.

| View | Frames | Display Hz | Display 1% low | App 1% low | Verified intervals | Extra refreshes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Street](results/0.7/monitor-street.json) | 6,600 | 163.46 | 121.30 | 115.12 | 6,598 / 6,599 | 1 |
| [Overview](results/0.7/monitor-overview.json) | 6,600 | 164.74 | 157.04 | 140.57 | 6,599 / 6,599 | 0 |
| [Orbit](results/0.7/monitor-orbit.json) | 1,650 | 164.95 | 164.93 | 151.40 | 1,649 / 1,649 | 0 |
| [Zoom](results/0.7/monitor-zoom.json) | 1,650 | 164.95 | 164.93 | 151.62 | 1,649 / 1,649 | 0 |
| [Play](results/0.7/monitor-play.json) | 1,650 | 164.95 | 164.92 | 150.74 | 1,649 / 1,649 | 0 |
| [Construction](results/0.7/monitor-construction.json) | 1,650 | 164.95 | 155.72 | 145.28 | 1,648 / 1,649 | 1 |
| [Planning](results/0.7/monitor-planning.json) | 1,650 | 164.95 | 164.92 | 151.15 | 1,649 / 1,649 | 0 |
| [River](results/0.7/monitor-river.json) | 1,650 | 164.95 | 164.91 | 148.21 | 1,649 / 1,649 | 0 |
| [Growth](results/0.7/monitor-growth.json) | 3,300 | 164.67 | 132.59 | 124.15 | 3,297 / 3,299 | 2 |

Street and overview ran for 6,600 frames after a 1,650-frame warm-up. Growth ran for 3,300 frames after 825. Other rows used 1,650 frames after 825. Display Hz and its 1% low use the monitor's presentation timestamps. The app column includes waits for the window system. The CPU can supply frames at uneven intervals while the monitor presents one per refresh. The panel's measured period was about 6.063 ms, slightly longer than the nominal 6.061 ms budget. These finite tests describe this hardware, driver and desktop session.

### Checking the slow runs again

In the first play run, slow frames occurred in bursts. For example, frames 1,600–1,799 averaged 8.05 ms including 6.78 ms waiting for a window image. GPU work averaged 5.73 ms in the same interval. Those durations can overlap. Simulation updates averaged under 0.01 ms and encoding the frame took 0.37 ms. In the first synchronized construction run the GPU never took longer than 3.57 ms, even though one refresh was missed.

The longest planning interval on repeat was 51.30 ms, of which 50.46 ms was waiting for the next window image. Waiting does not explain every miss. Releasing a zoning drag in the repeat took 9.79 ms including 4.62 ms of input and simulation time, with just 0.02 ms spent acquiring the window image.

These repeats cover uncapped routes with an overrun, and synchronized routes where the display missed a refresh or recorded a 1% low below 164.5 FPS. They used the same executable, route, settings, warm-up and sample size. The tables above retain all the first runs.

| View | FPS | 1% low | Draws | GPU ms | Worst app ms | Over 6.061 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [River](results/0.7/checkoff-river.json) | 300.3 | 141.7 | 39.4 | 3.15 | 10.88 | 27 |
| [Construction](results/0.7/checkoff-construction.json) | 456.3 | 189.9 | 33.4 | 2.03 | 9.79 | 6 |
| [Play](results/0.7/checkoff-play.json) | 272.5 | 216.6 | 25.7 | 3.51 | 4.93 | 0 |
| [Planning](results/0.7/checkoff-planning.json) | 370.7 | 108.6 | 28.6 | 2.44 | 51.30 | 45 |
| [Growth](results/0.7/checkoff-growth.json) | 249.2 | 197.0 | 29.8 | 3.85 | 5.96 | 0 |

| View | Frames | Display Hz | Display 1% low | App 1% low | Verified intervals | Extra refreshes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Street](results/0.7/checkon-street.json) | 6,600 | 164.95 | 164.93 | 152.65 | 6,599 / 6,599 | 0 |
| [Overview](results/0.7/checkon-overview.json) | 6,600 | 164.94 | 164.47 | 151.14 | 6,599 / 6,599 | 0 |
| [Construction](results/0.7/checkon-construction.json) | 1,650 | 164.95 | 164.93 | 153.49 | 1,649 / 1,649 | 0 |
| [Growth](results/0.7/checkon-growth.json) | 3,300 | 164.72 | 146.54 | 134.42 | 3,299 / 3,299 | 0 |

On repeat, 17,922 of 18,000 uncapped application intervals met the budget. 7 GPU intervals exceeded it. DXGI observed 18,150 frames with no extra refreshes. Refresh intervals can still vary, as the 146.54 FPS display low for accelerated growth shows. Use borderless fullscreen for the most consistent presentation. This desktop can exceed 165 FPS in each scene, but these results do not demonstrate a permanent 165 FPS lock.

### When the GPU is shared

The first pass and the repeats did not record other processes' GPU time. To check what might be changing between runs, I measured 3D engine utilisation separately using Windows performance counters alongside two longer 8× growth runs. The counters sample the whole desktop about twice a second from launch, including start-up and the warm-up. They report Annex and the sum of all other 3D use, across devices and engines. They cannot identify the cause of a particular slow frame.

The [9,900-frame run](results/0.7/probe-growth.json) averaged 135.35 FPS with a 52.49 FPS application 1% low. DXGI observed 9,897 frames and 105 extra refreshes. Three missing observations prevent calculating a complete displayed 1% low. Other applications [often used about half the 3D engine](results/0.7/probe-growth-gpu.csv). By the end of the run their use was down to about 1.5%. Annex averaged 164.94 FPS over the final 825 frames and finished with 356,229 residents.

On the [identical repeat](results/0.7/probe2-growth.json), the monitor showed all 9,900 frames on consecutive refreshes at **164.93 Hz**, with a displayed 1% low of **162.89 FPS**. The city finished with 350,457 residents. Median [3D usage by other processes](results/0.7/probe2-growth-gpu.csv) was 1.50%, compared with 51.56% in the first test. These medians use the samples with Annex active from 14 seconds after launch, after the 1,650-frame warm-up. Both routes start at 202,505 residents. The slower test runs longer, so the simulation advances further.

A separate [7,200-frame planning check](results/0.7/probe-planning.json) used the same counters with [light background use](results/0.7/probe-planning-gpu.csv). It averaged 393.66 FPS with a 223.04 FPS 1% low. Thirteen app intervals exceeded 6.061 ms. Even with the GPU mostly to itself, Annex can still encounter short stalls.

### How much should the window queue?

The [earlier build](https://github.com/Jdiller-86/annex/tree/014f4fbc8280c2a76351ddee9db9892a5ca8e576) queued two frames. Uncapped, one of its 32,400 intervals exceeded 6.061 ms. During accelerated growth a simulation update took 3.37 ms within a 6.24 ms frame. A repeat covering another 7,200 frames stayed inside the budget. With VSync on, the first nine runs included one skipped refresh during play and seven on the river. Over longer 6,600-frame repeats, play had none and the river missed one at a different point.

Reserving one more frame kept both shorter repeats in sync, at a cost of one more queued input frame. On the two-minute river pass, DXGI still counted two extra refreshes. The two-frame queue missed five on its own long pass. An experiment submitting the scene before acquiring a window image missed twelve. These trials took place at different times on a live desktop.

Annex keeps the shorter queue. A shader change projects each reflection ray once and stops at the end of the fade. The river's average GPU time fell from 3.21 ms to 3.12 ms in the uncapped test. The 6,600-frame and 19,800-frame VSync trials both held at 164.95 Hz. On large redevelopment ticks Annex now avoids an extra upload during a slow pan just before the buildings change. One 7,200-frame accelerated-growth trial slowed to 145.41 FPS with long waits for the window and GPU. An identical repeat averaged 246.86 FPS, with every interval inside the budget. The 3,300-frame VSync trial showed each frame on the next refresh.

See the [comparison reports](results/0.7/comparison.json). The earlier package used `release-` and `panel-`. Longer repeats start with `confirm`. The queue and submission experiments use `latency3full-`, `sustained` and `overlap-`. The shader and growth experiments use `ray` and `drift`. The experiments have descriptive revision labels. The packaged builds identify their Git revision.

### Earlier package and first-run display

The [preceding package](https://github.com/Jdiller-86/annex/tree/119eed24ee11f9fb504959d326d71a5bdd25874e) ran all nine routes uncapped. It met the application budget on 32,398 of 32,400 frames. One street frame took 6.64 ms, including a 5.33 ms wait for a surface image. One 8× growth frame took 6.49 ms, including 3.45 ms in the simulation. With VSync, zoom missed a single refresh over 1,650 frames. The first repeat and longer repeat covered another 4,950 frames without missing a refresh. The other eight routes presented on consecutive refreshes.

The [earlier measurements](results/0.7/comparison.json) also show a second performance issue. In a 1600 × 900 window with VSync, street averaged 135.8 FPS, overview 126.2 and play 140.4. Repeating play averaged 143.2 FPS. DXGI could only account for part of the windowed sequence. At 2560 × 1440, uncapped windowed street reached 379.8 FPS and overview 488.3.

This is why a new Windows install uses **borderless fullscreen**. A saved preference takes priority. On the test desktop, the native title test rendered 32 frames at each step and verified 2560 × 1440 fullscreen, 1600 × 900 windowed and 2560 × 1440 fullscreen again through the F11 handler. The renderer, window and settings agreed on each change. F11 saves the player's choice. An explicit `--size` requests a window for that session unless accompanied by `--fullscreen`.

### Windows backend choice

Before the default changed, [one build](https://github.com/Jdiller-86/annex/tree/b4cacd3258987ff7471a318b1b63f4555da7cd2b) was run with each backend forced. The [comparison reports](results/0.7/comparison.json) include the slow windowed runs. Each cell uses 3,600 frames with VSync off. In the slow portions of the Vulkan street trace the renderer waited longer for a surface image than it spent on the GPU. That result varied with the state of the desktop. It motivated preferring DirectX 12 for the game window when wgpu finds a matching device. Other systems and driver combinations can behave differently.

| API and window | Street FPS | Street 1% low | Street misses | Overview FPS | Overview 1% low | Overview misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Vulkan window | 139.2 | 73.3 | 2,100 | 151.7 | 75.6 | 1,946 |
| Vulkan fullscreen | 355.6 | 146.9 | 7 | 449.6 | 221.5 | 0 |
| DirectX 12 fullscreen | 380.7 | 304.0 | 0 | 485.0 | 377.4 | 0 |

## Reproduce on Windows

Use stable Rust, MSVC, a current graphics driver and Python. FFmpeg is needed only to encode video. Use a new evidence directory for each run. Some verification commands create saves in that directory. The Windows opt-in suite opens a real title window and toggles fullscreen with an isolated preference file. The [recording instructions](showcase/README.md#record-a-short-clip) include a short scenic clip and a longer recorded playthrough.

```powershell
$env:ANNEX_REVISION = git rev-parse HEAD
cargo fmt --all -- --check
cargo clippy --release --locked --all-targets --all-features -- -D warnings
cargo test --locked --release --all-features
cargo test --locked --release --all-features -- --ignored --test-threads=1 --nocapture
cargo build --release --locked
$game = "target/release/annex.exe"
& $game --playtest
& $game --verify-play --evidence artifacts/check/play
& $game --verify-expansion --evidence artifacts/check/expansion
& $game --verify-council --evidence artifacts/check/council
& $game --verify-gallery --size 1920x1080 --evidence artifacts/check/gallery
& $game --verify-steady --evidence artifacts/check/steady
& $game --verify-water --evidence artifacts/check/water
cargo run --release --locked --features tour -- --verify-water --clip --evidence artifacts/check/clip
python scripts/package.py
```

Run the performance checks separately on an idle desktop. Each report records the actual driver, API, display size and population. The normal Windows window selects DirectX 12 on the test card. To reproduce the Vulkan comparison, set `$env:WGPU_BACKEND = "vulkan"` in a separate shell. Use `--fullscreen` for the borderless measurements. Run `street`, `overview`, `orbit`, `zoom`, `river`, `construction`, `play` and `growth` as separate cameras. For the rainy planning run, substitute `--crossroads --season autumn --weather rain --camera planning` for `--spread --camera street`.

```powershell
$env:ANNEX_BENCH_CPU = (Get-CimInstance Win32_Processor).Name.Trim()
$game = "target/release/annex.exe"
$base = @("--benchmark", "--present", "--size", "2560x1440", "--trace")
& $game @base --spread --camera street --fullscreen --uncapped --warmup 600 --frames 2400 --report artifacts/street.json
& $game @base --spread --camera overview --fullscreen --uncapped --warmup 600 --frames 2400 --report artifacts/overview.json
python scripts/check_trace.py artifacts/street.json artifacts/overview.json --require-budget
& $game @base --spread --camera street --fullscreen --vsync --warmup 825 --frames 3300 --report artifacts/display.json
python scripts/check_trace.py artifacts/display.json --require-hz 165
```

Three shorter orbits put more pressure on close-range scenery. Run `--town --camera neighbourhood` to circle the houses, `--camera meadow` for the grassy bank and `--camera woodland` for the rocky hillside. These use the default seed. For each run the camera pauses at 70 m for the first tenth of the sample, then rotates once while moving between about 32 and 154 m. Both pitch and focal length change. To put a larger city under the same orbit, replace `--town` with `--stress` or `--spread`.

The trace checker recomputes the summaries from the accompanying CSV files. `--require-budget` checks each uncapped **application interval** and the measured GPU intervals. `--require-hz 165` checks **display observations** and requires a DirectX 12 window with working DXGI frame statistics on a 165 Hz monitor. Use a different report name for every route so the CSV files stay paired with their summary.

Earlier results are available for [0.6](verification-0.6.md), [0.2](verification-0.2.md) and [0.1](verification-0.1.md).

## Where the game goes next

[Household play](households.md) is the next major feature to explore. First test whether an evening at home and a week in a flat are compelling, if player choices survive time away, and how the camera and assets hold up on a populated map. The following city projects can come later.

1. **Compare a road project with transit.** Estimate queued riders, commuting time and the combined operating cost before approving a widening, parallel route or added departures. Use the two outcomes in Crossroads as a test case.
2. **Plan a school district.** Compare moving an existing school, expanding it and opening another campus. Show which streets would gain seats as a neighbourhood grows, with a grant and upkeep estimate.
3. **Plan for high water.** Add catchment storage, drainage and changing shoreline levels, starting with one river bend. Show how keeping a floodplain open competes with selling waterfront land.
