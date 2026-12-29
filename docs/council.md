# Running a growing town

Open **Sample cities → River town** for a small budget problem. Or choose **New city → Career** to grow from the first street. At 1× you get a minute per month. **Space** pauses time and **1**, **2** and **3** select 1×, 3× and 8×. A full day and night take 24 minutes at normal speed.

## Is the deficit temporary?

Press **U** for the advisor. It checks your actual roads, customers, schools, department budgets and debt. Clicking **Show on map** takes you to the affected area. You can inspect the problem before deciding how to respond.

1. Choose **Compare plans**. Look at the cost of holding tax rates, combining changes or holding department funding. A red shortfall tells you how much more you still need. A proposal can leave a gap when the city has too few safe savings.
2. Choose **Next 3 months**. The first row keeps your budget unchanged. Compare operating balances, population, jobs and utility shortages with the other rows. One-time grants count towards cash and stay out of operating income. Click a row for the change in jobs, the lowest cash balance and the number of plots affected by any shortages.
3. Choose **Review changes** to see the line items again. Confirm with **Apply** only when you are happy with the trade-offs. **Esc** closes the council. **F** shows the projected budget and the last settled month. **Y** shows the last two years of statements.

![A paused comparison of three budget plans against leaving the city alone](showcase/council/outlook.webp)

The first estimate uses current occupancy. It shows the balance if the bills came due now. The three-month preview runs the actual growth and settlement rules on private copies of your city. New households move in, utilities take on that demand, businesses employ workers, loans run down and grants are credited. The preview assumes you start no further projects or policies. A partial month ends on your next normal settlement date. The simulation stays paused and the preview does not spend money or change saves.

The suggested plan tries to close the present operating gap, favours smaller funding changes and penalises raising rates in weak markets. Read the preview before acting. A growing town can outgrow a perfectly sound budget cut. A utility cut must leave at least 10% spare on each affected road network at current demand. A combined plan checks the power supplied by waste incinerators as well. The advisor avoids relying on imported capacity for these cuts.

In the [recorded council session](results/0.7/council.json), a $1,054 monthly shortfall became a balanced operating budget at existing occupancy. The next three settlements earned $536, $1,098 and $1,109. A $35,000 Town grant brought cash to $182,623. The same plan left **258 plots short of power**. Opening the advisor again and raising electricity funding from 50% to 60% restored service for $15 per month. A new plant would have cost $8,000 up front.

## Who wants to build here?

**C** opens taxes. A base rate applies to each sector. Adjust the modest, middle and wealthy groups by up to four percentage points either way. The final rates run from 0% to 20%. Farms share the industry rate. Above 9%, rates also put pressure on occupancy.

High rates can shrink the tax base. In the [six-month test](results/0.7/taxes.json), River town started with 1,340 people. At 9% residential tax, 4,298 people lived there after six months. At 20%, the same town reached 2,680. A rate of 17% brought in the most residential tax at the six-month mark. In Metropolis that rate was 14%. Check the effect on demand and the rest of the city before choosing a rate.

Open **Demand** to look beyond the three summary bars. Positive numbers mean more interest in new space. Negative numbers mean the market has more space than buyers. An empty plot can stay empty even in a strong market. **V → Growth** shows which sites are ready, already building, at their limit or blocked. Select the specific plot for its reason.

| What you see | What to check | What to try |
| --- | --- | --- |
| Homes have no nearby work | **Job access** and the balance of workers and jobs | Join red homes to blue employment areas. If all streets connect, zone jobs nearer to homes. |
| Shops struggle | Customers, goods available and orders | Build housing within reach. Keep room for workshops or farms. Review taxes on shops. |
| Offices stay vacant | **Skills**, then school coverage and workload | Place schools near homes, add higher education and give residents time to train. Offices start at 12% citywide skills, grow at 30% and reach towers at 58%. |
| Demand is high but sites are blocked | **Growth**, **Traffic**, services and district height rules | Remove the specific constraint before zoning more land. Higher stages also need population, at least 400 for medium and 9,500 for high. |
| A busy street is holding back upgrades | Select the road and choose **Trace commutes** | Inspect the sending homes and employment areas. Try another connection, transit or a wider street. Local access and freight appear separately. |

