# Highway junctions

Open **Roads → Highway** and choose a layout in the **Junctions** row.
Press **I** to select Diamond from another tool, then press it again to
cycle the three layouts. Straight, Curve and Blocks return to ordinary
road drawing.

| Layout | What connects | Space between highway tips | Local road | New build |
| --- | --- | ---: | ---: | ---: |
| Diamond | Four curved ramps link a raised highway to the road below. | 512 m | 320 m across | $36,455 |
| Overpass | Two independent routes cross at different heights. Drivers cannot turn between them. | 448 m | 224 m across | $24,992 |
| Ramp pair | Two ramps join a local road on one side of the highway, at ground level. | 416 m | 144 m from centre | $13,787 |

These prices assume open ground and the default avenue. The local road
retains its class when you build on a street. The distances measure
centreline to centreline. Leave room at the sides for the verges.

## Place and connect

- Click on open land for an east–west highway, or drag from the centre
  along the desired highway direction. Grid rounds headings to 45°.
  Hold **Shift** or switch off **Snap** with **G** for free rotation.
- Click an existing straight highway to follow it. Click a street or
  avenue to cross it with a highway. A right-angle crossing snaps to its
  centre. At a crossing of two highways, choose Overpass and drag along
  the one you want to raise.
- For Ramp pair, drag from the highway toward the side to serve. An
  existing T-junction selects its own side. Use Diamond when the local
  road continues through the crossing.
- Cyan shows the through roads, gold shows the ramps, and white dots
  mark the outer ends. Extend any of those ends with ordinary roads.
  A perpendicular road exactly through a dot is joined automatically.
- Red marks a blocked placement. Check the message for conflicts.
  Use dry, gently sloping terrain. Leave the approaches clear of extra
  branches, plots, facilities and stops. Press **Esc** to cancel a drag.

The first dollar amount is the amount charged. The second, when shown,
is the value of existing road or structure being reused. A new deck
costs $12,000. Ramps cost $10/m. Other pavement uses the normal
street, avenue and highway prices. The game rounds the footprint once
before subtracting credit. Rotating the same layout leaves its price
unchanged.

## Upgrade, inspect and remove

Choose Diamond and point at the centre of a highway over a street or
avenue already built with Overpass. The tool snaps to the raised deck
and checks the extra land needed by the four ramps. On a crossing where
both roads already extend beyond the larger layout, adding the ramps
costs $8,839. A shorter crossing also needs the missing approaches.

Inspect shows the full length and peak load of a curved ramp. Info views →
Traffic shows load on the individual links. Through traffic uses the
raised deck and the road underneath independently. The diamond routes
turning trips through its ramps. Like other Annex roads, these links
support traffic in both directions. Visible vehicle streams represent
network demand and do not track individual trips through every turn.

The structure and its approaches form one edit. Add side streets,
zoning, stops and facilities on the ordinary streets or avenues outside
the marked ends. **Clear** highlights and removes the whole junction,
including the approaches. Roads beyond those ends remain in place.
**Undo** (**Ctrl+Z** or **⌘Z**) restores the previous layout and reverses
the charge.

## Save compatibility and verification

The save version remains 1. An ordinary road has the same fields as
before. Only assembled links have a `junction` object with an `anchor`
node and a `part`. The first highway endpoint identifies the group.
On load and before writing, the game checks the expected layout, road
classes, positions, shared nodes and internal link counts. The two roads
at the centre of a flyover have no shared node.

Run the focused checks and the opt-in offscreen replay from the project
root. The replay needs a working wgpu adapter and uses its own save slots
under the ignored `artifacts/interchanges/` directory.

```sh
cargo test --release --locked -j 2 interchange -- --test-threads=2
cargo test --release --locked -j 2 capture_interchanges -- --ignored --nocapture --test-threads=1
```

The replay uses the road toolbar to build, upgrade, undo and remove
junctions. It grows four districts on the starting budget, checks demand
on both levels and the ramps, and captures the results from above, on
approach and beneath the deck. It verifies that reloading the populated
city restores the same road graph and traffic loads.
