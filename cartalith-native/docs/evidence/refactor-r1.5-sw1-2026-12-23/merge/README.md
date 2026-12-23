# SW-1 joined with the working branch (LC-32, C-8, the exit crash fix)

2026-12-23, branch `r1.5-sw1-merge`: `89e35107b` (the join, made by the coordinator, did not compile), `11ac82db7` (texts), `a8ac2b6c5` (the join mended), and this folder. Not pushed. `seam_fit`, `rebound_lifts_beds` and `rock_column` are off.

**What the join broke:** four test calls of SW-1 lacked LC-32's date line argument, and the pin of `project_bridge.rs` was 5 lines short (10 564). `compute_civilisation`, `CivData`, `KeptCiv`, `MilWorld` and `FieldRefs` had joined by themselves. No code of the app changed.

## Reference values of the switched-on tree

| Gate | Value |
|---|---|
| GT-bench CPU | `terrain=0ea1661af214cc3c civ=6d83c248aadf3130`, 45 towns, 65 ways |
| GT-bench GPU (this PC's graphics card) | `terrain=2a03108bf9bb0eef civ=e5c247c04553aad8`, 44 towns, 59 ways |
| GT-bench planet (`SNAP_WORLD=1`) | `terrain=05b8618c45fe2276 civ=7060ab11ee846eaa`, 56 towns, 90 ways |
| GT-lod | `506cbceb63a218e0` |
| GT-export | `77b9b4d63b082ad4`, 12 artifacts |
| GT-info | `03089b1bc6c1e6ff`, 96 tiles |
| GT-world | `world_lines.txt` here, 1 890 lines, 270 a route |
| GT-coast | `coast_digests.txt` here, 90 digests |
| GT-switch | R0's four dumps plus `gen.causal_tail`, `crater.own_age`, `volc.age_weathering` (on in the app, off in the engine; rows and hidden list too) and `seam_fit`, `rebound_lifts_beds`, `civ.rock_column` (off in both, no row) |
| GT-save | the io and app records in the tree |
| GT-base | `AT_CURRENT`, `G1_0` and the `ea0` lines in the tree; 7 and 5 passed |
| GT-trace | `stage_reference.txt`, `stage_reference_causal.txt` as they are; 13 and 15 passed |
| GT-par | 7 815 passed, 0 failed, 257 ignored, 89 binaries, doctests 1 / 0 / 2 |
| Clippy, capped | 986 against R0's 991, the five known extras, no error |

**Nothing moved unexpectedly.** Every value equals SW-1's. GT-world: all 1 862 lines of SW-1 are present and equal; 28 are new, four names in seven routes: `params.seam_fit` (LC-32), `params.rebound_lifts_beds`, `params.civ.rock_column`, `civ.rock_column` (C-8).
GT-coast is 90 of 90 equal. With the three switches off the same binary gives today's old CPU digest and old lines.

## The other lanes' tests on the shipped order

- `rock_column` and the seam wiring run on the app's defaults, so on the shipped order: 7 passed.
- `seam_fit` (10 tests) and the engine's rebound and map-turning tests (9) start from `WorldParams::defaults`, where the order is off. Run again with the three switched on there (`wire_m.py`, `M_CAUSAL=1`): all 10 and 9 pass, and `volcano_record`'s 3.
- Not tried: the lanes' switches turned on together on an app world.

## The GF-0 bars on the shipped order: the harness stays as it is

**They cannot be run there as the harness stands, and the bar that could regress does not hold everywhere.** So nothing was changed.

- **`gf0_bars` was already broken before SW-1, on the old order too.** It panics on the first world: its B6 check replays the ice kernel on the finished land and wants the world back bit for bit, and gets another one, on all 15 worlds, with or without the switches. It is `#[ignore]`d,
  so nobody saw. Likely since the ice reads its snowline in metres (`passes.glacial_ela`, 2026-12-01), which the replay does not pass; I did not bisect it. **It needs a row.**
- **Four of its thirteen quick tests replay the old order's tail** and fail on the new one by construction (`replica_reproduces_generate_terrain`, `gf11_built_stage_reproduces_the_measured_arm`, each also `_today`). The harness needs a replay of the causal tail first.
- With the B6 check printing instead of stopping, both orders were measured: five seeds, three extents, on the older smooth-belt world and on today's (`GF0_TODAY=1`). `gf0_bars.txt`, old > new.

| Bar | On the shipped order |
|---|---|
| Negative control; same seed twice the same | hold: the control on all 30 worlds, the repeat on the 10 of 800 km, where it is run |
| B10, rock types and two-layer share | holds on 10 of 10 (9 or 10 types; 0.14 to 0.33) |
| B8, no river cell in the sea | holds on 30 of 30 |
| B8, lake share and small lakes against the old order | **at 800 km, where the bars are defined: 5 of 5 on today's world, 4 of 5 on the older one** (seed 24601: small lakes 53 to 67, limit 66). With the other extents 23 of 30 worlds hold; the other six misses are small lakes 7 to 20 and 27 to 43 at 80 km, 20 to 30 and 22 to 28 at 8 000 km, lake share 16.4 to 18.8 % and 12.0 to 14.4 % at 80 km |
| B1, B2, B4 | no pass on either order at 800 km as a whole; they are bars for the rock processes, which are off |
| B4, the edge of a hard bed | its population goes: on today's world at 800 km, 28 to 177 cells of the lower bed lie open beside an edge, where the old order had 2 934 to 4 945; 4 of 5 seeds cannot be measured |

## Not run

GT-frame (after the shell merge), GT-func, a device, a window, the timing again.