![Tracing commuting trips through a road between homes and workplaces](showcase/council/trips.webp)

The trace shows estimated peak-hour flows. Trips are spread among job centres and routes. The simulation does not assign every inhabitant a fixed home and workplace. In the replay, a $960 street connected 339 previously unmatched workers and jobs. After four months the linked city had 4,662 residents and 2,227 jobs. The same save without the link still had 650 residents and 393 jobs. When growth filled the connection, widening and adding a parallel avenue let traffic spread out.

## What does the map mean?

Press **V**. The legend changes with the selected view. Read the city total, the colour labels and then a single plot. **Natural** restores the normal picture. Press **O** to cycle between all problem markers, urgent ones and none. A badge counts nearby addresses with the same issue. Zoom in to separate the group.

- **Power, Water and Waste** show demand and supply in the same units. Green streets in one part of town cannot supply a disconnected neighbourhood. Inspect the local need before expanding capacity. If the advisor offers a funding change, you can visit the network from the same card.
- **Education, health and other services** show access. A blue pin is a provider. Select it for workload and funded capacity. A nearby school may be too full or on a separate street network. **Skills** show what residents have already learned.
- **Noise, Pollution, Public health, Crime and Approval** describe different outcomes. Use the legend for the current view. A quiet-hours policy helps noisy streets but can cost shops customers. Clean industry cuts smoke at the cost of industrial demand.
- Open **Departments** in the council to set funding from 50% to 150% across eight budgets. Each point above 100% buys less capacity. A loan can pay for urgent construction. Review the instalments and payoff cost before committing.

![Education access, workload and the school pin in the same view](showcase/council/education.webp)

In this town, **Serving 1,340 · capacity 8,240** means that 1,340 people live in the school catchment. The current budget supports neighbourhoods with up to 8,240 residents. Both figures count residents of all ages. A red street outside the catchment can still need a closer school even when the city has spare capacity. Select the blue pin to inspect an individual school.

## Change a neighbourhood without starting over

- **Move a school or other public building.** Use **Select → Move building**. Compare the gain and loss of coverage before clicking a valid site. The move costs a quarter of the building price. Right-click cancels. Undo restores the previous site and cash. Transit stops keep their route references.
- **Change the scale of new housing.** With low-density homes selected, use **Mixed**, **Narrow** or **Wide**. The same 237 m frontage in the replay held 14 mixed, 17 narrow or 8 wide plots. Opposite the school, small homes later averaged 9.2 m across and large ones 14.7 m. Rezoning for density can eventually bring neighbouring small sites together. District architecture settings still apply.
- **Line up a road.** Use **R** and drag from an existing street. The guide measures the junction angle and marks 90° with a square. **G** toggles the grid and **Shift** frees the line while held. Check both ends before paying for a connection.
- **Check the next unlock.** Click your rank beside the date. A promotion pauses play, highlights the award and shows newly opened tools, policies and finance options. Press **Enter** to continue.

Try the [twelve-year Alder Bend exercise](decade.md) to see transit, education, offices and utility spending interact as the town grows.

## Design references

The [SimCity 4 Deluxe manual](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/24780/manuals/SIMC4DpcMAN%28ukeng%29_DDAM.pdf#page=30) describes sector advisers, different wealth markets and the influence of education on employment. In Annex those concerns share one council book where the player can inspect and price a proposed change. The [Rush Hour route query](https://community.simtropolis.com/omnibus/simcity-4/reference/a-review-on-rush-hour-r30/) informed the decision to start a commute trace from a selected street.

The [Cities: Skylines manual on info views](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/255710/manuals/CitiesSkylines-UserManual_EN.pdf#page=10) connects citywide service data to map coverage. Its [progression and policies](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/255710/manuals/CitiesSkylines-UserManual_EN.pdf#page=19) make a population threshold an opportunity to rethink a district. Annex pairs a local reading with each map key and introduces new decisions on illustrated promotion screens. The thresholds, supply rules, artwork and simulation here are specific to Annex.
