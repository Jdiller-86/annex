# Architectural styles

An occupied parcel has one visual family. Pass the district choice to
`architecture::styled(land, lot, parts, style)` wherever the parcel is
meshed or rebuilt. `architecture::develop(land, lot, parts)` selects
`Style::Auto`. Vacant plots and civic facilities retain their own paths.

| Family | Street | Skyline | Workplaces and farms |
| --- | --- | --- | --- |
| Heritage | Brick, tiled gables, dormers, recessed entries and striped awnings | Masonry wings, pilasters, projecting towers and stepped crowns | Repeated ridges, paired gables and tall haylofts |
| Contemporary | Glazed bays, metal shades, timber fins and open carports | Offset slabs, rounded offices, split towers and roof lights | Shallow insulated caps, barrel vaults and photovoltaic arrays |
| Garden | Timber verandahs, hedges, ridge glazing and planted markets | Receding terraces, planted ledges, roof pavilions and unequal wings | Hipped sheds, planted depots and glazed lanterns |

Auto compares three smooth fields sampled at the street frontage using
the map seed. The two sides of a street share a sample at matching
addresses. Changing wealth, replacing a building or widening the road
does not reroll the family. Address, lot seed, stage and wealth still
control the individual design.

Geometry receives a local copy of the building plan. Capacity, lot
boundaries, the ground floor, construction timing, tenant identities and
access lanes remain independent of the override. The same meshes and
material codes work at every zoom. Structural pieces remain visible for
at least as long as the details they support.

## Verification

Run the CPU checks for all four choices, including the original instance
and triangle limits, rotated plots, access, planted roofs, construction
and district silhouettes on the same 80 lots.

```sh
cargo test --locked --release architecture::
```

With a GPU, these commands render offscreen and write only to the ignored
artifacts directory.

```sh
cargo test --locked --release architecture::showcase::compare_styles -- --ignored --nocapture
cargo run --locked --release -- --verify-gallery --size 2560x1440 --evidence artifacts/styles/gallery
```

The first command renders each manual style at fixed camera poses and
times. Compare the `porch`, `row`, `heights`, `market`, `avenue` and
`skyline` PNGs in `artifacts/styles`. The second command exercises the
normal Auto path and records the distance transitions and two-way camera
sweeps in `artifacts/styles/gallery/gallery.json`.
