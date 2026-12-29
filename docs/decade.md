# Twelve years in Alder Bend

**Grow Alder Bend from 79,622 to 107,160 residents in twelve years.** The city paid every bill, trained a workforce for its first offices and ended with fewer overloaded streets than it started with. Recheck traffic after raising density. By year seven the first two lines carried more than 15,000 peak riders, yet 134 road segments were overloaded. A third line and three local metro stops brought the count down to 50.

## Start with the eastern market

Open Alder Bend from **Sample cities**, or start with `--alder` on the default basin, seed 1764. Pause the clock. Years below count from taking office, when the sample has already run for 81 months.

1. In [Trade](region.md) (**J**), survey an **Avenue** east to **Eston** and choose **Both**. The road cost $43,681. Selling 380 produce orders brought in $3,735 per month after the fee. Extra traffic and road upkeep reduced the initial gain in the city budget to $1,865.
2. Add a $180 bus stop about 52 m along the new road from Five Points. In [Transit lines](transit.md) (**T**), run **Eston Local** east along the main avenue from Civic Square through The Crescent and Five Points to that stop. Use the five existing stops near N 640, starting at E 557.
3. Connect the existing metro entrances in **West Works → Civic Square → Willow Park → Southbank → Five Points** as **South Loop**. Compare both lines at the same interval before resuming time. Pausing a named line keeps its stops out of automatic service.

| Both lines | Bus riders | Metro riders | Monthly line costs | Overloaded segments |
| --- | ---: | ---: | ---: | ---: |
| Paused | 0 | 0 | $0 | 172 |
| Every 20 minutes | 863 | 4,251 | $821 | 128 |
| Every 10 minutes | 1,550 | 7,092 | $1,642 | 108 |
| Every 5 minutes | 2,498 | 11,768 | $3,284 | 73 |

Peak riders are rounded and include both directions. Each increase also costs one month of the increase up front. The five-minute plan relieved the most streets and also left the best monthly budget, $272 ahead of the ten-minute plan.

## Expand in stages

- **Year 1.** Keep five-minute service. In [Districts](districts.md) (**P**), switch on Clean air in Orchard Vale and Water reuse in Civic Square. Average farm pollution fell from 5.63% to 3.19%. Water demand fell by 9,823 units. The programs added $3,926 per month and saved $1,572 on operations. Raise the West Works shopping strip between E −1160 and E −76 along N 640 to High. In **Council → Policies** (**C**), start Doorstep recycling. Build a power plant and a recycling centre east of Anchor Mills. Upgrade just the western part of northern Five Points housing (E 1460 to E 1696, N 820 to N 1132) to High. This keeps new housing, jobs and utility demand in balance.
- **Year 2.** The city was buying 4,500 units of power from Eston. To try a closure, clear the first stretch of the avenue from E 2028 N 1112 to E 2880 N 1664. Leave it out for one month. Eston stops trading and waives its fee. The bus stops running and its $450 monthly operating charge disappears. South Loop still runs. Rebuild the stretch for $12,183. Trade and the bus resume automatically. A local $8,000 power plant then brings imports back to zero until the town grows again.
- **Year 3.** Add two more power plants and a recycling centre near Anchor Mills, then raise the main shopping strip in Five Points to High. New shops need power before they need customers.
- **Years 4 and 7.** In year 4, extend a street 192 m east from E 2336 N −848 for $960. In each phase, add two power plants and a recycling centre along this street for $21,200. Raise southern Five Points housing to High in year 4, then northern Southbank housing and shops in year 7.
- **Year 5.** Extend the central avenue north from E 0 N 928 to E 0 N 1440. Build a high school at E 36 N 1024, a college at E −39 N 1056 and a school at E 36 N 1096. Start the Reading programme in **Council → Policies**. Raise Education funding to 125% under **Departments**. Zone both sides of the extension from N 1176 to N 1420 for medium offices. The workforce skills score rose from 12.44% to 32.27% within the year. Offices grew to medium density and employed 1,400 workers.
- **Year 8.** Build three metro entrances near Linden Quay, the Southbank shops and Anchor Mills. Run **Mills Link** every five minutes between the Civic Square and Five Points entrances of South Loop via these three new stops. The stations cost $19,500 and the line cost $2,219 to launch. Overloads fell from 134 to 74 once the line was running.
- **Year 10.** Spend another $19,500 on three unassigned metro entrances near E 1650 N 951, E 1752 N 319 and E 881 N −237. Named lines lost riders as automatic service picked up trips. Overloads fell from 75 to 53 at unchanged population.

| End of year | Residents | Jobs | Cash | Monthly surplus | Overloaded segments |
| --- | ---: | ---: | ---: | ---: | ---: |
| Arrival | 79,622 | 44,501 | $440,097 | $32,201 | 81 |
| 1 | 88,672 | 52,251 | $825,435 | $36,039 | 99 |
| 2 | 89,320 | 52,214 | $1,229,236 | $35,510 | 96 |
| 3 | 89,620 | 56,337 | $1,730,516 | $43,565 | 103 |
| 4 | 99,305 | 56,567 | $2,172,070 | $36,658 | 116 |
| 5 | 98,980 | 58,582 | $2,487,431 | $35,300 | 114 |
| 6 | 98,979 | 58,606 | $2,911,864 | $35,380 | 114 |
| 7 | 105,812 | 60,143 | $3,277,820 | $32,033 | 134 |
| 8 | 107,823 | 63,072 | $3,746,462 | $40,870 | 75 |
| 9 | 107,822 | 63,070 | $4,236,873 | $40,866 | 75 |
| 10 | 107,160 | 65,153 | $4,852,279 | $53,131 | 50 |
| 11 | 107,160 | 65,153 | $5,489,845 | $53,131 | 50 |
| 12 | 107,160 | 65,152 | $6,127,413 | $53,128 | 50 |

All 144 monthly settlements were positive. The city earned $5,964,267 in operating surplus and spent $276,951 on construction and launching services. No month ended with a utility warning. During the cut the power supply briefly fell below demand but stayed above the warning threshold.

## Reproduce the run

```sh
cargo test --release --locked -j2 --bin annex verify::decade::alder_bend -- --exact --ignored --nocapture --test-threads 2
```

The [headless test](../src/verify/decade.rs) uses normal player transactions and temporary saves. It restores a second copy during the closure and again half a tick before collection in year 8. At all 132 month ends after the first save, the original at 8× and the restored copy at 3× matched exactly on city state, ledger, utilities, environmental fields, traffic, freight and transit loads. The figures above are from one release run. Timing and placement can change them in manual play.
