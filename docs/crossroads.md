# Crossroads

Choose **Sample cities → Crossroads** on the title screen, or **Help → Visit a sample city** while playing. Or run the following command from the repository.

```sh
cargo run --release --locked -- --crossroads
```

Alder Bend has grown across the expressway. The city has 153,373 residents, 62,661 jobs and 4,544 built plots. Two export routes cross the mountains and the bay. Fifteen districts have local plans. Two metro lines and two bus lines carry more than 20,000 peak-hour riders.

## Get people onto the trains

The city opens paused so you can compare two plans at the same population. The Market Line is still running its original timetable.

1. Click **Metro · 3,120 left behind**. Alternatively open **Transit lines** with **T**, then select **Market Line**.
2. Look at the orange sections between stops. Choose **Edit line**. Compare the charge and monthly bill for **10 min** and **5 min** departures.
3. Choose **5 min → Apply changes**. At the starting population, the queue falls to zero and the number of overloaded street segments falls from 183 to 85. The extra service costs $2,050 up front and $2,050 more each month.
4. Check **Traffic** to find the remaining bottlenecks. Close Lines with **T**, then use **Undo** to recover the initial cost and restore the original schedule. Keep the simulation paused for a direct comparison.

## Try a different route

Between the two diamonds, the central overpass crosses the highway without access ramps. Start with `--crossroads --camera market` to frame it. Press **I** and select **Diamond**. Move the cursor over the centre of the overpass. The quote shows how much of the existing infrastructure is reused. Click to install the ramps for $8,839. Check Traffic and the regional routes. A shorter drive to the highway can attract traffic through local blocks. In this sample the number of overloaded segments rose from 183 to 219.

Press **J** to compare Alder Pass and Rainier. Locate a gate and check which roads carry exports. Turn one agreement off while paused to measure the change in the traffic map and budget. Choose **Export** again to restore the deal.

Use **P** to compare neighbourhoods at the same population. A program's monthly expense and the number of eligible plots appear in the district panel. A style change preserves the population. Press **Space** when you are ready to see how the city grows.

## Camera stops

| Add to `--crossroads` | View |
| --- | --- |
| `--camera street` | The civic avenue at street level |
| `--camera flyover` | The northern diamond and approaching queues |
| `--camera approach --hour 18.5` | Traffic on the expressway after sunset |
| `--camera causeway --hour 17.4` | The western crossing toward Rainier |
| `--panel transit` | All four routes with the timetable controls |

Press **F10** for a clean photo. **Shift+F10** keeps the interface in the shot. Use **F5** to save in the current city slot. The [expansion replay](districts.md#reproduce-the-gpu-playtest) tests both transport choices and checks the restored city and finances.
