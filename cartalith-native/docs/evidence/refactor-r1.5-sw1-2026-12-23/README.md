# R1.5 SW-1: the causal order, crater ages and volcano ageing switched on together

**Corrected 2026-12-23 after the independent check** (`../refactor-r1.5-sw1-verify-2026-12-23/`): sections 5 and 7. The timing is taken (section 9) and the owner said yes (Ruling LC item 43).

2026-12-23, branch `r1.5-sw1`, from `r1.5-merge3` (`cdfd4f7ad`). Worktree `C:/cw/t8`, target `C:/cw/t8-target`, not pushed. Owner decisions: Ruling LC items 31, 34, 35, 38 and 41.
`REFACTOR_PLAN.md` SW-1, policy D-2. No picture was opened by this lane; it judged by numbers and scripts.

**Every world of the app moves, on purpose.** With the three switches forced off in the same binary, every old record held (section 4), so nothing but the three moves anything.

| Commit | What |
|---|---|
| `8412edc88`, `90ca2d479` | the load rule of R1.5's fixes, taken from `r1.5-c2-on` (`21698ba00`, `87ffe97aa`), still empty |
| `7505df2a5` | a world records whether its volcanoes were stamped by age (section 1) |
| `19aa7b1bd` | the tests (section 2) |
| `805a023f6` | **the switch-on**, with every moved expectation and record |
| the last one | this folder |

## 1. A world says how its volcanoes were stamped (fault 1 of the C-5/C-6b check)

`WorldState::volcanoes_aged`, written by the generator, saved with the volcano table (`project.json`, `geology.volcanoes_aged`, only when `true`) and read by `LithoSource::of`, now the one place where a world becomes
the tiles' and the exports' rock inputs. An archive without the key opens as stamped without ages, which is what it was. The live switch cannot say it: opening a save turns it on over the old ground, and the next save would then claim it.
Test: `a_reopened_world_remembers_whether_its_volcanoes_were_stamped_by_age`, both kinds, through save, reopen, save, reopen.

## 2. Tests

`mutants.txt`: every mutant is an exact literal, the source is restored, the control was green.

- **The 14 survivors of the C-5/C-6b check:** all killed. Eight new tests, and three older ones that now look further.
- **C-2b:** `causal_no_river_runs_through_a_maar` makes each world with domes and without. The C-2 check's mutant is killed.
- **LC-31's three:** a canyon from north-east to south-west (`a_canyon_from_north_east_to_south_west_keeps_its_bed`), a river across the seam (`a_river_across_the_seam_is_carved_like_any_other`: the same river, turned, is
  cut bit for bit the same) and an order-8 river (`an_order_8_river_has_the_widest_valley`). Its two survivors are killed.
- **The load rule:** `an_old_save_regenerates_with_the_fixes`: the app's own project comes back as itself and regenerates equal to itself (the LC-31 check found `causal_tail = false`); a save without the keys, and one
  that says `false`, regenerate as a new world does. Each fix alone moves that world, so the test holds all three.

## 3. The switch-on

