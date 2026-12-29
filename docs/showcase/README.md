# Photographing Annex

Find the current skyline, neighbourhood, woodland, door and stair photographs with their camera settings in [From the skyline to the front door](../rooftops.md). The council shots below illustrate the interface earlier in 0.7 development.

## Council and neighbourhoods in 0.7

The new [River town image](council/river-town.webp) is a 2560 × 1440 capture. The [wider frame](council/block.webp) uses distance 260 in place of 180. These commands also reproduce the school, street, interface and river examples. The [council guide](../council.md) explains the decisions behind them.

```sh
cargo run --release --locked -- --town --hour 14 --view "-335,-333,180,38,142" --weather clear --season summer --size 2560x1440 --clean --capture river-town.png
cargo run --release --locked -- --verify-council --evidence artifacts/council
cargo run --release --locked -- --verify-water --evidence artifacts/water
```

## Earlier 4K views

Each [showcase](../../README.md#screenshot-showcase) image comes from the game. The 4K and 720p views are separate, native renders. The repository stores WebP copies to keep the download small. The commands below produce PNG originals.

Build the game once with `cargo build --release --locked`. Then choose a row below and put its options after the double dash. This example photographs the terrace at sunset.

```sh
cargo run --release --locked -- --alder --camera terrace --hour 17.6 --season autumn --weather clear --clean --size 3840x2160 --capture terrace.png
```

Substitute a fresh output filename for every photo. A capture uses the default basin, clear skies and summer unless specified. Omit `--clean` for a shot with controls. For the orchard frame, `farmyard` opens the procedural plot gallery.

| Open a 4K shot | Camera and lighting options |
| --- | --- |
| [Downtown from above](4k/downtown-from-above.webp) | `--stress --view -260,-180,360,38,35 --hour 14` with `--clean` |
| [Works and offices](4k/works-and-offices.webp) | `--stress --view -170,-90,150,34,40 --hour 14` with `--clean` |
| [Main streets](4k/main-streets.webp) | `--town --view -335,-333,260,38,142 --hour 14` with `--clean` |
| [City lights](4k/city-lights.webp) | `--stress --view -260,-180,360,38,35 --hour 20.5` with `--clean` |
| [Interchange](4k/interchange.webp) | `--crossroads --view -1792,781,300,35,30 --hour 14` with `--clean` |
| [Wild river](4k/wild-river.webp) | `--view 900,-1500,420,38,35 --hour 14` with `--clean` |
| [Foothills](4k/foothills.webp) | `--view -1412,-3900,1500,30,10 --hour 14` with `--clean` |
| [First lesson](4k/first-lesson.webp) | `--career --lesson 2 --hour 11` with the interface |
| [Laying out blocks](4k/laying-out-blocks.webp) | `--town --view -330,-560,720,48,24 --panel blocks --from -640,-576 --point -128,-864 --hour 11` with the interface |
| [Zoning by the block](4k/zoning-by-the-block.webp) | `--town --view -330,-300,520,48,24 --panel zones --point -330,-592 --hour 11` with the interface |
| [Build menu](4k/build-menu.webp) | `--town --view -335,-333,260,38,142 --panel civic --hour 14` with the interface |
| [Terrace at sunset](4k/terrace-at-sunset.webp) | `--alder --camera terrace --hour 17.6 --season autumn --weather clear` with `--clean` |
| [Spring on the quay](4k/spring-on-the-quay.webp) | `--alder --camera quay --hour 17.8 --season spring --weather clear` with `--clean` |
| [Spring gardens](4k/spring-gardens.webp) | `--alder --view -485,-374,44,16,-24 --hour 15.15 --weather clear --season spring` with `--clean` |
| [Autumn on the bend](4k/autumn-on-the-bend.webp) | `--alder --camera arc --hour 16.35 --season autumn --weather clear` with `--clean` |
| [Snow on the bend](4k/snow-on-the-bend.webp) | `--alder --camera arc --hour 15.45 --season winter --weather snow` with `--clean` |
| [River at sunset](4k/river-at-sunset.webp) | `--stress --camera river --hour 17.6` with `--clean` |
| [Winter crossing](4k/winter-crossing.webp) | `--stress --camera river --hour 16.75 --season winter --weather clear` with `--clean` |
| [Downtown at dusk](4k/downtown-at-dusk.webp) | `--stress --camera street --hour 18.38` with `--clean` |
| [Rain on main](4k/rain-on-main.webp) | `--stress --camera street --hour 19.15 --season winter --weather rain` with `--clean` |
| [The orchards](4k/the-orchards.webp) | `--camera farmyard --hour 15.4` with `--clean` |
| [Apple harvest](4k/apple-harvest.webp) | `--camera farmyard --hour 15.45 --season autumn --weather clear` with `--clean` |
| [Garden suburb](4k/garden-suburb.webp) | `--spread --camera suburb --hour 15.9` with `--clean` |
| [Valley skyline](4k/valley-skyline.webp) | `--spread --camera skyline --hour 15.5` with `--clean` |
| [The capital](4k/the-capital.webp) | `--metropolis --camera skyline --hour 17.8` with `--clean` |
| [After dark](4k/after-dark.webp) | `--spread --camera street --hour 21` with `--clean` |
| [Playing annex](4k/playing-annex.webp) | `--spread --camera skyline --hour 15.5` with the interface |
| [Title screen](4k/title-screen.webp) | `--panel title` with the interface |
| [Finding problems](4k/finding-problems.webp) | `--spread --panel problem --hour 11` with the interface |
| [First career](4k/first-career.webp) | `--town --career --panel milestones --hour 11` with the interface |
| [West junction](4k/west-junction.webp) | `--crossroads --view -1792,781,152,13,23 --hour 16.85 --season autumn` with `--clean` |
| [Causeway](4k/causeway.webp) | `--crossroads --camera causeway --hour 17.4 --season summer` with `--clean` |
| [Market in the rain](4k/market-in-rain.webp) | `--crossroads --camera street --hour 16.25 --weather rain --season spring` with `--clean` |
| [Market Line](4k/market-line.webp) | `--crossroads --panel transit --hour 17.5` with the interface |

## Sample city previews

After a release build, `python scripts/cards.py --cities` takes the six built-in previews directly from the game. For one picture, use a camera below with `--clean --size 400x400 --capture NAME.png`. The files in [the preview folder](../../src/hud/samples) use the names below.

| Name | View |
| --- | --- |
| town | `--town --view -347,-253,70,29,22.5 --hour 15.4` |
| city | `--stress --camera street --hour 17.35 --season spring` |
| valley | `--spread --view -720,3400,330,28,33 --hour 16 --season autumn` |
| metropolis | `--metropolis --view -260,-180,362,33,22.5 --hour 14.4` |
| alder | `--alder --camera quay --season spring --hour 17.38` |
| crossroads | `--crossroads --view -1792,781,152,13,23 --hour 16.85 --season autumn` |

## Build menu cards

Run `python scripts/cards.py` after a release build. It photographs 40 views, including the full set of public buildings, and packs them into [cards.png](../../src/hud/samples/cards.png). FFmpeg must be on the path. To find other subjects, run `cargo test --release card_views -- --ignored --nocapture`.

## Your own city

Use **F6**, **F7** or **F8** to pin a new view, then **F5** to save it with the city. For a matching photo in another season, load the city, return to the pin and press **K**. Press **Esc** to close the panel and the info view. Use **F10** for a clean frame at the current resolution, **Shift+F10** for controls and annotations or **Ctrl+F10** for a clean 3840 × 2160 picture at the same framing.

This command takes a 4K photo from the first pin in your first save slot. Add `--save-path PATH` to use another [save](../save-format.md#save-locations). It reads the city without replacing it.

```sh
cargo run --release --locked -- --load --view F6 --season autumn --weather clear --size 3840x2160 --clean --capture autumn.png
```

To place the camera directly, use `--view X,Z,DISTANCE,PITCH,YAW`. The first two values name a point in metres east and south of map centre. Distance is in metres. Pitch is the downward angle in degrees. At a yaw of zero the camera sits south of the target. A yaw of 90 places it east of the target.

## Record a short clip

With FFmpeg on the path, this command renders a silent 29.5-second tour of the changing city at 60 frames per second. Use a new filename for each recording. Add `--draft` for a 12 FPS preview. The second command records a longer walkthrough. It builds a district, shows five months of growth in a labelled time lapse, restores power from the advisor and follows real traffic, transit and planning controls in the sample cities. The third command records a 41-second flight through five cities, from the roofs of the business district and the farm belt to sunset downtown. All three use a separate save path.

```sh
cargo run --release --locked --features tour -- --record-tour seasons.mp4 --postcard --size 1920x1080
cargo run --release --locked --features tour -- --record-tour annex.mp4 --size 1920x1080
cargo run --release --locked --features tour -- --record-tour rooftops.mp4 --rooftops --size 2560x1440
```
