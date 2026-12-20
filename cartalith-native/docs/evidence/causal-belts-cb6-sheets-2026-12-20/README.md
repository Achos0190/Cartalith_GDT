# CB-6 thrust sheets on wide bare flanks, in Python (O11 option 2, 2026-12-20)

This folder tests the option Fable advised on O11 (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.9): thrust sheets on wide bare
flanks in CB-6, with no ruling changed. Fable's advice is recorded in section 11.9 as advice pending the owner, not as a
ruling. Python only; no engine code changed.

**Question.** CB-8's best erosion (`grow+K=2+D=0.5+keep=1`, `causal-belts-cb8-erosion-2026-12-20/`) leaves four bare flanks
over CB-R2's 1.86 (Hovius: half-width over mean outlet spacing, read by `hk.py` on drained surfaces). Do imbricate thrust
sheets with wedge-top basins between them, on the outer part of a bare flank wider than a threshold, bring those flanks
under 1.86 after the same erosion, without breaking a flank that passes? And do coherence, B13a and B13b hold, at 800,
1 600 and 3 200 km?

## 1. Answer

**No. The sheets fix two of the four failing flanks, leave two, and push one held-out flank over. Three bare flanks read
over 1.86 with the sheets on, so, as Fable's advice says for that case, O11 is parked for the owner. No build specification
is written.**

| Flank (half-width at its transverse outlets) | CB-8's candidate | With the sheets (W0 110 km) | Why |
|---|---|---|---|
| 3 200 km 31337 `0+` (118 km) | 2.15 | **1.17** | width: the sheets gather it |
| 800 km 71077345 `0-` (135-148 km), all three surfaces | 2.0-2.01 | **1.64** | width: the sheets gather it |
| 3 200 km 12345 `2+` (239 km) | 2.47 | 2.46 | not width: 11 of its 16 transverse outlets drain into seas enclosed by land, and 59 % of its outer half already carries round 4's folds and sheets (section 4) |
| 1 600 km 71077345 `1+` (117 km), three surfaces | 2.41 | 2.26-2.41 | not width: CB-8's own regression, the drainage of the ground the erosion starts from, kept (section 5) |
| 1 600 km 483920 `0+`, held out, draw 1 (103 km) | 1.15 | **2.99** | new: the wide stretch now drains along strike, and the reading rests on 4 outlets of the narrow stretch (section 4) |

Every other bare flank that reads stays under 1.86 (main design, `results/main.jsonl`): over all lines, bare pairs over
1.86 go from 8 of 31 to 5 of 26. Lines that lose a reading lose it because the flank now has fewer than 3 transverse
outlets, as the real wide folded flanks have (800 km 483920 `0+` on all three surfaces, 1 600 km 31337 `1+`, 3 200 km
71077345 `0-` on draw 0). No folded flank changes its reading: the two folded flanks over 1.86 after are Ruling KZ's (1 600 km 12345
`0+`, 2.36) and 3 200 km 71077345 `2-` on the bare surface (2.02), both as before the sheets.

**Two more findings:**
- **Width does not separate the failures.** Read at their transverse outlets (`hk`'s width, the measure the real flanks'
  97-107 km is in), seven bare flanks under CB-8's candidate are 117 km or wider. Three of them pass: 3 200 km 12345 `0+`
  (168 km, 1.04), 3 200 km 71077345 `0-` (134-154 km, 0.29-0.37) and 800 km 483920 `0+` (124 km, 0.61) (CB-8's
  `results/r2.jsonl` and `heldout.jsonl`). Of the four that fail, two fail for other reasons (sections 4 and 5). "Every
  failing bare flank is 117-239 km wide" was true, and O11 was put as a width question on it; `MISTAKES.md`'s row on
  attributing a number to a cause carries this.
- **The 1 600 km 71077345 `1+` regression is inherited drainage**, and a flow-spreading router does not fix it or the grid
  dependence (sections 5 and 6).

