# Districts

Open **City → Districts** or press **P**. The map temporarily hides building heights so you can see every street. Switch **Colours** off to look at a neighbourhood while leaving its plan open. Close the panel with **P** to return to your previous data view.

To try six named districts with different needs, run this from the repository root.

```sh
cargo run --release --locked -- --districts --panel districts --distance 2540
```

## Draw a plan

1. Choose **New** and drag a rectangle on the map. You can start on empty land before you lay roads. The preview shows dimensions in metres and area in hectares.
2. Use **Add** to extend the district. A district can have several parts. Draw over another plan to transfer land, including any plots with centres in the transferred area. **Erase** clears the plan in the rectangle.
3. Click **Rename**, type a unique name of up to 24 characters and press Enter. Esc cancels the name edit.
4. Choose **Select** and click a coloured area. Clicking a name in the list also centres the camera. When inspecting a building, use **Plan** to see the rules for its district.
5. **Remove** asks before deleting the selected plan. Erasing or transferring its last cell also retires a district. Buildings, utilities and roads stay in place. Undo with Ctrl+Z or Cmd+Z.

Each of the 16 available colours belongs to one district. A 32 × 32 m cell holds one colour. The centre of a plot or facility determines which rules apply. Rebuilding a plot leaves the plan in place.

## Give streets a local style

Use the arrows beside **Style**. The colour overlay switches off so you can see the architecture. **Automatic** chooses a family for each neighbourhood from the map seed and street frontage. **Heritage** adds masonry, pitched roofs and dormers, **Contemporary** favours glass, metal and clean rooflines, and **Garden** brings planted terraces and green roofs. Every family still varies with lot size, use, development stage, wealth and seed.

Changing style is free. It preserves residents, jobs, tax receipts and construction progress. Large districts update in small groups of blocks, starting near the camera. You can pick another style or undo during the change.

## Choose local programs

The panel shows prospective monthly costs even for programs that are off. The switches and **Monthly programs** show what the city will pay at current occupancy. Hover over **City ops & policies** in **Budget** for the citywide split. Actual costs settle once at month end.

| Program | Local effect | Monthly cost |
| --- | --- | --- |
| Clean air | Factories, farms, active power plants and recycling centres emit 45% less. The reduction reaches downwind neighbours across district lines. | $19 per developed factory, $6 per developed farm, $105 per active plant or recycling centre |
| Water reuse | Reduces resident and job water use by 30%. The fixed connection load stays the same. The whole connected network benefits. | $0.28 per unit saved, with a separate $0.16 saving in ordinary water operations |
| Housing grants | Adds 24 points to local housing demand, up to 100%. Reduces the occupancy penalty of high residential taxes by up to three tax points. The tax rate itself stays the same. | $0.32 per resident |
| Protect heights | New homes and shops remain low-rise. Existing buildings keep their heights. Industry and farms follow ordinary zoning. | Free |

Value and pollution are averages across zoned plots. Road load is the busiest frontage in the district. The citywide demand bars still describe the whole market.

## Reproduce the GPU playtest

```sh
cargo run --release --locked -- --verify-expansion --evidence artifacts/expansion
```

The replay opens Alder Bend through the sample picker. It compares all three styles on the same blocks, undoes them and checks the resulting image. It also paints and renames a district, verifies the water meter and program bill, closes a month and exercises both choices in the reload dialog. The test also verifies clean and HUD screenshots pixel for pixel.

In the second half the replay compares an avenue with a street to the west market, cancels the preview, builds the connection and exports labour. Undo suspends the agreement and a new road restores it. It then creates the four-stop Quay Express, checks for fewer overloaded road segments, switches the same camera between summer and snow and settles a second month. After reloading, it compares the entire city, pinned climate, ledger and traffic on every street. The [Crossroads](crossroads.md) chapter then tests the queue alert, edits the Market Line schedule, reverses the expense, adds highway ramps, undoes the change and reloads it. The output includes PNG captures, three isolated saves and `expansion.json`.

## Try a policy experiment

Pause the demo and choose **Foundry Hill**. Note the local pollution reading and switch **Clean air** off. Compare the new pollution and value readings, then undo. Next switch **Water reuse** off, press **P** to leave the district plan and check **Info views → Water**. The most exposed area can be outside the district, because communities share capacity through the roads.

A plan changes future development. Undo restores the previous policy while preserving time, settled income and buildings that have already grown.
