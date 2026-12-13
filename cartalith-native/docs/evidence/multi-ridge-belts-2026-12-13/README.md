# Multi-ridge orogenic belts (2026-12-13)

Owner, 2026-12-13: *"Pull in the multiridge belts"* and *"Want that done before the refractor"*. Source:
`RC_ENGINE_CHANGES.md` §6b.1 (v2.35, the junction predicate) and §6b.2 (v2.36, the thrust-sheet belt), on the DCC
line the port follows (Ruling AP). This folder holds the scope (section 1) and each batch's measurements. Status is
`STATUS.md`'s; what is left is `OUTSTANDING_WORK.md`'s.

## 1. Scope

### 1.1 The reference, read at its symbols

`reference/Cartalith v2.71 DCC test.html`, line numbers checked on 2026-12-13 (`grep -n` on each name):

| Symbol | Line | What changed after the v2.10 freeze |
|---|---|---|
| `orogenyWidthScaleK(mapWidthKm)` | 3472 | new in v2.36: `min(16, max(1/16, 800 / mapWidthKm))`, 800 for a missing or non-positive width |
| `OROGEN_BELT_MAX_FRAC` | 3491 | new, 0.30 |
| `OROGEN_BELT_MIN_CELLS` | 3500 | new, 8 |
| `orogenBeltHalfWidth(blurR, widthK, W, H)` | 3501 | new: `min(cap, max(min(8, cap), blurR * 1.9 * widthK))`, `cap = 0.30 * min(W, H)` |
| `thinMask` | 3744 | unchanged (ported: `cartalith_terrain::thin_mask`) |
| `_polyMeta` | 3765 | unchanged |
| `traceBoundaries` | 3786-3836 | v2.35: branch count is the crossing number (`deg = b===0 ? 0 : (cross\|\|2)`, 3796); the walk prefers a neighbour not 8-adjacent to the previous cell, sorts orthogonal first, claims the stepped-past cell of the same group, and stops at `2*(W+H)` steps |
| `currentBoundaryGraph` | 3839 | unchanged (ported: `tag_boundary_types`) |
| `buildOrogenyField` | 3865 | v2.36: the collision branch is a stack of four thrust sheets across `1.55 * halfBelt` (constants `nSheet` 4, `beltSigK` 0.34, `beltBendK` 0.45, `beltDevK` 0.38), one shared bend, per-sheet deviation scaled by the spacing, the fold ripple at `0.80 * spacing`, a plateau and a foreland basin, and the collision radius `halfBelt * 2.2`; no along-strike `aj` factor on collision |
| `smoothOrogeny` | 3992 | unchanged |
| the call site, `resistanceToOrogeny` | 4366-4372 | passes `widthK: orogenyWidthScaleK(state.mapWidthKm)` |

### 1.2 Where it plugs in

`cartalith_engine::generate_terrain` builds the orogeny field only when `p.world_structure.enabled`, the port's model
of the reference's `state.tect.tectonicGraph` gate: `trace_boundaries` -> `tag_boundary_types` ->
`build_orogeny_field` -> `smooth_orogeny`, before the height stage. **Classic worlds (the app's default, World
Structure off) never build it, so neither batch reaches them** (owner question Q1). The only other caller,
`vector::trace_fault_lines`, keeps the v2.10 tracer and has no shipped caller.

### 1.3 Switches (DECISIONS.md section 7p)

Each is hidden (`params::NOT_OFFERED`), on in `params::defaults` (new worlds in the app), off in
`WorldParams::defaults` (every golden) and off for a save without the key:

- `tect.boundary_crossing_number` (MRB-1): the v2.35 tracer.
- `tect.thrust_sheet_belt` (MRB-2): the v2.36 belt.

### 1.4 Batches and their bars

The bars below were written from `RC_ENGINE_CHANGES.md` §6b before the harness ran. Measurement:
`crates/cartalith-godot/tests/mrb_belts.rs` (ignored), Earth-like World Structure, seeds 12345, 31337, 4242,
810621, 71077345, at an 800 km region (2048 x 1311) and a 40 075 km world (2048 x 1024, wrapped).

**MRB-1, the v2.35 tracer.**
- B1.1 parity: `trace_boundaries(.., true)` equals the reference's tracer exactly (points, length and curvature
  bits) on every fixture mask, and its digest equals the reference's on every real world mask.
