# How Annex works

Annex owns a city in Rust. Its authoritative data comprises streets, parcels, buildings, facilities, residents and jobs per building, taxes, money, district plans, ordered transit stops, trade agreements and a tick counter. The winit window, wgpu renderer and egui interface consume this model. The same Rust logic can run a complete city without a GPU.

## Land, water and the camera

The fully open 10,240 × 10,240 metre region covers 104.86 km². East is +X, south is +Z and up is +Y. The origin is the map centre. A seed and a landform select the watershed, coastline, rock ridges, slopes, moisture and vegetation. The four generators produce a river basin, island sound, highland lake or tidal delta. The delta splits into three channels. The starting area is kept buildable.

A shared 1,281 × 1,281 lattice stores elevation, normal components and moisture at 8 m intervals. Terrain, picking, foundation pads, roads and water depth all use it. A ray cast refines the first ground hit and tests oriented building volumes for tall facades. The camera orbits the focus, eases toward its target and adjusts height to clear terrain. When zooming down toward a slope, the camera corrects the target using the elevation of the point under the cursor. This correction runs on wheel input.

When loading a region, workers sample the surrounding ridges in eight directions and bake a terrain texture with four channels. Woodland density, shelter, local drainage and soil colour help distinguish shaded forest floors, open meadows and exposed slopes. The same seed determines the planting pattern. Clearing trees leaves the ground beneath them intact.

A second bake adds gullies and spurs that are finer than the lattice. Four scales of furrows follow the fall of each slope, and smaller channels drain into larger ones. The result is a 2,048 × 2,048 map of surface lean. It shades the hills and never changes a height, so building, water and saves are unaffected. Flat land and beaches stay smooth.

A tree's chance of growing rises steeply across the edge of a wood, which closes the canopy inside and leaves saplings along the margin. A smooth field groups oak, birch, fir and pine into stands. Conifers take over with height and on dry ground.

The map uses 40 × 40 chunks, each 256 m wide. Unbuilt land uses four meshes with interior sampling at 8, 16, 32 or 64 m. The transitions at 920, 2,050 and 4,500 m blend vertices onto the next mesh's triangles while retaining every border sample. Built areas retain the finest mesh for alignment with streets. A lower-resolution ring of procedural scenery continues the same watershed past the buildable boundary. It receives no zoning or simulation.

## Tutorial and camera

`src/tutorial.rs` holds ten lessons. A step is done when the live city shows it, so any way of doing it counts, and it stays done. Suggested spots come from the same plans as the tools. `src/hud/lessons.rs` draws the card, frames the next control and puts signs on the map. A test plays the whole tutorial and checks that its advice grows a town of 200 residents.

`src/camera/motion.rs` moves a goal that the visible camera follows. Key speed eases in and out and is integrated exactly, so the frame rate does not change the distance. A dragged map stays under the cursor and glides briefly on release.

`src/tools/ground.rs` draws the grid and plots while a building tool is out. It surveys 640 m squares around the camera, two per frame, and keeps them until the city changes.

## Streets and sites

- Street, avenue and highway widths are 10, 18 and 26 m. Straight drags, quadratic bends and block layouts all produce line segments on the same planar graph. Crossings split links, dead ends receive turning heads, and elevated spans over water acquire piers and, on long spans, cable supports. A bridge across water is distinct from a grade-separated road interchange.
- Placement, the cost estimate and the preview share a proposed edit. The 8 m grid is optional. Upgrading a street adjusts the front setback and moves stops to the new kerb. Obstructed edits fail before spending funds.
- `City::plots` divides the frontage of each street into one fixed row of plots, and zoning, services and the preview all use it. Ordinary plots are 24 × 28 m and farm plots 64 × 67 m. `Block::size` picks street spacings that hold two full rows back to back.
- Plots follow usable roads on either side. An oriented rectangle and a spatial index reject conflicts, slopes and water. Highways have no direct lot access. Planting uses clearance masks so streets, pads and stop entrances remain usable.
- An edit invalidates affected parcels and derived fields. For large cities, updating scene geometry and recomputing network analysis can run concurrently on the same immutable post-edit city. A short undo history reverses construction costs while preserving later economic changes.

The [Crossroads sample](crossroads.md) extends Alder Bend using the construction tools and operating surpluses. A grade-separated overpass has independent paths through the crossing. A diamond adds turning connections and a ramp pair connects a single side. A road can end at a market gate on the map edge. Its visible continuation outside the playable area carries scenery and traffic without adding taxable lots or road costs.

## Buildings and population

