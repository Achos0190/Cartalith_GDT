# Check of OG-11b and OG-11c: the late repairs over the date line, one rule for the open sea

2026-12-23, branch `r1.5-og11bc-verify` on `r1.5-og11bc` (`3ac953389`). I built none of it. All figures are from my own runs and my own worlds (`tools/ogv.rs`; seeds no lane used), quick release build, CPU. No source file is changed here. No picture was opened.

**MERGE, with both switches off.** They move nothing. Switched on, they do what the README says, in both orders, and with the crater and volcano ages. Its "next to nothing" is a little too modest for planets (finding 1).

## 1. Findings

| # | How bad | What |
|---|---|---|
| 1 | low, text | **Ordinary planets move more often than the README says.** It has 2 of 10, at most 3 cells and 6 m. Mine: 9 of 25 in the new order, 8 of 25 in today's, at most 102 cells and 211 m. One lake cell in all goes; no town moves, none is renamed. Regions: 0 of 50 |
| 2 | low | **A second sea that touches the map only at the date line is no longer open.** Before, the edge column made it so. It is neither polar nor the largest, so its shallows inside a mountain belt are now treated as a hollow: 34 to 36 sea-floor cells higher, by at most 122 m, all still under water, on one planet (and one cell on another). The water map calls that sea a lake, so the rule agrees with it. The README says "the rule changed on 0 of the 20 ordinary worlds"; on mine it did on 4 of 25 planets |
| 3 | low, text | **"A world made without it is drawn as before" holds for a world as it was made, not for a turned one.** On small planets (800 km, 60 volcanoes), 20 of 40 turned worlds get other gullies in the zoomed tiles, on about 0.1 % of their cells, because a volcano over the new edge is now one. At the app's settings: 0 of 30. It is the correction the owner said yes to with LC-32 |
| 4 | low, a gap | **No test has a sea that touches only the south pole** or only the far sides of a region: a rule that looks at a sea's first cell alone passes every test (section 7). My 400 rough maps hold the code itself |

## 2. Off is off

Ten worlds (seven regions, three planets; 60 fields, all places, roads, lanes, 13 layers), the branch against its base `38419f500`, **in both orders**, the new one with both ages on: identical, 4 063 and 4 032 lines. The only new line is the parameter itself.

## 3. The open sea

**The rule is right** (`seas.txt`). Ten seas of my own and 400 rough maps, each on a planet and a region, with and without "the largest", against my own second writing of the rule: no difference. On planets also against the water map: its ocean is always
open, and what is open and no ocean always touches a pole.

| Sea | Answer on a planet |
|---|---|
| Two oceans, both off the poles | the larger is open, the other is a hollow (the water map: a lake) |
| An ocean that misses the poles | open; before, only through the date line |
| An inland sea larger than the ocean at the pole | both open |
| Joined only over the date line | one sea |
| Two that touch at a corner, also over the line | two seas; the larger is open. The water map says the same |
| No sea, all sea, one cell of either | right |

**One rule, read by both.** `late::open_sea` is the only place that asks, and it asks once. **At the right moment:** asked again just before the craters are dried, in 250 runs of 125 worlds, no cell under the sea had stopped being open, and on three runs
5 or 11 cells had become so. The craters' own flood reaches those anyway. The breach reads it on the very field it was made from, in both orders.

## 4. The volcanoes over the line

`frames.txt`, 40 planets of 800 km round, 60 volcanoes, and 30 at the app's settings; the question is the one the tiles ask.

| Worlds | As made: cells drawn unlike before | Turned: cells unlike before |
|---|---|---|
| Old, today's order | **0** | 3 499 |
| Old, new order with ages (a dome over the line on 2) | **0** | 3 604 |
| Made with the switch | 8 455 | 4 847 |
| All of these at the app's settings | 0 | 0 |

