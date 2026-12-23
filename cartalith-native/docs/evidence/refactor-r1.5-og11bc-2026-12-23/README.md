# OG-11b and OG-11c: the late repairs go over the date line, and one rule for the open sea

2026-12-23, branch `r1.5-og11bc`, from `r1.5-merge4` (`f7324c8d5`) with the recheck of LC-32 merged in. Ruling LC item 18. All figures are from this lane's own runs, quick release build, CPU.

- **On ordinary maps little moves.** Regions do not: 0 of 10 here, 0 of 50 in the check. Planets change now and then: 2 of 10 here (1 to 3 cells, at most 6 m); **9 of 25 in the check, at most 102 of 2 million cells, by at most 211 m**, one lake cell in all, no town.
  *(Corrected 2026-12-23 after the check, `../refactor-r1.5-og11bc-verify-2026-12-23/README.md`, findings 1 to 3; this line said "next to nothing".)*
- **It shows where a mountain belt or a small planet meets the date line:** up to 347 cells of 524 288, one to five tiny lakes at the line fewer.
- **Two switches, both off.** Planets: `seam_fit`, with LC-32. Regional maps: the rule moves them too, though barely, so it has its own, `largest_sea_open`.

## 1. What changed

| Row | Change | Where |
|---|---|---|
| **OG-11c** | **One open sea,** `cartalith_terrain::open_sea`, made once by `late::open_sea` before the breach and read by the breach and by `dry_active_craters`. Open is a sea joined to a pole row, round the planet, **or the largest one**. A second sea at a pole stays sea: it is never filled | S21b, a new line of the stage graph |
| | **The belt breach goes over the date line,** in both orders, corners included. Before, the edge column was a way off the map | `orogen::breach`, `beside4` |
| **OG-11b** | **Flank pits** are filled over the line (F-04) | `fill_edifice_flank_pits` |
| | **Dry craters read that open sea** (F-14). On a planet whose ocean touches no pole a crater was raised to the lowest way in from the pole, over its own rim | `dry_active_craters` |
| | **The question "one volcano or two": two, before.** The far half climbs to the map's edge and `EdificeFrame::from_volcanic_field` found a second volcano there, with its own radius, gullies and flanks. Now one | the frame, the flank mask, the zoomed tiles' gullies |

**The tiles do not ask the switch.** As LC-32's colour, they ask the volcano's own marks (`stands_over_the_line`), so a world made without it is drawn as before.

**Not taken: a flood basalt over the line.** It leaves no mark a finished world could be asked by, and drawing it on both sides for every planet would change today's maps. It needs a field in the volcano table, not a few lines.

## 2. What moves

`worlds.txt` (`tools/og11.rs`). Both arms of a planet have `seam_fit`, so this is these two rows alone. "Hard" is made to find it: 85 or 90 % land, or a planet 2 400 km round.

| | Worlds | Changed | Most cells, highest change | Lakes, all worlds, today's order | Causal order |
|---|---|---|---|---|---|
| **Ordinary planets** | 10 | 2 | 3, 6 m | 466 > 466 | 439 > 439 |
| **Ordinary regions,** 400 to 3 200 km | 10 | **0** | 0 | 1 263 > 1 263 | 1 202 > 1 202 |
| Hard: planets, 85 % land | 12 | 3 | 65, 303 m | 537 > 532 | 478 > 473 |
| Hard: planets 2 400 km round | 12 | 4 | 267, 794 m | 185 > 182 | 172 > 170 |
| Hard: both | 12 | 9 | 347, 1 048 m | 483 > 470 | 474 > 464 |
| Hard: regions, 85 % land | 24 | 1 | 16, 19 m | 2 086 > 2 086 | 2 052 > 2 052 |
| Hard: regions, 90 % land | 24 | 3 | 10, 15 m | 1 999 > 1 999 | 1 991 > 1 991 |

- **Both orders** move the same places, with other notches.
- **The lakes that go are 1 to 3 cells wide and lie at the line:** the repairs already remove such lakes everywhere else. Every other lake stays. The parked lake-loss row is untouched.
- **A high number is one cell,** where a notch was cut to the map's edge before and now is not, or the other way.
- **A second sea that touches the map only at the date line is no longer open** (the check, finding 2). The edge column made it so before. It touches no pole and is not the largest, so its shallows inside a mountain belt are a hollow now: on one planet 34 to 36
  cells of sea floor stand up to 122 m higher, all still under water, on another one cell. The water map calls such a sea a lake too.
