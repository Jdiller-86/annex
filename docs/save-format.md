# Saving and recovering a city

Choose a slot in City, press F5 to save, then F9 to load. Each slot has a previous copy that Shift+F9 restores. The loaded city replaces the current unsaved game. Choose **City → New city or sample** to preview a landform and seed or pick a built city. Your current game stays paused until you cancel or start the new city.

Closing a changed city pauses the simulation. Pick the destination slot and choose **Save and quit**, **Keep playing** or **Quit without saving**. Esc returns to play. A failed save keeps the city open. F9 and the new-city confirmation replace unsaved changes, so save first if you want to keep them.

| Platform | Default first slot |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Annex\city-1.annex` |
| macOS | `~/Library/Application Support/Annex/city-1.annex` |
| Linux | `$XDG_DATA_HOME/Annex/city-1.annex` or `~/.local/share/Annex/city-1.annex` |

The `--save-path PATH` option changes the first slot and puts the other two alongside it. Add `--load` to open it immediately. Keep an independent copy before transferring saves between devices.

## Version 1

Each .annex file contains UTF-8 JSON with numeric `version` set to 1. The `city` object contains the region seed, roads and node indices, lots with density, stage, age, wealth and occupancy, facility parcels, cash, the three tax rates and the integer tick count. Positions are in metres in the east and south axes around map centre. An optional `terrain` field records Sound, Highlands or Delta. Its absence always selects the original Basin generator. Basin saves retain their original JSON fields. Use a build with landform support to open the additional map types. The remaining fields are `camera`, `hour`, `speed`, `tick_fraction` (remaining simulation seconds), `overlay` and `grid`. Floating point numbers round-trip through serde_json. Undo history, shadows, foliage, meshes, derived service fields, economic totals and traffic routes are transient.

On save, an existing readable file is retained as .bak before the new file replaces it by same-directory rename. Each replacement is written to a separate file and synced first. Loading validates the version, graph, geometry, lot attributes, budget and timing fields before touching the running city. An unreadable file or one from a different save version is preserved. Recover the previous copy with Shift+F9 and save in a different slot.

Breaking changes require prior approval. Preserve version 1 readers and test older snapshots when extending this format.
