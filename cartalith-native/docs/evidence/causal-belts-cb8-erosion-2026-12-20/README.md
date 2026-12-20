# CB-8 in Python: does a network-growth erosion gather the bare flanks? (2026-12-20)

This folder answers the question CB-6 round 4 left for CB-8 (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, round 4's "Next"
item 2; Ruling KX (c) gives the bare flanks to CB-8). It also runs section 11.8's early check "Rock-aware erosion does
nothing". It is Python only, and no engine code changed.

**Question.** Does an erosion that grows a drainage network gather a smooth bare flank into Hovius's outlet spacing? Two
tests:
- CB-R2: half-width over the mean spacing of the transverse outlets, at most 1.86, read by round 4's `hk.py`.
- Coherence back in the real span (0.18-0.60) after erosion, at 800, 1 600 and 3 200 km.

## 1. Answer

**No erosion passes every bare flank. CB-8 has no build specification yet.**

The best candidate is `grow+K=2+D=0.5+keep=1`: network growth with the folds standing from the start. It does three things
well:
- **Folded flanks pass at every scale.** 1 of 34 is over 1.86 on round 4's surfaces, tuning plus held out, and that one is
  Ruling KZ's front across the strike.
- **Coherence comes into span on 17 of 20 surfaces.** The other three are held-out 483920 at 800 and 1 600 km (0.63-0.69).
  The stand-in has 5 of 12 held-out surfaces over.
- **Every bare flank narrower than 117 km passes.** That is 8 distinct flanks. The real bare flanks that have a reading are
  97-107 km wide.

It still fails 4 bare flanks, all 117 km wide or more:

