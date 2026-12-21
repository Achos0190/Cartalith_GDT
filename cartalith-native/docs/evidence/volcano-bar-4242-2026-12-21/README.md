# The grey bar on 4242's 800 km volcano: a crater stamp's square clamp (2026-12-21, read-only trace)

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

## Simplest fix idea (not built; after the refactor)

In `stamp_one_crater`, clamp only the cells the crater actually modified: skip the top clamp when `t >= 1.25` (the rim's
reach; keep the bottom clamp at 0 where the bowl can undershoot), or accept a `soft_top` flag as
`stamp_one_volcano` does and skip the `> 1.0` branch so H2's `soft_ceiling` saturates the top. It changes generated
output, so it goes behind a section 7p switch (on in `params::defaults`, off in `WorldParams::defaults`, off when absent
on load); the JS goldens (`golden_parity_volc_craters`) must not move. Named mutant: restore the unconditional clamp and
assert the cells outside `t < 1.25` keep a value above 1.0 when the window overlaps a soft-top summit.

Files: `frame_crop_region800_s4242.png` (the frame at the bar, 3x), `height_before_after_stamp_craters.png`.
