# Regional trade

Each edge of the 10.24 km square leads to a different town. The map seed
determines the names, customers, suppliers, volumes and prices. Each product
has one buyer. All three utilities have a supplier, with two competing towns
offering one of them.

## Try a connection

1. Pause River town and press **J**, or open **Guide** and choose **Regional
   trade**. Click **Map** to see the four destinations. Pick a row or a map
   sign. On the original map, Rainier to the west buys labor.
2. Choose **Survey a road**. Compare **Street**, **Avenue** and **Highway**.
   The gold line is a proposal. The estimate uses occupancy on the starting
   network at survey time. It shows export income after the fee and the share
   of that road's capacity needed for exports alone. Hover over the terms for
   the volumes and prices. Construction, upkeep and city operations are
   separate. **Cancel** spends nothing.
3. **Build** buys the entire route as one road edit. **Undo** reverses that
   edit. The road can also be widened, connected to new neighborhoods or
   removed in pieces using the normal tools.
4. Choose **Export**, **Import** or **Both**. The selected town and panel
   heading show the net monthly trade balance for that town and all towns
   respectively. **Off** ends the agreement while leaving the road in place.
   The controls change the projection immediately. Cash settles at month end.
5. Use **Gate** for a street-level visit. The lamps on a destination board
   are green for an active agreement serving that network and amber otherwise.
   **Load** takes you to a road carrying the trade. Compare total peak usage
   with **From trade** in the inspector. **F** opens the budget. Hover over
   **Regional trade** there to separate exports from imports and fees.

On the paused opening month of River town, the west street costs $27,304.
Its 839 residents support 69 orders at $10 each. After the $65 fee that
leaves $625/month in trade and adds 138 peak trips. The city's deficit
falls from $692 to $201 after accounting for maintenance and operations.
Buying recycling from Rainier can cover a local shortfall but adds expense
and traffic. Local capacity is always used first.

For a bigger trade-off, let an untouched River town reach the end of month
four, then pause. Survey streets east, north and west in that order. Import
power from Eston and export to Alder Pass and Rainier. The shortage clears
and the three agreements together net $3,854/month. The west street now
has 720 peak trips, or 169% of capacity. Try a wider road, a second
crossing, or suspending exports by choosing **Off**. A second crossing
can spread the load but cannot sell the same orders twice.

A road that ends at a gate continues into the landscape. Traffic passes the
town sign and follows the slope beyond it. Only the part inside the survey
boundary costs money, supports buildings and counts towards traffic demand.
A junction right on the boundary keeps its local turns.

## Draw a road yourself

Use **Draw road** or any ordinary road tool. Reach any buildable point on
the chosen edge, 5,120 m from the center. The **G** grid assists straight
and curved roads near the boundary. Hold **Shift** to suppress the grid.
An existing road or junction under the pointer still takes precedence.
**Edge** visits the middle of the selected boundary before a gate exists.

A crossing needs an actual junction within the normal join tolerance and
an arm leading inland. An isolated node or a road running along the edge
does not count. A corner has one destination. Connect the crossing to a
street or avenue serving zoned plots. Highways carry through traffic and
need a local street connection for frontage.

The survey tries up to 48 leading junctions on the network serving the most
plots. It searches a 64 m grid, checks slopes and bridge prices, straightens
safe sections, then runs the normal road quote and parcel checks. It does
not automatically move buildings, adjust frontages or relocate stops.
It can miss a narrow pass or a cheaper alignment. Extend the network by
hand and try again if the search finds no route. Joining additional road
networks or letting the city grow can change the final trade volumes.

## How the figures work

| Neighbor buys | Local occupancy needed for one monthly order |
| --- | --- |
| Labor | 12 residents |
| Services | 5 commercial jobs |
| Goods | 4 industrial jobs |
| Produce | 1 farm job |

- A town buys up to 280–520 orders at $6–10 per order. Only residents
  and jobs on connected streets count. Orders are rounded down.
- Each supplier offers 3,000–6,000 units of power, water or recycling for
  $13–22 per 100 units. Purchases cover only the whole units missing on
  connected networks. Lower rates fill first. An equal rate uses north,
  east, south, west order. The invoice rounds up to whole dollars.
- Each open agreement costs $65 per month, even when idle. All crossings
  to that town share one fee and one set of limits. Separate road networks
  share imports in proportion to their shortages. Islands without a road to
  that supplier get nothing.
- An order adds two peak trips. Imports add one trip for every 16 units or
  part thereof. These are statistical flows. They follow the road model's
  travel-time splits between local users and reachable gates. Street,
  avenue and highway capacities are 425, 1,450 and 4,200 trips respectively.
  Additional crossings can spread the same orders across multiple routes.
  The regional map highlights roads carrying trade in mint and uses red for
  overload. Total traffic also affects operations and development.
- Losing the last connection to a zoned plot suspends that town's
  agreement. Fees, shipments and traffic stop. Reconnect to resume or
  choose **End deal**. Like tax rates, agreements survive construction undo.
  Undo preserves cash already earned or spent at month end.

## Persistence and verification

Save version 1 stores only the optional four-entry `city.trade` array in
north, east, south, west order. It is omitted when all agreements are off.
Older slots open with trade off, including cities that already have a road
to the edge. Markets, crossings, quotes, flows and bills are derived. A
survey is transient. Physical gantries require at least 34 m of approach.
The map and panel still recognize shorter roads.

Run the regional model, save and UI checks from the project root with
`cargo test --locked --release -j 2 region:: -- --test-threads 2`.
The optional GPU check writes offscreen views under `artifacts/region`.

```sh
cargo test --locked --release -j 2 capture_regional_trade -- --ignored --test-threads 2 --nocapture
cargo run --locked --release -j 2 -- --town --camera map --panel region --minimap --size 800x540 --capture artifacts/region/11-compact.png
```