- B1.2 junctions: a real-triple-point count (§6b.1: 1 040 to 23 at 512 px), not thousands.
- B1.3 no retrace: points per skeleton cell at most 1.1 (v2.35's shipped defect read 2.86).
- B1.4 time: the orogeny stamp and `generate_terrain` no slower than before.
- B1.5 heights: land share unchanged; land percentiles reported; frames at x1, x4, x16 show no new artefact.

**MRB-2, the v2.36 thrust-sheet belt.**
- B2.1 parity: `build_orogeny_field` and `smooth_orogeny` equal the reference's on the captured cases
  (`orogeny_v236_fixture.rs`: collision at widthK 1, at the floor 1/16, at the cap 4, a negative seed, a large
  belt, and the four other types), and `orogenyWidthScaleK` / `orogenBeltHalfWidth` on their tables.
- B2.2 sheets at the 800 km default: at least 0.45 of belt stations carry 4 or more crests (§6b.2 measured 0.50-0.57
  at 17.7-cell spacing, which is the 800 km default), against MRB-1's 0.00-0.09.
- B2.3 at the world extent: the half-belt floors at 8 cells, so sheets are not resolvable (§6b.2); the bar is no
  loss against MRB-1 in the 2-crest share and no new artefact in the frames.
- B2.4 heights: land share unchanged; land p99 within 15 % of MRB-1's.
- B2.5 time: the stamp no more than 1.5 times MRB-1's.

### 1.5 Owner questions (defaults in force)

- Q1. Classic worlds, the app's default, never build the structured orogeny field (reference behaviour), so these
  belts appear only in World Structure worlds. Extend it to Classic? Default: no, as the reference.
- Q2. At the world extent the belt's sheets fall under the grid (§6b.2 calls it a resolution limit, not a tuning
  knob). Default: leave it to the world-scale terrain plan's refinement.
- Q3. MRB-1 diverges from v2.71 in one place, the loop pass (section 2.2). Default: keep the divergence, which is a
  section 7p fix of a reference defect.

## 2. MRB-1: the v2.35 tracer (built 2026-12-13)

### 2.1 What was built

`cartalith_terrain::trace_boundaries(mask, w, h, crossing_number)`: `false` is the v2.10 tracer, kept for the
goldens and `trace_fault_lines`; `true` is v2.71's (`branch_count`, `walk`). The engine passes
`p.tect.boundary_crossing_number`.

### 2.2 The one divergence from v2.71

v2.71's loop pass starts a walk at the first unvisited interior cell in scan order and walks one way only. On a
real plate map most of those cells are in the middle of an open chain: the walk that reaches a junction claims the
cells beside it, which are the first cells of the junction's other branches, so the node pass skips those
branches. The loop pass then walks each from its middle to one end, leaves the cells behind it unvisited, and
every next cell starts another walk over the same path. Measured on region800 seed 12345 with the reference's own
code (`tools/mrb_real_mask_check.js`): 710 polylines, 127 054 points, 11.0 per skeleton cell, one cell walked 478
times; the stamp took 6.1 s. The port walks back from the start as well when the walk ends on a node and joins the
halves: 49 polylines, 10 918 points, 0.95 per cell, at most 4 walks over a cell, 47 fewer cells of 10 658 stamped,
0.72 s. The node pass, pure loops and every walk step are v2.71's own. `tools/orogeny_v236_capture.js` applies the
same change to the reference's source as a one-line textual patch (`LOOP_PATCH`, asserted to match once), so the
golden is the reference's code plus that visible edit. §6b.1's own text ("Claim the skipped cell during the walk")
fixed the walk; it did not fix this.

### 2.3 Measured (dev profile, opt-level 1; other agents' work was running on the machine, so times compare arms
within one run only)