| World and flank | Half-width | Stage 5 (no erosion) | After the candidate |
|---|---|---|---|
| 3 200 km 12345 `2+` | 239 km | 2.37 | 2.47 |
| 3 200 km 31337 `0+` (the owner's comb flank) | 118 km | 2.84 | 2.15 |
| 800 km 71077345 `0-` | 135-148 km | 1.99-2.0 | 2.0-2.01 |
| 1 600 km 71077345 `1+` | 117 km | 0.91 | 2.41 |

The last one is made worse by the candidate (section 4).

**What doesn't work:**
- Stream power in km with no uplift (`sp`) leaves 4 of 10 bare flanks over. By eye it combs.
- No erosion tried, the stand-in included, is grid-independent. At half the cell size they cut 0.55-0.75 as deep (section 5).

**Rock.** The existing rock kernel inside today's dissection moves the cut toward shale. Its rho of the change against κ is
0.50-0.55, against a permuted control of 0.001. CB-C2 (d) itself reads:
- 0.18 with limestone crests and 0.125 with sandstone crests, at the engine's contrast exponent 0.5;
- 0.39 at exponent 1.0.

So section 11.8's kill condition ("rho stays under 0.15") is not met for carbonate cover, and is met for sandstone (section 6).

**Two findings correct earlier rounds** (section 7):
- Round 4 read CB-R2 on surfaces with internal pits. 2-55 % of a belt drained into them and was not counted.
- The stand-in's half-depth cut at finer cells does not come from area counted in cells.

## 2. What was run

`cb8.py` (every erosion, the reader, the rock check, the sheets and the tables) and `cells.py` (grid dependence). Both
import round 4's `k6.py`, which puts `hk.py`, `erode.py`, `folds.py`, `read.py` and `fast.py` on the path.

**Surfaces.**
- 3 200 km and 1 600 km: round 4's own stage-5 surfaces, `f6_<stem>_<surface>.npz`, copied from round 4's scratch.
- 800 km: drawn by `cb8.py make` from region800 dumps of the current engine (`66cc390b`, `mrb_belts.rs` with
  `MRB_ARMS=c0+nf`).
- Each world has two surfaces:
  - `none`, the bare belt;
  - round 4's folds `new+wide+wob=15+stiff=40`, draw 0 (`_1` is draw 1, run on the held-out seeds).
- The `nf` arm turns `tect.belt_folds` off. It was a local, uncommitted harness line.

**Worlds.**
- Tuning: 3 200 km 12345, 31337 and 4242; 1 600 km 12345 and 31337; 800 km 12345, 31337 and 4242.
- Held out, run once after the design was frozen: 71077345 and 483920 at all three scales.

**The reader.**
- `read.world`: coherence, on a grid coarsened to 1.5625 km.
- `hk.world_flanks`: CB-R2, limit 1.86, unchanged.
- A flank is bare when less than half of its own ground is in the fold zones (round 4's rule).
- **Every surface is drained before it is read** (`drain`: a priority flood with an ε of 0.01 m, Barnes et al. 2014). It
  stands in for the engine's late `breach_belt_pits`, which the stand-in does not have (section 7).
- `stuck` in the results is the share of belt cells that drained into a pit before draining. It is recorded for `run`
  lines, and left out of the lines re-read from saved surfaces.

**The erosions** (`+name=value` sets a constant):

| Name | What it is | Source |
|---|---|---|
| `sd` | the stand-in, `erode.dissect`: the engine's `orogen_dissect` at its defaults (K 0.03 a step, 24 steps, routing rebuilt every 4, area in cells, pinned where `E` is at most 10 m or at sea) | the engine |
| `sp` | stream power `dh/dt = -K A^m S + D lap h`, area in km², lengths in km, implicit in the receiver (n = 1), priority-flood routing rebuilt every step, no uplift | Howard 1994 (detachment-limited law); Perron, Kirchner and Dietrich 2009 (stream power with linear creep); Braun and Willett 2013 (the implicit step) |
| `grow` | the same law while the belt rises. Every free cell starts on the belt-free ground (`World.join(L, 0)`) and is lifted back to its surface at a steady rate over the run. `keep=1`: the folds and the syncline fill stand from the start and only the envelope rises | Castelltort and Simpson 2006 (rivers on a widening range keep their courses or are captured; the spacing follows the half-width); Willett et al. 2014 (divide migration) |
| `widen` | `grow` with each cell starting to rise at `T0 (1 - E / E_ref)` of the run (`E_ref` the crest within 150 km) | Castelltort and Simpson 2006 |
| `none` | no erosion, only the drain | - |

**Fixed in every run:**
- With m = 0.5, `K t` is dimensionless and `D t` is in km², so the constants mean the same at every scale.
- No cell is cut below `min(S, 10 m)`. This is the engine's `OrogenTuning::floor_m`; without it the rivers graded to the
  sea cut land below sea level, and the reader saw sea.
- N = 120 steps for `grow` and `widen`. The synthetic flank's cut does not move with more steps: 480 reads like 120.

**Rounds.** At most two rounds of changes, then the held-out seeds.

## 3. Numbers

All tables are in `results/tables.md` (`cb8.py tab`). "Over" counts flank-surface pairs over 1.86, out of those with 3 or
more transverse outlets. Coherence is the median, with the range in brackets.

**Round 1, the tuning worlds, round 4's folds (draw 0)** (`results/r1.jsonl`):

| Erosion | Bare over / read | Folded over / read | Coherence | Cut p50 / p90 m |
|---|---|---|---|---|
| none (stage 5) | 3 / 9 | 2 / 19 | 0.79 (0.48-0.85) | 0 |
| `sd` | 4 / 8 | 0 / 18 | 0.42 (0.25-0.60) | 60 / 220 |
| `sp+K=1+D=0.5` | 4 / 10 | 0 / 17 | 0.37 (0.26-0.53) | 108 / 389 |
| `grow+K=1+D=0.5` | 2 / 8 | 7 / 18 | 0.36 (0.26-0.59) | 78 / 305 |
| `grow+K=2+D=0.5` | 2 / 7 | 5 / 18 | 0.32 (0.22-0.55) | 193 / 735 |
| `widen+K=2+D=0.5` | 1 / 8 | 5 / 18 | 0.33 (0.21-0.53) | 178 / 662 |
| `grow+K=2+D=0.5+lift=1` | 1 / 7 | 5 / 18 | 0.32 (0.21-0.53) | -47 / 302 |

On the bare surfaces (`none`) the same order holds:
- the stand-in leaves 4 of 8 bare flanks over;
- `grow` leaves 2 of 7-8;
- `widen` leaves 1 of 8.

Network growth gathers bare flanks, but with the folds rising it breaks folded ones. The rivers set on the low ground cut
across the rising folds: 3 200 km 4242 `0+` goes from 1.29 to 2.1-2.2, with 25-27 outlets.

**Round 2: the folds stand from the start** (`results/r2.jsonl`):

| Erosion, round 4's folds | Bare over / read | Folded over / read | Coherence | Cut p50 / p90 m | p95 height kept |
|---|---|---|---|---|---|
| **`grow+K=2+D=0.5+keep=1`** | 2 / 7 | 1 / 17 | 0.41 (0.24-0.48) | 203 / 710 | 0.91 |
| `+rough=100` (100 m of 8 km noise on the ground it rises from) | 2 / 7 | 1 / 14 | 0.34 (0.22-0.45) | 203 / 717 | 0.91 |
| `grow+K=4+D=0.5+keep=1+lift=1` | 1 / 6 | 2 / 17 | 0.35 (0.24-0.49) | -51 / 512 | 0.99 |

- With `keep`, the one folded flank over is 1 600 km 12345 `0+` (2.36), Ruling KZ's front across the strike.
- Roughness adds nothing.
- `lift` loses outlets (6 bare flanks read instead of 7), and one bare flank reads 4.47.
- The design was frozen as `grow+K=2+D=0.5+keep=1`.

**Held out: 71077345 and 483920, three scales, two draws** (`results/heldout.jsonl`):

| Surface | Erosion | Bare over / read | Folded over / read | Coherence |
|---|---|---|---|---|
| round 4's folds | none | 4 / 16 | 0 / 18 | 0.81 (0.73-0.89) |
| round 4's folds | `sd` | 3 / 16 | 0 / 18 | 0.59 (0.37-0.77) |
| round 4's folds | **candidate** | 4 / 16 | 0 / 17 | 0.47 (0.28-0.69) |
| bare | `sd` | 1 / 8 | 2 / 9 | 0.46 (0.28-0.80) |
| bare | candidate | 2 / 8 | 1 / 9 | 0.30 (0.23-0.59) |

Per flank, the candidate:
- **fixes** 3 200 km 483920 `0+`: 2.13 at stage 5, 0.81-0.83 after (stand-in 1.83-1.96);
- **leaves** 800 km 71077345 `0-` at 2.0 (stand-in 2.2-2.3);
- **breaks** 1 600 km 71077345 `1+`: 0.91 to 2.41 (section 4).

Coherence is over 0.60 on 800 km 483920 (0.69, 0.63) and 1 600 km 483920 draw 1 (0.63). The stand-in reads 0.77 and 0.72
on the same surfaces.

**Every bare flank the candidate reads, by width** (tuning on round 4's folds; held out on both surfaces): the eight distinct bare
flanks narrower than 117 km all pass (0.24-1.58). Of the seven 117 km or wider:
- 4 fail: 239, 135-148, 118 and 117 km;
- 3 pass: 3 200 km 12345 `0+` at 168 km reads 1.04; 3 200 km 71077345 `0-` at 134-154 km reads 0.29-0.37; 800 km 483920
  `0+` at 124 km reads 0.61.

On the real side, by the same reader (`causal-belts-cb6-folded-2026-12-19/results/real_fixed.jsonl`):
- the bare flanks that read are 97-107 km wide (Peru 1.67, the Sierra Nevada 1.84, Chile 1.67);
- every real flank wider than that is folded or thrust and drains along strike to 1-2 gaps: the Zagros 227 km, the Valley
  and Ridge 160 km, Bolivia 337 km;
- the Himalaya, at 165 km, reads 0.54 on 3 outlets.

No real bare flank 117-240 km wide was measured, so there is nothing to check those four against.

## 4. Frames, opened and looked at

Each sheet has one column per arm. Its rows are the window at x1, x1 with rivers, an x4 window, and x4 with rivers.

| Sheet | Columns | Seen |
|---|---|---|
| `frames/cb8_31337_west.jpg` (3 200 km 31337 west, corner 150,820) | round 4: stage 5, `sd`, `grow` without keep, the candidate; bare with `grow` | `sd` keeps the whalebacks and their trellis but draws straight parallel D8 strands on the coastal slope. `grow` without keep cuts a dense dendritic network straight across the folds, which fade. The candidate keeps the whalebacks: rivers run in the synclines and cross in gaps, and the coastal flank gathers into fewer, longer valleys. The bare surface eroded is dendritic and radial, with many outlets on the east coast |
| `frames/cb8_12345_worst.jpg` (3 200 km 12345, corner 984,580; flank `2+`, 2.47) | round 4: stage 5, `sd`, the candidate; bare with `grow` | The flank falls to an inland sea's shore. Stage 5 and `sd` are smooth with faint gullies. The candidate dissects it into many short valleys, but few reach the divide, so the transverse outlets are few and clustered |
| `frames/cb8_heldout_region1600_s483920.jpg` (held out, corner 759,114) | round 4: stage 5, `sd`, the candidate; bare with the candidate | En echelon whalebacks on every column but the bare one. Stage 5 and `sd` draw rows of straight parallel D8 rivers on the filled flats. The candidate replaces them with dendritic valleys on the seaward edge and keeps the folds inland. Coherence here: 0.82 at stage 5, 0.68 after `sd`, 0.58 after the candidate |
| `frames/cb8_region800_s12345.jpg` (800 km 12345, corner 582,859) | round 4: stage 5, `sd`, the candidate; bare with `grow` | The stand-in hatches the steep flank with straight diagonal gullies (a comb at x4). The candidate cuts dendritic valleys of varied length there; the bare arm looks the same. Stage 5's filled basin carries straight parallel rivers until something erodes it |
| `frames/cb8_outlets_region1600_s71077345_1plus.png` (the flank the candidate breaks) | stage 5 with round 4's folds; the candidate. Transverse catchments in colour, outlets in magenta | Stage 5: one large catchment reaches the divide from the south and the outlets spread along the front. After the candidate the southern half drains in short coastal streams that stop short of the divide (more than 0.15 half-widths away), so the reader does not count them. The transverse outlets that remain cluster on the inner bay to the north. The mean spacing falls to about 49 km, and the ratio rises to 2.41 on 6 outlets |

The last frame is the pattern behind every failing bare flank. A wide bare flank dissects into many short coastal
catchments, and the few that reach the divide sit on one part of the front. On the owner's comb flank (31337 west `0+`)
the outlets fall on only part of the front in the same way.

## 5. The erosion is not grid-independent

`cells.py` builds a synthetic flank: 200 by 100 km at 40 m/km, with 30 m of value noise. It erodes the flank on a 1.5625 km
grid and on a 0.78125 km grid, then compares the cut at matched km points (`results/cells.jsonl`).

| Erosion | Noise lattice | Cut p50, 1.5625 to 0.78125 km | Mean |
|---|---|---|---|
| `sd` | 3.1 km | 104 to 55 m | 157 to 104 m |
| `sp+K=0.72+N=24` | 3.1 km | 146 to 98 m | 200 to 141 m |
| `grow+K=2+D=0.5` | 3.1 km | 200 to 111 m | 263 to 161 m |
| `sd` | 6.25 km | 95 to 52 m | 156 to 102 m |
| `sp+K=0.72+N=24` | 6.25 km | 219 to 164 m | 224 to 164 m |
| `grow+K=2+D=0.5` | 6.25 km | 201 to 111 m | 266 to 163 m |

Three variations change nothing:
- more steps: 96 for `sp` reads like 24, and 480 for `grow` reads like 120;
- a channel-head area (`ac=5` km²): worse, 19.5 to 11.0 m;
- a coarser noise lattice: the ratios stay at 0.55-0.75.

**Why.** At m = 0.5 the coefficient does not depend on the cell size, even for the stand-in, which counts area in cells:
`K (A / c²)^0.5 / (L / c) = K A^0.5 / L`. The difference comes from the router. On a slope where the flow has not yet
gathered, a D8 cell drains a strip one cell wide, so its area halves when the cell halves.

**Not D8 alone (added 2026-12-20 by the thrust-sheet round).** With the area spread to every lower neighbour (`+mfd=1.1`,
Freeman 1991) the ratios are 0.58-0.59 at the median and 0.64-0.65 at the mean, against D8's 0.55 and 0.61 in the same run
(`../causal-belts-cb6-sheets-2026-12-20/results/cells.jsonl`). On a slope where the flow has not gathered, any router gives
a cell its upslope length times its own width.

Round 4's "counting in cells, it cuts half as far" has the right number and the wrong cause. A CB-C4-style bar on the
dissection (the same window at two grids, within 25 m) fails for every erosion tried.

## 6. Rock: CB-C2 (d) inside today's dissection

`cb8.py rock` on 3 200 km 4242, round 4's folds, draw 0 (`results/rock.jsonl`).

**The rock map is a stand-in for stage 6**, which is not built:
- fold-ground cells whose fold height is at least half the most fold height within 12.5 km (one median spacing) are the
  competent facies;
- every other fold-ground cell is shale;
- 108 814 fold cells in all, 13.2 % of them crest.

κ is from `geology::ROCK_PROPS`: limestone 0.60, sandstone 0.80, shale 2.5. The coefficient is multiplied by κ^c, with c
being `tect.resist`'s default 0.5.

The rock map is held still: no contact is crossed as the surface drops. So this is an upper bound on what rock can do
through contacts that follow the folds.

| Erosion | c | Crest rock | rho(κ, cut) | rho(κ, rock cut - blind cut) | rho(strength, relief change), B1′-style | Median cut, crest vs shale: blind, then rock-aware |
|---|---|---|---|---|---|---|
| `sd` | 0.5 | limestone | **0.18** | 0.55 | 0.064 | 186 vs 134, then 171 vs 245 m |
| `sd` | 1.0 | limestone | 0.39 | 0.55 | 0.088 | 186 vs 134, then 168 vs 463 m |
| `sd` | 0.5 | sandstone | **0.125** | 0.50 | 0.060 | 186 vs 134, then 194 vs 245 m |
| candidate | 0.5 | limestone | 0.106 | 0.37 | 0.129 | 516 vs 386, then 605 vs 735 m |
| candidate | 1.0 | limestone | 0.234 | 0.37 | 0.167 | 516 vs 386, then 752 vs 1 232 m |

Every permuted control (rng seed 20261220) is at most 0.005 in absolute value.

How to read it:
- Rock-blind erosion cuts the crests deeper, because they are high and steep. The rock turns that over.
- The weak absolute rho is that blind pattern competing with the rock.
- The rock signal is real: the change correlates with κ at 0.37-0.55, every control is under 0.005, and the crest-versus-shale
  cut is reversed.
- CB-C2 (d) passes at 0.15 only for carbonate cover at the default contrast, or for any cover at c = 1.0.
- B1′ (the relief reading GF-2 failed) stays under 0.15 except on the candidate at c = 1.0 (0.167).

So section 11.8's kill condition is not met. CB-8 can be rock-aware, but its contrast is a design constant to set against
CB-C2 (d), not the engine's 0.5 by default.

## 7. Corrections to earlier rounds

1. **Round 4's CB-R2 readings, before and after the stand-in, were taken on surfaces with internal pits.**
   - In plain D8 with no fill, a cell that drains into a pit has no outlet.
   - Measured here before draining (`stuck`): 2-55 % of belt cells, over every tuning and held-out surface before and after
     the stand-in. It is highest at 800 km and lowest at 3 200 km.
   - Drained, round 4's verdict on folded flanks holds: 0 of 18 over after the stand-in on tuning draw 0, and 0 of 18 on the
     held-out draws.
   - Some bare readings move a long way. 1 600 km 12345 `0+` on the bare belt: round 4's 1.60 before and 3.28 after the
     stand-in become 0.66 and 0.90 drained. The bare-surface `stuck` share there is 0.36.
   - The same flank with round 4's folds, draw 0, reads 0.66 at stage 5 and 0.55 after the stand-in, drained. Ruling KZ
     takes it out of CB-R2 either way.
   - Round 4's other draws were not re-read.
2. **The stand-in's half-depth cut at finer cells is the D8 router on unconverged slopes, not area counted in cells**
   (section 5).

## 8. What comes next

1. **The wide bare flanks are a design question, not a tuning one.** Every failing bare flank is 117-239 km wide. No real
   bare flank that wide was measured: real flanks that wide are folded or thrust and drain along strike. The options:
   - (a) CB-2/CB-3 give a bare flank no more than the real bare width (about 110 km), so wide envelopes carry folds or
     thrust sheets (round 4's row 3 already puts thrust sheets on the crystalline zones);
   - (b) stage 5 puts thrust sheets or piggyback basins on any flank over that width, so it drains along strike;
   - (c) CB-R2 reads only flanks within the measured real width, and wider bare flanks are judged by eye. This changes Ruling
     KX (c), which wants every flank of every test world to pass.

   This is a question for the owner (the study's O11). (a) and (b) are CB-2/CB-3 and CB-6 work, not CB-8.
2. **The 1 600 km 71077345 `1+` regression.** Network growth can cluster the transverse outlets on part of a front. A next
   round would try a longer run, so trunks capture back toward the divide (Willett et al. 2014), or a front that advances
   with `widen` and the folds kept. Both are untried.
3. **Grid independence.** A router that spreads flow on hillslopes would reduce the strip effect: multiple flow directions,
   Freeman 1991, or D-infinity, Tarboton 1997, recalled and not read here. Measure it with `cells.py` before CB-8's Rust.
4. **Rock.** CB-8 can be rock-aware. Set its contrast against CB-C2 (d) on CB-7's real rock map, once stage 6 exists.
5. **The candidate is the starting point** for whichever way the owner answers. Its constants: `K t` 2, `D t` 0.5 km²,
   m 0.5, n 1, 120 steps, the folds kept, the floor 10 m. Its sources are in section 2.

## 9. Reproduce

Python 3.11 with numpy, scipy, numba and Pillow. Set `CB5_FIELDS` (the stage-3 dumps) and `CB5_OUT` (the surfaces) as in
round 4's README. The 800 km dumps need `mrb_belts.rs` with an arm `"nf" => p.tect.belt_folds = false` and
`MRB_ARMS=c0+nf` (a local line, not committed).

```
py -3.11 cb8.py make region800_s12345_c0+nf none new+wide+wob=15+stiff=40 new+wide+wob=15+stiff=40_1
py -3.11 cb8.py run region3200_s31337_c0+nf new+wide+wob=15+stiff=40 none sd grow+K=2+D=0.5+keep=1 >> r.jsonl
py -3.11 cb8.py rock region3200_s4242_c0+nf new+wide+wob=15+stiff=40 sd 0.5 limestone
py -3.11 cb8.py sheet cb8_31337_west region3200_s31337_c0+nf 150,820 new+wide+wob=15+stiff=40@sd ...
py -3.11 cb8.py tab results/heldout.jsonl
py -3.11 cells.py sd sp+K=0.72+N=24 grow+K=2+D=0.5      # CELLS_LATTICE=4 for the 6.25 km lattice
```

The outlet frame is round 4's `causal-belts-cb6-folded-2026-12-19/outl.py`, run on the saved surfaces
(`outl.py region1600_s71077345_c0+nf <surface> 1+ 460,1311,0,330`) with its two images set side by side.

Write one output file per process. Two processes appending to one file interleaved their lines here, and four lines had to
be re-read from the saved surfaces (`cb8.py reread`).

## Sources

- Hovius, N. (1996). Regular spacing of drainage outlets from linear mountain belts. *Basin Research* 8, 29-44.
- Castelltort, S. and Simpson, G. (2006). River spacing and drainage network growth in widening mountain ranges. *Basin
  Research* 18, 267-276. doi:10.1111/j.1365-2117.2006.00293.x
- Perron, J. T., Kirchner, J. W. and Dietrich, W. E. (2009). Formation of evenly spaced ridges and valleys. *Nature* 460,
  502-505.
- Braun, J. and Willett, S. D. (2013). A very efficient O(n), implicit and parallel method to solve the stream power
  equation governing fluvial incision and landscape evolution. *Geomorphology* 180-181, 170-179. Recalled, not re-read.
- Willett, S. D., McCoy, S. W., Perron, J. T., Goren, L. and Chen, C.-Y. (2014). Dynamic reorganization of river basins.
  *Science* 343, 1248765. Recalled.
- Howard, A. D. (1994). A detachment-limited model of drainage basin evolution. *Water Resources Research* 30, 2261-2285.
  Recalled.
- Barnes, R., Lehman, C. and Mulla, D. (2014). Priority-flood: an optimal depression-filling and watershed-labeling
  algorithm for digital elevation models. *Computers & Geosciences* 62, 117-127. Recalled.
- Freeman, T. G. (1991), multiple flow directions; Tarboton, D. G. (1997), D-infinity. Named for section 8 only, recalled.
