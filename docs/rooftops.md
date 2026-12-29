# Annex 0.7 · From the skyline to the front door

[![Houses, a clinic and a bus on the main road through River town](showcase/rooftops/narrows.webp)](showcase/rooftops/narrows.webp)

Start **River town** and follow the avenue past the clinic. Seen from above, the frontages differ in width and the gardens run together. Fences, paths and planting mark the neighbours' choices. Bring up the zoning tool to see exactly where the plots end.

## Reading the skyline

<p>
  <a href="showcase/rooftops/north.webp"><img src="showcase/rooftops/north.webp" width="49%" alt="Stepped towers, roof terraces and rooftop equipment at midday"></a>
  <a href="showcase/rooftops/night.webp"><img src="showcase/rooftops/night.webp" width="49%" alt="Lights in tower windows and lines of lamps along the waterfront"></a>
</p>

A stepped office tower keeps its shoulders and crown as the camera pulls back. Look for rooftop plant, stair towers and terraces. After sunset, each group of windows reflects the use of that floor. The lamps along the streets and bridges make the road network visible from across the river.

## A run of houses

<p>
  <a href="showcase/rooftops/ivy.webp"><img src="showcase/rooftops/ivy.webp" width="49%" alt="An overhead view of the same neighbourhood with paired driveways and pools"></a>
  <a href="showcase/rooftops/fenway.webp"><img src="showcase/rooftops/fenway.webp" width="49%" alt="Dormers and brick chimneys in a block of houses"></a>
</p>

Change the size of the frontage when zoning. Notice the different spacing of porches and drives. Roof pitch, dormers, chimneys and the position of the front door come from a [building plan](designs.md). The same plan determines which walls face the street and which openings look into a living room or bedroom. The glass gives a view of the furniture. Entering a home is the subject of the [next design study](households.md).

## The last few metres

<p>
  <a href="showcase/rooftops/reveal.webp"><img src="showcase/rooftops/reveal.webp" width="49%" alt="A pitched porch with an entrance, landing and front path"></a>
  <a href="showcase/rooftops/pathdown.webp"><img src="showcase/rooftops/pathdown.webp" width="49%" alt="Steps and a rail between a garden and a sloping sidewalk"></a>
</p>

A porch sits in front of a door opening. The path runs from the landing to the edge of the sidewalk. Where the street climbs too sharply for a plain walk, the game fits level treads, a handrail and stone along exposed faces. The drive has its own slope to follow both corners of the curb. A very steep street can still leave a steep driveway.

## On the high street

<p>
  <a href="showcase/rooftops/shop7.webp"><img src="showcase/rooftops/shop7.webp" width="49%" alt="Market entrances and front windows behind green striped awnings"></a>
  <a href="showcase/rooftops/shop13.webp"><img src="showcase/rooftops/shop13.webp" width="49%" alt="Outdoor seats on the sidewalk at a neighbourhood noodle shop"></a>
</p>

Look through the market windows to see the shelves. Round the corner, the restaurant has tables on the sidewalk. The sign, awning, stock and open space by the entrance all depend on the business and the width of its frontage.

## At the edge of town

<p>
  <a href="showcase/rooftops/woods.webp"><img src="showcase/rooftops/woods.webp" width="49%" alt="Mature woodland and individual tree crowns on the slope"></a>
  <a href="showcase/rooftops/fieldday.webp"><img src="showcase/rooftops/fieldday.webp" width="49%" alt="Sunlit grass and a poplar at the edge of a clearing"></a>
</p>

These two views are a short walk apart. Follow the shadow under the trees out into the clearing. The same ground surface carries the grass, scattered stones and low plants. Zooming back lets the larger patches of foliage take over as individual blades become too small to distinguish.

## Recreate the photographs

These are WebP copies of game frames rendered at **3840 × 2160** with DirectX 12. Select a photograph for the full file. The [source build](https://github.com/Jdiller-86/annex/tree/814c3df3731af56c4565d4b6959b438722124412) uses the default seed, 1764. Run this from the repository or pass the arguments after the second `--` directly to the desktop executable.

```sh
cargo run --release --locked -- --town --view -347,-253,70,29,22.5 --hour 15.4 --size 3840x2160 --clean --capture narrows.png
```

Keep the size, clean flag and capture option. Replace the city, camera and hour together for another view. Omit `--clean --capture narrows.png` to move the camera yourself.

| Photograph | City and camera |
| --- | --- |
| [River town](showcase/rooftops/narrows.webp) | `--town --view -347,-253,70,29,22.5 --hour 15.4` |
| [Downtown](showcase/rooftops/north.webp) | `--stress --view -260,-180,393,45,22.5 --hour 14.6` |
| [Waterfront](showcase/rooftops/night.webp) | `--stress --view -260,-180,900,45,35 --hour 20.5` |
| [Frontages](showcase/rooftops/ivy.webp) | `--town --view -398,-375,111,45,22.5 --hour 10` |
| [Roof detail](showcase/rooftops/fenway.webp) | `--town --view -367,-249,35,24,35 --hour 9.98` |
| [Front door](showcase/rooftops/reveal.webp) | `--town --view -414,-424,13,17,184 --hour 13.3` |
| [Hillside](showcase/rooftops/pathdown.webp) | `--spread --view 3754.2,-1781.2,6,19,282 --hour 10.5` |
| [Woodland](showcase/rooftops/woods.webp) | `--town --view 830,-470,120,29,168 --hour 13` |
| [Meadow](showcase/rooftops/fieldday.webp) | `--town --view 816,-468,37,14,145 --hour 14.4` |
| [Market](showcase/rooftops/shop7.webp) | `--town --view -151.68,-203.35,16,10,190 --hour 15.4` |
| [Restaurant](showcase/rooftops/shop13.webp) | `--town --view -204.51,-156.65,16,10,10 --hour 9` |

See [earlier camera positions](showcase/README.md) and [how the game was tested](verification.md).
