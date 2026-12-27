# Twelve years in Alder Bend

You can grow the sample beyond 100,000 residents and finish with fewer overloaded streets than you started with. **Check the traffic map again after raising density.** By the seventh year, the first two lines were carrying over 15,000 peak riders together, yet 141 road segments were over capacity. Adding Mills Link and then filling gaps in automatic coverage brought that count down to 53.

## Start with the eastern market

Open Alder Bend from **City → New city or sample**, or start with `--alder` on the default basin, seed 1764. Pause the clock. Years below count from taking office, when the sample has already run for 112 months.

1. In [Region](region.md) (**J**), survey an **Avenue** east to **Eston** and choose **Both**. The road cost $43,681. Selling 380 produce orders brought in $3,735 per month after the fee. Extra traffic and road upkeep reduced the initial gain in the city budget to $2,095.
2. Add a $180 bus stop about 52 m along the new road from Five Points. In [Lines](transit.md) (**T**), run **Eston Local** east along the main avenue from Civic Square through The Crescent and Five Points to that stop. Use the five existing stops near N 640, starting at E 557.
3. Connect the existing metro entrances in **West Works → Civic Square → Willow Park → Southbank → Five Points** as **South Loop**. Compare both lines at the same interval before resuming time. Pausing a named line keeps its stops out of automatic service.

| Both lines | Bus riders | Metro riders | Monthly line costs | Overloaded segments |
| --- | ---: | ---: | ---: | ---: |
| Paused | 0 | 0 | $0 | 123 |
| Every 20 minutes | 826 | 3,638 | $821 | 102 |
| Every 10 minutes | 1,501 | 6,241 | $1,642 | 84 |
| Every 5 minutes | 2,060 | 9,827 | $3,284 | 58 |

Peak riders are rounded and include both directions. Each increase also costs one month of the increase up front. The five-minute plan relieved the most streets. The ten-minute plan left $326 more in the monthly city budget.

## Expand in stages

- **Year 1.** Keep five-minute service. In [Districts](districts.md) (**P**), switch on Clean air in Orchard Vale and Water reuse in Civic Square. Average pollution across the farms fell from 5.64% to 3.19%. Water demand fell by 8,366 units. The programs added $3,512 per month, partly offset by $1,339 saved on operations. Build a recycling centre east of Anchor Mills. Raise the northern housing and main shopping strip in Five Points to High.
- **Year 2.** The city was buying 1,149 units of power from Eston. To try a closure, clear the first stretch of the avenue from E 2028 N 1112 to E 2880 N 1664. Leave it out for one month. Eston stops trading and waives its fee. The bus stops running and its $450 monthly operating charge disappears. South Loop still runs. Rebuild the stretch for $12,183. Trade and the bus resume automatically. A local $8,000 power plant then brings imports back to zero.
- **Years 4 and 7.** In year 4, extend a street 192 m east from E 2336 N −848 for $960. In each phase, add two power plants and a recycling centre along this street for $21,200. Raise southern Five Points housing to High in year 4, then northern Southbank housing and shops in year 7.
- **Year 8.** Build three metro entrances near Linden Quay, the Southbank shops and Anchor Mills. Run **Mills Link** every five minutes between the Civic Square and Five Points entrances of South Loop via these three new stops. The stations cost $19,500 and the line cost $2,219 to launch. Overloads fell from 141 to 120 with automatic coverage and to 80 with the line.
- **Year 10.** Spend another $19,500 on three unassigned metro entrances near E 1650 N 951, E 1752 N 319 and E 881 N −237. Named lines lost riders as automatic service picked up trips. Overloads fell from 86 to 53 at unchanged population.

| End of year | Residents | Jobs | Cash | Monthly surplus | Overloaded segments |
| --- | ---: | ---: | ---: | ---: | ---: |
| Arrival | 65,349 | 43,395 | $483,229 | $37,385 | 65 |
| 1 | 80,721 | 50,242 | $967,223 | $46,198 | 86 |
| 4 | 90,865 | 52,144 | $2,623,865 | $48,132 | 100 |
| 7 | 99,332 | 55,503 | $4,342,520 | $48,675 | 141 |
| 8 | 102,448 | 57,056 | $4,947,826 | $52,274 | 86 |
| 10 | 103,027 | 58,047 | $6,250,614 | $57,983 | 53 |
| 12 | 103,027 | 58,048 | $7,642,217 | $57,986 | 53 |

All 144 monthly settlements were positive. The city earned $7,316,095 in operating surplus and spent $157,107 on construction and launching services. No month ended with a utility warning. During the cut the power supply briefly fell below demand but stayed above the warning threshold.

## Reproduce the run

```sh
cargo test --release --locked -j2 --bin annex verify::decade::alder_bend -- --exact --ignored --nocapture --test-threads 2
```

The [headless test](../src/verify/decade.rs) uses normal player transactions and temporary saves. It restores a second copy during the closure and again half a tick before collection in year 8. At all 132 month ends after the first save, the original at 8× and the restored copy at 3× matched exactly on city state, ledger, utilities, environmental fields, traffic, freight and transit loads. The figures above are from one release run. Timing and placement can change them in manual play.
