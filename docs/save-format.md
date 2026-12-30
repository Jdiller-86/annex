# Saving and recovering a city

Press **Esc** and choose **Save city** or **Load city** to use one of three slots. Press **F5** to save or **F9** to load the selected slot.

Annex also saves a changed city every five minutes of play to its own file, `autosave.annex`. It never writes to your slots. The load menu lists it as **Autosave**. Open it, then press **F5** to keep it in a slot. Change the interval or turn it off under **Settings**. If a load or a new city would replace unsaved changes, Annex pauses for confirmation. **Cancel** keeps the city. Choose a different slot to save it first. The game also pauses while you preview landforms, seeds and sample cities.

The slot selector chooses the target for both commands. Canceling a load leaves that target selected. If you try to replace a different save, Annex shows its population, month and seed before writing. This also applies after loading a backup, opening a fresh game, or changing a save outside the game. **Cancel** or **Esc** leaves both files alone. Select the intended slot and press **F5** again. Once you load or save the main file, you can keep quicksaving to that slot without a prompt while it remains unchanged on disk.

Closing the window or choosing **Menu → Quit** pauses a changed city. Changes to the saved view, clock or speed also count. Pick the destination slot and choose **Save and quit**, **Keep playing** or **Quit without saving**. Esc returns to play. A failed save keeps the city open so you can try another slot.

## Recover a previous city

When you replace a save, Annex copies the original file byte for byte to `.bak` in the same folder. Each slot keeps up to one backup. Saving an unchanged city and view leaves both files alone.

1. Save any work you want to keep in a different slot.
2. Select the affected slot and press **Shift+F9**. This loads its backup into the game, even if the main file is missing or damaged. Neither file changes.
3. Check the city, choose a free slot and press **F5**. If you need to keep all three slots, make independent copies of the files first.

If a second game is saving to the same slot, or the file changes during a save, Annex can stop the write. Keep the current city open and use a different slot. Check the contents of both cities before replacing either one.

Annex refuses to replace damaged, unsupported or read-only files and symbolic links. If you use `--load` and the game exits because a save cannot be read, start again without `--load`. Keep the same `--save-path` if you used one.

## Pinned views

The three camera positions in **City** belong to that city. Press F6, F7 or F8 to pin a free position or return to an occupied one. Hold Shift to overwrite a pin or Ctrl/Cmd to remove it. F5 saves the set. Seasonal changes, moving traffic and construction stay current when you return to a pin. Wind, waves and precipitation continue while the simulation is paused.

## Household saves

**Annex City** uses the city folder listed below. **City & Households** puts its slots, backup files, settings and autosave under a separate `Households` subfolder. Both editions accept a plain city. In the expanded edition, choose **Load game → Open a copy** to bring an existing City save into the new folder. Saving that copy leaves the original in place. Changes in one copy do not sync to the other.

Once you play a household, the save includes a `households` record. Use the expanded edition to continue, even when you last saved from the map. The current City edition rejects that file before installation. Keep earlier copies away from older readers that predate this check. Overriding `--save-path` bypasses the default directory choice. Use separate paths when running two editions.

A household has a stable address (lot seed, map position and unit), a roster of residents, a floor plan and possessions. The city keeps the population total. Played residents reserve part of existing occupancy. The simulation protects a reserved home when a street or zoning change would displace its residents. Move the household through **Homes** before replacing that building.

The optional register uses its own format number inside a version 1 city save. It records the shared calendar, the pace chosen at city hall and the last family played. Schedules, relationships, memories, income, work, activity queues, visits, unfinished actions, custom looks, furnishings, changes to the structure and the condition of objects survive loading. Navigation, lighting, the visitor index and rendered models are rebuilt. Active edits must be applied or discarded first.

Each home can remember the selected resident, floor, cutaway, exterior view, interior framing and follow camera. The city view is stored separately while playing a family. Returning to a different person or moving house takes precedence over a previous camera. Saves without view information use the standard framing. The game never restores a menu, held pointer or unfinished placement from a bookmark.

## Save locations

