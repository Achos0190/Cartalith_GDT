# LC-25: a town's frame follows the river that is drawn on the map, where that helps

2026-12-22, branch `r1.5-drawn-river`. GDScript only, DLL of `8b61b6c13`. Ruling LC item 25 and its continuation ("only where it helps").
**It moves pictures: it waits unmerged for the owner's eye (`pictures/`, OG-10).** The first form, which refitted every town with a drawn
river, is commit `9c49d13cb`; its evidence is in `04c53777f`.

## The rule

1. The frame is fitted as before (sea, lakes, the town model's river; the 60 % and 10 m rules).
2. Where the picture draws the map's river, that frame is judged: does it show its water well? Yes: it stays, to the last digit.
3. No: the frame is fitted to the drawn river instead: to its bank and one drawn width past it, within the same 60 % and 10 m rules.

- **"Shows its water well"** (`_water_shows`): in both pictures the drawn river, or the sea and lakes, cover at least a tenth
  (`DRAWN_FIT_SHOWN` 0.1). From the geometry, no pixels. Sea and lakes count, because the water that 31 Revislaislaulabrook shows (38 % of the
  dock) is mostly its lake; its drawn river alone covers 5 %.
- **Once per town, not per picture.** The dock previews the City Viewer (S-04), so both keep one frame. It is judged for the dock's square
  and for a 5:3 canvas, and one of them showing too little is enough to refit. Not for the live window: dragging its edge would
  make the town jump in size.
- **Longer reach** (`DRAWN_FIT_MAX_GAP` 0.8, before 0.6) as in the first form. Three towns need it: 86, 15, 95 (seed 1200), which showed no
  drawn river in the dock at all. Houses there: 59, 58 and 60 %.

## Why a tenth

The drawn river would move the frame of 31 towns. The picture that shows least water, in the frame of before (`measure.txt`):

| Seed | Refitted | Left as they were |
|---|---|---|
| 483920 | 0.2 0.3 0.9 1.4 2.7 2.7 3.5 3.9 4.2 4.4 5.5 | 14.9 (233), 16.8 (116), 24.1 (31), 34.6, 37.5 |
| 1200 | 0 0 0 0 0.7 0.9 1.1 2.1 5.2 5.6 7.3 | 18.3, 22.1, 25.2, 31.6 |

Nothing lies between 7.3 and 14.9 %. The nearest town is 2.7 points away (170 Ithlethdell). Two seeds: another world may have a town in that stretch.

## What changes against today

| Seed | Towns | Frame changes | By over 10 % | First form, over 10 % |
|---|---|---|---|---|
| 483920 | 238 | 11 | 11 | 14 |
| 1200 | 237 | 11 | 10 | 10 |

"By" is the largest shift of one side against the frame's longer side. The other 453 towns keep their exact frame. `measure.txt` lists all 21.

- Houses: 19 towns go from 100 % to 58-70 %; 86 from 68 to 59 %, 221 from 70 to 68 %, 150 from 82 to 83 %.
- The refit helps every one of the 21. Six showed a tenth or more in one picture and hardly any in the other: 96, 109, 215 (483920), 39, 72, 136 (1200).
- 31, 116 and 233 stay. So do the frames of Ruling LC item 24, except 86, 221 and 150.
- 86 Viknordness: 0.0 -> 3.2 % water in the dock, 5.3 -> 7.9 % in the viewer.
- No river at all, before and after: 217 Vikbjorwick (483920) and 29 Qirashushoasis (1200), 0.9 and 1.7 town lengths off. Under 3 % in one
  picture because the water touches the houses, which asks for no growth: 28, 113, 189, 193, 208 (483920), 59, 131, 227 (1200).
- No house or wall leaves a frame. In 221 Krunhaskvragpeak one quay street's end is 17 m outside; 66 towns already had such points outside.

Shares are of the picture without the town drawn over it, the viewer as a 5:3 canvas; `water_pixels.txt` has the real pictures' water pixels.

## Pictures

Left today, right with this change; the dock's picture at its real size and enlarged, the City Viewer below. `01_` Viknordness, `02_` to `10_` the
largest changes (nine; eleven more change by over 10 %, and many tie at 62 %: there those that gain most water), `11_` and `12_` 31 and 116, which stay.
Graded by the numbers only; nobody has looked at them yet.

## Gates

| Gate | Result |
|---|---|
| `_drawnriver_probe` (headless) | 13 literal checks; both seeds: 86 gets its river, 31, 116 and 233 keep their frame |
| mutants (`mutants.txt`) | 14 of 14 killed, three of them on the real towns 86 and 31; `no_threshold` takes the threshold away |
| GT-frame, `factionhub` and `declutter`, desktop, `claude/codebase-refactor`'s scripts against this branch | PASS: 32 frames, 646 check lines, 84 px of note outside the masks, no failure |
| `_shellf_probe` literal checks, `_shellc_probe` | 6 of 6, 42 of 42 |
| `_viewerframe_probe`, seed 483920 | 10 of 10 |
| `--check-only` on every touched script, `right_dock.gd`, `shell/app.gd`; GT-has | 0 errors; the 12 known names |
| not run | tablet and phone forms, a device, the other probes that open the viewer |

## Reproduce

`_drawnriver_probe.tscn -- --seed N --out F`, then `tools/drawnriver_measure.py N=F`; `tools/drawnriver_mutants.py`. Pictures:
`_shellc_dump_probe.tscn -- --boxes --ids ...` and `_viewerframe_probe.tscn -- --quick 1 --shots ... --ids ...` on each tree with that tree's
own probes, then `../refactor-r1.5-shell-followup-2026-12-22/tools/shellf_sheets.py`.
