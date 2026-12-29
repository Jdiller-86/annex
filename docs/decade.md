# Twelve years in Alder Bend

You can grow the sample beyond 100,000 residents and finish with fewer overloaded streets than you started with. **Check the traffic map again after raising density.** By the seventh year, the first two lines were carrying nearly 17,000 peak riders together, yet 121 road segments were over capacity. Adding Mills Link and then filling gaps in automatic coverage brought that count down to 64.

## Start with the eastern market

Open Alder Bend from **Sample cities**, or start with `--alder` on the default basin, seed 1764. Pause the clock. Years below count from taking office, when the sample has already run for 73 months.

1. In [Trade](region.md) (**J**), survey an **Avenue** east to **Eston** and choose **Both**. The road cost $43,681. Selling 380 produce orders brought in $3,735 per month after the fee. Extra traffic and road upkeep reduced the initial gain in the city budget to $1,955.
2. Add a $180 bus stop about 52 m along the new road from Five Points. In [Transit lines](transit.md) (**T**), run **Eston Local** east along the main avenue from Civic Square through The Crescent and Five Points to that stop. Use the five existing stops near N 640, starting at E 557.
3. Connect the existing metro entrances in **West Works → Civic Square → Willow Park → Southbank → Five Points** as **South Loop**. Compare both lines at the same interval before resuming time. Pausing a named line keeps its stops out of automatic service.

| Both lines | Bus riders | Metro riders | Monthly line costs | Overloaded segments |
| --- | ---: | ---: | ---: | ---: |
| Paused | 0 | 0 | $0 | 151 |
| Every 20 minutes | 859 | 4,037 | $821 | 121 |
| Every 10 minutes | 1,534 | 6,796 | $1,642 | 99 |
| Every 5 minutes | 2,387 | 11,152 | $3,284 | 68 |

Peak riders are rounded and include both directions. Each increase also costs one month of the increase up front. The five-minute plan relieved the most streets and also left the best monthly budget, $56 ahead of the ten-minute plan.

## Expand in stages

- **Year 1.** Keep five-minute service. In [Districts](districts.md) (**P**), switch on Clean air in Orchard Vale and Water reuse in Civic Square. Average pollution across the farms fell from 5.63% to 3.19%. Water demand fell by 9,410 units. The programs added $3,811 per month, partly offset by $1,505 saved on operations. Build a power plant and a recycling centre east of Anchor Mills. Raise the northern housing in Five Points to High.
- **Year 2.** The city was buying 4,500 units of power from Eston. To try a closure, clear the first stretch of the avenue from E 2028 N 1112 to E 2880 N 1664. Leave it out for one month. Eston stops trading and waives its fee. The bus stops running and its $450 monthly operating charge disappears. South Loop still runs. Rebuild the stretch for $12,183. Trade and the bus resume automatically. A local $8,000 power plant then brings imports back to zero until the town grows again.
- **Year 3.** Add two more power plants and a recycling centre near Anchor Mills, then raise the main shopping strip in Five Points to High. New shops need power before they need customers.
- **Years 4 and 7.** In year 4, extend a street 192 m east from E 2336 N −848 for $960. In each phase, add two power plants and a recycling centre along this street for $21,200. Raise southern Five Points housing to High in year 4, then northern Southbank housing and shops in year 7.
- **Year 8.** Build three metro entrances near Linden Quay, the Southbank shops and Anchor Mills. Run **Mills Link** every five minutes between the Civic Square and Five Points entrances of South Loop via these three new stops. The stations cost $19,500 and the line cost $2,219 to launch. Overloads fell from 121 to 81 once the line was running.
- **Year 10.** Spend another $19,500 on three unassigned metro entrances near E 1650 N 951, E 1752 N 319 and E 881 N −237. Named lines lost riders as automatic service picked up trips. Overloads fell from 80 to 61 at unchanged population.

| End of year | Residents | Jobs | Cash | Monthly surplus | Overloaded segments |
| --- | ---: | ---: | ---: | ---: | ---: |
| Arrival | 74,771 | 47,962 | $535,962 | $44,061 | 70 |
| 1 | 92,736 | 49,196 | $960,239 | $38,877 | 93 |
| 4 | 101,766 | 53,595 | $2,516,253 | $47,034 | 101 |
| 7 | 108,144 | 54,688 | $4,159,672 | $44,543 | 121 |
| 8 | 110,139 | 57,433 | $4,774,509 | $53,104 | 80 |
| 10 | 111,876 | 61,252 | $6,162,656 | $64,342 | 64 |
| 12 | 111,875 | 61,252 | $7,706,864 | $64,342 | 64 |

All 144 monthly settlements were positive. The city earned $7,357,209 in operating surplus and spent $186,307 on construction and launching services. No month ended with a utility warning. During the cut the power supply briefly fell below demand but stayed above the warning threshold.

## Reproduce the run

```sh
cargo test --release --locked -j2 --bin annex verify::decade::alder_bend -- --exact --ignored --nocapture --test-threads 2
```

The [headless test](../src/verify/decade.rs) uses normal player transactions and temporary saves. It restores a second copy during the closure and again half a tick before collection in year 8. At all 132 month ends after the first save, the original at 8× and the restored copy at 3× matched exactly on city state, ledger, utilities, environmental fields, traffic, freight and transit loads. The figures above are from one release run. Timing and placement can change them in manual play.