A stable parcel seed, street address, density, development stage, use and wealth determine a building plan. The same floor area drives occupancy and geometry. Detached homes hold 2–7 people. Apartment capacity uses 88% of floor area and 30, 38 or 51 m² per resident for the three wealth tiers. Office capacity uses 82% and 34, 31 or 27 m² per job. Industrial jobs use floor area plus a production allowance. Farms use field area and development stage. Actual occupancy approaches a target over time.

The kit assembles foundations, setbacks, several roof shapes, stepped, curved, L-shaped or split towers, facade bays, porches, garages, equipment, shopfronts and yard props. Fields use orchards, vineyards, row crops, hay, sheds, silos and greenhouses. Industrial yards have loading docks, tanks, metal sheds, pipe racks and stacks. A developing office or apartment exposes concrete decks and columns above the occupied floors. Taller sites can have climbing cranes. Lot age controls this transition, including after a reload.

City buildings also claim the ground between them. A survey measures the free land behind and beside each address, shares it with the neighbours and fills it with parking courts, alleys, workshops or planting. A 4 m paving map per chunk then covers claimed yards, street margins and small leftovers. Houses keep their lawns. An edit surveys only the addresses near the change, and undo restores the same result. None of this affects capacity, taxes or saves.

Fine props, street details, block features and district features fade at approximately 410, 850, 1,850 and 3,600 m respectively. Primary volumes last into the regional view. The GPU fades each instance within the last quarter of its range. The CPU retains a margin around each chunk until the fade completes. Each built chunk indexes its consecutive mesh parts by lot. When a building grows or changes hands, Annex regenerates just its plan, copies the unchanged spans and updates the chunk bounds. A full rebuild remains available for a new layout or a restored save.

The camera uses a 49 degree lens on the street. As it rises to planning height it steps back up to 2.55 times further behind a proportionally longer lens, which keeps towers upright without changing the scale of the ground. Detail, fog and picking all measure distance as if through the street lens. A part gives up its shadow within the same range in which it fades.

A [district plan](districts.md) assigns one of 16 districts to each painted 32 m cell. A lot takes its rules from its centre. Automatic architecture uses smooth seeded fields along the street. Heritage, Contemporary and Garden plans override that choice. A [style change](styles.md) queues affected chunks nearest the camera first and leaves the population, construction stage and tax base intact.

## Statistical simulation

The display and camera run every frame. The simulation accumulates elapsed time in 100 ms fixed steps at 0×, 1×, 3× or 8×. Every ten steps it recomputes demand, occupancy, redevelopment and traffic. A month takes 100 steps, or ten seconds at normal speed. One monthly ledger transfers receipts minus street upkeep, facilities and operations to cash. The budget panel previews the same ledger using current occupancy. It also shows the last amount actually booked. At settlement the city appends an aggregate record, dropping the oldest when there are 24. **Trends** reads those records even after load or undo. It takes no samples during rendering. The next payment can differ from the preview as the city grows.

Residential demand responds to jobs and population. Commercial demand responds to customers and existing retail and office jobs. Industry and farming share a labour market. Tax rates affect demand and occupancy. A starter allowance lets a small town begin. Land value, utilities, service coverage, traffic, age and demand govern redevelopment. Medium density needs at least 400 residents and high density needs 9,500. The inspector uses the same upgrade rules. Separate wealth thresholds for investment and decline reduce oscillations.

Connected road components pool power, water and waste capacity separately. Demand depends on local occupancy and use. The citywide capacity total can look adequate while a disconnected area is short. A 320 × 320 field samples civic coverage and pollution every 32 m. Industry, agriculture, power and recycling emit different spatial footprints with a westerly drift. Clean air, the waterfront, services and parks improve local value. Pollution, congestion and shortages depress it.

The simulation caches spatial cells and building capacities. When an emitting lot changes, it recalculates the combined pollution inside the affected area, including overlapping plumes in stable source order. Clean air rules apply at the emitting lot. A water reuse program reduces demand before capacity is shared, so a neighbouring district can benefit. Housing grants and height rules apply during growth. Program costs settle with the monthly accounts.

### Peak-hour traffic

Each 640 m employment district has up to four destinations per connected network. Multi-source Dijkstra traversal gives a travel-time gradient toward jobs. A gravity model apportions trips by job count and travel time. Flow descends toward the destinations, splitting across parallel alternatives with weights that fall as detour time increases. Loads are divided by capacity for each street class. During road edits, existing destination trees can be extended or trimmed if the retained junctions still have the same travel times and downstream choices. A new shortcut or changed split triggers a new solve. Vehicle animation reuses paths on unchanged links.

