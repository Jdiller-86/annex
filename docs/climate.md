# Weather

Press **K** to open Weather, or choose **City → Weather**. The top card shows the city date, prevailing conditions and estimated air temperature. The dot on the ruler follows the date, even when you pin the view to a different season. The three columns at the bottom forecast the next three months using your current settings.

- Choose a season to keep its landscape and sunlight. Choose **Follow calendar** to restore the annual cycle.
- Choose **Clear**, **Cloudy**, **Fog**, **Rain**, **Storm** or **Snow** to hold that weather. Choose **Follow forecast** to resume the local sequence. A pinned season still affects the odds of each weather type.
- Use **Tab** and **Shift+Tab** to move between choices, then **Enter** to select one. Press **K** to close the panel. **N** switches between day and night.
- Info views use clear lighting to preserve their legends. **Hide info view** in Weather returns to the normal scene with the current weather.

These controls affect the view only. Seasons and storms leave city growth, traffic, budgets and public services alone.

## Time and saves

An empty city begins on 1 July, Year 1 under clear skies. The ruler advances one calendar month per budget month, or 100 simulation ticks. It accounts for month lengths and leap years. The local time of day keeps its own existing pace. Sample cities open at the date they reached during construction.

The map seed and month determine the prevailing weather. The weather moves through a front near each month boundary. Changes in foliage take longer. Wet pavement lingers after rain, and snow builds up or thaws gradually. Pausing holds the date and forecast. Wind, water and falling precipitation keep moving. Manual choices still fade in over 1.8 seconds, with ground conditions settling over three seconds.

Automatic settings add no data to a v1 save. For explicit choices, the optional `climate` object contains only the pins, such as `{"season":"autumn","weather":"rain"}`. Loading restores those choices or derives the forecast from the saved city clock. A save made mid-transition restores the target view. Starting a new city returns to automatic settings.

## Reproducible views

| Option | Values |
| --- | --- |
| `--season` | `auto`, `spring`, `summer`, `autumn` (also `fall`), `winter` |
| `--weather` | `auto`, `clear`, `cloudy`, `fog`, `rain`, `storm`, `snow` |
| `--panel climate` | Open Weather at launch. Omit `--clean` to show the HUD. |

Normal play follows both cycles unless a save or a command-line option pins one. Captures, benchmarks, gallery verification, play verification and tour recording start in clear summer conditions by default. This also applies to a capture or benchmark loaded from a save. Set both options to `auto` to sample the calendar and local forecast. For comparisons, pin both options and keep the same map, date, camera, hour and resolution. Benchmark reports include the starting tick and climate pins. Omitted axes follow the simulation clock, so their timing depends on the elapsed time of the run.

Run the following commands with a release build of Annex.

```text
annex --stress --panel climate --season auto --weather auto
annex --stress --camera river --hour 15.75 --season autumn --weather clear --size 1920x1080 --clean --capture artifacts/climate/autumn.png
annex --stress --camera river --hour 13 --season winter --weather snow --size 1920x1080 --clean --capture artifacts/climate/winter.png
annex --stress --camera street --hour 22 --season winter --weather rain --size 1920x1080 --clean --capture artifacts/climate/rain.png
annex --benchmark --stress --camera street --hour 22 --season winter --weather storm --size 2560x1440 --warmup 150 --frames 550 --report artifacts/climate/storm.json
```

## Rendering and checks

The sky, regional cloud shadows, haze, foliage, snowpack, road film and waterways share a single climate sample. Wet asphalt uses the existing water reflection pass. Reflections can only include scenery visible to the camera and fade toward material lighting at the screen edge. River ice forms in the shallows, leaving the channel open. Storms use darker clouds, gusts and heavier rain without sudden flashes.

Nearby drops and flakes use one depth-tested instanced draw, including mixed precipitation during a transition. The GPU derives their world positions from time and the seed. They fade out by a camera focus distance of 1,020 m. At planning scale, the lighting and surfaces still show the season and weather.

```text
cargo test --release --locked -j 2 climate -- --test-threads 2
cargo test --release --locked -j 2 climate::offscreen -- --ignored --test-threads 2
```

The second command requires a graphics adapter. It writes the rendered frames under `artifacts/climate/regression` and checks night visibility, the start of a transition, moving flakes, mixed precipitation, traffic map consistency and the overhead view. It then follows twelve months of live play, checking the city against a second simulation each month.
