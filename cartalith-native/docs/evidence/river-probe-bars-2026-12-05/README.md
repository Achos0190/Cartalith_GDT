# `_rivertown_probe.gd`'s three pre-existing failures, decided (2026-12-05, `OUTSTANDING_WORK.md` 2)

Windowed runs, scratch project seeded with the main tree's `.godot` and untracked `*.import` files
(`scratch_code/sync.sh.txt`), scratch APPDATA, `C:/cw/.win_lock` per run (`scratch_code/rt.sh.txt`).

| Failure | Side | Evidence |
|---|---|---|
| City Viewer frames near-empty | **Probe environment.** The 2026-11-29 scratch copy had no `fonts/*.ttf.import`, so `urban_layout_look.gd`'s preload of `Cinzel-Variable.ttf` failed ("has no resource loaders", 187 SCRIPT ERRORs in that log) and the viewer drew a dark plate with pins. Seeded with the imports, 0 SCRIPT ERRORs and full town plans | `frames_384/combined_before.png` (this tree, before the product fix, imports present); `logs/base384.txt`; the probe now fails a frame under 80 distinct colours (old dark frames 13 to 39, drawn plans 107 to 187) and stops with a FAIL when the viewer is missing. `logs/mut_noimport.txt`: all `*.ttf.import` removed, the shell's scripts fail to load and the run cannot pass (rc 2) |
| "staircase at least halved" (129 -> 95 at 384) | **Probe, plus one product defect.** The bar compared the MAP's drawn curve (quarter-cell spline) with the raw D8 trace. At 384 (seed 483920), 77 on-state corners over 30 deg: 64 are the map curve's own corners; 4 are two 180-degree hairpins (towns #61, #223) in the sea-reach splice (product, fixed); the rest are towns that keep the raw trace by design (no drawn run, or sea or drawn lake in the box; offsets 85 to 671 m) | `logs/base384.txt`, the OWN CORNERS lines in `logs/q384.txt`; hairpin polylines in `logs/dump.txt` |
| "median turn under 30 deg" (51.8 at 2 048) | **Probe.** At 2 048 cells the map curve's own median sharpest turn in the town boxes is 54.2 deg; the towns read 50.7 (they follow it). The 30 deg bar was set at 384 only | `logs/final2048.txt` |

**Product fix** (`urban_adapter::um_water_ctx_box_smooth`, the sea-reach splice; `URBAN_RULES_VERSION` 13, acts only
with `urban_river_smooth` on): where the drawn curve runs on past the raw end by less than the splice gap, the raw
reach to the sea joins at its first point that runs forward from the curve's last step and is at least a 22 m raster
cell past it. Before: the tail started at the raw end, behind the curve's end, and the river doubled back (180 deg).

**Probe bars now** (check 3): every corner over 30 deg of a town ON the drawn curve (offset <= 30 m) is the map curve's
own (within 30 m of a map vertex turning more than 29 deg: the map's points are 32-bit, the town's 64-bit, and one corner
read 29.97 against 30.0x at 2 048, `logs/dump2048b.txt`); a corner where a drawn run ends is a join (seed 640402 #81's
45.7 deg turn into its reach to the sea, `logs/dump640402.txt`), counted apart; the median town's sharpest turn is no
sharper than the map's own +1 deg; control: with the switch off the raw trace has corners the map does not.

**Results, final tree:** seed 483920 at 384 full run PASS (`logs/f3_384.txt`, frames `frames_384/combined_after.png`),
at 2 048 PASS (`logs/f3_2048.txt`), seed 640402 PASS; seeds 1234, 77017, 300125, 909090 at 384 and 912345 at 1 024
PASS. Mutants: the pre-fix dll turns SMOOTH red (4 corners on the curve, `logs/mut_prefix.txt`, `logs/before_newbars.txt`);
`--mutate off` fails ONE CURVE twice and the median-turn bar (`logs/mut_off.txt`); the two Rust literals (drop the
`tail.drain`, drop the raster-cell clause) are killed by `a_drawn_run_a_little_past_the_raw_end_joins_the_sea_reach_without_doubling_back`
and `a_drawn_run_ending_beside_a_sea_reach_point_joins_without_a_jog` (179.9 and 65.9 deg).

**RR-T2 seed search** (`logs/seed_*.txt`): 0 stream-ranked towns on seeds 1234 (201 river towns), 77017 (213), 300125
(218), 640402 (218), 909090 (212) at 384 and 912345 at 1 024 x 768 (212); with the five earlier seeds, no world with
two stream towns is known.
