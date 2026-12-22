# LC-25: the town framing follows the river that is drawn on the map

2026-12-22, branch `r1.5-drawn-river` from `c1dfc4097`. GDScript only, the DLL is `8b61b6c13`'s. Ruling LC item 25.
**It moves pictures: it waits unmerged for the owner's eye (`pictures/`, OG-10).**

## The rule

- Where the picture draws the map's river (`drawn_river`), the frame is fitted to that river: its bank, and one drawn river width past it.
  Elsewhere the town model's river counts, as before. `urban_shore.gd::draws_map_river` is the one test; the draws and
  `CityViewerWindow.fit_with_water` both ask it.
- Sea and lakes, the 60 % rule and the 10 m rule are unchanged.
- **One addition, a judgement for the owner: `DRAWN_FIT_MAX_GAP` 0.8.** Water farther from the town than 0.6 of its longer side was never
  framed. Viknordness's drawn river is 309 m off a town 405 m long (0.76), so without this the town lost even the river it showed.
  A drawn river may now be 0.8 away. Three hamlets use it, all on seed 1200: 86, 15, 95. The 10 m rule then puts the houses of
  two just under 60 %: 86 at 59 %, 15 at 58 %. Setting the constant to 0.6 takes this part out alone.

## What moves

| Seed | Towns | With a drawn river | Frame changes | By over 1 % | By over 10 % |
|---|---|---|---|---|---|
| 483920 | 238 | 197 | 16 | 16 | 14 |
| 1200 | 237 | 213 | 16 | 13 | 10 |

"By" is the largest shift of one side of the frame against its longer side. The other 443 towns keep their frame exactly. No town without a
drawn river moves. Every town over 10 % is in `measure.txt`, with frames in metres, water and houses.

| Water in the picture, towns with a drawn river | Dock, median | Dock, under 3 % | Viewer, median | Viewer, under 3 % |
|---|---|---|---|---|
| 483920 | 18.7 -> 20.1 % | 10 -> 6 | 21.2 -> 23.8 % | 4 -> 1 |
| 1200 | 20.2 -> 21.2 % | 9 -> 2 | 20.7 -> 22.0 % | 8 -> 3 |

Measured from the geometry without the town drawn over it (`tools/drawnriver_measure.py`); the viewer as a 5:3 canvas.
86 Viknordness: dock 0.0 -> 3.2 %, viewer 5.3 -> 7.9 %.

**Why 24 towns move by over 10 % though many have nearly the same river.** Three (86, 15, 95) through the longer reach. For 20 the model's
river touched the houses, and water that touches them asks for no growth; the drawn river is narrower or lies beside it (its bank 0.2 to 49 m
from the houses), so those towns now get the margin that every town beside a river gets, up to the 60 % limit. One (221) already had a margin,
now on the drawn river's side.

**Towns that may be judged worse.** The houses of 22 towns go from 100 % to 58-70 %. In most the river was hardly visible in at least one of the
two pictures. In 31 Revislaislaulabrook (water in the dock 38 -> 70 %), 116 Vellethshade (30 -> 46 %) and 233 Tibflavoctregum (24 -> 28 %) it
already showed well in both, so they lose house size for little. 31 and 116 are among the pictures.

**Built parts.** No house or wall that was in a frame leaves it. In 221 Krunhaskvragpeak the end of one quay street is 17 m outside
(66 towns on the two seeds already had suburb or quay points outside the frame, by the older rule that fits the wall or the houses).

**Still without water:** 29 Qirashushoasis (seed 1200) and 217 Vikbjorwick (483920): the drawn river is 523 and 324 m off, 1.7 and 0.9 of the town.

## Pictures

Left before, right after; dock picture at its real size and enlarged, City Viewer below. `1_` Viknordness; `2_` the five largest changes (many tie
at 62 %, there the largest gain of water in the dock): 15, 95, 72, 209, 62; `3_` the two doubtful ones, 31 and 116; `4_` two ordinary
river towns that move by 1 %: 128, 150. `water_pixels.txt`: water-coloured pixels in the real pictures.

In the real pictures of 86 the water goes from 0.2 to 3.3 % in the dock and from 3.9 to 6.3 % in the viewer. No one has looked at the
sheets yet: they were graded by these numbers only.

## Gates

| Gate | Result |
|---|---|
| `_drawnriver_probe` (headless) | 8 literal checks; both seeds, town 86 included, green |
| mutants (`mutants.txt`) | 8 of 8 killed; the old line restored is red on the literal case and on the real town 86 |
| "before" frames against the old code's own (`_shellf_probe --seed` on `c1dfc4097`) | 475 of 475 equal within rounding (0.05 mm) |
| `_shellf_probe`, `_shellc_probe` | 9 of 9 on both seeds; 42 of 42 |
| `_viewerframe_probe`, seed 483920 | 10 of 10. It now looks for the water that is drawn |
| `--check-only` on every touched script, `right_dock.gd`, `shell/app.gd` | 0 errors in the text |
| GT-has | OK, the 12 known names |
| not run | GT-frame, the tablet and phone forms, a device, the other probes that open the viewer |

## Reproduce

`_drawnriver_probe.tscn -- --seed N --out F`, then `tools/drawnriver_measure.py N=F`; `tools/drawnriver_mutants.py`. Pictures:
`_shellc_dump_probe.tscn -- --boxes --ids ...` and `_viewerframe_probe.tscn -- --quick 1 --shots ... --ids ...` on each tree with that tree's
own probes, then `../refactor-r1.5-shell-followup-2026-12-22/tools/shellf_sheets.py`.