| Platform | Default first slot |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Annex\city-1.annex` |
| macOS | `~/Library/Application Support/Annex/city-1.annex` |
| Linux | `$XDG_DATA_HOME/Annex/city-1.annex` or `~/.local/share/Annex/city-1.annex` |

Slots 2 and 3 use `city-2.annex` and `city-3.annex`. The automatic save is `autosave.annex` and preferences are in `settings.json`, both in the same folder. The first slot's backup is `city-1.annex.bak`. If the platform's data and home paths are unavailable, Annex uses the `Annex` folder in the working directory.

With `--save-path PATH`, the first slot uses that exact path. For example, `--save-path Harbor.annex` puts `Harbor.2.annex` and `Harbor.3.annex` alongside it. The automatic save becomes `Harbor.auto.annex`. Add `--load` to open the first slot immediately. Keep an independent copy before transferring saves between devices.

## Version 1

Each .annex file contains UTF-8 JSON with numeric `version` set to 1. The `city` object contains the region seed, roads and node indices, lots with density, stage, age, wealth and occupancy, facility parcels, cash, the original three base tax rates and the integer tick count. Positions are in metres in the east and south axes around map centre. An optional `terrain` field records Sound, Highlands or Delta. Its absence always selects the original Basin generator. Basin saves retain their original JSON fields. Use a build with landform support to open the additional map types. An optional `views` array contains three validated camera poses for F6–F8. Empty slots are null. An absent array means all slots are empty, and the writer omits it in that case. The remaining fields are `camera`, `hour`, `speed`, `tick_fraction` (remaining simulation seconds), `overlay` and `grid`. Floating point numbers round-trip through serde_json. Undo history, shadows, foliage, meshes, derived service fields, economic totals and traffic routes are transient.

Each file is limited to 96 MiB. Loading validates the version, graph, geometry, lot attributes, budget and timing fields before touching the running city. Annex writes and syncs the new save in the destination folder before updating the backup. For an existing slot it takes a temporary lock and checks the exact bytes again before replacing each file by rename. If the final rename fails, Annex keeps the main file and tries to restore the earlier backup. For a new file it uses a hard link when the file system supports one, with a checked rename as a fallback.

The optional `city.districts` record is omitted when no plan exists. Its 320 × 320 row-major cell grid contains 0 for unassigned land and 1–16 for stable area slots. Each occupied slot stores a name, local policies and an optional architecture style. Missing styles use the seeded automatic selection. The loader checks grid length, slot references and unique names. Statistics and label positions are derived at load time. The district brush, colour overlay and undo history are temporary.

A career stores `city.progress` with the rank reached (`level`, 0 to 8) and `bailed_out` once the council has helped. Sandboxes, samples and older saves omit it, which leaves every tool open. The slower 1× clock applies to all cities.

An optional `city.council` record holds the office tax rate, a four-by-three table of wealth adjustments, eight departmental funding percentages, adopted policies and loans with their remaining payments. A city without this record uses a default council, with 100% funding and no debt or policies. Each lot's optional `skill` is an integer from 0 through 100 and defaults to 0. Neither the default council nor a zero skill requires a new field on disk.

Lot widths are recorded in existing parcel geometry. The Mixed, Narrow and Wide choices are placement preferences. Existing streets are never repartitioned on load. For a wide parcel that now renders multiple small homes, the capacity check allows the former single building's capacity as well. Rebuilding the meshes can change the appearance of an older city. Moving a facility updates its address and keeps its index, including any transit line references.

Work catchments, council proposals, route traces and pending milestone cards are transient. Career rank and grant money are saved. A load does not pay the same grant twice. Opening a city using offices or new facilities in a build that predates them may fail because older readers do not recognise those entries.

When a market is open or suspended, `city.trade` stores agreements for north, east, south and west. A missing array means all four agreements are closed. The game derives shipments and fees from the current roads, occupied plots and imported utility demand.

An ordinary road omits `junction`. Each link of a [highway interchange](interchanges.md) includes a group anchor and a role. The loader validates the full group and its geometric layout. At a grade-separated crossing the two decks have separate nodes. Use a current build to edit these structures.

The optional `city.months` array holds up to 24 consecutive closed months, oldest first. Each records residents, jobs, revenue, operating costs, overloaded roads, peak riders on named lines, tax rates and demand. The last entry is the month immediately before the current one. Old cities start recording at their next settlement. Changing a project with Undo leaves the financial record intact.

An optional `city.transit_lines` array stores the name, colour, mode, frequency and ordered stop indices for each line. Older slots use automatic service. Demolishing a facility remaps the remaining indices before writing. A road closure can interrupt a valid line. Its stops and service settings persist for repairs.

An optional `deck_levels` hint preserves the side of a bridge occupied by the camera or a pinned view when the position alone is ambiguous. Older saves infer the deck from the view.

A top-level `tutorial` object keeps the current lesson, the steps already done and the number of zoned plots when the lesson began. Saves omit it when the tutorial is off, and older saves open without it.

A top-level `climate` object stores pinned seasons and weather. Omitted settings follow the calendar and the local forecast. The save needs no frame history or particle positions. Screenshots are independent PNG files inside `Screenshots` beside the active slot.

Older builds can discard unknown fields if they resave a city. Keep a separate copy before opening a newer city in an older build.

Breaking changes require prior approval. Preserve version 1 readers and test older snapshots when extending this format.
