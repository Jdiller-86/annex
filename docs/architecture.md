# Annex design and verification plan

## Scope

One fully open 10,240 × 10,240 m region. Use metres, a horizontal XZ plane centred at the origin, and Y up. A headless Rust model owns the city. The desktop shell uses winit for events, wgpu and WGSL for 3D, and egui for the interface. The game targets Windows, Linux and macOS. Monitor the specific adapter and backend when benchmarking. No city-scale agent update or offscreen per-person pathfinding.

## Frame and simulation clocks

The render loop handles camera motion and tool previews each frame. Accumulate elapsed time on a fixed 100 ms simulation clock with pause and speed multipliers. Stagger expensive analyses and reuse results between land-use changes. A rendered car or window light is visual detail and never an authoritative citizen. Keep city state serializable, versioned and separate from caches, camera GPU resources and procedural meshes. Preserve the first public save schema unless an upgrade is explicitly approved.

## Land and architecture

A seed controls low-frequency topography, a meandering watershed, coastal shelf, roughness and moisture. Keep the CPU height function used for road alignment, building pads and picking consistent with the GPU surface. Partition the world into 40 × 40 chunks of 256 m. Use a shared elevation lattice, distance-dependent tessellation and edge continuity. Thin forest detail towards the horizon. Reuse tree and prop meshes, with deterministic tint, scale, type and orientation. Derive surface variations from noise generated in the project.

Sample lots along both sides of usable road frontage. Combine a local architectural palette with a per-parcel seed. Lot type, density, development stage and wealth constrain buildable area, storeys, massing and setbacks. Generate foundations, roofs, facades, yards and utilities as modules. Keep distinguishing volumes at lower detail levels. Hide fine features when they take less than a few pixels. Farms should read as fields and outbuildings, industry as production halls with yards and plant, independent of commercial zoning.

## Growth without individual households

Compute capacity from occupied floor area and use. Estimate demand from housing, available jobs and customers, taxation, and the cost of service shortfalls. Let nearby land value and access affect occupation, investment and redevelopment. Use the transport graph for connectivity and aggregated journeys to jobs. Public transport lowers demand for road capacity. Distribute plant capacity among reachable users and account for disposal, fire, crime, health, schools and park effects. Concentrate industrial externalities near their source and let exposure lower land value. Tax receipts and maintenance use the same ledger shown to the player.

Illustrative residential calibration (occupancy varies). A town with 300 houses averaging 3.5 residents houses 1,050. Adding 900 apartment lots averaging 50 brings that to 46,050. A stress mix of 900 houses averaging 4, 900 apartment lots averaging 48 and 400 towers averaging 160 houses 110,800 across 2,200 residential lots, leaving 800 or more for jobs and services. A larger core of 1,200 towers averaging 220 plus 800 apartment lots averaging 50 exceeds 300,000. These are design checks, not population bonuses or benchmark measurements.

## Rendering budget

Target native 2560 × 1440 on a Ryzen 9 9900X and Radeon RX 9070 XT. At 165 Hz a frame takes about 6.06 ms. Keep terrain, shadows, opaque geometry, water, atmosphere and UI measurable. Group visible instances by mesh and detail tier. Reuse static GPU buffers, reject chunks outside the camera frustum, and avoid resubmitting unchanged data. Prioritize silhouette stability and readable shadows over expensive full-screen effects. Do not treat CPU submission time as GPU frame time.

## Verification

- Check terrain determinism, seam handling, road splitting, lot access, density and wealth, taxes, utilities, pollution and transport response with repeatable tests.
- Inspect a seeded gallery of at least 20 lots in each of four land uses at multiple scales and in different light.
- Test the full placement and growth loop from an empty map. Compare city state and subsequent growth across a save round trip.
- Benchmark a release build with at least 3,000 developed buildings and 100,000 residents, connected roads, trees and active simulation. Warm up, measure completed frames at street and overview cameras, log average FPS, mean of the slowest 1% frame times converted to FPS, frame-time percentiles, draw calls and visible counts. Disclose resolution, present path, duration and adapter. Verify the final build from a fresh clone.

Regional play, disasters, weather and advanced transport are deferred.