[Transit](transit.md) starts automatically with two unassigned stops of the same mode on a connected network. A bus stop reaches 270 m on foot and metro reaches 600 m. Named lines use an ordered list of stops. Bus routes follow roads and metro uses direct links. The peak-hour model assigns flows across segments, tracks directional capacity and returns unserved trips to the roads. Line frequency sets the number of available seats, the bus load on each road and the operating cost. Unchanged commute assignments can be reused between simulation steps.

Each of four seeded [regional markets](region.md) can buy local output or fill a utility deficit. Only connected road networks participate. An export order adds two trips. Imported services add one trip per 16 units or part thereof. Traffic routes to the gates, and the ledger includes invoices, receipts and agreement fees. When the last link breaks, the deal suspends.

The renderer animates vehicles, signals and pedestrians from local intensity and a clock. Traffic streams align opposing approaches at junctions, stagger queues at signals and distribute vehicles evenly on closed loops. No resident has a schedule, itinerary or per-frame path search. At camera distances beyond 1,700 m, traffic still affects congestion and the overlay, while the tiny vehicle models drop out.

## Rendering and instrumentation

The renderer batches shared meshes by shape into GPU instance buffers and culls chunks against the camera frustum. It reuses static batches within a small camera tolerance. For a new view the CPU stages each shape group directly into a shared transfer before requesting the next swapchain image. Shadow caching and temporal history only advance once the surface is ready. Traffic, construction previews and other transient geometry use a separate stream. Vegetation crosses from branching geometry to crown impostors, with nearby ground cover generated from the same seed. Each of the four species has one branching pattern for both. The impostor atlas stores leaf brightness and coverage, plus the lean and depth of every bough, so a distant crown still has a sunlit side and shaded hollows.

`src/render/earth.rs` generates four tiling ground materials when the game starts: grass, stony soil, bedded rock and the woodland floor. Each stores brightness, warmth and slope around a neutral value. The terrain shader samples them at up to three sizes, bends the larger ones so tiles never line up, and projects rock onto the face it belongs to. Lawns, fields and empty lots use the same materials.

WGSL materials use a GGX lighting model, procedural surface atlases, facade interiors, sky reflections and a changing solar direction. The same procedural cloud field colours the sky and attenuates direct sunlight on the terrain. The renderer caches the large shadow map, updates moving shadows separately and adds local lights at night. The water surface passes its wave direction to the composite step so that near-shore reflections move with the ripples. A 160 × 160 warm and cool light field carries local colour into the surrounding terrain and the regional view. A per-parcel table drives window brightness from occupancy and power. Changes in either the scene or the simulation invalidate the lighting data. Ambient occlusion, temporal antialiasing and a light bloom pass precede the HUD. Overlay data combines the geographic field with direct parcel and road lookup indices. The traffic view flattens tower volumes so streets remain visible.

The 165 Hz frame budget is approximately 6.06 ms. F3 reports a rolling FPS and frame-time estimate, the active presentation mode, draws, chunks, instances and triangles. F4 cycles between VSync, a 165 FPS cap and uncapped rendering. A surface that supports only FIFO stays synchronized. With a software cap the CPU submits GPU work before waiting for the next presentation deadline. The limiter maintains its phase across small scheduling errors and abandons missed deadlines after a stall. It never changes the simulation tick. The optional cap prefers Mailbox, then Immediate. Immediate can tear. The benchmark records wall-clock frame intervals. Where supported, timestamps inside command buffers measure GPU work separately. See [verification](verification.md) for commands, hardware and results.

[Weather and seasons](climate.md) follow the map seed and simulation calendar, with saved overrides. The renderer interpolates atmospheric visibility, foliage colour, surface wetness, snow, ice and precipitation. Local animations continue on pause. Info views suppress weather effects so the underlying values stay legible.

## Persistence

[Version 1 saves](save-format.md) store the authoritative city and view. Loading rebuilds terrain, traversal data, service fields and meshes. Procedural assets are generated locally. The packaged executable needs no asset server or external art files.

## Interface theme

`src/hud/theme.rs` draws every surface in the interface. A panel is a square steel frame with a title bar. A dark well holds related information or a tray of buttons. A raised plate can be pressed and a flat one is unavailable. Gold marks the current choice and the way forward, green marks healthy figures, and orange and red mark trouble.

`src/hud/dock.rs` lays out every permanent control in one bar along the bottom edge: views and build tools on the left, management panels on the right, and the clock, demand, residents and treasury in a strip below. Picking a build tool opens a tray of picture cards standing on the bar. `scripts/cards.py` photographs those cards in the sample cities. Alerts sit in the top left corner, the tutorial card takes their place while it is open, and side panels and the map stand on the dock. A test checks that no two controls overlap from the smallest window to an ultrawide one, and that every panel stays on screen.
