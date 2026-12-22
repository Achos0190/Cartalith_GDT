# Softer variants, for the owner's choice (Ruling LC item 29)

> **Dated 2026-12-22, before the owner's choice.** `README.md` holds what C-6b is now (variant A). The numbers here are of the
> numbers approved first (0.52, 4 and 367 m/Myr, 0.30). The variants can be run again at commit `ba4d5551a`; the parameter that held them
> is gone since.

The owner saw the first frames: **too much gone**. `FIRST_ROUND.md` holds what they saw; this is what came after.

**The depth no longer jumps at 3.2 km.** From 2 to 4 km a new crater's depth now runs straight from the simple law (284 m) to the complex
one (259 m). The range is Grieve 1987's: about 2 km in sedimentary rock, about 4 in crystalline. Osinski et al. 2022 find the two rocks less
far apart, near 3 km; Collins et al. 2005 use 3.2 (read in the paper's own text; the other two only as search extracts). The depth still falls by
9 % over that range, because the two laws are 9 % apart; no join can remove that. **Bar 3** therefore holds but for that range, where the
share kept falls by at most 0.02 (before: 0.12 in one step). Test and mutant `jump_at_4_km`.

## The variants

The same rule with other numbers (`WearRule`; `CraterParams::wear`, temporary). Surface age stays at 100 million years in all of them: a
lower one makes no crater younger, it only takes the old ones away.

| Number | Range | Approved | A | B | C |
|---|---|---|---|---|---|
| Share left after settling | 0.45-0.59, data | 0.52 | **0.59**, top | 0.52 | 0.52 |
| Quiet ground, m per million years | 1-8, sources | 4 | **1**, bottom | 4 | **1**, bottom |
| Mountain belt, m per million years | 180-600, judgement | 367 | **180**, bottom | 367 | 367 |
| How the belt weight bites | no source | as it is | **squared**, spares a belt's edge | as it is | as it is |
| Rim's own fading, per million years | 0.13-0.62, extrapolated | 0.30 | **0.13**, bottom | **0, outside** | **0, outside** |

B and C let a rim wear only with its ground, which is **outside the sheet's range**. At 0.13 every rim is gone after about 20 million years, so
B inside the range would look like the approved rule. The support is thin: Deep Bay (13 km, about 99 million years) still has a ridge of up to
100 m round it, from an encyclopedia; against it, Brent (396 million years) has no rim. C is not "A with belts as approved": that would look like
A on every sheet but the belt edge, so I used the column to show lasting rims on slow ground.

| Truth and effect | Today | Approved | A | B | C |
|---|---|---|---|---|---|
| Miss, 16 real craters, points of 100 (12 fitted / 4 held out / all) | 47 / 46 / 47 | 19 / 17 / 19 | 20 / 14 / 18 | 19 / 17 / 19 | 18 / 16 / 17 |
| Miss, six real rims | - | 36 | 41 | 46 | 46 |
| Median depth left, quiet land | - | 88 m | 143 m | 88 m | 125 m |
| Median depth left, belt weight 0.1 to 0.9 | - | 0 m | 64 m | 0 m | 8 m |
| Craters on quiet land with a rim over 10 m | - | 6 % | 18 % | 92 % | 100 % |

(The last three rows are arithmetic over the 837 land craters of the 20 worlds: `tools/variant_counts.py`, before later stages. The misses are the
engine's own: `c6b_variant_miss`.)

**Being more visible costs nothing against the real bowls.** The 16 craters even prefer slower ground; 4 m was chosen from erosion studies,
not fitted. Craters that lasted sit on the slowest ground, so they do lean that way. It costs something on the rims, which rest on six craters.

**What the eye gets** (`data/variant_contrast.txt`: spread of brightness inside the crater at x16):

| Crater | Today | Approved | A | B | C |
|---|---|---|---|---|---|
| 136 km, 83 million years, planet | 49 | 24 | **45** (its lake stays) | 19 | 19 |
| 4.7 km, 79 million years | 16.0 | 10.2 | **14.4** | 10.0 | 13.4 |
| 7 km, 3 million years, lowland | 25.9 | 13.3 | **14.6** | 12.5 | 12.8 |
| 5.3 km, 2.7 million years | 17.5 | 9.2 | **9.6** | 8.5 | 8.5 |
| 9.5 km, 99 million years, belt edge (weight 0.30) | 34.6 | 26.2 | 25.8 | 26.2 | 25.6 |

(On the belt edge the mountainside's own light and dark hides the difference from this measure. A does keep a hollow there: 38 % of the
depth, against 1 % in the approved rule.)

**I would choose A.** It is the only one that brings old craters back, every number is inside its range, and it misses the real craters no more
than the approved rule. **Lasting rims do not help the eye**, which I had expected them to: the sheet fixes the depth from rim to floor, so a rim
that stays takes that height from the bowl.

**What A does not do:** young and lowland craters stay about half as strong as today. Today draws them 1.2 to 3.9 times deeper than real new
ones, and no number inside the sources gives that back. If they still look too faint, the honest way is a drawing choice (for example all craters
1.5 times too deep), said as such. It is not built.

**If A is chosen, bar 2 must be set again.** It asks that 45 to 70 % of the quiet land craters keep over a quarter; A and C keep 100 % (approved
62 %). In belts A keeps 10 %, just inside. Lakes with A: 116 -> 102 on 4242 and 39 -> 37 on 246371 at 800 km (approved: 100 and 36). The other
worlds' lakes were not counted for the variants.

Sheets, five columns, rows x1, x4, x16, in `sheets/variants/`:
- `1_old_large.jpg`: only A keeps the lake that today's crater has.
- `2_old.jpg`: a faint hollow in A, almost nothing in the others.
- `3_belt.jpg`: the middle of a belt; no variant keeps this one.
- `3b_belt_edge.jpg`: the edge of a belt; A keeps a hollow, the others nearly nothing.
- `4_lowland.jpg`: all variants are much shallower than today, A least.
- `5_young.jpg`: about as sharp as a crater on a normal map gets, in every variant.
- `6_region.jpg`: a whole map, and the part of it with the most craters.

## Why 4242 at 800 km loses 8 towns

**It loses no town.** The 40 places the generator sites (its cap at this size) are there in every arm. What goes are 8 roadside hamlets, founded
by a dice roll where roads meet away from a town: the meetings fall from 35 to 9 (`data/why_4242.txt`).

The chain: today's over-deep craters pull land under the sea. The sea level is solved for a fixed share of land, so without them it comes out 1.14 m
higher (the reason is read from the rule; the 1.14 m is measured). 4242's shore is flat: 3 437 coast cells change side. 19 of the 40 towns move,
17 of them by the sea. Other towns give other roads and fewer meetings. Sea level, ground, rivers and weather each do part of it: any one alone
costs 3 to 4 hamlets.

**It is not a fault of the craters, and not of one crater's shape.** Towns follow the changed shore. But the placement is touchy: taking one of
today's craters away (count 99 instead of 100) moves 10 of the 40 towns and costs 3 hamlets, while 3 cm of noise on the ground moves nothing.
**All variants give the same result on 4242** (40 towns, no hamlet). On the other five worlds the variants stay within 4 places of today
(`data/settlements_by_rule.txt`).

## The unexplained crater (bar 5)

4242 at 1 600 km, cell (837, 809): **a river mouth**. The crater lies two cells from a steep shore; the river that passed next to it now runs through
the bowl and leaves at 1 m above the sea. With the river carve off the crater is 41 m deep, as the rule says; ice, karst, pit fill and volcanoes
make no difference (`data/probe_837_809.txt`). The census missed it because the river's cells lie beside the crater's centre, not on it.
