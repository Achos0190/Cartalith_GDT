# CB-5's Python prototype: trunk rivers routed on the belt envelope (2026-12-15)

`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.8 asks for a Python prototype before CB-5 is built in Rust. This is it, run
on real CB-4 worlds rather than a 200 km toy square. **No Rust and no app code changed.** Everything here is a prototype,
its measurements and a verdict.

**Verdict: no-go for CB-5 as section 11.1 states it.** Trunks are necessary: with no trunk, 0-7 % of outlets capture at
3 200 km. They are not sufficient: as specified, capture is 0.63, 0.65 and 0.82 at 3 200 km, so CB-R3 (0.8) holds on 1
seed of 3. The valleys read as trenches. On CB-4's own relief the trunks raise the belt's closed basins about tenfold.
Section 6 says what fails and what would have to change. CB-5's Rust lane should not start until a revised design passes
this prototype.

Contents: 1 what was run; 2 the prototype; 3 what was fixed in the prototype on the way (and is not the design); 4 the
numbers; 5 frames, opened and judged; 6 verdict, causes and what would change; 7 limits; 8 reproduce.

## 1. What was run

- Worlds: `origin/main` `b8b934b4` (CB-4 verified), the `mrb_belts` harness, arm **`c0`** (the causal switch on, CB-4).
  Region 3 200 km seeds 12345, 31337 and 4242, and the planet (40 075 km) seed 12345. Release binary, fresh worktree
  `C:/cw/cb5p` with its own target, scratch `APPDATA`/`LOCALAPPDATA`/`CARTALITH_CONFIG_PATH`; all are removed now.
  Command (per world tag):
  `MRB_ARMS=c0 MRB_WORLDS=region3200 MRB_SEEDS=12345,31337,4242 MRB_FIELDS=<dir> mrb_belts-*.exe measure_multi_ridge_belts --ignored --nocapture`.
  The belt's margins as the harness printed them are in `results/harness_margins.txt`.
- Inputs read from each dump: `.height.f32` (as metres above the sea through the sidecar's `sea` and `mpu`),
  `.env.f32` (`E`, metres), `.zone.u8`, `.btype.u8` (the belt's margin cells), `.tc.f32` and `.col.u8` (fold
  wavelength = 27 x competent member, x1.15 over salt).
- Script: `cb5_proto.py` (one world per call, prints one JSON line, writes `<stem>_cb5.json` and frames).
  `cb5_table.py` makes `results/table.txt`. Each world takes about 20-60 s.

## 2. The prototype (`cb5_proto.py`'s docstring has the detail)

Stage 4 as section 11.1 states it:

- **Margins.** These are the `btype` collision and ocean-continent cells, cut into connected pieces. Arc length is the
  geodesic distance from one end. The strike is a principal-axis fit over 150 km. The sidecar's traced polylines are the
  graph's, not the belt's: on 3 200 km seed 12345 they held one 14-point collision line and one 136-point
  ocean-continent line, against 1 840 margin cells.
- **Front-to-divide distance `W_fd`.** For each margin, side of the crest and 50 km of arc, the divide is `E`'s maximum
  across strike. `W_fd` is the 98th percentile of the distance from the divide on that side.
- **Outlets.** They are placed every `W_fd / 2.1` (Hovius) in arc length on each side, with the phase at half a spacing.
  Rust seeds the phase in planet km. The outlet is the belt-edge cell of a narrow strip that lies farthest from the
  divide. The head is that strip's highest `E`.
- **Catchments.** Each outlet owns the strip between its neighbours, from the front to the divide. One collision trunk
  in three is antecedent: its head is halfway down the back slope, and the back strip joins its catchment.
- **Course.** A Dijkstra path inside the catchment. The cost is km times `1 + 1.5 n(x, y)`, plus 0.05 km per metre
  climbed on `E`. `n` is a smooth noise in planet km at 25 km wavelength (the wander term). The course **ends where it
  first meets the toe (`E` <= 10 m) or the sea**: that cell is the outlet.
- **Valley.** A concave graded floor, with slope proportional to `(x + 2 km)^(-1.67 x 0.45)` from the head (Hack, and a
  concavity of 0.45). It is held under the ground and does not increase toward the outlet. The outlet sits 1 m under the
  lowest ground within 2 cells. The sides rise 250 m/km (the parked `GAP_SIDE_M_PER_KM`).
- **Tilt.** Each catchment is tilted to its trunk at 2 m/km by distance to the course (`TILT_M_PER_KM`; section 11.1's
  value), inside the belt only.
- **Stage 5 growing on it.** `S5 = min(ground + tilt, V) + folds x (1 - w)`, where `w` is the corridor weight: 1 on the
  course, falling to 0 at one fold wavelength past the valley's rim. Corridor cells are held 1 m per cell above their
  trunk's floor, so the trunk is the corridor's base level.

Arms, each routed by priority flood from the sea and the map edge (a cell drains to the neighbour that reached it first,
i.e. its lowest, or over its depression's spill). Area is accumulated in km^2.

| Arm | Ground | Relief on it |
|---|---|---|
| `cb4` | the dump as is (no trunks) | - |
| `trunks` | `B`, CB-4's height low-passed over land at one fold wavelength (sigma 9.4 km at 3 200 km) | CB-4's own fold-scale relief `R = H - B`, x (1 - w) |
| `flat` | as `trunks` | `R` with its negative part removed in the belt |
| `s3` | `S3`: CB-4 low-passed at 3 wavelengths, blended to `H` over `E` 0-200 m (the stage-3 stand-in) | none, no trunks |
| `syn0` | `S3` | synthesised whalebacks (section 11.1 stage 5: trains one wavelength apart across the smoothed strike, lognormal lengths median 25 km and p90 50 km, relay gaps 15-40 %, cos^2 over half the wavelength, flat synclines, amplitude min(110 m/km x lambda, 0.8 E)), no trunks |
| **`syn`** | `S3` with trunks | whalebacks x (1 - w): **the design under test** |
| `syn_t10` | as `syn`, tilt 10 m/km | as `syn` |
| `syn_graded` | each belt cell takes `S3` at its nearest course cell (the envelope's along-strike fall replaced by the trunk's) | as `syn` |
| `syn_terrace` | each syncline (between two crests) flat across strike at its trunk's crossing level | as `syn` |
| `syn_ng`, `syn_terrace_ng`, `syn_terrace_ng10` | as `syn` / terrace / terrace with a 10 m/km tilt | whalebacks with a median of 80 km and gaps of 2-8 %, so trunk corridors rather than relay gaps end most of them |
| `syn_rim` | as `syn` | plus a continuous 150 m frontal ridge over `E` 10-400 m, opened only by the corridors |

## 3. What was fixed in the prototype on the way (not the design)

Each of these was found by tracing the flow along a failing course (`dbg` runs, not kept), and fixed before the numbers
below.

- **The sidecar's polylines are not the belt's margins** (above): 8 trunks on 3 200 km 12345 became 30.
- **The outlet** was first graded to the low-pass ground. CB-4's lowland beside it is lower, so the river left the
  course one cell short of the outlet. Fixes: the outlet sits under the lowest ground within 2 cells, and corridor
  cells stay above the floor. Capture on the `trunks` arm went from 0.06 to 0.36 on 12345.
- **Courses that ran on along the toe or past a sea inlet** lost the river at a flat or at the sea. Courses now end at
  the first toe or sea cell. On 12345 `trunks` went from 0.33 to 0.50 and `syn` from 0.47 to 0.63.
- **The first stage-3 stand-in, `L + E`**, used for `L` a 40 km low-pass of the belt-free land. It had 121 closed basins
  over 25 km^2 in the belt on its own. `L` dips under a belt toward its coasts, and `E` is negative over the foreland
  moat. Its trunks ended in pits. It tested the stand-in, not the design, and was replaced by `S3` above, which holds 1,
  14 and 9 basins on its own.

## 4. The numbers (`results/table.txt`, `results/<stem>_cb5.json`)

Three 3 200 km seeds in the order 12345, 31337, 4242; then the planet, seed 12345.

**The trunks** (same courses in every arm):

| World | Trunks (antecedent) | Hovius ratio | Catchment median km^2 | Sinuosity median (p10-p90) | Straight runs > 20 km (longest) | Valley depth median (`trunks` arm) |
|---|---|---|---|---|---|---|
| 3 200 km 12345 | 30 (2) | 2.10 | 3 439 | 1.12 (1.06-1.28) | 19 of 30 (66 km) | 1 398 m |
| 3 200 km 31337 | 78 (6) | 2.10 | 847 | 1.08 (1.00-1.28) | 21 of 78 (67 km) | 1 449 m |
| 3 200 km 4242 | 28 (3) | 2.10 | 9 467 | 1.15 (1.08-1.25) | 25 of 28 (52 km) | 1 890 m |
| planet 12345 | 724 (60) | 2.10 | 8 041 | 1.06 (1.00-1.12) | all (275 km) | 1 395 m |

The Hovius ratio is 2.10 by construction, so CB-R2 holds trivially. CB-R5 (sinuosity 1.05-1.4) holds; **its straight-run
rule fails on every world**. The planet's 19.6 km cells make every course a run of straight cells.

**CB-R3, the share of trunks whose outlet cell carries at least half its catchment** (in brackets: the same within 2
cells of the outlet):

| Arm | 12345 | 31337 | 4242 | planet |
|---|---|---|---|---|
| `cb4` (no trunks) | 0.07 (0.20) | 0.06 (0.24) | 0.00 (0.18) | 0.26 (0.90) |
| `trunks` | 0.50 (0.60) | 0.62 (0.73) | 0.75 (0.82) | 0.83 (0.98) |
| `flat` | 0.57 (0.67) | 0.63 (0.74) | 0.75 (0.82) | 0.88 (0.99) |
| `syn0` (no trunks) | 0.00 (0.13) | 0.03 (0.22) | 0.00 (0.11) | 0.24 (0.89) |
| **`syn`** | **0.63** (0.70) | **0.65** (0.76) | **0.82** (0.93) | **0.89** (0.99) |
| `syn_t10` | 0.67 | 0.68 | 0.82 | 0.90 |
| `syn_graded` | 0.70 | 0.69 | 0.89 | 0.90 |
| `syn_terrace` | 0.73 | 0.68 | 0.89 | 0.89 |
| `syn_ng` | 0.60 | 0.67 | 0.79 | 0.89 |
| `syn_terrace_ng` | 0.70 | 0.65 | 0.89 | 0.89 |
| `syn_terrace_ng10` | 0.77 | 0.69 | 0.89 | 0.89 |
| `syn_rim` | 0.70 | 0.65 | 0.86 | 0.89 |

**Where the water goes, `syn` arm, medians over trunks**:

| | 12345 | 31337 | 4242 |
|---|---|---|---|
| course to outlet: the outlet's flow over the most flow on the course | 1.00 | 1.00 | 1.00 |
| share of a catchment whose water first meets its own course | 0.46 | 0.51 | 0.50 |
| share of a catchment whose water meets any course | 0.60 | 0.70 | 0.73 |

So the courses deliver what they collect. The loss is in collection: 27-40 % of each strip drains past every course.

**Closed basins over 25 km^2 touching the belt** (count; the bar is "must not rise"; CB-R4 allows at most 30 on a stage-5
surface):

| Arm | 12345 | 31337 | 4242 | planet |
|---|---|---|---|---|
| `cb4` | 2 | 5 | 4 | 5 |
| `trunks` | **32** | **50** | **73** | **412** |
| `flat` | 14 | 23 | 27 | 405 |
| `s3` | 1 | 14 | 9 | 33 |
| `syn0` | 17 | 27 | 61 | 72 |
| `syn` | 13 | 28 | 42 | **422** |
| `syn_terrace` / `syn_terrace_ng` | 36 / 44 | 32 / 37 | 78 / 134 | 471 / 465 |
| `syn_rim` | 21 | 85 | 104 | 426 |

**Land where `E` is 0** (section 11.8's whole-world bar, 20 m): RMS 0.0-5.5 m on every arm and world, and at most 0.009 %
of those cells moved more than 1 m. It passes.

## 5. Frames, opened and judged (`frames/`)

Each frame shows four panels, left to right: `cb4 | trunks | syn | syn_rim`. They are hillshades with x3 vertical
exaggeration, the same in every panel. `x1` is the whole window and `x4` is a quarter of its width about the densest
cluster of outlets. In `_rivers` frames, blue is drainage over 200 km^2 (planet: 4 cells), red is the courses and
yellow the outlets.

- **3 200 km 4242, x4** (`region3200_s4242_c0_x4_hs.jpg`, `_x4_rivers.jpg`). In `trunks`, every trunk is a straight-sided
  gash 1-2 km deep. Where a corridor smooths the folds, flat white planes stand beside the cut, and one has a
  rectangular cliff. In `syn` and `syn_rim`, the whaleback field is a regular dotted texture. The trunks are smooth
  planar V-gorges with no tributaries, running in straight stretches with right-angle jogs from the 8-connected path.
  The river overlay shows **the strips between trunks draining straight down-dip in parallel streams** that exit the
  belt between outlets. That is the capture loss in section 4. **Trenches, not natural valleys.**
- **3 200 km 4242, x1**. The `trunks` gorges are visible at x1 as dark gashes across the belt.
- **3 200 km 12345, x4**. The `trunks` corridors read as smoothed swaths across the fold trains, with straight parallel
  furrows at the bottom right. The courses are visible as cuts at the belt's north end.
- **Planet 12345, x4**. Each trunk notches the 1-2 cell ridge as a one-cell saw-tooth. The 400-odd new closed basins on
  every trunk arm are those notches' one-cell pits (383 km^2 a cell). At the planet's scale the trunks are below a cell,
  and section 11.4's sampling rule should give them no weight.
- **`syn_terrace`** (seen in an earlier run's frames, same courses). Its steps draw long straight scarp lines across
  strike in the relay gaps. It is not a look to keep.

## 6. Verdict, causes and what would change

**No-go.** The design as section 11.1 states it fails three ways:

- **CB-R3: 1 seed of 3 at 3 200 km.** The trunk courses carry all they collect to the outlet. But only half of each
  strip drains into its own course, and 27-40 % into no course at all.
  - The 2 m/km tilt cannot turn water off a wedge whose dip is 17-35 m/km. Over `W_fd`, a stream drifts along strike
    by `W_fd x tilt / dip`. That is `W_fd/9` to `W_fd/17`, where reaching a trunk takes up to half a spacing
    (`W_fd/4.2`). That is arithmetic, not a measurement.
  - Each structural fix tried adds no more than 0.1-0.14, and the gain varies by seed: a 10 m/km tilt, synclines graded
    or terraced to the trunk, long whalebacks ended by the corridors, a continuous frontal ridge. 31337 never passes
    0.69.
  - None reaches 0.8 on all three seeds. Every one that gains capture adds closed basins.
- **Basins.** On CB-4's own relief (`trunks`), trunks raise the closed basins in the belt from 2-5 to 32-73. On the
  synthesised stage 5, trunks hold or lower them against no trunks (17 -> 13, 27 -> 28, 61 -> 42). But the whaleback
  field itself breaks CB-R4 on 4242 (61 without trunks), which is the risk section 11.8 names for CB-6. On the planet,
  trunks add over 400 one-cell pits.
- **Trenches.** A concave graded floor under a planar wedge is 1.4-1.9 km deep at mid-course. With fixed 250 m/km sides
  and no tributaries it draws a straight V-gorge. 19-25 trunks per 3 200 km world have straight runs over 20 km.

**What would change it** (for the CB-5 brief, to be re-run through this prototype before any Rust):

1. **Read capture at CB-6, not at CB-5.** Section 11.8 already reads CB-R3 "on a plain D8 routing" of the stage-5
   surface. This prototype shows the trunks alone take capture from 0-7 % to 50-82 %, and the rest is the structure's.
   CB-5 should be judged on course-to-outlet (1.00 here) and own-course share. CB-R3 itself moves to CB-6's gate.
2. **Make the strips between trunks drain along strike.** It has to be structural, not a tilt. Two candidates were not
   built here:
   - outlets denser than Hovius's main rivers, with the in-between strips counted as the small front catchments that
     real belts have (the bar would then exclude them by definition, a change to CB-R3 for the owner);
   - synclines closed down-dip by staggered whalebacks whose relay gaps never line up across trains, so a gap drains
     into the next syncline, not to the front.
3. **Do not carve finished valleys at CB-5.** Place the course and its floor as pins (section 11.1 stage 7's "trunk
   floors pinned"), give the floor a bounded depth (at most the local fold relief, not a graded cut from the divide), and
   leave the valley's shape and tributaries to CB-8's dissection. The 250 m/km planar V is what reads as a trench.
4. **Course as a vector in planet km.** The course should be a smoothed polyline with curvature noise, rasterised, not an
   8-connected grid path. That would end the straight runs and the right-angle jogs.
5. **No trunk cut below about two cells** (section 11.2's sampling rule): none at the planet.

## 7. Limits

- `B` and `S3` are stand-ins taken from the finished CB-4 world, not the engine's own stage-3 surface (`L + E` is not
  dumped).
- The strips are cut on `E`'s crest, but the ground is CB-4's low-pass. Where the two divides differ, part of a strip
  drains to the other side and counts against capture. This prototype cannot say how much of the 27-40 % that is. A
  Rust CB-5 routing on `S3 = L + E` has the divide at `E`'s crest by construction.
- The antecedent side is arbitrary here: one side of each margin, where Rust reads the lower plate. Antecedent capture
  on `syn`: 0, 0.83, 1.0 and 0.9 by world.
- 31337's 78 trunks have small catchments (median 847 km^2), so the cell-level geometry weighs most there.
- Only one planet seed and three 3 200 km seeds were run; 800 and 1 600 km were not. Run times are single runs on a
  shared machine, and no timing claim is made.

## 8. Reproduce

```
git worktree add --detach C:/cw/cb5p origin/main          # b8b934b4
CARGO_TARGET_DIR=C:/cw/cb5p_target cargo test --release -p cartalith-godot --test mrb_belts --no-run
APPDATA=<scratch> LOCALAPPDATA=<scratch> CARTALITH_CONFIG_PATH=<scratch>/cfg.json MRB_ARMS=c0 MRB_WORLDS=region3200 \
  MRB_SEEDS=12345,31337,4242 MRB_FRAME_SEEDS=0 MRB_FIELDS=<fields> <mrb_belts.exe> measure_multi_ridge_belts --ignored --nocapture
  (and MRB_WORLDS=world40k MRB_SEEDS=12345)
python -I cb5_proto.py <fields> region3200_s12345_c0 <out>       # one call per world; CB5_SAVE=1 also writes each arm's surface
python -I cb5_table.py <out> region3200_s12345_c0 region3200_s31337_c0 region3200_s4242_c0 world40k_s12345_c0
```
