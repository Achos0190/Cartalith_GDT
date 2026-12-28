# Independent check of `r1.5-c11`: lava course, height limit, craters, lava per style (2026-12-27)

Checked: `f629b18e2` (A), `f7441b74c` (B), `f9f669b5a` (C), `164e2d9f4` (D) on base `8cbe0a3d6`, by someone who did not build them. No product code changed; every patch was made for a scratch build and put back.
Worlds: 25 of my own (seeds 5501 to 5525: 13 regions of the World Structure kinds, 6 ordinary maps, 6 planets) and 17 of the builder's (his 15 "volcanic" ones, 24601, 123456), all at the app's defaults and 1,024 cells unless said; five of mine again at 2,048.

## Verdicts

| Switch | Fit to go live? |
|---|---|
| A `volc.lava_course` | **Yes.** A few flows still climb (3 %, against 22 % today), and lava still crosses lakes, as today |
| B `volc.height_limit` | **Not yet.** The cause is right and the heights are right. But on ordinary maps it re-shapes the land of the whole map a little, and that alone moves up to a quarter of the towns. That is a side effect and should be taken out first. The owner should also decide on the sinking islands, with the sea floor |
| C `civ.crater_keep_out` | **Yes.** It works everywhere it was tried and does little on real worlds |
| D `lava_style` | **Works; the owner should first see Night and Tanaka relief**, where lava is faint. No sheet shows either |

## 1. All four off

All six gates equal the values in the brief (GT-bench CPU, GPU and planet, GT-lod, GT-export, GT-info). Stage references 5 passed, `g1` 5, the `fh` run 7. GT-world: 1,925 lines unchanged, 21 new, all with the switch off.

## 2. A: lava

Young flows (volcano under 10,000 years, fissure walls left out), on the finished ground, height read every tenth of a cell along the flow:

| | Off | Lava course on | All on |
|---|---|---|---|
| My 25 worlds: flows / climb over 50 m / over 100 m / worst | 303 / 72 / 62 / 743 m | 323 / 5 / 1 / 496 m | 245 / 2 / 1 / 124 m |
| His 17 | 234 / 45 / 36 / 1,759 m | 294 / 12 / 7 / 558 m | 151 / 4 / 4 / 152 m |
| Mine at 2,048 cells (5 worlds) | 126 / 20 / 10 / 904 m | 120 / 2 / 0 / 97 m | 99 / 0 / 0 / 47 m |

- **"1 of 662" is too good: it is 17 of 617.** The builder reads the height only at the flow's stored points, which on a coarse grid are kilometres apart; what lies between them is not seen (7106, one volcano: he has 25 and 43 m, the same two flows climb 80 and 86 m). All 8 that climb over 100 m are on maps with cells over 3 km. On cells under 3 km: 7 of 405, the worst 86 m.
- Length and width stay inside the cited spans. Regions, all on, middle and longest: scoria cones 2.4 and 8.0 km, stratocones 2.5 and 7.8 km, shields 10.7 and 43 km; width 0.31, 0.47 and 0.99 km; largest area 134 km2 (Mauna Loa 1950: 112). At 2,048 cells: 2.3, 2.7 and 12.7 km. One world at both sizes is not one land, so only the spans can be compared.
- **Sea:** every flow that ends at the sea ends under water, all on at a middle depth of 67 m (187 m today). Good.
- **Lakes: lava does not stop at a lake that lies above the sea.** `walk` only asks for the sea level. 40 of 396 flows run partly over a lake, 22 for more than half their length (77 and 28 of 537 today). An old gap, made smaller here, that the builder does not mention.
- With the course on 15 flows turn by more than 90 degrees in one step (none today). Rare; seen in the numbers, not judged by eye.
- No flow reached the date line on 6 planets, so a flow across it was **not** seen.

## 3. B: heights

**The cause is right:** a drawn metre became `0.9 / (1 - sea level)` metres. **It is repaired at the conversion** (`place_sized_volcano`) **and there is a clamp as well** (highest per kind). On ordinary maps (sea level 0.42) the conversion is unchanged, so there only the clamp works: 32 of 79 scoria cones and 3 of 19 stratocones stood over it, none after. 20 of the 79 scoria cones then have exactly the same height, 735 m at the tip.

| Newly built height, metres, middle / highest | Off | On |
|---|---|---|
| Ordinary, scoria / strato / shield | 655 / 1,518, 3,586 / 8,833, 3,628 / 6,595 | 486 / 735, 3,586 / 4,819, unchanged |
| His 15 high-sea worlds | 1,965 / 6,164, 8,225 / 51,404, 3,758 / 55,384 | 520 / 738, 3,354 / 4,905, 1,586 / 10,201 |

### Why towns move on ordinary maps: a changed normalisation, not the lower volcanoes

After erosion, ordinary maps get a **land curve** (`LandCurve`, gamma and top) that is fitted to the whole map, and **its top is the highest land, which may be a volcano**. Lower that volcano and the curve changes for every cell of land. I ran the pipeline with the two effects apart (`measure/cause.txt`):