Files: `mrb1_harness.txt` (every printed line), `mrb1_real_mask_check.txt`, `mrb1_mutants.txt`, frames
`mrb1_*.jpg` (before left, after right; in the x1 frames the rows outside the grid are painted grey, since the
harness's tile path clamps there).

| World | Seed | Junctions before -> after | Points per cell | Collision margins, longest km | Stamp ms | Generate ms | Land p50 / p90 / p99 m |
|---|---|---|---|---|---|---|---|
| region800 | 12345 | 3 894 -> 27 | 1.35 -> 0.95 | 395, 96.9 -> 6, 156.0 | 6 037 -> 720 | 11 349 -> 6 137 | 583/1 730/6 137 -> 623/1 994/6 467 |
| region800 | 31337 | 4 475 -> 21 | 1.39 -> 1.00 | 0 -> 0 | 4 101 -> 634 | 9 399 -> 6 216 | 547/2 660/3 590 -> 538/2 695/3 609 |
| region800 | 4242 | 4 378 -> 22 | 1.39 -> 1.59 | 231, 34.9 -> 4, 162.2 | 4 222 -> 1 189 | 8 827 -> 7 091 | 225/879/3 029 -> 255/1 013/3 346 |
| region800 | 810621 | 4 978 -> 24 | 1.42 -> 0.95 | 458, 19.2 -> 2, 154.1 | 5 277 -> 733 | 12 340 -> 5 938 | 779/2 262/4 548 -> 911/2 838/5 521 |
| region800 | 71077345 | 4 523 -> 21 | 1.39 -> 0.97 | 424, 179.0 -> 7, 334.9 | 4 575 -> 762 | 9 726 -> 5 754 | 562/1 741/3 031 -> 635/1 958/3 239 |
| world40k | 12345 | 4 121 -> 31 | 1.36 -> 0.98 | 389, 1 811 -> 6, 8 001 | 4 061 -> 690 | 8 589 -> 5 250 | 490/1 660/5 893 -> 513/2 125/6 254 |
| world40k | 31337 | 5 789 -> 30 | 1.45 -> 0.93 | 186, 1 684 -> 3, 10 463 | 5 770 -> 658 | 9 297 -> 5 421 | 1 185/1 861/5 562 -> 1 201/1 934/5 541 |
| world40k | 4242 | 4 997 -> 24 | 1.42 -> 0.97 | 768, 2 409 -> 12, 11 026 | 4 837 -> 715 | 9 250 -> 5 598 | 431/1 180/4 482 -> 452/1 347/4 830 |
| world40k | 810621 | 5 632 -> 37 | 1.45 -> 1.00 | 343, 1 786 -> 2, 8 794 | 5 877 -> 836 | 10 761 -> 5 224 | 891/1 378/6 086 -> 969/1 704/6 917 |
| world40k | 71077345 | 4 890 -> 46 | 1.41 -> 0.96 | 625, 1 620 -> 23, 13 368 | 4 995 -> 776 | 9 592 -> 5 347 | 496/1 274/5 116 -> 516/1 515/4 927 |

Against the bars:
- **B1.1 holds.** `golden_parity_orogeny_v236.rs`: six fixture masks (a staircase, a Y, a ring, three plate maps)
  equal the reference exactly, the synthetic three unpatched; the v2.10 arm equals v2.10's. On all ten real masks
  the harness's `trace digest` equals `tools/mrb_real_mask_check.js`'s for the same tracer (v2.10 for `base`, v2.71
  with `LOOP_PATCH` for `b1`).
- **B1.2 holds**: 21-46 junctions against 3 894-5 789.
- **B1.3 holds on 9 of 10 worlds** (0.93-1.00). Region800 seed 4242 reads 1.59: v2.71's walk enters a 14-cell
  ring that does not contain its start and circles it to the `2*(W+H)` cap (6 720 points over 14 cells; the stamp
  1 189 ms against 634-762 on the other region seeds). That is the reference's own behaviour, bounded by the cap
  §6b.1 asks for, and is left as a row (`OUTSTANDING_WORK.md`, MRB-1b).
- **B1.4 holds**: the stamp is 4-9 times faster and `generate_terrain` 1.2-2.1 times faster (one run each).
- **B1.5 holds**: land share moves at most 0.001. Land heights move (RMS 314-1 006 m, every cell, through the sea
  level the land share fixes): a margin is now one long typed polyline instead of hundreds of fragments, so more of
  the boundary stamps as collision; p90 rises 1-25 %. The frames show the belts as continuous ranges where they were
  lobed (x4), with no new artefact at x1, x4 or x16.

Belt cross-sections are MRB-2's bar; MRB-1's (the old single-ridge profile) read 0.96-1.00 of stations with 2 or
more crests and 0.00-0.17 with 4 or more.

Mutants (`python mrb_mutants.py b1`, output `mrb1_mutants.txt`; Python, exact literal, restored in `finally`): 9 of
10 turn a test red: the branch count
ignoring the switch, an all-set ring read as a node, no forward preference, no orthogonal sort, no claim, a cap of
`(w+h)/8`, no back walk, a back walk allowed beside the first step, the back walk not reversed. The survivor, the
standard library's `atan2` in place of `js_atan2` in `poly_meta`, is equivalent on every reachable input: a walk
steps one cell, so the angles are of the eight unit directions, which both libraries round correctly.
