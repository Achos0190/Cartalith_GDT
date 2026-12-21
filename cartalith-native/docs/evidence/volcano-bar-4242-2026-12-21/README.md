# The grey bar on 4242's 800 km volcano: a crater stamp's square clamp (2026-12-21, traced, then fixed)

Question: what draws the straight-edged, axis-aligned grey bar (about 3 x 21 km) on the east side of the snow disc in
`cb9-switch-2026-12-21/frames/region800_s4242_on.jpg` (also flagged in the 2026-12-20 8K review). Built on `86d1a53c`;
Earth-like archetype, seed 4242, 800 km, 2048 x 1311 (0.39 km per cell). Nothing was changed; the probes were scratch
edits (stage-by-stage height dumps and a print in `stamp_one_crater`), reverted, not committed.

## Cause

**The height field, not the colour, a label or a tile.** `cartalith_terrain::stamp_one_crater` (called by
`stamp_craters`, engine `stamp_craters(` in `generate_terrain_inner`, after the volcano stamps and before H2's
`soft_ceiling`) clamps every cell of its **square window** (`cx +- 1.3 r`, `cy +- 1.3 r`) to `[0, 1]`:

    field[i] = if stored < 0.0 { 0.0 } else if stored > 1.0 { 1.0 } else { field[i] }