| World | Curve (gamma, top) | Towns moved: both | only the volcanoes lower | only the curve changed |
|---|---|---|---|---|
| 24601 | 4.860, 1.266 > 4.964, 1.243 | 13 of 44 | **0** | **13** |
| 123456 | 3.831, 1.229 > 4.117, 1.139 | 11 of 46 | 6 | 10 |
| 5516 | 8.0, 1.193 > 8.0, 1.126 | 10 of 42 | 3 | 8 |
| 5519 | 3.762, 1.299 > 3.782, 1.291 | 12 of 48 | 6 | 12 |
| 5518 | gamma in the fourth decimal | 1 of 45 | 1 | 1 |
| 5514, 5515, 5517 | the same | 0 of 130 | 0 | 0 |

- No random draw shifts: before the curve, not one cell off the volcanoes differs. The sea level stays 0.42.
- **How far the land moves away from volcanoes:** over 50 km from any cone the middle change is 0.3 to 0.7 m, 95 % under 1.2 to 6 m, a few cells up to 244 m. Small, but over most of the map, and town placement is that sensitive. The towns that move with the volcanoes alone are mostly far from them too (70 to 419 km on 123456); most likely through rivers and the ranking of places, which I did not trace.
- The builder's README says the towns "follow the changed ground". On 24601 none does so because of a volcano.
- **Suggested, not built:** fit the curve without the volcanoes, or keep the curve that the unlimited heights give. The table says that would leave 24601 as it is, and 0 to 6 towns moving on the other four.
- World Structure maps have no such curve. There the sea level is solved again, which moves the far land by 3 to 162 m and 201 of 335 towns on the 13 worlds where it changes noticeably; on the other 21, 102 of 729.

### Islands

Confirmed: on his 15 worlds volcanoes above the sea fall from 191 to 67 (he counted 186 to 67). Islands 267 > 239, of 40 cells or more 145 > 136, towns 335 > 325, people 1.34 > 1.28 million; the share of land stays. On my 12 high-sea worlds: 155 > 87 volcanoes, islands 469 > 463, towns 636 > 637. So mostly the volcanoes sink, not the towns. New land comes up elsewhere because the sea level drops (up to 3,100 cells away from any cone, on 9601).

### The sea floor

True, and worse than said: 32 km deep on 5501, 43 to 66 km on three of my planets, 72 km on his own 9419 and **77 km** on a supercontinent (5513). Where the sea level is over 0.65, mostly a third to 98 % of the sea is over 11 km deep; ordinary maps reach 3 to 5 km and have none. The cause is the same factor, on the reading side: ground below the sea is read with the land's metres (`peak / (1 - sea)`), which grow as the sea level rises. It is not the volcano stamp's own error, so B does not touch it. The planets' part already has a line in `OUTSTANDING_WORK.md`.
Correcting it would mean a metre scale of its own below the sea (for example sea level to the floor = a chosen depth), in one function, and then moving every reader to it: the sea's colours by metres and the pale coast edge (`RenderCtx::sea_depth`, `coast_edge_fall`), the Sample readout, lava benches, the arc shelf of the mountain belts, and about 36 files that repeat the formula. It changes the sea's colours on every such map, and volcanoes on the sea floor would then need their feet placed again, which may bring islands back. **So the islands and the sea floor are best decided together.**

## 4. C: towns and craters

- **Reaches every pass:** first placement, junction hamlets, villages, Seed villages, Auto-populate and the hamlets of a recovery run. Tried on six worlds by putting craters under the towns that are there (`measure/fixtures*.txt`): last eruption 20 years ago, and 499,999: every settlement in a zone goes (52, 19, 10, 51, 51, 55 to 0). A caldera with a lake: 3, 2, 1 and 1 to 0. **Craters over the date line** (three planets): 3, 3 and 2 to 0.
- **Dead (500,001 years):** on good soil the towns stay (166 of 171 on six worlds); on poor soil most go, the rest find a better cell of the same crater.
- **Definition:** living means the last eruption under 500,000 years ago (Davidson and De Silva 2000, about stratocones and other long-lived volcanoes). It is sourced, but it is applied to scoria cones too, which erupt once. That only makes the rule stricter. "Fertile" means as good as the world's middle soil, which can be next to nothing (0.003 to 0.08 on a scale to 1); the builder says so.
- **Pinned and hand-placed towns stay**, in the real library: 45 towns with 16 of them in a zone, and one put down inside a crater, are all there after a recompute, and the hand-placed one after generating again. Auto-populate replaces every town by design, that one too.
- A recovery run founds no hamlet if its place is barred; it does not look for another.
- **Useless without B? No, and hardly more useful with it.** On my 25 worlds it is the other way round from the builder's: without B 1 town by a living crater and 2 in dead ones, with B none. On his 17: without B 0 and 1, with B 2 and 1. With the rule all are 0. It moves 0 to 2 towns a world.

## 5. D: lava per style