- **The sea's rule changed** on 0 of these 20 ordinary worlds, but on 4 of the check's 25 planets, and on 9 of 36 hard planets (at most 35 274 cells); on 3 the ocean touched no edge (F-14's case). **No sea cell was lost on any world.** The breach never filled such a sea before either, on these: the depth guard of CB-4 held it.
- Regions: the largest sea lay inland on 2 and 3 of 24, up to 64 139 cells; what moves is a shore strip of at most 16 cells.
- **Settlements were not counted.** With `seam_fit` a planet's towns are laid out anew anyway (LC-32).

**A planet that was turned draws other gullies** (the check, finding 3). A world made without the switch is drawn as before as long as it lies as it was made. Turned ("Center landmasses"), a volcano over the new edge is one volcano now and not two: 20 of 40 small planets
(800 km round, 60 volcanoes) get other gullies in the zoomed tiles, on about 0.1 % of their cells; at the app's settings 0 of 30.

**My advice on the regional switch:** switch it on with `seam_fit`, so that there is one rule. Nobody will see it. (Both on since 2026-12-23: `../refactor-r1.5-seam-on-2026-12-23/README.md`.)

## 3. Pictures

`sheets/`, by the app's own route with its rivers (`tools/app_tiles.gd`), the date line in the middle, a red box round what differs; judged by script (`sheets.txt`), not looked at. **All three are hard cases: ordinary maps have next to nothing to show.**

| Sheet | Pixels clearly different: whole map, 8 times, 32 times closer | What it is |
|---|---|---|
| `planet.jpg` | 0.002, 0.13, 2.0 % | A 40 075 km planet with 85 % land: a belt crosses the line; five tiny lakes go |
| `small.jpg` | 0.001, 0.08, 0.7 % | A planet 2 400 km round |
| `dry.jpg` | 0.004, 0.08, 0.3 % | The same size with 85 % land |

## 4. Tests

- `open_sea::tests`: maps drawn by hand, planet and region. `seam_tests`: the breach, the flank pits, the frame and its gullies, the crater of a planet whose ocean misses the poles; each against the same thing inland or cut elsewhere, each with the old behaviour as its control.
- `stages::late::tests`, `stages::carve::tests`: each stage against the function it calls, on all eight settings of planet and switches. **This is what the LC-32 recheck wanted:** with the switch off the carve and the drying do nothing new, and a region does not read it.
- The far half in the tiles, the export session, the Sample panel, the crater lake and the landmark text: one test each.
- **Mutants** (`mutants.txt`, `tools/mutants.py`): 32, all killed; three only after the maps of two tests were made harder. Ten of the recheck's survivors are among them.

One tie: with corners, 1 of 48 rough patches differs in 6 cells when the planet is cut elsewhere, where two cells have the same height to the last bit.

## 5. Gates

Switches off, on `900b1ff59` (`gates.txt`):

- Tests, 0 failed: hydrology 92, terrain 636, engine 429 (JS goldens, layering, stage graph), `cartalith-godot` 2 543, `civ_it` 237, stage graph with trace 15, stage references 5.
- GT-bench CPU as given. GT-world: every recorded line the same, and 7 lines each for the five fields that came since. GT-coast 90 of 90. GT-save, io route, 4 passed.
- Clippy: one new, an argument list, given its `allow` afterwards with a comment set right; no code changed.

## 6. Left

- A flood basalt over the line (section 1). Lava flows and benches, and a maar's kept lake, still end there.
- Lake loss itself: parked, as ruled.
- The recorded traces have no row for S21b, on purpose: the records stand while the rule is off. Give it one when they are taken again at the switch-on.
- **Switching on:** `seam_fit` as LC-32's README says; `largest_sea_open` the same way (default, hidden row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`).
- `crater.own_age` and `volc.age_weathering` together with these: not run. No full suite, no graphics card, window, device or timing. The flood for the open sea runs once as before; on every world it is kept a little longer (one byte a cell).