That line sits outside the `t < 1.0` / `t < 1.25` branches that decide which cells the crater touches, so it also runs on
the window's corners and on cells the crater never changed. This is the reference's own line (`stampOneCrater`). It is
harmless in the reference, where nothing is above 1 yet. Here the volcano stamps run with `soft_top` (they keep what
they add above 1, to be saturated smoothly later by H2), and the volcano's flank is above 1.0 (max 1.14 in the window).
So a crater whose window overlaps that ground flattens the overlap to exactly 1.0 and leaves a rectangle with a vertical
wall of about 0.07 (about 2 km of metres on this world's scale) where the ground outside stays above 1.

Measured on the dump (`height_before_after_stamp_craters.png`: left before `stamp_craters`, right after):

- crater at (1513, 972), r = 22 cells (8.6 km): window x 1484..1541, y 943..1000, exactly the rectangle. Before the
  crater the window held 1 570 cells above 1.0 (max 1.1426); after it the max is 1.0, with 1 150 cells at exactly 1.0
  and 2 845 of the window's 3 364 cells changed. The crater's own bowl and rim are the round ring east of the wall.
- a second, smaller square (8 x 8 cells, 3 km) at the crater (1478, 991), r = 2.4, window 1474..1481 x 987..994: the same
  clamp. It is the little square west of the bar.
- no other stage makes it: the field before the volcano stamps has no step there; every later stage only carries it
  (levelling, the supervolcano stamp, erosion, the breach and the late kinds change it by a few percent; the wall stays).
- the 3 x 21 km bar the frame shows is the part of the window that survives where the volcano's snow disc covers the rest
  (the snow colour hides the rest of the clamp); the same wall is in the height field at 2 048 cells for the whole window.

## Does it predate CB-9?

Yes. The rectangle is in the belts-off arms too (`w1`: planet window only, no belt zones, folds, causal, sheets or
rock; and `f1`: folds only) as well as `c9`. Switching the volcano edifice model off removes it (no soft-top ground above 1
for the crater to clip); switching off dry craters, fill pits, the supervolcano, calderas, domes, maars or the lava bench
does not. CB-9 only moves where the high ground and the craters fall. It is a latent defect of any crater whose window
overlaps ground above 1.0 at that stage: volcano summits and, with the orogen relief on, high belt crests.

## Simplest fix idea (as written at the trace; built 2026-12-21, see "The fix" below)

In `stamp_one_crater`, clamp only the cells the crater actually modified: skip the top clamp when `t >= 1.25` (the rim's
reach; keep the bottom clamp at 0 where the bowl can undershoot), or accept a `soft_top` flag as
`stamp_one_volcano` does and skip the `> 1.0` branch so H2's `soft_ceiling` saturates the top. It changes generated
output, so it goes behind a section 7p switch (on in `params::defaults`, off in `WorldParams::defaults`, off when absent
on load); the JS goldens (`golden_parity_volc_craters`) must not move. Named mutant: restore the unconditional clamp and
assert the cells outside `t < 1.25` keep a value above 1.0 when the window overlaps a soft-top summit.

Files: `frame_crop_region800_s4242.png` (the frame at the bar, 3x), `height_before_after_stamp_craters.png`.

## The fix (built 2026-12-21, owner: "Fix the grey bar"; "Shouldn't be behind a switch, default behaviour")

**No switch, by the owner's ruling.** `stamp_one_crater` takes a `soft_top` flag (`stamp_craters` passes it on); the
engine passes `p.tect.orogen_relief`, the same condition that makes the volcano stamps keep ground above 1 and that runs
`orogen::soft_ceiling_to` after the craters. With it on, a crater clamps only the cells it changed (`t < 1.25`, the rim
term's outer bound) and only at the bottom (0, where the bowl undershoots); the top is left to `soft_ceiling`. With it
off (every JS golden: `WorldParams::defaults` has `orogen_relief` false) the reference's square-window clamp runs byte
for byte. This is a disclosed change to generated output under `DECISIONS.md` section 7p, without a switch at the
owner's word: **a saved world regenerates with the fix**, and on the measured worlds only those where a crater's window
overlapped ground above 1 change (the digests below).

Results:

- **The window at the crater stage, seed 4242, Earth-like, 800 km, `c9` (the app's world)**
  (`harness/crater_window_4242_800.txt`; `#` a cell at exactly 1.0, `+` above 1): with the reference clamp 1 150 cells
  at exactly 1.0, max 1.0, and a step over 0.03 on all 58 rows of the window's west edge (and over 0.01 on all 58 in
  the finished field), the trace's numbers. With the fix: 0 cells at exactly 1.0, the same 1 150 cells above 1 (max
  1.1426, the flank's own), and 0 of 58 rows with a step on either edge, at the crater stage or in the finished field.
- **The frame** (the shipped tile path, Quality, Satellite look, 3 px per cell about (1505, 972), 480 x 360; opened):
  `crop_fix_before_region800_s4242.png` (reference clamp: the grey-white rectangle and the small square west of it)
  and `crop_fix_after_region800_s4242.png` (fixed: both gone, the flank continuous, the crater's ring and lake as
  before).
- **`coast_detail` digests** (arms `k1;f1;c9`, region800, region3200 and world40k, seeds 12345, 4242, 71077345; the
  same tree with the reference clamp forced, `harness/coast_digests_reference_clamp.txt`, equal line for line to
  `cb9-switch-2026-12-21/harness/coast_digests_after.txt` and `coast_digests_cb9.txt`; fixed in
  `harness/coast_digests_fixed.txt`): **7 of 27 move**, all with the orogen switch on as the app has it: region800 s4242
  `k1`/`f1` (`0x1fcedfdce427ff4c` -> `0xb28bd3cd51c43eb3`) and `c9` (`0x6b35f736cf1602f9` -> `0x27588b3764ca95ef`);
  region3200 s4242 `k1` (`0x1b4e293429fee79f` -> `0x6ee60b4a5a1d4537`), `f1` (`0xc85f7afd170556c1` ->
  `0xea874133ad89fa5e`), `c9` (`0xd17996b8abb1d7d7` -> `0xf8d95f37b9bc841e`); region3200 s71077345 `k1`
  (`0xa85dc6d95b0653e8` -> `0x894d5cf260b21767`). The land shares are unchanged to four places. Every world40k digest
  and every 12345 digest holds.
- **Tests**: `orogen_soft_top_tests::crater_soft_top_keeps_the_ground_it_never_touched` (`cartalith-terrain`): a
  crater on a summit at 1.1 leaves every cell with `t >= 1.25` at 1.1 with `soft_top` on and the window's corner at 1.0
  with it off; the bowl on ground at 0 still clamps to 0. Named mutant `if soft_top {` -> `if false {` (the
  unconditional reference clamp): red (`soft top keeps the untouched corner above 1`), reverted by a targeted edit.
  `golden_parity_volc_craters` and every other JS golden pass unchanged.

The probe was a scratch harness (`harness/gbar_probe.rs.txt`, kept as text: it read two scratch environment hooks in
`generate_terrain_inner`, `GBAR_DUMP` and `GBAR_OFF`, that were removed before the commit and do not exist in the tree).