- All 18 styles were drawn off and on. Satellite relief is equal to the bit on screen, tiles and export; the 17 others change in all three. The 3D view's tiles equal the 2D tiles in every style.
- Tiles and export at one scale: the change lava makes agrees (correlation 0.66 to 0.88 in four styles, middle difference 2 to 4 of 255).
- Lava against the ground it covers (OKLab times 100, middle; two close-ups; about 2 is just visible):

| Style | | Style | | Style | |
|---|---|---|---|---|---|
| Cel / Toon | 15.1, 17.2 | Watercolor | 9.9, 12.6 | Vintage atlas | 7.2, 7.1 |
| Village | 13.1, 15.4 | Default | 9.2, 10.8 | Print | 7.6, 9.6 |
| Antique | 10.9, 9.6 | Imhof | 9.2, 7.5 | Ink wash | 6.5, 7.3 |
| Natural Vibrant | 10.1, 12.7 | Atlas | 8.5, 9.3 | Blueprint | 6.0, 8.2 |
| Ink | 9.7, 12.8 | Nautical, Woodcut | 8.3 to 9.4 | **Night** | **4.8, 5.5** |
| | | | | **Tanaka relief** | **6.6, 5.4** |

- "Night is the exception" is not the whole of it: Tanaka relief is about as faint, and against the ground beside the flow fainter still.

## 6. All four on

- **Cliffs:** no new kind. The steepest step between two land cells falls on most high-sea worlds (5525: 6,318 > 2,810 m) and stays the same or within 3 % on the others; steps over 1,000 m become fewer or stay (5501: 571 > 84), but for 5510 (353 > 364).
- **Sea to land beyond a cone:** none to speak of on ordinary maps (0 to 6 cells); on high-sea maps the coast shifts everywhere as the sea level drops (see 3).
- **Date line:** the step over it is the same off and on, on all six planets.
- **Rivers that climb over 50 m from one cell to the next:** as many or fewer on 40 of 42 worlds; one more on 5513 (72 > 73). On his planet 9419 (256 cells, sea level 0.89, ground 72 km deep) it goes from 4 to 6, and the worst from 778 to 2,899 m, by the height limit; I did not trace it.
- **Old project:** a copy of a saved world opens and saves again with its land unchanged. The one new key in it, `young_after_ice`, is C-7's, not this branch's. Generated again with all on: 9601 moves 13.5 % of its land by over 10 m, towns 17 > 16; the other project not one cell.
- **Time** (seconds, middle and range; the machine was busy with other work):

| | Land, off | Land, on | Settlements, off | on |
|---|---|---|---|---|
| 5504, 1,024 | 3.23 (2.84..4.71) | 3.21 (2.81..4.44) | 2.45 (2.38..3.54) | 2.62 (2.29..2.67) |
| 5515, 1,024 | 3.83 (2.92..4.16) | 3.94 (3.25..4.61) | 4.15 (3.47..4.92) | 3.63 (3.33..4.66) |
| 5504, 2,048 | 18.17 (14.67..20.17) | 15.39 (15.01..19.78) | 7.37 (7.25..8.02) | 8.67 (5.39..9.19) |
| 5515, 2,048 | 16.10 (14.86..18.11) | 16.88 (14.91..19.02) | 8.76 (7.19..10.83) | 7.41 (6.03..9.29) |

  No difference that can be told from the noise.

## 7. The two untested wires, and rules put back

- **Recovery hamlets:** three worlds, a cone put under the places a recovery run founds. Rule off: 1, 1, 2 founded in a zone. On: 0, 0, 0. With the wire cut: 1, 1, 2 with the rule on. **Red.**
- **The screen's volcano table:** the screen changes with `lava_style` in every style but Satellite relief. With the wire cut it does not, while the tiles still do. **Red.**
- Both wires work. **Neither has a test in the suite.**
- Two rules reverted by me: a shield without a highest: control 1 passed, reverted 1 failed; no zone round a living crater: control 5 passed, reverted 3 failed.

## 8. Sheets

Every frame drawn again with my own library and compared by script. All 18 sheets of the before-and-after kind have "off" on the left and "on" on the right, none is blank. On the town sheets each ring stands on a town of the world of its own side. The 8 style sheets: right way round in seven; on Satellite relief both sides are alike, as they should be (first row of each compared). `9104c_sat` shows alike pictures that differ only in the rings, as the README says. The builder's own `measure/sheets.txt` has 9 lines "BAD" that his README does not mention; I looked into them: open water where the islands sank, and those town pictures. No fault.

## Claims that were wrong or loose

1. Towns on ordinary maps "follow the changed ground": it is the refitted land curve.
2. "1 of 662 flows climbs": 17 of 617, once the ground between the stored points is read.
3. Sea floor "up to 30 km": up to 77 km.
4. "By a living crater, today's heights: 0": true of his worlds, not in general.
5. Night the only faint style: Tanaka relief too.
6. Not said: lava runs over lakes.

## Not run

The full suite, GT-coast, a device, a lava flow across the date line (none came up), the climbing river of 9419, and the last two rows of each style sheet.

`tools/` has the harness (`wire.py`, `v11.rs`), the scratch library (`dll.py`), the runs in the real app without a window (`on_v.gd`) and the readers; `measure/` the results.
