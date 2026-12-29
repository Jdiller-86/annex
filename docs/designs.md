# Building plans in Annex

Annex has an internal drawing board for houses, apartments, shops and offices. The game fits each design to a site and grows it in the city. The drawings describe the exterior and the uses behind its windows. Furnished views appear behind the glass. Walkable interiors and the people who use them belong to the [next major feature](households.md).

## Move a front door

Use the [source build prerequisites](../README.md#build-from-source), Python 3.12 and Tk 8.6. The command-line checks work without Tk. On Ubuntu the desktop workshop uses `python3-tk`.

```sh
python scripts/design.py --plan "Birch Lawn"
```

1. Start on the **standard** site in **Heritage**, variant **0**. The first preview builds a Rust test binary. Select **Duplicate** and give the drawing a unique name.
2. Pick **Entry**. Click the fourth cell from the left in the street row of the ground floor. Pick **Back door** and click the second cell in the bottom row. Each brush moves the opening and leaves a hall in the old position. **Ctrl+Z** undoes a paint stroke.
3. Set the roof to **gambrel**, canopy to **gable**, flue to **lounge**, pitch to **0.939**, eave to **0.47** and porch to **0.68**. Use **Validate** to catch a broken plan.
4. Choose **front**, then **Render** or **Ctrl+Enter**. Inspect **entry**, **garden**, **roof**, **street** and **dusk**. Try the **narrow**, **wide**, **corner** and **hill** sites before saving.
5. **Save page** or **Ctrl+S** validates the book, checks that the source has not changed on disk and replaces one JSON file. Review the diff and rebuild with `cargo build --release --locked`. Use **Reset** to discard an unsaved draft.

| Birch Lawn | After editing both floors, the roof and entrances |
|---|---|
| [![Street side before](showcase/rooftops/birch-front.webp)](showcase/rooftops/birch-front.webp) | [![Street side after](showcase/rooftops/draft-front.webp)](showcase/rooftops/draft-front.webp) |
| [![Garden side before](showcase/rooftops/birch-garden.webp)](showcase/rooftops/birch-garden.webp) | [![Garden side after](showcase/rooftops/draft-garden.webp)](showcase/rooftops/draft-garden.webp) |

The example [draft](examples/birch.json) also changes the rooms next to the openings and the upstairs windows. Both images use the same address, time and camera for each pair. Render the exact draft without saving it to the catalogue.

```sh
python scripts/design.py --list
python scripts/design.py --check
python scripts/design.py --check --draft docs/examples/birch.json
python scripts/design.py --render --plan "Birch Lawn" --out artifacts/original
python scripts/design.py --render --draft docs/examples/birch.json --out artifacts/revised
python scripts/design.py --render --plan "Sparrow Court" --view entry --view rear --view evening --out artifacts/doors
python scripts/design.py --render --plan "Wick Lane" --site hill --style Garden --variant 0 --view entry --view roof --size 3840x2160 --out artifacts/hill
python scripts/test_design.py
```

Each run writes a PNG for each requested view and a `study.json` with the address, lot dimensions, grade, street sides, floor count, part count and seed. By default it renders six views at 1920 × 1080. Two optional closer views are available with `--view rear` for the garden or service door and `--view evening` to check the front under artificial light. Reuse a folder only if you want to replace the same views. Styles are **Heritage**, **Garden** and **Contemporary**. Variants run from 0 to 15.

## Fit the doors

The **Entry** and **Back door** brushes control position. On a house, **Door** and **Patio** under **Structure** change the joinery without moving those cells.

| Setting | Available finishes |
|---|---|
| `door` | `panelled` with a solid six-panel leaf and knocker, `plank` with a diamond light, `craftsman` with a shelf, `fanlight` with an arch, `modern` with a narrow light, or `local` |
| `patio` | `sliding`, `french`, `folding` or `local` |

Omitting either setting from a JSON draft selects `local`. This lets the address choose a finish. To compare doors on the same house, keep the style, site and variant fixed. Render **entry** and **evening** for the front and **rear** for the other side. Check the approach in **front**, **garden** and **dusk**. The entrance occupies the whole window bay on its floor. Only the selected door supplies any glass there. Its frame, the hardware, light and threshold stay in the same opening.

## Drawings and validation

The catalogue contains [16 houses](../src/architecture/plans/houses.json) and [12 larger buildings](../src/architecture/plans/buildings.json). A page contains a unique name, a ground floor, an upper floor and a set of construction settings. Each row runs left to right as seen from the street, with the street at the top of the drawing. Use three to eight rows and columns. Both floors must have the same dimensions. To change grid size edit the row strings in a JSON draft.

| Code | Use | Code | Use | Code | Use |
|---|---|---|---|---|---|
| E | Street door | G | Garden or service door | H | Hall |
| S | Stairs | L | Living room | K | Kitchen |
| D | Dining | B | Bedroom | W | Bath |
| J | Study | A | Balcony | R | Shop |
| O | Office | U | Service | Q | Meeting |

Place one E in the first ground row and one G in the last. Mark stairs on both floors in the same cells. A stair stroke updates both floors. Visitors must reach every stair and the rear door from the entry without cutting through a bedroom, bath or service room. The kitchen or living room chosen for a flue must exist.

* **House.** Width is a preference in metres. Allowed values are 5 to 22. Pitch ranges from 0.28 to 1.12, eave from 0.36 to 0.75 and porch fraction from 0.31 to 0.86. A cross gable or bungalow projects 1.21 to 2.68 m, a corner bay 1.70 to 2.03 m. Other forms use zero. Dormers fit gable, gambrel and Dutch roofs. The `modern` setting supplies a second roof choice for contemporary construction.
* **Larger building.** Choose a use and a court, row, terrace or loft form. Width ranges from 8 to 38 m, pitch from 0.21 to 0.84. Each upper section retains 0.55 to 0.99 of the corresponding dimension. The base is one to four storeys. The longest run of A cells along the upper front gives the preferred balcony position.

Keep at least one plan for each house form and each larger building use. The renderer reserves slot zero for construction without a floor plan and has room for 63 named plans. [The validator](../src/architecture/plans.rs) runs on the same data in the workshop and in the game.

## From paper to a street

* The generator first finds the street, available width, depth, cross-slope and side streets. It favours narrower plans on hills and lets corner drives open away from a junction. District style and address influence the final form and materials.
* A drawing supplies the outside rooms on all four walls of each floor. Windows, blinds and lights respond to the use behind them. A mirrored plan reverses the openings too. House doors snap to whole bays clear of projecting wings. The porch, walk, letterbox and garden path use those fitted positions. On larger buildings the lobby stays on the central public approach and the service door follows the rear bay.
* Close to the camera, a wall has a physical opening with a recessed door and trim. Distant walls reserve the same space when the fine geometry disappears. A separate plane of shop merchandise ends at the door jambs. The block's stair core, upper floors and parapet share the same plan.
* Foundations support only the building. [Steps and rails](../src/architecture/settle/access.rs) are fitted after surveying the door sills and the ground. A short yard can turn a flight along the wall. Grass, paths and planting follow the terrain across the property line. At the street end the [kerb survey](../src/construction/kerb.rs) uses the same graded sections as the road mesh. The [approach](../src/construction/kerb/access.rs) can add stairs and rails or lengthen a driveway and seat the car on its new slope.

The [preview harness](../src/architecture/plans/review.rs) selects a specific drawing for a single site and uses the game's terrain, meshes, lighting and renderer. It lives in the test binary. The shipped game embeds the catalogue, uses ordinary site selection, and never reads user-supplied plans. City saves keep the original addresses, zoning and seeds. Rebuilding with an edited library can change the appearance of an older city without changing its simulation data.
