# R1.5 step C-6b: craters wear by their own age and by where they lie

2026-12-22, branch `r1.5-c6b`. CO-4 and CO-10 of `CAUSAL_ORDER_DESIGN.md`; owner Ruling LC items 8, 11, 13, 20, 29, 30 and 34. **The owner chose
variant A and approved its pictures** (`sheets/variants/`), with realistic depth and no extra for the eye. Behind `crater.own_age`, off on this
branch; its switch-on is the branch `r1.5-c6b-on`.

- `VARIANTS.md`: how A was chosen, the sets not chosen, why 4242 loses its roadside hamlets, the crater that was a river mouth.
- `FIRST_ROUND.md`: the first build and its measurements, with the numbers approved before; what was built and why CO-10 is not a protection
  mask (still true).

## The rule

`cartalith-terrain/src/crater_age.rs`. For a crater `D` km wide that formed `t` million years ago on ground of belt weight `b`:

```text
speed = 180^(b*b)                                            metres worn per million years
bowl  = [ 0.59 + 0.41 exp(-t / 0.02) ] * exp(-speed t / H(D))   share of the rim-to-floor depth left
rim   = exp(-0.13 t)                   * exp(-speed t / H(D))   share of the rim's height left
```

| Number | Value | Range | Where it stands | Source |
|---|---|---|---|---|
| Share left after settling | 0.59 | 0.45-0.59 | top | fitted to 12 dated craters (best fit 0.52) |
| Settling time, million years | 0.02 | 0.005-0.05 | middle | same fit |
| Quiet ground, m per million years | 1 | 1-8 | bottom | Degeai and Peulvast 2006; Hergarten and Kenkmann 2015 |
| Mountain belt, m per million years | 180 | 180-600, judgement | bottom | Portenga and Bierman 2011: 182 in quiet, 367 in active land |
| Belt weight | squared | no source | judgement | spares a belt's edge |
| Rim's own fading, per million years | 0.13 | 0.13-0.62, extrapolated | bottom | Hergarten and Kenkmann 2019, cold land |
| Slider | a quarter to four times | - | owner | Ruling LC item 29 |
| Depth of a new crater | 0.14 D^1.02 km to 2 km, 0.149 D^0.40 from 4 km, joined between | - | - | Pike 1980 in Grieve 1987; Garvin and Schnetzler 1992; the join Grieve 1987 |

## The bars

Numbered as in the calibration sheet, section 6. On the sheet's six worlds unless said.

| # | Bar | Result | |
|---|---|---|---|
| 1 | 16 dated craters through the engine; miss at most 0.21 | each within 0.001 of the hand-worked value; miss 0.183 (today 0.47, the numbers approved before 0.188) | HIT |
| 2 | Setting | set again, below | HIT |
| 3 | Kept never rises with age or speed, never passes 1, rises with size | from 2 to 4 km it falls by at most 0.02, where craters change shape (approved) | HIT but for that |
| 4 | Surface 10 000 years old: bowl at least 80 %, rim 99 % | 84 % and 99.9 % for 1.2 km | HIT |
| 5 | Depth in metres at every grid; never deeper than new in the finished map | 0 of 607 (today 296); all 20 worlds 5 of 2 270 (today 838): four with a carved river through the middle, one at sea inside a 139 km crater | HIT |
| 6 | Count, place, size the same; switch off identical | asserted on every world of the census; gates below | HIT |
| 7 | Crater lakes | below | reported |
| 8 | CO-10 | as in `FIRST_ROUND.md`; the whole-world test holds with the new numbers | HIT |
| 9 | Frames | approved by the owner, `sheets/variants/`, column A | HIT |

The grid part of bar 5 was measured in the first round (2 048 against 4 096 cells); the depth law is still the only thing that sets it, and the unit
test covers three grids.

### Bar 2, set again

The old bar (45 to 70 % of the quiet craters keep over a quarter) described the old numbers. With these, the rule says something else, and that
is the bar. **It is worked out without looking at a generated crater**: widths follow the app's size law, ages are even over the surface's 100
million years, wear is the rule's (`tools/bar2.py`).

- **(a) Quiet land (weight under 0.1): every crater keeps over a quarter.** The narrowest, 1 km wide and 140 m deep, still keeps 28 % at 100 million
  years.
- **(b) How many of them keep over a half: 35 % on 800 km maps, 45 % at 1 600, 50 % at 3 200, all on a planet**, give or take two standard errors for
  the number of craters. Wider maps have wider, deeper craters, which last longer. This is the part that can fail: a wrong speed, age or width
  shows here.
- **(c) A belt's middle (weight 0.9 up): at most 10 % keep over a quarter.** The rule expects 3 to 4 % at weight 0.9.
- Nothing is asked between 0.1 and 0.9: the blend and the square there are judgements.

Measured on the 20 worlds (`data/bar2.txt`): **(a)** 626 of 626, the least 0.30. **(b)** 38 % where 35 is expected, 42 for 45, 47 for 50, 100 for
100; all inside two standard errors. **(c)** 3 of 106. HIT. Two unit rows hold (a) and (c)
(`quiet_ground_keeps_craters_and_a_belts_middle_does_not`).

## What changes with the switch on

20 worlds, 2 270 craters, 837 on land (`data/census_tables.txt`, `data/census.tsv`). The two changes that run on another branch (C-2's order, C-5's volcanoes) are not
in these numbers.

| Land craters | Number | Median depth in the finished map, before -> after | Median share left by the rule | Crater lakes, before -> after |
|---|---|---|---|---|
| quiet (weight under 0.1) | 626 | 170 -> 102 m | 0.52 | 228 -> 134 |
| between | 44 | 192 -> 62 m | 0.40 | 11 -> 3 |
| belt (0.5 up) | 167 | 147 -> 0 m | 0.00 | 18 -> 2 |

- **Lakes:** all lakes 1 543 -> 1 405 (9 % fewer; 13 % with the numbers approved before), lake cells 804 574 -> 796 226 (1.0 % fewer). Crater lakes
  257 -> 139.
- **Coast:** 0 to 0.2 % of the cells change side (most: 3 418 on 4242 at 800 km, 4 032 at 1 600 km); the sea level moves by at most 0.0003.
  Median land height moves by 0 to 8 m, 0 to 1 m on 19 of the 20.
- **Towns:** they follow the changed shore, traced in `VARIANTS.md` (Ruling LC item 30).
- **Time:** each world was made once with the switch off and once on, beside other lanes: the ratio on over off is 0.98, from 0.68 to 1.23. No
  cost shows; a quiet machine has not measured it.

## Gates with the switch off

GATES

## The switch-on, `r1.5-c6b-on`

ON
