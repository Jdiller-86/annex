# Transit lines

Choose **Transit** to place bus stops or metro entrances on street frontage. Two unassigned stops of the same kind on a connected road network run automatically. That remains the starting service in existing cities. A bus stop reaches up to 270 m on foot and a metro entrance reaches 600 m.

## Find a bottleneck

A **Bus** or **Metro** warning opens the affected line and frames its route. A broken connection takes priority over a full vehicle. Otherwise Annex shows the line with the largest peak-hour queue. Paused services do not trigger warnings. Try the [Crossroads challenge](crossroads.md) to compare different departure intervals.

## Plan a line

1. Open **City → Transit lines** or press **T**. Choose **Traffic** to find a red corridor, then **Coverage** to check where people can walk to a stop. **City** restores the normal view.
2. Choose **+ Bus line** or **+ Metro line**. If there are too few connected stops, the button opens construction instead. You can also inspect an automatic stop and choose **Plan line**.
3. Select **B** or **M** markers in travel order. Buses follow the fastest connected streets, including partial blocks. Metro runs directly between entrances. Both modes need street access and a single connected road network. The return journey follows the same stops in reverse.
4. Give the line a name and colour. Choose a departure interval. Select a numbered stop to move it **Earlier** or **Later**, **Locate** it or **Drop** it. Check the launch charge and monthly cost, then choose **Create line**. Canceling a draft spends nothing.

Each city supports 32 lines of 2–32 distinct stops each. Lines can share stops. A stop reserved by any named line leaves the automatic pool, including while paused. Other districts can keep their automatic service.

## Choose service

| Departure interval | Departures per hour each way | Bus places each way | Metro places each way |
| --- | ---: | ---: | ---: |
| Paused | 0 | 0 | 0 |
| 20 minutes | 3 | 240 | 1,950 |
| 10 minutes | 6 | 480 | 3,900 |
| 5 minutes | 12 | 960 | 7,800 |

Launching or increasing service costs one month of the increase up front. The monthly operating cost covers both directions and depends on departures, one-way distance and stops. Each bus stop also costs $9 a month and each metro entrance costs $140, paid once even when shared. Hover over **Facilities & transit** in **Budget** to separate line costs from facility upkeep. Reducing or removing service remains possible in debt.

## Read the results

Click a line, a coloured route or a numbered stop. **Fit line** frames the route. **Show stop** closes in on the selected platform. **Coverage** draws its walking radius. The line counts nearby residents and jobs once each, even where walking areas overlap. **Peak riders** shows boardings across both directions. **Max load** measures the busiest section in one direction. The bar shows section loads, and each stop reports boardings and exits.

Connect housing to jobs at different stops. Short walks, direct routes and frequent departures attract commuters. Competing lines share demand and seats become available again when riders get off. People unable to board continue to use the roads. Buses also occupy road space, so adding empty buses to a congested street can make traffic worse. If a five-minute service fills up, try a parallel line or metro.

The model assigns trips in groups. It uses current occupancy, reachable workplaces and capacity on each section. It does not schedule individual passengers or transfers. The moving symbols on the map illustrate service along the actual path and pause with the city clock. Street-level coaches use the ambient traffic system and can carry the first matching line colour on a shared street.

## Change or restore service

Use **Edit line → Apply changes** to change the name, colour, level or stop order. **Remove → Remove line** keeps the buildings and lets eligible unassigned pairs resume automatic service. **Esc** backs out of a confirmation, draft or detail view. **Undo**, **Ctrl+Z** or **Cmd+Z** reverses the last committed change and its launch fee. The clock, growth and settled accounts keep their current values.

After a street edit, buses reroute when possible. A cut connection suspends riders and line costs until the streets reconnect. Select a cut line to see the missing links as red dashes. A red stop has lost its own street access. Demolishing a stop removes it from every line and closes lines left with fewer than two stops. Stop upkeep continues while a building remains in place.

Version 1 saves may contain `city.transit_lines`. The field is omitted when empty. Each order contains a name of 1–28 characters, a mode, a palette index, a service level and ordered indices into `city.sites`. Paths, demand and map symbols are rebuilt on load. Invalid orders fail validation before replacement of the live city. A disconnected line remains a valid, repairable order. Use a build with line support when resaving a city with named service.

## Reproduce the congestion check

The Twin Banks test starts with the paid, grown city on Basin seed 1764. It builds two metro entrances near E −316 N 477 and E −192 N 188 and compares automatic service with five-minute departures at the same occupancy. The offscreen test repeats the change through the planner and captures matching traffic views under `artifacts/transit`.

```sh
cargo test --release --locked -j 2 a_frequent_metro -- --test-threads 2 --nocapture
cargo test --release --locked -j 2 transit_map_offscreen -- --ignored --test-threads 1 --nocapture
```