One commit by hand: `params::defaults`, three hidden rows, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`; the docs of the three fields; the "Crater age" text. `WorldParams::defaults` keeps all three off.

| Expectation | Old | New | Moved by |
|---|---|---|---|
| Registry rows | 200 | 203 | the three rows |
| `NOT_OFFERED`, `EXCLUDED`, the "loads off" rule | | three keys more; a fix is the exception to the rule | D-2 |
| `exactly_the_ruled_divergences_ship_at_the_app_boundary` | | three `neutral` lines | |
| Round trips (`params_mapping`, `project_round_trip`, `save_round_trip`) | | the expected table has the fixes settled | the load rule |
| `an_old_save_without_the_causal_belts_...` | `0x1cb0_c51d_202c_0989`, `0x208c_1e74_0e96_eaa0` | **the same**, with the three fixes off in its worlds | |
| `gf0_geology_harness` | | the three off: its bars were measured on the reference's order | |
| `volcano_cx_bars` arms `causal_tail`, `aged` | they turned a switch on | `old_order`, `unaged`: they turn it off; `town_trace` compares `unaged` with `app` | otherwise a world would be compared with itself |
| `port_candidates_move_onto_the_shore` | shared world, seed 12345 | a world of its own, seed **1** | see below |
| `provinces_follow_terrain_through_reprovince_and_polity_move` | seed 483920 | seed **912345** | see below; **on no list** |
| Layering pins | `lib.rs` 8 804, `param_catalogue.rs` 432, `params.rs` 2 899 | 8 814, 436, 2 931 | test helper; lists; rows |

- **The port test's seed.** The C-2 check's 314159 no longer serves: with all three on, no town moves there. Of fifteen seeds (`port_seeds.txt`) seed 1 has the most: two towns move and harbours go from 3 to 5; in today's order two move, 1 to 3.
- **The province test.** On 483920 the only reshaped province now belongs to a City that stands on another faction's land, and such a move takes no cells, by rule (`civ_polity_move_plan`). It is not new: on 912345 a City stood so
  *before* the switch-on. The test now asks for a seat on its own land, and 912345 has nine provinces, every seat at home (`seats.txt`, six seeds, five arms).

## 4. The records

Five arms of one binary (`tools/wire_all.py`, `tools/arms.sh`): all off, all on, and each switch alone. **All off gives every old record**, so each new value is the three switches' and nothing else's.

| Record | Old (all off) | New (all on) | Causal order alone | Crater ages alone | Volcano ages alone |
|---|---|---|---|---|---|
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9` `civ=23d3e0d8aa93d235`, towns 43, ways 60 | `terrain=0ea1661af214cc3c` `civ=6d83c248aadf3130`, towns 45, ways 65 | `terrain=94e0b54e024d1cca` `civ=3012d1737416a3a1`, towns 42, ways 59 | `terrain=0a51466be53dc456` `civ=6f7b2c0df9fe3942`, towns 45, ways 60 | `terrain=5069b724d6c1b187` `civ=7fc756da1e1dd274`, towns 52, ways 72 |
| GT-bench GPU | `terrain=1cc4d6f53d934736` `civ=8e0465ff7dce3852`, towns 45, ways 65 | `terrain=2a03108bf9bb0eef` `civ=e5c247c04553aad8`, towns 44, ways 59 | not run | not run | not run |
| GT-bench planet | `terrain=b9e6d91a1eeeb199` `civ=6d36dbf0f97a102c`, towns 55, ways 83 | `terrain=05b8618c45fe2276` `civ=7060ab11ee846eaa`, towns 56, ways 90 | not run | not run | not run |
| GT-lod | `24554e6069c08462` | `506cbceb63a218e0` | `5c1a6f4a02e89d6b` | `20ea90f746994387` | `ffcc266ce462cf33` |
| GT-export | `ed579ee2496165c2` | `77b9b4d63b082ad4` | `e070a761210caa51` | `94d24c3f916787fc` | `b5ea38d3fa1393c1` |
| GT-info | `2c69715e08a2c163` | `03089b1bc6c1e6ff` | `7f0b778d181907be` | `ff6dc1094a6897ef` | `1ae508b500b3a145` |