- Reopened, through the real writer and reader: the same marks and the same answer, 72 of 72.
- Of 186 volcanoes over the line (each world counted as made and as turned, in both orders), 162 have one owner on both sides. I looked at the other 24: each time a second volcano of the table stands within two cells of where the frame leads, overlapping the first, and the frame follows the marks
  uphill to it, as it does inland. No volcano is found where none stands.

## 5. What moves

`fifty_causal.txt` (2 048 cells, the new order with LC-31, crater ages and volcano ageing), `fifty_ref.txt` (1 024 cells, today's order), `hard.txt` (planets 2 400 km round, 85 % land). `seam_fit` is on in both arms of a planet.

| | Worlds | Changed | Cells | Most in one world, highest | Lake cells, all worlds | Ocean cells |
|---|---|---|---|---|---|---|
| **Planets, new order, ages on** | 25 | 9 | 223 | 102, 211 m | 3 147 187 > 3 147 186 | the same |
| **Regions, new order, ages on** | 25 | **0** | 0 | | the same | the same |
| Planets, today's order | 25 | 8 | 165 | 102, 107 m | the same | the same |
| Regions, today's order | 25 | **0** | 0 | | the same | the same |
| Hard planets, new order, ages on | 25 | 22 | 5 969 | 1 589, 1 004 m | 595 572 > 595 503 | the same |

- **"Ordinary maps show nothing" holds**: at most 102 of 2 million cells, nearly all at the line (the rest is finding 2), one lake cell in all, no town. On the hard planets four of 25 get other towns.
- **With the crater ages and the volcano ageing** (not run by the builder): the first, second and last row are with both. No cell that is not a number, no ocean cell lost, the same kind of change.

## 6. The cell that moves 1 048 m

**It is right. The notch moved to the other of two cells, one step apart** (`cell.txt`, the builder's world, seed 50538, 2 400 km round, 85 % land, at column 1, row 251).

A river goes over a corner there, from column 1 in row 250 to column 0 in row 251. One of the two cells beside that corner has to be opened. Before, the edge column was "a way off the map" to the breach, so it left the corner alone and the river cut the lower
one, column 1 in row 251: 4 567 to 3 518 m. Now the breach sees the corner and opens the other, column 0 in row 250: 4 558 to 3 598 m. So one cell is 1 048 m higher and its neighbour 1 040 m lower. The bed is the same to the metre. With the
ages on the same two cells do the same.

## 7. Mutants

`tools/mut.py`, `mutants.txt`; none is the builder's; terrain and engine crate, all tests; the control is green.

| Mutant | |
|---|---|
| The craters do not get the open sea: in today's order, in the new one (two) | KILLED, by the stage graph |
| The breach's flank mask stops at the line | KILLED |
| The ages are matched on one side of the line only | KILLED |
| The east neighbour round the planet is a row off | KILLED |
| **A sea counts as touching the edge only by its first cell** | **SURVIVED.** The one that matters: such a rule takes an ocean at the south pole for a hollow |
| The open sea is made only when the breach runs, not for the craters alone | SURVIVED. The app always has both |
| `owner_near` by its other branch | SURVIVED, though the comment of `a_volcano_over_the_date_line_is_recovered_as_one` names it as killed. On both sides of the line stands the same volcano, so it changes next to nothing |
| Land that was open sea when the sea was made still counts as water to the craters | SURVIVED. Rare: section 3 |
| The west neighbour is missing in the last row | SURVIVED: one cell at a pole |

**Wanted with the switch-on:** one drawn map in `open_sea::tests` with a sea at the south pole and one at a region's right side.

## 8. Switching on

**Agreed: switch `largest_sea_open` on with `seam_fit`, in one commit.** One rule for every map, and nobody will see it: 0 of 50 ordinary regions move, and with it on GT-bench on a region gives SW-1's own record to the bit.
A second commit would take the same records again for nothing. After it no map reads the old rule but the goldens' defaults.

I tried it on a throwaway tree (branch `og11bc-trial-throwaway`, `5833d5150`, not for merging): this branch with `r1.5-sw1-merge` (`11ac82db7`) and both on. **The list, and what I saw go red (R):**

| What | Where |
|---|---|
| First | SW-1 merged. One conflict with this branch: `layering.rs`, `lod_worker.rs`: **3 915** (3 855, 21 and 39 more) |
| Defaults | `params::defaults`: `seam_fit` and `largest_sea_open` `true`. `WorldParams::defaults` stays `false` for both: the JS goldens run wrapped worlds (D-2) |
| `PARAMS` | two hidden rows, group `world`, `gen.seam_fit` and `gen.largest_sea_open`, beside `gen.causal_tail` |
| `NOT_OFFERED`, `EXCLUDED` (`param_catalogue.rs`), `JS_PATHS` (empty path), `R15_FIXES` | both keys. **Not** in `LOADS_WHEN_ABSENT`: a fix is on whatever a save says |
| The fields' own comments | `WorldParams::seam_fit`, `::largest_sea_open`: "off in the app until ... no `PARAMS` row" is then untrue |
| Tests with a list or a count | `params_it/param_catalogue.rs`: 203 to 205 rows (R), the two lists (R); `params_mapping.rs`: two `neutral` lines in `exactly_the_ruled_divergences_ship_at_the_app_boundary` (R); `resave_gate.rs`: `KEYS_SINCE_THE_FIXTURE`; `layering.rs`: `params.rs` and `param_catalogue.rs` (R, two tests) |
| **A test that cannot take the keys as it stands** | `an_old_save_regenerates_with_the_fixes` asks that every fix moves its world, and that world is an ordinary region: neither does. `gen.seam_fit` needs a planet there. `gen.largest_sea_open` needs a rare region (seed 105887, 400 km, 90 % land moves 8 to 10 cells at 1 024) or is left to `the_repairs_follow_their_switches` |
| Records that move | not run by me: GT-bench of the planet, `world40k` in GT-coast, GT-switch's dumps, the three `resave_gate/*.app.tsv` (`params.json` only). Seen: `fh_r2_baseline::AT_CURRENT` (R), `g1_baseline::G1_0` (R) and the hashes of `ea0` (R): their 40 075 km rows (10 of the 20 in `AT_CURRENT`); GT-world's 14 `params.` lines for the two switches read `true` (its world is a region) |
| Records that must not move | the JS goldens, `stage_reference.txt`, GT-bench of the region (checked), every 800 km row, the knowledge fixtures (checked), the old-save digests (checked), every ruled bar of `fh_r2`, `g1` and `ea0` (checked) |
| The trace | S21b has no row on purpose. With `stage_reference.txt` unmoved there is no reason to take it again for this; leave the entry in `HELPERS` |
| Documents | `DECISIONS.md` section 7p; `GENERATION_PARAMETERS.md`: 205 rows, two entries, and "Not parameters yet" loses `seam_fit` (it does not name `largest_sea_open`); `SAVEFILE_COMPAT.md`: the paragraph of the fixes; the rows LC-32, OG-11b and OG-11c in `REFACTOR_PLAN.md`; `OUTSTANDING_WORK.md`, `STATUS.md` |
| Not in this commit | C-8's two switches: they wait for the sediments |

## 9. Gates

- **Full workspace suite, once, last, on the clean tree:** 7 813 passed, 0 failed, 257 ignored, 89 binaries, doctests 1 / 0 / 2.
- Clippy, five crates, all targets, against the base `38419f500`: the same 973 lines, nothing new.
- The switch-off records of section 2.
- The throwaway tree, both on: engine and app crates 2 974 passed, 5 failed, all five in section 8's list. The 12 ignored baselines: 9 passed, 3 failed, those three named there.

## 10. Not run

GT-coast, GT-world, GT-save and GT-switch (the builder's runs stand, with my ten worlds beside them); the graphics card, a window, a device, timing. The three sheets were not opened. Worlds of 4 096 cells and more.