## 2. What a sheet is here

`sheets.py`. The machinery is round 4's whaleback placing (`folds.whalebacks` with `k6`'s stiff axes and turned strike, the
`wide` constants), on a copy of the world whose only ridge ground is the sheet ground. After it, the syncline fill
(`o8.syncline_fill`) runs over everything. The fill between the sheets is the wedge-top (piggyback) basin: the sediment that
"accumulates on top of the frontal part of the orogenic wedge, including piggyback and thrust-top basins" (DeCelles and
Giles 1996, read through a search summary).

| What | Rule (main design `sh=110+in=0.5+long=1`) | Source |
|---|---|---|
| Where | a bare flank's own ground (folded share under 0.5, the reader's rule), where its half-width is at least W0 = 110 km, from half its half-width off the divide to the front; on the belt (`E` over 10 m), off the sea, and never where round 4 places a ridge (zones fold belt, internal, retro, basement arches, core) | W0: judgement just above the real bare flanks (97-107 km). The outer half: judgement; the wedge grows at its front (Davis, Suppe and Dahlen 1983, recalled) and `hk.AT_FRONT` reads the front there |
| Spacing | 2 x the cover's (round 4's row 4 thrust-sheet spacing, unchanged): 2 x 27 x the competent member x 1.3, each its own `N(1, 0.21)` | round 4's row 4: a judgement bounded by the crystalline belts' measured spacing (75th percentile 14-17 km); imbricate spacing grows in proportion to sheet thickness in experiments at zero initial taper (Mandal and colleagues, search summary) |
| Length | the fold's ridge-body draw scaled by the same 2: median 40.4 km, 90th percentile 122 km, clipped to 12-400 km, a chain at most 400 km, the shortest kept 12 km | a sheet is a fold scaled twice in plan, so it keeps the fold's aspect. Without the scaling a sheet 2 spacings apart keeps the fold's 20 km median, and `o8.FULL_ASPECT` lowers it to about a third (round 1). The Lewis thrust sheet runs about 450 km along strike (the study's section 2.1) |
| Cross-section, height cap, strike, links, plunge | round 4's rows 4-6, unchanged: `cos^2`, half-width 0.30-0.45 of the spacing, at most `min(110 m/km x the cover's lambda, 0.8 E)` | round 4. A sheet is drawn symmetric: an asymmetric ramp anticline was not needed to test the drainage, and was not tried |
| Draws | `folds.draws`' salt 66 + 20 + k (the folds use 66 + k) | - |
| Fill | `o8.syncline_fill`, unchanged (0.5 m/km in the zones) | round 4's row 7 |

The sheets stand from the start of the candidate erosion, as the folds do (`keep=1` lifts only the envelope).

**Switch-off identity.** The arm `off` rebuilds round 4's saved surface through the same code: bit for bit on the bare
surface, and within one float32 step on a folded one, because the saved fold field is float32 (`build`'s assertion). Its
erosion reproduces CB-8's reading exactly (1 600 km 71077345, `results/r1.jsonl`: `1+` 2.41 on 6 outlets).

Every real flank wider than 107 km is folded or thrust (round 4's `results/real_fixed.jsonl`, the reader's own half-width):
the Zagros (275 km), the Valley and Ridge (151) and Bolivia (347) drain along strike to 1-2 gaps and have no reading; the
Himalaya (167) reads 0.54 on 3 outlets. The four failing flanks are 56-96 % forearc
(`belt::zone::FOREARC`), so the sheets there stand for an accretionary wedge rather than a foreland fold-thrust belt. Davis,
Suppe and Dahlen's critical taper covers both. Real wide forearcs that drain along strike were recalled, not measured here:
the Great Valley of California behind the Coast Ranges, the Willamette Valley, the Makran's coastal ranges.

## 3. What was run

**Surfaces.** Round 4's stage-5 surfaces, copied from CB-8's scratch (`f6_<stem>_<surface>.npz`). `none` is the bare belt;
`new+wide+wob=15+stiff=40` is round 4's folds, draw 0; `_1` is draw 1. Every arm is eroded by CB-8's candidate, then drained
(`cb8.drain`), then read by `read.world` and `hk.world_flanks`.

**Rounds.** Two rounds of changes, then the threshold sweep, then the held-out seeds:

| Step | Worlds | Arms | File |
|---|---|---|---|
| round 1 | the four failing flanks' worlds, draw 0 | `sh=110` (sheets only beyond 110 km), `sh=110+in=0.5` (the outer half), `off` | `results/r1.jsonl` |
| round 2 | the same | `sh=110+in=0.5+long=1` (lengths scaled with the spacing) | `results/main.jsonl` |
| all flanks | the eight tuning worlds, draw 0 | round 2's arm | `results/main.jsonl` |
| threshold | every world whose sheet ground changes with W0, draw 0 | W0 90 and 130 km | `results/sens.jsonl` |
| held out | 71077345 and 483920 at 800, 1 600 and 3 200 km, draws 0 and 1 and the bare surface | round 2's arm | `results/main.jsonl` |

71077345 is not fully held out here: two of the four failing flanks are on it. 483920 is.

A world with no sheet ground (3 200 km 4242, 800 km 12345 and 4242 at W0 110) equals the candidate by construction. Its
saved candidate surface is re-read, not eroded again (`stuck` reads "re-read").

## 4. Numbers

All tables are in `results/tables.md` (`sheets.py tab`).

**Round 1 against round 2, the four failing flanks (draw 0):**

| Arm | 3 200 km 12345 `2+` | 3 200 km 31337 `0+` | 800 km 71077345 `0-` | 1 600 km 71077345 `1+` |
|---|---|---|---|---|
| CB-8's candidate | 2.47 (12) | 2.15 (6) | 2.0 (10) | 2.41 (6) |
| `sh=110`: sheets only beyond 110 km off the divide | 2.2 (12) | 2.15 (6), unchanged | 2.0 (10), unchanged | 2.41 (6) |
| `sh=110+in=0.5`: the outer half | 2.19 (12) | 1.58 (5) | 1.38 (7) | 2.41 (6) |
| **`sh=110+in=0.5+long=1`: and sheets as long as their spacing asks** | 2.46 (12) | **1.17 (4)** | **1.64 (8)** | 2.41 (6) |

The band beyond 110 km is too narrow to hold a sheet on flanks 117-150 km wide, so round 1's first arm reads like the
candidate on three of the four. Round 2 was kept for realism (a sheet keeps a fold's aspect). Its readings are within the
spread of round 1's second arm, so the choice does not decide the verdict.

**The threshold** (draw 0):

| Flank | W0 90 | W0 110 | W0 130 |
|---|---|---|---|
| 3 200 km 31337 `0+` | 1.16 | 1.17 | 1.66 |
| 800 km 71077345 `0-` | 1.71 | 1.64 | 1.81 |
| 3 200 km 12345 `2+` | 2.46 | 2.46 | 2.46 |
| 1 600 km 71077345 `1+` | 1.94 | 2.41 | 2.41 |
| 1 600 km 483920 `0+` (held out) | 0.66 (3) | 1.15 | 1.15 |
| 3 200 km 483920 `0+` (held out) | 0.48 | 0.56 | 0.55 |

The two flanks the sheets fix pass at all three thresholds; the other verdicts do not move. The threshold matters little,
because 19 of the 25 bare flanks have a median half-width over their own ground of 110 km or more anyway: W0 changes which
50 km stations qualify, not which flanks (`results/grounds.jsonl`). Only 800 km 12345 `1+` (91 km) gains sheets at 90 km, and it has no reading either way.
Fable's caveat stands: the threshold is post hoc.

**Held out** (all three surfaces of 483920 and 71077345, `results/main.jsonl`):
- 3 200 km 483920 `0+`: 0.77-0.83 becomes 0.56-0.68.
- 3 200 km 71077345 `1+`: 0.49 becomes 1.54 on draw 0 and the bare surface (3 outlets), 0.49 on draw 1.
- 800 km 483920 `0+`: 0.61 (4 outlets) becomes no reading on every surface (fewer than 3 transverse outlets).
- **1 600 km 483920 `0+`: 1.15 stays 1.15 on draw 0 and the bare surface, and becomes 2.99 on draw 1.** Its outlet frame
  (`frames/outlets_region1600_s483920_draw1_0plus.png`): the wide southern stretch has one catchment that reaches the
  divide, at the small lake by the bend; every other transverse outlet sits on the narrow northern strip. The sheets of
  draw 1 take that southern one away. The 4 left cluster, so the mean spacing falls. One flank's reading
  then turns on whether a single catchment reaches the divide.

**Coherence (B1, real span 0.18-0.60).** On the fold ground it is unchanged within 0.01: the sheets stand off it. Read on
the sheet ground after erosion (`coh_sheets`):
- 3 200 km: 0.27-0.35.
- 1 600 km: 0.24-0.52.
- 800 km: 0.42-0.75, over 0.60 on 800 km 31337 (0.75) and 483920 (0.68-0.69).

So at 800 km the sheets keep a contour look after the candidate.

**B13a and B13b.** The land share is unchanged on every line (B13a 0). The median of land where `E` is 0 is unchanged
against the candidate (B13b 0). The sheets stand on belt land, and the fill raises only.

**Where the four failing flanks' water goes** (`fronts.py`, candidate surfaces, `results/fronts.jsonl`). On 3 200 km 12345
`2+`, 11 of 16 transverse outlets drain into seas enclosed by land and 5 into the open sea. The other three failing flanks
drain to the open sea: 6 of 6, 14 of 16 and 8 of 8. `2+`'s front is mostly inland-sea shore, which Hovius's linear belts do
not have. That is nearer Ruling KZ's ria coast than a width question. Its outer half is 28 % fold belt and 31 % core, which
round 4 already folds or sheets, and 41 % forearc, which gets these sheets.

## 5. The 1 600 km 71077345 `1+` regression: inherited drainage

`why1.py` follows the water of the flank's crest strip (the cells within 0.15 half-widths of the divide, which a transverse
catchment must reach). Read on three surfaces: the ground the candidate starts from (the bare belt's envelope taken off,
held at the floor as its first step holds it), stage 5, and after the candidate (`results/why1.jsonl`):

| Surface | to this flank's front | short of the front | to another flank | no exit (`why1.py`) | crest outlets at the front (arc length, km) | CB-R2 |
|---|---|---|---|---|---|---|
| the ground the candidate starts from | 0.05 | 0.55 | 0.40 | 0.01 | 4: 406-447 | 2.45 |
| stage 5 (no erosion) | 0.22 | 0.43 | 0.00 | 0.34 | 13: 82-741 | 0.91 |
| after the candidate | 0.05 | 0.65 | 0.24 | 0.06 | 5: 391-448 | 2.41 |
| after the candidate, `pre=0.25` | 0.07 | 0.82 | 0.06 | 0.05 | 5: 391-447 | 2.34 |
| after the candidate, `pre=0.75` | 0.28 | 0.46 | 0.06 | 0.21 | 7: 82-741 | 0.89 |

The candidate ends with the outlets of the ground it started from: the same cluster at 391-448 km of a 755 km flank. Network
growth keeps the first rivers' courses (Castelltort and Simpson 2006), and on this flank the belt-free ground's rivers run
along it or across the divide, not down the belt's fall.

**Ablation.** `pre=<share>` (added to `cb8.py`) lets that share of the rise stand from the start, so the first rivers see the
belt's fall (`results/erosion.jsonl`, the last two rows above):
- `pre=0.25`: 2.34 (6), the outlets still clustered;
- **`pre=0.75`: 0.89 (7)**, back to stage 5's 0.91, with the outlets spread over the flank's 82-741 km again.

The cause is the start's drainage, not the erosion law. It is a CB-8 item (Fable's caveat), not O11. `pre` was run on this
flank only. Whether it keeps network growth's gains on the other flanks is not measured.

**The frame** (`frames/why_1plus_region1600_s71077345.png`, the start, stage 5, the candidate; the front red, transverse
outlets magenta). On the start the southern half drains in dendritic streams along the peninsula, and the transverse outlets
sit on the inner bay. Stage 5 adds one large catchment from the divide to the east coast. The candidate's outlets sit on the
inner bay again, with one on the north-east coast, and the large eastern catchment is gone.

## 6. A flow-spreading router does not fix it

`cb8.py`'s `+mfd=1.1`: the area spread to every lower neighbour by `slope^1.1` (Freeman 1991, recalled), with incision still
along the steepest receiver.
- **The regression:** 1 600 km 71077345 `1+` reads 2.21 (5) against 2.41 (`results/erosion.jsonl`).
- **Grid dependence:** `cells.py`, half the cell size cuts p50 0.58 and mean 0.64 as deep at the 3.1 km lattice, and 0.59 and
  0.65 at 6.25 km. D8 gives 0.55 and 0.61 in the same run (`results/cells.jsonl`).

So MFD moves neither. The reason is arithmetic: on a slope where the flow has not gathered, the area a cell drains is its
upslope length times its own width, whatever the router. With `A^0.5`, halving the cell lowers the coefficient on hillslope
cells by `sqrt(2)`. D-infinity (Tarboton 1997) spreads flow the same way and was not tried. What would end it is stream power
on channels only, with hillslopes left to creep. That needs a channel-head rule; CB-8's `ac=5` km2 was tried and reads 0.56.

## 7. Frames, opened and looked at

Each sheet has one column per arm: round 4's stage 5, the candidate (before), stage 5 with the sheets, the sheets after the
candidate (after). Rows: x1, x1 with rivers, an x4 window, x4 with rivers.

| Sheet | Seen |
|---|---|
| `frames/cb6s_31337_west.jpg` (3 200 km 31337 west, corner 150,820) | With the sheets, stage 5's smooth coastal half of the peninsula carries long, narrow ridges parallel to the coast, longer than the folds inland, with rivers running along strike between them. After the candidate (x4 with rivers) the sheets still stand as long ridges along strike on the outer flank, with streams between them along strike (a trellis); before, the same ground drains dendritically straight to the coast. The comb of short coastal gullies on the south-east coast is thinner, but not gone |
| `frames/cb6s_12345_worst.jpg` (3 200 km 12345, corner 984,580; flank `2+`) | The sheets are hard to see at x1 and x4: the flank's sheet ground is small (4 026 cells) and the world's sheets are low (90th percentile 82 m). Before and after look alike, as the reading does (2.47, 2.46). The flank's ground is broken by inland seas |
| `frames/cb6s_heldout_region1600_s483920_draw1.jpg` (held out, draw 1, corner 759,114) | The sheets on this low forearc are subtle (90th percentile 158 m; the cap is 0.8 `E`): at x4 one short new ridge in the third column, gone after the candidate. The fourth column's dendritic valleys and long strike-parallel trunk match the second's |
| `frames/outlets_region1600_s483920_draw1_0plus.png` (candidate left, with the sheets right; the front red, transverse outlets magenta) | 6 transverse outlets before merging (5 after) on the left, 5 (4) on the right. The one the sheets take away is the southern one, at the small lake by the bend; the rest sit on the narrow northern strip, 4 of them in two close pairs. The wide southern stretch has short coastal catchments on both surfaces |
| `frames/why_1plus_region1600_s71077345.png` | Section 5 |

## 8. What this means for O11 (for the owner; not a ruling)

The four failures that O11 put down to width are three different things:
1. **Width:** 31337 `0+` and 800 km 71077345 `0-`. Thrust sheets fix both, at W0 90-130 km.
2. **A front on enclosed seas:** 12345 `2+`. Neither the sheets nor the erosion move it. It is nearer Ruling KZ's case: a
   front that is not a linear belt's.
3. **CB-8's inherited drainage:** 71077345 `1+`. `pre=0.75` fixes it on that flank. It belongs to CB-8.

And the sheets add a fourth: a flank whose wide stretch now drains along strike, as real wide flanks do, read only on the few
outlets of its narrow stretch (1 600 km 483920 `0+`, draw 1, 2.99).

Section 11.9 carries the question with these numbers.

## 9. Reproduce

Python 3.11 with numpy, scipy, numba and Pillow. Set `CB5_FIELDS` (the stage-3 dumps) and `CB5_OUT` (the surfaces; round 4's
`f6_*` and `d3_*` files and CB-8's `@grow+K=2+D=0.5+keep=1` surfaces copied in).

```
py -3.11 sheets.py run region3200_s31337_c0+nf new+wide+wob=15+stiff=40 sh=110+in=0.5+long=1 > a.jsonl
py -3.11 sheets.py run region1600_s71077345_c0+nf new+wide+wob=15+stiff=40 "off@mfd=1.1" "off@pre=0.75" > b.jsonl
py -3.11 sheets.py tab results/main.jsonl
py -3.11 sheets.py grounds region3200_s12345 ...
py -3.11 sheets.py sheet cb6s_31337_west region3200_s31337_c0+nf 150,820 <surface> <surface>@<erosion> ...
py -3.11 why1.py region1600_s71077345_c0+nf new+wide+wob=15+stiff=40 1+ base new+wide+wob=15+stiff=40@none ...
py -3.11 fronts.py region3200_s12345_c0+nf new+wide+wob=15+stiff=40@grow+K=2+D=0.5+keep=1
py -3.11 outl3.py <name> <stem> <flank> <y0,y1,x0,x1> <saved>...
cd ../causal-belts-cb8-erosion-2026-12-20 && py -3.11 cells.py "grow+K=2+D=0.5+mfd=1.1" "grow+K=2+D=0.5"
CELLS_LATTICE=4 py -3.11 cells.py "grow+K=2+D=0.5+mfd=1.1"            # the 6.25 km noise lattice
```

One process writes one output file; the lines in `results/` were concatenated from one file per run.

## Sources

- DeCelles, P. G. and Giles, K. A. (1996). Foreland basin systems. *Basin Research* 8, 105-123. The wedge-top depozone's
  definition, read through a search summary, not the paper.
- Boyer, S. E. and Elliott, D. (1982). Thrust systems. *AAPG Bulletin* 66, 1196-1230. Imbricate fans and duplexes; recalled,
  not read here. No constant is taken from it.
- Davis, D., Suppe, J. and Dahlen, F. A. (1983). Mechanics of fold-and-thrust belts and accretionary wedges. *JGR* 88,
  1153-1172. Recalled (the study's section 10.1 cites it).
- Mandal, N. and colleagues: imbricate thrust spacing in experiments, a chapter in *Evolution of Geological Structures in
  Micro- to Macro-scales* (Springer, `10.1007/978-94-011-5870-1_9`). Search summary only: spacing grows linearly with bed
  thickness at zero initial taper.
- Castelltort, S. and Simpson, G. (2006). River spacing and drainage network growth in widening mountain ranges. *Basin
  Research* 18, 267-276.
- Freeman, T. G. (1991). Calculating catchment area with divergent flow based on a regular grid. *Computers & Geosciences*
  17, 413-422. Recalled.
- Tarboton, D. G. (1997), D-infinity. Named only, recalled.
- Hovius, N. (1996). Regular spacing of drainage outlets from linear mountain belts. *Basin Research* 8, 29-44.