| Record | What moved | Alone: order, craters, volcanoes |
|---|---|---|
| GT-coast, 90 digests | 90 of 90 (off: 90 of 90 equal to the LC-31 check's) | not run |
| `world_lines.txt`, **the new complete GT-world record** | 1 862 lines: 266 a route, seven routes, one more a route than before (`ws.volcanoes_aged`). **242 moved** against the switched-off tree: 35 names, listed in `records.txt`; the three switches, the land and what is read from it | 186, 207, 221 lines |
| `fh_r2_baseline::AT_CURRENT` | relations, belief and urban 20 of 20 rows; roster none | 20 20 20; 13 10 6; 16 18 13 |
| `g1_baseline::G1_0` | manpower 20 of 20; governments none | 20, 20, 20 |
| `ea0`: standing verdicts | 137 / 8 / 145 to 143 / 12 / 135 | 138/12/140, 134/8/148, 137/9/144 |
| `ea0`: factions with E over 1 | 104 to 116 | 113, 104, 106 |
| `ea0`: six hashes | all six, old and new in the code and in `ea0.txt` | all six each |
| `ea0`: industrial standing, industrial mobilisation, field armies at the cap | 247/1/42 to 248/0/42; 289/1/0 to 290/0/0; 13 to 9 | `ea0.txt` |
| `knowledge_eval_24601`, `_71077345`, `_9137` | taken again: towns 52 to 46, 42 to 46, 46 to 42; all 100 tests of the crate pass on them | the order moves most; craters and volcanoes little, but on 71077345 |
| `resave_gate/*.app.tsv` | `params.json` only, +90 bytes: the three keys, `true`. The gate now holds the rest of `params.json` to the fixture itself | |

Every ruled bar held and none was re-pinned: M2, M3, M5 and M6 of `fh_r2`, every ordering of `ea0` at 290 of 290 and 160 of 160. Between the LC-31 check's switched-off GT-world and mine only `civ.sea_routes` differs (7 lines, the maths half that was
merged after it) and the new field.

**Did not move, as asked:** `stage_reference.txt`, the JS goldens, the two old-save digests, the `resave_gate` io records.

## 5. The planner's discharge on close maps: where it is lost is shown, why is not proven

**Shown, here and by the check: the carve takes the water out of its own channels.** Before the carve no river cell has under a tenth of its trace discharge; right after it 66 % have, at 150 km. **Not proven: the mechanism below.** The check found the
discharge as low at river cells without a lower neighbour (0.016) as at those with one (0.015). A loss upstream starves every cell below it, so such a count cannot decide. Read the next paragraph as the likely explanation.

**The likely mechanism: the water runs beside the drawn river, not in it.** The carve cuts a bowl round every river cell, one after another down the river. Where bowls overlap, and on close maps they are 4 to 11 cells wide each way, a cell beside the river is cut towards the floor
of a bowl further down, so it ends lower than the river's own next cell. The closing drainage then follows those side cells, and the river cell keeps only the water of its own bank. The planner reads the river cell.

`discharge.txt`: channel cells with at least 20 cells of trace discharge; stored discharge over the trace's, median.

| World | Valley, half-width | A cell beside lies lower than the next river cell | At the river cell | Most within the valley | At the river cell if only the bed is cut |
|---|---|---|---|---|---|
| 60 km | 10.7 cells | 70 % | 0.016 | 4.0 | 1.00 |
| 150 km, two worlds | 4.3 | 55 and 52 % | 0.017, 0.012 | 1.2, 1.3 | 0.97, 1.06 |
| 250 km | 2.6 | 42 % | 0.53 | 1.05 | 0.94 |
| 400 km | 1.6 | 31 % | 0.84 | 1.03 | 0.96 |
| 800 km | 0.8 | 32 % | 0.87 | 1.05 | 1.00 |
| 3 200 km | 0.2 | 33 % | 0.86 | 1.01 | 1.04 |

- **The water is not lost:** the most within the valley is what the trace had. (4.0 at 60 km: the window is 21 cells wide and takes in other rivers.)
- **Leaving the valley beside the bed uncut gives the river its water back** (last column). That points to the valley cut, but it changes the whole valley at once and does not show which cells divert the water. The routing roughness is not it: without it the 150 km river has 0.05.
- **Older than LC-31, and older than C-2:** today's order gives 0.018 at 150 km.
- **Wide maps have it too, less:** there one cell in ten along a river reads next to nothing (p10 0.001 to 0.007), where the cell cut open beside a diagonal step takes the water.
- **What it reaches:** everything that reads `flow_discharge` at a river cell: the planner's depth, current and hull gate, the ford and bridge price of roads, flow terms of town sites. The planner takes a stage's largest value, which hides part of it.
- **Ways to mend it,** for whoever takes the row: keep the trace's discharge on the network cells, or never cut a side cell under the bed beside it. The first moves no land.

