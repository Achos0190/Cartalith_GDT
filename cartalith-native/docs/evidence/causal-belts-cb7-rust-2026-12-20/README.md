# CB-7's rock types, in Rust (2026-12-20)

The engine now builds CB-7 as `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11 specifies it (rows G-R1 to G-R15), behind a
new hidden switch, `tect.belt_rock`, off at both boundaries. It acts only where `tect.belt_causal` and `tect.belt_folds`
are on (the beds also need `tect.orogen_relief`). The owner's settings apply: Ruling LA (r), (v), (w), (y), (z), (aa),
(ab), (af), (ai). The prototype in `../causal-belts-cb7-study-2026-12-20/` was the reference for numbers, not for bits.

**Result, in short.**

- **Nothing changes with the switch off.** The 18 `coast_detail` digests are identical to the base commit's
  (`59ae9532`) and to CB-8's committed file. The rock-blind arm's 224 harness dumps on 8 worlds are byte-identical to
  the base build's, except the 8 `.cb8.json` files, which differ only in their timing.
- **What meets its bar on every world read:** G4 (crests on the member 0.86-0.91, syncline floors weak 0.998-1.000), G6
  (`lift` 1.28-2.27), G9 (0.43), G11 (speckle 0.0002-0.004), G12 (0.46-0.84), the depth at half the cell (1.016-1.071),
  B13a and B13b, coherence, G8's unit tests and frames, and G15 on 7 of 8 worlds.
- **What does not, and is the owner's to weigh** (section 4):
  - **G7, CB-R2:** three flanks fail with the rock that pass rock-blind: 800 km 4242 `0+` (2.41 on 7), 800 km 71077345
    `0-` (2.24 on 8) and 3 200 km 31337 `0+` (2.50 on 6, the warp widened it 108 to 142 km).
  - **G10, the strike valley:** deeper with the rock on every world with 3 or more pieces (0.50-3.5 of rock-blind's,
    bar 0.5). The valley the reader finds now sits at the schist band's outer edge, where the cover's shale (kappa 2.5)
    meets the band's schist (0.8). The frame shows no knife-edge valley there.
  - **G3:** shale and basement folds verge at 800 km 4242 (2.95, 1.51) and in the unit test (1.51), but read 1.14 on
    800 km 71077345's shale cells and 1.14 on 1 600 km 4242's basement cells.
  - **G5** on 3 200 km 31337 after stage 7: gneiss 0.107 of fold-belt land (bar 0.10). CB-8 cuts 418-795 m through thin
    shale-detached cover.
  - **G13** on 1 600 km 71077345: 0.73 (bar 0.75).
  - **G14** at the band's outer edge: 1.62-1.67 of rock-blind's roughness on 800 km 4242 and 71077345 and on 1 600 km
    4242 (bar 1.35). It is met on 1 600 km 71077345, the study's world (1.06), and on fold ground everywhere (1.03-1.20).
  - **G15** on 800 km 4242: 1.51 (bar 1.5).
  - **LB-B6:** the planet-km column agrees to 0.999. The stage-6 rock agrees on 0.41-0.80 of matched cells, because the
    windows draw different belts upstream of CB-7.
- **Frames, opened** (section 5): the CB-7 world looks at least as good as rock-blind on 1 600 km 71077345 (Ruling LA
  (y)), with crisper fold ridges and no etched lines in the relief. Zone 3's edge at 800 km 4242 is no longer a ruled line.
- **CB-8's three owed items are done** (the coordinator's fold-in, section 7): two dissect tests, each mutant red, and
  the 12345 `2+` wording corrected in CB-8's README section 13 and in STATUS.
- **Cost** (section 6): CB-8 with the rock takes 1.13-1.22 times CB-8 alone. The whole world takes 1.09-1.11 times,
  stage 6 included.

## 1. What was built

| Row | Where | What |
|---|---|---|
| switch | `TectonicParams::belt_rock`, `params.rs`, `param_catalogue.rs` | hidden (`NOT_OFFERED`), off in both defaults and for a save without the key; parameter count 200 |
| G-R10 (b), Ruling LA (ai) | `belt::warp_corners`, `belt::Causal::warp` | each cell's section and distance read bilinearly at its warped box position, so every zone edge and `E` move by `foreland::warp_km`. A corner the ridge does not reach keeps the cell's own value |
| G-R10 | `foreland::warp_km`, `planet_noise` | the 40 km planet-periodic displacement (120 km octave, 30 km at a quarter) that every rock lookup reads |
| G-R9 | `foreland::MEMBER_K`, `beds_at(.., member_k)`, `structure::cover_at(.., member_k)` | the competent member 1.3 times its draw; the folds' spacing follows it |
| G-R1 | `structure::forelimb_share`, `Pass::verge` | each fold's forelimb share by the detachment at its axis middle: salt 0.5 (symmetric), otherwise the sheets' 0.35, toward S8's front |
| G-R2 | `Structure::lens_share`, `fill_m`, `prism` | each fold cell's share of its own lens's peak; step 7's fill; the prism ground |
| G-R6 | `structure::prism_r`, `flank::sheet_ground(.., r)` | each forearc's trench sediment from its nearest `SUBDUCTION_OC` cell; the outer `0.5 r` of the flank is prism, and the sheets keep only that part |
| G-R3, G-R4, G-R5, G-R11 (b), G-R12, G-R13 | `geology::beds` (new): `stack_at`, `BeltBeds::new`, `pair_at`, `band` | stage 6: the stack per patch and band at the warped point; depth `t0 min(1, share / 0.25) + t0 level - fill`; the member where the 3 x 3 span crosses it; the schist band 0-30 km from the core |
| G-R7, G-R8, G-R14 | `beds::Erosion` | CB-8's rock: `(kappa / 0.8) ^ c`, `c` 1, fractured granite and gneiss at `F` 0.5 in zones 3, 4, 7, 9, re-read every step under the cut so far |
| G-R15 | `dissect::RockNet` | `ln f` averaged over the ground cells of each network block, nearest block where none, bilinear |
| G-R11 (a) | `beds::gneiss_reach_km`, `build_geology` | a collision core's gneiss edge bows 10-30 km from the margin |
| stage 6 off the ground | `BeltBeds::set_stage6` | `build_geology` on stage 5 (no volcano) at the ground's sea; CB-8 reads its rock pair there |
| finished world | `geology::Cb7Rock`, `build_geology` | the rock at stage-6 depth plus CB-8's cut on the ground, the warped column and cap elsewhere; step 3's cover skipped on the ground |
| engine | `cartalith_engine` | stage 6 between the relief's rise and CB-8; CB-8 returns its cut, which the geology stage reads |

## 2. How it was measured

`mrb_belts` was built at the base and at this build (binaries kept under `C:/cw/cb7b_base_bin` and
`C:/cw/cb7b_new_bin`, outside the tree). It dumped arms `c0+sh` (rock-blind) and `c0+sh+rk` (CB-7) with `MRB_STAGES` on
3 200 km 12345, 31337, 4242 and 71077345, 1 600 km 4242 and 71077345, and 800 km 4242 and 71077345.
`MRB_TWOX` (the depth bar) ran on the four 3 200 km worlds. The harness gained:

- the `+rk` suffix;
- `cb8_run` with the rock;
- CB-7's dumps (`.rk6.u8`, `.rk7.u8`, `.ig.u8`, `.band.u8`, `.prism.u8`, `.lens.f32`, `.fillm.f32`, `.dep.f32`,
  `.cut.f32`);
- the G4, G5 and G12 prints (`cb7_dumps`);
- `beds_up2` for the depth bar.

`tools/cb7bars.py` reads the rest on the dumps, each arm on its own stage 3 and its own CB-8 surface, drained as the
study's saved surfaces were. Its docstring states each reader, and the G10 reader is the study's `cb7r.valley` verbatim.
G14 reads only cells whose 3 x 3 is land in both arms, because the warp moves the coast. `tools/cb7frames.py` draws the
frames. `tools/unit_mutants.py` and `tools/world_mutants.py` run the mutants.

## 3. The bars

Rock-blind / CB-7 where both are read. A bar marked "red" misses its number as written.

| Bar | Number | Read | |
|---|---|---|---|
| Switch-off identity | the switch off: every output bit-identical | 18 digests identical; 216 of 224 dumps byte-identical, the other 8 the timing in `.cb8.json` | met |
| G3 vergence | at least 1.25 on shale and basement, 0.9-1.1 on salt, per world with 500 or more cells (800, 1 600 km) | 800 4242: shale 2.95, basement 1.51, salt 1.06; 800 71077345: shale **1.14**, salt 0.93; 1 600 4242: basement **1.14**, salt 0.99; 1 600 71077345: salt 0.94. Rock-blind 0.89-1.18. Unit test 1.51 / 1.03 | red on 2 of 6 reads |
| G4 | crests on the member at least 0.8; floors weak at least 0.8 (level 0, outside the band) | 0.861-0.905; 0.998-1.000 | met |
| G5 | zone-2 land cover at least 0.8, gneiss at most 0.1, stages 6 and 7 | cover 1.000 / 0.893-1.000; gneiss 0.000 / 0.000-0.046, and **0.107 on 3 200 km 31337** at stage 7 | red on 1 world |
| G6 `lift` | at least 1.25 | 1.28 (800 4242) to 2.27 (1 600 4242); 71077345 1.47-1.61. **Passes only on the drained surface**: undrained stage 7 on 800 km 4242 reads 1.096, under 1.25 (verifier 2026-12-20) | met on the drained surface |
| G7 | CB-R2 binding fails not above rock-blind's; coherence 0.18-0.60; B13a within 0.005; B13b within 15 % | **+1 on 800 4242, 800 71077345 and 3 200 31337** (12345 `2+` fails both arms, judged by eye); coherence 0.30-0.49; B13a at most 0.0004; B13b at most 3.2 %; `stuck` 0.13-0.65 / 0.20-0.64 | red on 3 worlds |
| G8 (a) | contacts across the ground's edge where no ridge stands: reported | 1 244-4 887 pairs per world | reported |
| G8 (b), (c) | unit tests and frames | `the_warp_moves_every_rock_lookup_by_up_to_fifty_km`, `a_cell_reads_its_section_at_its_warped_point`; frames below | met |
| G9 | share with `T` over 1 km 0.38-0.48 | 0.4303 (unit test, 400 000 points, 40 seeds) | met |
| G10 strike valley | at most 0.5 of rock-blind's (3 or more pieces) | 3 200: 12345 **1.69**, 31337 **0.503**, 4242 **1.47**, 71077345 **1.63**; 1 600: 4242 **3.51**, 71077345 **0.72**; 800 4242 **0.89** (3 pieces); 800 71077345 1 piece | red |
| G11 speckle | at most 0.02 | 0.0002-0.0039 | met |
| G12 | floors weak with the level at most 0.85 | 0.463-0.844 | met |
| G13 forearc | at least 0.75 (10 000 or more forearc land cells) | 3 200: 12345 0.86, 31337 0.81, 71077345 0.80; 800 71077345 0.89; **1 600 71077345 0.73** | red on 1 world |
| G14 etched lines | at most 1.35 at the band's edge, 1.25 on fold ground (800, 1 600 km) | band edge: 1 600 4242 **1.67**, 1 600 71077345 1.06, 800 4242 **1.62**, 800 71077345 **1.66**; fold ground 1.03-1.20 (3 200 km, block 1 cell, not binding: 1.01-1.44) | red at the band's edge on 3 of 4 |
| G15 carve edge | at most 1.5 | 0.60-1.27, **1.51 on 800 4242** | red on 1 world, by 0.01 |
| Depth at half the cell | 0.9-1.1 | rock-blind 0.941-0.959, CB-7 1.016-1.071 | met |
| LB-B6 | stage-6 rock identical at matched planet km, 800 km against 1 600 and 3 200 km windows, 100 km in from the edge | column code 0.999-1.000; stage-6 rock 0.41 / 0.80 (4242: 3 200, 1 600) and 0.45 / 0.62 (71077345); on cells on the intersect ground in both 0.47-0.89 | not met (section 4) |
| LB-B7 | karst's and the carve's bars re-run | not run (section 8) | owed |

## 4. What the bars found

- **CB-R2 (G7).**
  - The three new failures are bare and sheet flanks: 800 km 4242 `0+` (44 to 57 km half-width, 7 outlets, 0.71 to
    2.41), 800 km 71077345 `0-` (141 to 144 km, 5 to 8 outlets, 1.14 to 2.24) and 3 200 km 31337 `0+` (108 to 142 km,
    3 to 6 outlets, 0.83 to 2.50).
  - The rock puts more outlets on the front: weak cover (shale's factor 3.1) incises faster, and more catchments reach
    the toe.
  - On 31337 the warp also widens the flank, so 6 outlets make it binding.
  - 800 km 71077345 `0-` is the flank CB-8's README names as O11's class (2.15 on 7 without the sheets).
- **G10.**
  - With the band, the core's edge has no kappa step: the core's rim is schist (LB-4), and so is the band. The step
    moves to the band's outer edge (schist 0.8 to shale 2.5). There CB-8's cut doubles on 3 200 km 4242: a median 755 m
    inside the band, 1 292 m outside it, against rock-blind's 480 m on the same cells (`results/band_edge.txt`).
  - `cb7r.valley` takes the lowest 1 km bin within 15 km of the core, then the highest bins either side. Beyond the
    band it finds member crests standing over the shale (G6 is the same effect), so it reads a valley 13-15 km out,
    500-1 000 m deep on 4 of 18 pieces of 4242.
  - The frame (`frames/valley_region3200_s4242.jpg`, opened) shows the fold train continuous across the band's edge and
    no strike valley along it. The study itself called 4242's reading bimodal and fragile (its section 13.2).
  - Without the band (`ISO_KM` 0) the read is 1.35 on 3 200 km 71077345, against 1.63 with it. So the rock deepens
    the strike valley in either form, and the band's outer edge adds to it.
  - Rock-blind's own reading is not the study's either (119-255 m here, 225-289 m there): CB-8's fade (Ruling LA (ac))
    and the sheets came after the study. The bar is red as written; whether the reader or the band's outer edge should
    change is the owner's.
- **G3.**
  - The study grouped cells by their own column. A fold verges by the column at its axis middle (G-R1), so a world
    where most folds sit on salt (71077345: 127 648 salt cells against 4 542 shale) reads its few shale cells inside
    symmetric folds.
  - The unit test (a ramp on 800 km cells, both columns present) reads 1.51 on shale and basement and 1.03 on salt.
  - 1 600 km 4242's basement reads 1.14. At 0.78 km cells a fold's forelimb is two or three cells, and the bar is
    specified at 800 km.
- **G5 on 31337.**
  - All 3 177 gneiss cells are on shale- or salt-detached columns, none in the band. Their stage-6 depth is 1.97-2.28
    km, the cut 418-795 m, together past the cover's base.
  - The bar's prototype figures are for 71077345 and 4242, which pass (0.013 and 0.000).
- **G14.**
  - The band's outer edge is a kappa step of 3.1 (schist to shale). G-R15 spreads it over a 1.5625 km block, so the cut
    ramps over 4 cells at 800 km and 2 at 1 600 km instead of stepping.
  - The ramp's two ends still read as curvature against rock-blind's smooth fold ground.
  - The study read G14 only on 1 600 km 71077345 (1.25 with G-R15), and that world passes here (1.06). Its "800 km owed
    on the build" is this read.
- **LB-B6.**
  - The columns agree, being planet functions.
  - The stage-6 rock does not, because the windows' belts differ before CB-7 runs. The intersect ground agrees on 0.62
    (3 200 against 800 km) and 0.995 (1 600 against 800 km on 4242).
  - The rock agrees on 0.47-0.89 where both windows have ground. The depth rule reads the structure, and the structure
    reads each window's own zones and `E` (BR-2; Ruling KF's gate at 800 km).
  - Making it hold means a planet-anchored structure: not CB-7's to change. The bar's named mutant (the lens peak from a
    maximum filter) has no literal in this build, which reads the peak per fold.

## 5. Frames (opened and looked at)

- `frames/rock_region3200_s4242.jpg` (rock-blind and CB-7: hillshade, then rock; whole map and the x4 window with the
  most fold relief):
  - CB-7's cover is striped along strike: sandstone member crests, shale synclines, the green band along both sides of
    the core.
  - Rock-blind's cover is one cap colour with a straight patch edge.
  - The hillshade's fold ridges are crisper with the rock. No etched lines.
- `frames/rock_region1600_s71077345.jpg` (Ruling LA (y)):
  - The CB-7 relief is at least as good as rock-blind's: the same drainage, crisper ridges north of the band, no line
    along any contact.
  - The rock map shows the member as rings round the fold noses inside shale, with the schist band between the core and
    the fold belt. Rock-blind's straight limestone and sandstone stripes are gone.
- `frames/zones_region800_s4242.jpg` (zones, rock-blind then CB-7):
  - Zone 3's edge was a ruled arc about 200 km long across the belt. It is now bowed and wavy.
  - The core's edge bends too. The warp also moves the coast at 800 km (40 km against a 512 km map height).
- `frames/valley_region3200_s4242.jpg` (G10's deepest pieces, with the core's and the band's edges drawn): no valley
  along the band's edge; folds run across it.
- `frames/bandedge_region800_s4242.jpg` (the finished world at the band's edge):
  - A dotted line of small pits follows the band's outer edge in the finished relief.
  - It is not in CB-8's stage 7 (`results/s7_bandedge_region800_s4242.jpg`, stage 5 and 7 of both arms).
  - Corrected 2026-12-20 (the verifier's ablation; the first reading, that the late geology stages read the rock cell
    by cell, was wrong). With the app's switches `geology_processes` is off, and turning off karst, the carve or stream
    power changes nothing: the band edge's p95 roughness is 56-59 m either way. Stage 7 itself is already rougher at the
    edge with the rock (23.7 m against 15.0 m rock-blind). What follows is the stages after CB-8 sharpening the ramp
    CB-8's rock leaves across the kappa step at the band's edge (the G14 effect).
  - So the cause is CB-8's kappa-step ramp, not the late stages' reading scale. Reading the rock at the network's scale
    in those stages would likely not cure it. Reported, not fixed: the answer is to be re-asked after the owner's eye
    review of the frames.

## 6. Cost

Quiet machine, each world's two arms run twice in one process (`results/cost.txt`; the bars' runs were loaded by the
mutant builds):

| World | CB-8 rock-blind, ms | CB-8 with the rock, ms | Ratio | Whole world, ms | Ratio |
|---|---|---|---|---|---|
| 3 200 km 4242 | 2 648, 2 643 | 3 222, 3 240 | 1.22 | 7 823, 7 785 / 8 652, 8 670 | 1.11 |
| 800 km 71077345 | 6 085, 6 154 | 6 955, 6 936 | 1.13 | 11 265, 11 273 / 12 180, 12 327 | 1.09 |

The rock read runs every step: `Erosion::factors` with G-R12's 3 x 3 span per ground cell. Stage 6 builds the column
off the ground with one more `build_geology` call.

## 7. CB-8's owed items (the coordinator's fold-in)

- `a_world_maps_hollow_on_the_seam_is_inland`: a hollow across a world map's seam is inland. Mutant: the call site's
  `inland(field, gw, gh, inp.sea, false)`, red.
- `a_lakes_spill_falls_as_its_outlet_is_cut`: a walled bowl whose notch is cut reads its lowest beside-hollow cell at
  33.0 m. With the per-step reset dropped it reads 143.2 m, red.
- CB-8's README section 13 and STATUS: the 12345 `2+` change is the fade build's canyons toward deep below-sea pits
  taken out (row 1219, column 923: 4 395, 147, 4 137 m; 1 043 cells cut over 1 km less), not a lowland cut less.

## 8. Unit tests and mutants

New tests:

- `geology::beds` (7);
- `belt::structure`:
  - `a_fold_verges_by_what_it_is_detached_on`;
  - `the_structure_exports_its_lens_share_and_fill_and_widens_with_the_member`;
  - `a_forearc_takes_its_prism_by_its_trench_sediment`;
  - `a_cells_sediment_is_its_nearest_margins`;
- `belt::dissect`:
  - `the_rock_factor_is_read_at_the_networks_blocks`;
  - the two above;
- `belt::a_cell_reads_its_section_at_its_warped_point`.

Unit mutants: all 26 are red alone (`results/unit_mutants.log`, `tools/unit_mutants.py` holds each literal).

- G11's span collapsed;
- the member's slot test closed;
- fill not read as the first bed;
- the member not scaled, in the stack and in the craton's cap;
- G4's `RIDGE_SHARE` 1.0 and `t0` dropped;
- G12's level 0;
- the fill threshold read as km;
- G9's `ACCRETE_AT` 0;
- G8's `WARP_KM` 0, red both in the rock lookups and in zone 3's section read;
- G13's `FRACTURE_F` 0;
- G6's `ROCK_C` 0;
- the off-ground contact read in metres;
- the gneiss reach flat;
- G3's salt share 0.35;
- the member not scaled in the folds;
- the lens share off its own peak;
- `PRISM_SHARE` 1.0;
- the forearc's sheets not cut;
- no margin read as full sediment;
- the cell's own trench read;
- G-R15's divisor, nearest block and bilinear read each dropped.

World mutants (`results/world_mutants.log`): each bar on one world with its named literal, both arms rebuilt.

| Bar | Mutant | World | Read | Bar's verdict |
|---|---|---|---|---|
| G3 | the salt share 0.5 to 0.35 | 800 km 4242 | salt 1.06 to 1.58 | red |
| G5 | the cut read in metres as km | 3 200 km 71077345 | gneiss at stage 7 0.016 to 0.989 | red |
| G6 | `ROCK_C` 1 to 0 | 3 200 km 4242 | `lift` 1.93 to 1.14 | red |
| G10 | `ISO_KM` 15 to 0 | 3 200 km 71077345 | 1.63 to 1.35 | already red; the band makes the read worse, not better |
| G13 | `FRACTURE_F` 0.5 to 0 | 3 200 km 71077345 | 0.80 to 0.68 | red |
| G14 | G-R15's `k` forced to 1 | 800 km 71077345 | band edge 1.66 to 3.00, fold ground 1.20 to 1.50 | red |
| G15 | D12's fade weight forced to 1 | 3 200 km 4242 | 1.27 to 1.16 | **green**: the bar is a ratio of two arms that both take the mutant, so it cannot see the fade |

G4, G9, G11 and G12's mutants are unit-level (above). The harness prints G4 and G12, and its first `+rk` run
already reads them. G6's first world run found the harness dumped no rock where `ROCK_C` is 0; it now dumps the rock
either way, and CB-8 still reads none.

LB-B7 (karst's and the carve's bars) was not re-run: those bars read the finished world with
`geology_karst`/`geology_carve`, and with G10, G7 and G14 open the owner may change the rock first.

**Green:** `par_test.py` on the tree rebased onto origin `8b2fc431`: 7 587 passed, 0 failed, 231 ignored, 81 binaries
(doctests 1 passed). The aarch64 build (`cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot`) finishes.

## 9. Reproduce

```
MRB_ARMS="c0+sh;c0+sh+rk" MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242,71077345 MRB_FIELDS=<dir> MRB_STAGES=1 \
  <mrb_belts exe> measure_multi_ridge_belts --ignored --nocapture        # cwd crates/cartalith-godot; MRB_TWOX=1 for the depth bar
CB5_OUT=<scratch> py -3.11 -I tools/cb7bars.py <dir> region3200_s4242 ...
py -3.11 -I tools/cb7bars.py <dir> lbb6 region800_s4242 region3200_s4242 100
py -3.11 -I tools/cb7frames.py <dir> rock region1600_s71077345
py -3.11 -I tools/unit_mutants.py <cartalith-native> <target dir>
py -3.11 -I tools/world_mutants.py <cartalith-native> <target dir> <scratch>
```