## 6. Pictures for the owner (OG-10)

One sheet a world in `sheets/`, two columns, "Today" and "All three switched on"; the whole map, then 4 and 16 times closer round a volcano and round a crater. Made by the app's own route (`tools/app_tiles.gd`:
`lod_synthesize_tile`, Quality, "Satellite relief", rivers drawn by the app), one library for both columns, the switches set as parameters.

| Sheet | World | Clearly different pixels at 16 times: volcano, crater |
|---|---|---|
| `m150.jpg` | 150 km, seed 4242 | 30 %, 29 % |
| `m400.jpg` | 400 km, seed 1999 | 15 %, 8 % |
| `m800.jpg` | 800 km, seed 246371 | 1 %, 1 % |
| `w3200.jpg` | 3 200 km, seed 555 | 10 %, 6 % |
| `isl8.jpg` | island world, seed 8 | 9 %, 1 % |
| `arch24601.jpg` | archipelago, seed 24601 | 5 %, 3 % |
| `planet.jpg` | whole planet, seed 9001 | no volcano wide enough to show; 4 % |

- The places were picked by script (`tools/spots.rs`): the frame with the most volcanoes of 10 000 years and more, craters, river cells and moved ground. **A volcano, a crater and a river in one 16-times frame exists only on `m800`;** craters are rare on land (5 on the 150 km map).
- No frame is empty; the black bands are the map's own margin in the whole-map frame (`sheets.txt`). **Nobody has looked at them.**

## 7. What a user would see

`rivers.txt`, the seven picture worlds, all off against all on (the LC-31 check's own counters, its `lv.rs` with these worlds and with its two arms set to none and all three):

| World | Rivers that end dry | Mouths shut | Climbs over 5 m | River cells cut over 500 m | Dry hollows over 20 m | Lake cells | Towns (none on water) |
|---|---|---|---|---|---|---|---|
| 150 km | 135 to 0 | 0 to 0 | 1 928 to 503 | 1 496 to 420 | 22 to 26 | 13 975 to **8 134** | 40 to 40 |
| 400 km | 108 to 0 | 1 to 0 | 387 to 59 | 352 to 5 | 42 to 31 | 1 051 to 601 | 44 to 41 |
| 800 km | 54 to 0 | 0 to 0 | 392 to 243 | 5 281 to 0 | 92 to 94 | 198 783 to 178 126 | 44 to 43 |
| 3 200 km | 82 to 0 | 12 to 1 | 561 to 383 | 941 to 0 | 519 to 535 | 57 243 to 55 432 | 52 to 49 |
| Island world | 11 to 0 | 0 to 0 | 23 to 8 | 361 to 0 | 33 to 30 | 951 to 866 | 28 to 28 |
| Archipelago | 25 to 0 | 1 to 0 | 46 to 0 | 1 227 to 0 | 52 to 4 | 4 617 to 4 420 | 42 to 42 |
| Planet | 316 to 0 | 5 to 2 | 712 to 221 | 8 229 to 1 | 60 to 45 | 8 301 to 5 698 | 49 to 54 |

No river cell in the sea on any of them. What could look wrong to a user, most important first:

1. **The 150 km map loses 42 % of its lake water.** In the crater frame of its sheet the lake shrinks from 3 931 to 1 825 cells, by the causal order alone. **The lakes are not drained: they never form.** The check followed the twelve
   largest: not one outlet is cut lower. Today's order leaves pits at sea level there that fill to a lake; in the causal order the same ground stands at 113 to 476 m before its rivers are cut, with no hollow. Which reordered stage removes the pits is not known.
2. **More snow on that map's volcanic massif:** white ground in the 16-times frame goes from 5 to 24 %. The land there is 2.8 degrees colder with the causal order alone (2.4 to -0.4 on average): the stored climate is now that of the finished land (`windows.txt`).
3. **Nothing at the planet's "39 m wall"** (seed 9001, cell 844, 738). An earlier version of this list called it a river that ends behind a wall. It is a one-cell channel stub that no drawn river passes; the river beside it reaches the sea. The "mouths
   shut" of the table count such stubs.
4. **Volcanoes change height, both ways,** by the ageing alone (the approved C-5 change): on the island world single slopes fall by up to 1 504 m, on the archipelago they rise by up to 1 264 m, because a volcano too young to be worn is no longer
   lowered by its draw. Land in the volcano frames moved 84 to 266 m on average on five of the maps (`windows.txt`).
5. A project saved before this opens with its old land and keeps it. **Regenerating it gives another land,** by ruling (item 1), and the update offer does not mention it.

## 8. Gates on the switched-on tree

| Gate | Result |
|---|---|
| Tests of the crates touched and of those that read the app's defaults (hydrology, terrain, engine, godot, knowledge, civ), doctests included | 5 387 passed; the two red were the layering pins, mended, and the suites touched after that run again: 0 failed |
| Ignored baselines, on the release binary of the final code | `fh_r2_baseline` 7 passed, `g1_baseline` 5 passed. All off, on the old pins: 7 and 5 passed |
| GT-layer; stage graph | 13 passed; 14 passed |
| GT-trace (`stage-trace` on, all recorded worlds) | 13 and 15 passed: `stage_reference.txt` and `stage_reference_causal.txt` as they are |
| GT-save | io route 4 passed; app route: the probe's own PASS, then 1 passed on the new records |
| GT-switch | the four dumps are R0's, line for line, plus the three keys: `true` in the app, `false` in the engine |
| GT-bench, GT-lod, GT-export, GT-info, GT-world | the release binary gives the new records of section 4 again; GT-world's 1 862 lines byte for byte |
| Clippy, capped, against R0 | 988 against 991, no error; the extras are the five known ones (one more, in a test of mine, is mended) |
| GT-func | 538 lines, none differs from the last lane's record (`C:/cw/shf_run/gate_fix`). Run headless: the window lock was busy, and the probe reads no pixel |
| GT-frame | **not run**, see section 11 |

## 9. The timing run, ready and not run

**Taken by the coordinator on a quiet PC, within the bar of 10 %:** +1.9 % at 800 km, +3.9 % on the planet, +4.9 % at 800 km without ice (`../refactor-r1.5-sw1-verify-2026-12-23/quiet_sw1.txt`).

The binaries: `C:/cw/c2v/old.exe` (today: this code with the three off; its CPU, GPU and planet digests are today's), `new.exe` (all three on) and R0's own `r0.exe`. C-2's two binaries are kept as `old_c2.exe` and `new_c2.exe`.
On a quiet machine, with no build and no Godot (the script refuses otherwise), about 25 minutes:

```
python -I C:/cw/t8/cartalith-native/docs/evidence/refactor-r1.5-c2-verify-2026-12-22/tools/quiet_time.py
```

It judges OG-7: the new median against 1.10 times the greatest R0 total, and against `old`. To build them again: `bash docs/evidence/refactor-r1.5-sw1-2026-12-23/tools/timing_build.sh C:/cw/t8/cartalith-native C:/cw/c2v`.


## 10. Texts due (put into the three documents on `r1.5-sw1-merge`, on top of what was there)

**`DECISIONS.md` §7p, three lines:**

> - 2026-12-23 - **R1.5's first three fixes switched on in the app** (SW-1; owner Ruling LC items 1, 12, 31, 34, 35, 38 and 41): `gen.causal_tail` (the surface processes in causal order, with rivers as deep as their discharge and
>   the distance make them), `crater.own_age` (each crater wears by its own age and ground) and `volc.age_weathering` (each volcano wears by its own years; a dome or a maar may cross a planet's seam). On in `params::defaults`, off in
>   `WorldParams::defaults` (no golden moves), hidden.
> - **They are the exception to the rule that a save without a key loads it off** (Ruling EV): a saved world regenerates with them, whatever its save says (`params::R15_FIXES`). The land a project was saved with stays until it is regenerated.
>   An opened old world is therefore not reproduced bit for bit by a regenerate any more.
> - A world records how its volcanoes were stamped (`WorldState::volcanoes_aged`), so the furrows drawn at close zoom follow the ground and not the switch. Evidence: `cartalith-native/docs/evidence/refactor-r1.5-sw1-2026-12-23/`.

**`DECISIONS.md` §7l-i:** the amendment of 2026-12-22 is in force: "effective when C-6b lands" becomes "in force since SW-1, 2026-12-23".

**`GENERATION_PARAMETERS.md`:** the row count is **203** (200 before `gen.causal_tail`, `crater.own_age` and `volc.age_weathering`), and three rows:

> | `gen.causal_tail` | `causal_tail` | bool | `false`¹ | — | **—** | **On in the app since SW-1 (2026-12-23), for saved worlds too; not offered.** Ice on its own climate, rivers last, as deep as their water makes them. |
> | `crater.own_age` | `crater.own_age` | bool | `false`¹ | — | **—** | **On in the app since SW-1, for saved worlds too; not offered.** Each crater starts at the measured depth for its size and wears by its own age and by the ground it struck. Needs `crater.physical_model`. |
> | `volc.age_weathering` | `volc.age_weathering` | bool | `false`¹ | — | **—** | **On in the app since SW-1, for saved worlds too; not offered.** Each volcano is lower, rounder, gullied and filled in by its own years. Needs `volc.edifice_model` and `volc.morphometry`. |

`crater.age`: "How fast craters wear: 0.5 the chosen speeds, 0 a quarter of them, 1 four times; never none." `crater.surface_age_myr`: each crater's own age is its draw times this.

**`SAVEFILE_COMPAT.md` §8.4, after `volcanoes`:**

> - `volcanoes_aged` (optional; added 2026-12-23, SW-1; `version` stays 1): `true` when the volcanoes of the table were weathered by their own years when they were stamped. Written only when `true`. **Absent means stamped without their
>   age**, which holds for every archive written before; a reader MUST then draw their furrows without it. It records the stored ground; `volc.age_weathering` in `params.json` says only what the next regenerate does. An older build ignores the key.

And where the file lists what an absent parameter means: `gen.causal_tail`, `crater.own_age` and `volc.age_weathering` are on after opening any project, also when it says `false`; they apply at the next regenerate.

**`STATUS.md` and `PROGRAM_OUTLINE.md`:** SW-1 done; the causal order is the app's; the discharge finding of section 5 needs a row, and so does AK-1, which now matters for every reopened project (an opened old world and its regenerated version share an atlas key).

## 11. Not run

- **GT-frame.** Its reference frames show the old worlds, so every probe that draws a generated map differs by design. It needs a new reference, taken in many windowed runs on three forms, on a PC that other lanes were using.
- The full workspace suite in one go (the verifier's); the crates not named in section 8 were not touched.
- GT-coast with each switch alone; the GPU and planet benches with each switch alone.
- GT-has, GT-deny (no `#[func]` and no dependency changed), any device, and any look at a picture.
- A fix of section 5, as asked, and which stage removes the pits of seed 4242 (section 7, point 1).

## Files

`mutants.txt`; `records.txt`, `world_lines.txt`, `ea0.txt` (section 4); `discharge.txt` (5); `sheets/`, `sheets.txt`, `spots.txt` (6); `rivers.txt`, `rivers_order_alone.txt`, `windows.txt` (7); `port_seeds.txt`, `seats.txt` (3); `runs_log.txt`;
`tools/`: `wire_all.py` (the measuring binary: `dq.rs`, `spots.rs`, an environment switch for the arms), `arms.sh`, `tab.py`, `rec.py`, `ed.py`, `mutants.py`, `app_tiles.gd`, `sheets.py`, `win.gd`, `timing_build.sh`.
