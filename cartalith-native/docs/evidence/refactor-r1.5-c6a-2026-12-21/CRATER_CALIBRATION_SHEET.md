# Crater calibration sheet (R1.5 step C-6a, owner gate OG-3)

2026-12-21, on `de0c4642`. For Ruling LC item 11, CO-4: weather each crater by its own age and by where it lies.
No product code was changed. Nothing here is pinned until the owner answers section 1.

---

## 1. For the owner: one screen

**What real craters do.** I compared 16 dated craters, from 49 000 to about 400 million years old and from 0.9 to
100 km wide.

- A crater loses about **half its depth very early**, often within 100 000 years: walls slump, and lake mud or sand
  fills the floor. After that it stays recognisable for a long time on quiet ground.
- **Rims go sooner than bowls.** They fade over a few million years.
- What finally removes a crater is the ground around it wearing down: a few metres per million years on old quiet
  ground, hundreds in active mountains.

**What the app does today.** Every crater is treated as 100 million years old, and only its size counts. Small ones
lose half their depth and all of their rim. Anything over about 5 km stays almost brand new for ever, in mountains too.

**What the new rule would do** (share of the original depth left):

| Crater | Today | New rule, quiet ground | New rule, mountain belt | A real one |
|---|---|---|---|---|
| 1.2 km, 60 000 years | 62 % | 54 %, sharp rim | 48 %, sharp rim | Meteor Crater: about 86 % |
| 10 km, 1 million years | 99 % | 51 %, clear rim | 20 %, low rim | Bosumtwi: about 60 % |
| 24 km, 15 million years | 100 % | 47 %, rim nearly gone | 0 % | Ries: about 31 % |
| 13 km, 100 million years | 100 % | 20 %, no rim | 0 % | Deep Bay: about 52 % |
| 90 km, 214 million years | 100 % | 20 %, no rim | 0 % | Manicouagan: about 1.7 km of rock worn off; its present depth share was not found |

("Today" leaves out the "Crater age" slider, which takes up to another 40 % off at its default; see question 5.)

**How good is it?** The typical miss is 17 to 19 points out of 100, against 46 to 47 for today's rule. Real craters
scatter that much. A flat "every crater keeps 46 %" misses by about 21 points, so the big gain is the early settling.
The mountain speed comes from river-sediment measurements, not from craters: I found no dated crater in a mountain belt.

**What you would see.** Mountain craters all but vanish. Quiet lowlands keep soft, shallow, mostly rimless bowls.
**Sharp young craters would be rare**: ages are spread evenly over 100 million years, so only about 1 in 100 is
younger than 1 million years. The design promised "a few sharp young ones"; most maps would have none or one.

**Your choices**

| # | Question | My recommendation |
|---|---|---|
| 1 | Use this rule: quick settling to about half, then wear by the ground around it? | **Yes** |
| 2 | Quiet ground wears at **4 m per million years**? The sources allow 1 to 8. Lower keeps more old craters, higher fewer. | **Yes, 4** |
| 3 | Mountain belts wear at **about 370 m per million years**, so craters there almost all disappear? | **Yes** |
| 4 | **New finding:** the app also draws craters **too deep**, typically 1.2 to 3.9 times a real fresh one before later stages, and deeper still on a finer grid. Correct the starting depth to the measured size law in the same step? Without it the new rule still starts from the wrong depth. | **Yes**, same switch |
| 5 | The "Crater age" slider now also shallows each crater by its age, which would count age twice. Let it set the wear speed instead: middle = as measured, left = slower, right = faster? | **Yes** |

If you say no to 4, craters on 800 km maps still start about 1.4 to 4 times too deep, but wear in the right order.
Before anything switches on you still get the before and after frames at four zooms (OG-10).

---

## 2. The real craters

**How to read it.** "Now" is rim crest to the visible floor, with lake water counted as open bowl. "Original" is, in
this order, a published reconstruction, or today's depth plus the measured fill. The second is a floor value, because
it leaves out what the rim lost. "Kept" is now over original. Where a source gives a range I used the middle.

**Trust marks.** **P** = I read it in the paper's own text. **A** = from the paper's abstract or its publisher or
repository record, some of these seen only as a search extract. **S** = secondary (museum, NASA caption, encyclopedia, crater website); the primary was
not opened, so treat it as **not verified at the primary source**. **NV** = not verified, not used as a number.

### 2a. The 16 craters with a depth (used for the fit or held out)

| Crater | D, km | Age, Myr | Setting | Now, m | Fill, m | Original, m | Kept | Rim above surroundings, m | Lake |
|---|---|---|---|---|---|---|---|---|---|
| Yilan, China | 1.85 A | 0.0493 ± 0.0032 A | cool, humid hills | 150 A | 110 A | 260 (now + fill) | 0.58 | NV | former |
| Meteor Crater, USA (**held out**) | 1.2 P | 0.0611 ± 0.0048 A [1] | dry plateau | 180 P | NV | 210 S | 0.86 | 30-60 P | former |
| Wolfe Creek, Australia | 0.89 A | 0.120 ± 0.009 A | desert edge | 50 P | 120 A | 178 A | 0.28 | NV | no |
| Tswaing, South Africa | 1.13 A | 0.220 ± 0.052 A | savanna, on granite | 119 S | 90 S | 209 (now + fill) | 0.57 | 60 S | yes |
| Lonar, India | 1.88 A (1.71 before erosion A) | 0.570 ± 0.047 A [2] | seasonal, basalt | 150 S | NV | 230-245 A | 0.63 | 20 S, was 40 A | yes |
| Zhamanshin, Kazakhstan (**held out**) | 14.4 P | 0.87 P | dry steppe, loess | 182 P | 166 P [3] | 348 (now + fill) | 0.52 | 30 P | no |
| Bosumtwi, Ghana | 10.5 P | 1.07 A | rain forest | 358 P [4] | 180-300 P | 598 (now + fill) | 0.60 | 190 P [4] | yes |
| Pingualuit, Canada | 3.44 S | 1.4 ± 0.1 S | glaciated shield | 409 P | NV | 457 S | 0.89 | 120 P | yes |
| Tenoumer, Mauritania | 1.9 A | 1.57 ± 0.14 A [5] | desert | 110 S | 200-300 S | 360 (now + fill) | 0.31 | NV | no |
| El'gygytgyn, Russia (**held out**) | 18 P | 3.58 ± 0.04 A | arctic upland | 350 A | 315 P (drilled) | 665 (now + fill) | 0.53 | 140 A | yes |
| Roter Kamm, Namibia | 2.5 P | 4-5 A [6] | desert | 130 P | up to 340 P | 470 (now + fill) [6] | 0.28 | NV | no |
| Ries, Germany | 24 S | 14.808 ± 0.038 S | temperate upland | 100-200 S | 330 A | 480 (now + fill) | 0.31 | NV | former |
| Popigai, Russia | 100 A | 35.7 ± 0.2 A | arctic shield edge | 260-408 P | NV | 520-960 P | 0.45 | NV | NV |
| Goat Paddock, Australia (**held out**) | 5 A | about 50 A [7] | tropical savanna | 100-150 S | about 200 A | 325 (now + fill) | 0.38 | NV | former |
| Deep Bay, Canada | 13 S | 99 ± 4 S | glaciated shield | 320 S [8] | NV | 610 S [8] | 0.52 | NV | yes |
| Brent, Canada | 3.8 A | 396 ± 20 S (database: over 453 P) | shield, long buried, then glaciated | 60 S | over 250 S | 600 + 100 rim S | 0.09 | none | yes, two |

1. Barrows et al. 2019. Phillips et al. 1991 had 49.7 ± 0.85 ka. The design's "about 50 000 years" is the older value.
2. Contested: a cosmogenic study gives 37.5 ± 5.0 ka, against 570 ka by argon dating.
3. An equivalent infill inferred from a scaling model, not drilled. The authors call this crater anomalous.
4. Rim 210-350 m above the lake, lake 78 m deep, lake 80-100 m below the land outside. The same paper gives an apparent
   original depth of about 550 m below the old ground, so "kept" may be lower than 0.60.
5. Earlier dates run from 21 ka to 2.5 Myr.
6. Best current estimate; an older single date was 3.7 ± 0.3 Myr. Two published size laws predict 360 m from rim to
   breccia for this crater, below now + fill (470 m).
7. A minimum age from Early Eocene pollen in the fill; NASA's page says likely under 50 Myr.
8. Lake 220 m plus a ridge of up to 100 m. The 610 m is a seismic depth of the buried bowl; its reference level is not
   stated. One page also gives a conflicting minimum age of 140 Myr.

### 2b. Old craters with measured rock loss (never used in the fit)

All P, from Degeai and Peulvast 2006, tables III and IV: rock worn off since the impact.

| Crater | D, km | Age, Myr | Rock removed, m | Mean rate, m/Myr | Today |
|---|---|---|---|---|---|
| Clearwater East, Canada | 16 ± 2 | 287 ± 26 | about 240 ± 240 | 0.9 ± 0.9 | deep lake basin; depth share NV |
| Rochechouart, France | 20 ± 5 | 214 ± 8 (206.9 in Cohen et al. 2017 A) | about 710 ± 380 | 3.4 ± 1.9 | rim and outer rings eroded away (A) |
| Manicouagan, Canada | 90 ± 10 | 214 ± 1 | about 1 710 ± 600 | 8.0 ± 2.8 | ring lake in the trough, over-deepened by glaciers |
| Charlevoix, Canada | 56 ± 5 | 357 ± 15 | about 1 300 ± 490 | 3.7 ± 1.5 | hills, no bowl |

### 2c. Seen but not usable for a fit

| Crater | Why it is left out |
|---|---|
| Xiuyan, China, 1.8 km, 149 m deep (A) | age contested, about 50 ka to over 330 ka |
| Kara-Kul, Pamir, 52 km (P) | the only mountain case. Rim about 1 000 m above the floor and 120-200 m above its surroundings, but **undated** ("probably Pliocene"), and some authors read it as a rift |
| Upheaval Dome, USA | size, age (under 170 Myr) and removed depth all disputed |
| Gosses Bluff, Australia, 22-24 km, 142.5 ± 0.8 Myr (S) | only the central uplift stands; no removed depth found (NV) |
| Santa Fe, USA, 6-13 km (A) | in mountains and no crater shape is left, but age is only 300-1 200 Myr |
| Vredefort, South Africa, 250-300 km (A) | 5-10 km worn off in about 2 020 Myr; far beyond any bowl |
| Chesapeake Bay, USA, 85 km, 35 Myr (A) | buried under sediment, not worn |

### 2d. Fresh-crater size laws used

- **Up to 3.2 km (simple):** depth from rim to floor = 0.14 D^1.02 km. Pike 1980, as given in Grieve 1987. I saw it as
  a search extract; the 2026 Roter Kamm paper (P) independently gets 360 m for 2.5 km from the same two sources, which
  matches. Fudali's reconstruction of Lonar (230-245 m) also lies near it (242 m at 1.71 km). Melosh 2011 (P) gives the rounder
  "about 1/5" of the diameter, which is 40 % deeper; Wolfe Creek's 178 m follows that one.
- **Over 3.2 km (complex):** 0.149 D^0.40 km. **My interpolation**, a judgement: the line through Garvin and Schnetzler's
  two model depths (0.384 km at 10.5 km, 0.436 km at 14.4 km, both P). It gives 0.94 km at 100 km, inside their
  520-960 m for Popigai. Collins et al. 2005 (P) use 0.4 D^0.3 from Venus, about twice as deep at 14 km.
- **Rim of a fresh simple crater:** about 4 % of the diameter (Melosh 2011, P).
- **Not verified, not used:** the often quoted Grieve and Pesonen 1992 coefficients.

---

## 3. Today's engine on the same craters

**Switches.** `crater.physical_model` on (the app's value), `crater.surface_age_myr` 100, `passes.diffuse_d` 0.15 (the
reference value, so its factor is 1), `crater.age` left out of this table. `tau` came from the real
`crater_degradation_tau` and depths from the real `stamp_one_crater`, in a throw-away test that is not committed
(`engine_rows.csv`). The bowl keeps `exp(-tau)`; the rim keeps `exp(-25 tau)`.

| Crater | Observed kept | Today (all 100 Myr) | Today's speed, own age |
|---|---|---|---|
| Yilan | 0.58 | 0.82 | 1.00 |
| Meteor Crater | 0.86 | 0.62 | 1.00 |
| Wolfe Creek | 0.28 | 0.42 | 1.00 |
| Tswaing | 0.57 | 0.58 | 1.00 |
| Lonar | 0.63 | 0.82 | 1.00 |
| Zhamanshin | 0.52 | 1.00 | 1.00 |
| Bosumtwi | 0.60 | 0.99 | 1.00 |
| Pingualuit | 0.89 | 0.94 | 1.00 |
| Tenoumer | 0.31 | 0.83 | 1.00 |
| El'gygytgyn | 0.53 | 1.00 | 1.00 |
| Roter Kamm | 0.28 | 0.90 | 0.99 |
| Ries | 0.31 | 1.00 | 1.00 |
| Popigai | 0.45 | 1.00 | 1.00 |
| Goat Paddock | 0.38 | 0.97 | 0.99 |
| Deep Bay | 0.52 | 1.00 | 1.00 |
| Brent | 0.09 | 0.95 | 0.83 |
| **RMS miss, all 16** | | **0.47** | **0.53** |

- **Own age alone makes it worse** (0.47 to 0.53), as the design predicted.
- **Refitting the speed does not rescue the formula.** With its one speed refitted, the size-squared law still misses by
  0.33 on the fit set, 0.37 held out. In this law, age matters only through age / size squared, and the real craters do
  not order that way.
- **Rims:** today's rule leaves none of the original rim at 1.2 km (6 in a million). Meteor Crater's stands 30-60 m high.

**The drawn depth is also off (question 4).** `stamp_one_crater` draws `0.02 + 0.004 x radius in cells` of the height
scale, up to 0.4. It is a grid number, not metres, so the depth changes with the grid. Fresh depth on seed 314159
(Earth-like, 800 km, 24 979 m per unit), before the later stages:

| Crater | Real fresh, m | 2 048 cells | 4 096 cells | 8 192 cells |
|---|---|---|---|---|
| 1.2 km | about 170-240 | 653 | 807 | 1 113 |
| 10.5 km | about 400-600 | 1 842 | 3 185 | 5 871 |
| 24 km | about 500 | 3 569 | 6 638 | 9 992 |

Later stages (soft ceiling, land levelling, carving) roughly halve this at 800 km. Measured in the finished map
(the world made with and without craters), 37 of 103 belt and quiet craters on the four 800 km worlds are still deeper than a
**brand-new** real crater of their size.

---

## 4. The proposal

For a crater of diameter `D`, formed `t` Myr ago (the existing draw times `surface_age_myr`; no new draw), at belt
weight `b` (0 to 1, from stage S6):

```text
speed(b)  = R_QUIET^(1-b) * R_BELT^b                       metres per Myr
bowl kept = [ F + (1 - F) * exp(-t / T_SETTLE) ] * exp( -speed(b) * t / H(D) )
rim kept  = exp( -S_RIM * t )                    * exp( -speed(b) * t / H(D) )
```

`H(D)` is the fresh depth of section 2d in metres. It must be the physical depth, not the drawn one.
Central peak and rings: use the rim's share (**judgement**; no data found). The shock mark in the rock
(`impact_field`): only the second factor, four times slower, as today's 4:1 ratio (Ruling of 2026-09-02).
`passes.diffuse_d / 0.15` multiplies `speed` and `S_RIM`, which keeps the owner's one-diffusivity ruling.

| Constant | Value | Range the data allows | Source |
|---|---|---|---|
| `F`, share left after settling | 0.52 | 0.45-0.59 | fitted to the 12 craters |
| `T_SETTLE`, Myr | 0.02 | 0.005 (the lowest tried) to 0.05 | fitted; weak, no crater younger than 0.049 Myr is in the set |
| `R_QUIET`, m/Myr | 4 | 1-8 | chosen, not fitted: 0.9 to 8.0 round four old craters (Degeai and Peulvast 2006 P); under 4 for large parts of the Canadian and Baltic shields (Hergarten and Kenkmann 2015 P) |
| `R_BELT`, m/Myr | 367 | 180-600 (judgement) | mean of 221 basins in seismically active land, 367 ± 55 (Portenga and Bierman 2011 A). Their inactive basins average 182 ± 30 |
| `S_RIM`, per Myr | 0.30 | 0.13-0.62 | erosion per metre of relief: tropical 0.62, arid and temperate 0.30, cold 0.13 (Hergarten and Kenkmann 2019 P). **Using it on a crater's own rim is my extrapolation** |
| the blend between belt and quiet | geometric | not constrained | judgement |

**Held out.** Every fourth crater in age order, starting at the second: Meteor Crater, Zhamanshin, El'gygytgyn, Goat
Paddock. The order was set by rule, but I had already seen all the values, so this is a weaker test than a blind one;
leave-one-out over all 16 is given beside it.

| Rule | Fit, 12 | Held out, 4 | Leave-one-out, 16 |
|---|---|---|---|
| Today | 0.47 | 0.46 | 0.47 (nothing fitted) |
| Every crater keeps the same share (0.46) | 0.21 | 0.21 | 0.22 |
| Size-squared law, speed refitted | 0.33 | 0.37 | 0.35 |
| Settling only | 0.21 | 0.18 | 0.22 |
| **Proposal** | **0.19** | **0.17** | **0.21** |

| Crater | Observed | Proposal | Residual | Set |
|---|---|---|---|---|
| Yilan | 0.58 | 0.56 | -0.02 | fit |
| Wolfe Creek | 0.28 | 0.52 | **+0.24** | fit |
| Tswaing | 0.57 | 0.52 | -0.05 | fit |
| Lonar | 0.63 | 0.52 | -0.12 | fit |
| Bosumtwi | 0.60 | 0.51 | -0.08 | fit |
| Pingualuit | 0.89 | 0.51 | **-0.39** | fit |
| Tenoumer | 0.31 | 0.51 | +0.20 | fit |
| Roter Kamm | 0.28 | 0.49 | +0.22 | fit |
| Ries | 0.31 | 0.47 | +0.15 | fit |
| Popigai | 0.45 | 0.45 | 0.00 | fit |
| Deep Bay | 0.52 | 0.20 | **-0.32** | fit |
| Brent | 0.09 | 0.00 | -0.08 | fit |
| Meteor Crater | 0.86 | 0.54 | **-0.32** | **held out** |
| Zhamanshin | 0.52 | 0.52 | -0.01 | **held out** |
| El'gygytgyn | 0.53 | 0.50 | -0.02 | **held out** |
| Goat Paddock | 0.38 | 0.26 | -0.13 | **held out** |

The misses have a pattern: the three sandy desert craters are emptier in the rule than in life (sand fills them), and
the glaciated ones and the dry plateau are fuller. That is a fill effect, and I did not fit it from three craters.

**Rims** (six craters; not fitted):

| Crater | Observed rim kept | Today | Proposal |
|---|---|---|---|
| Meteor Crater | 0.94 | 0.00 | 0.98 |
| Tswaing | 1.33 (rim higher than the 4 % rule) | 0.00 | 0.93 |
| Lonar | 0.50 | 0.01 | 0.84 |
| Zhamanshin | 0.08 | 0.92 | 0.76 |
| Bosumtwi | 0.72 (original rim from a model) | 0.85 | 0.72 |
| Pingualuit | 0.87 | 0.23 | 0.64 |

**Old craters, independent check.** With each crater's own measured erosion put in, the rule leaves Rochechouart 12 %,
Manicouagan 8 % and Charlevoix 9 % of the bowl (Clearwater East 31 %); today's rule leaves at least 99.7 %. Their rates were
one source for the 1-8 range, so this checks the formula, not `R_QUIET`.

**Checks on the numbers.**

- Contested ages swapped for Lonar, Tenoumer, Meteor Crater, Roter Kamm and Brent: `F` stays 0.52, misses 0.20 and 0.18.
- All originals taken from the size laws instead of from published values and fill: `F` 0.61, misses 0.27 and 0.24
  (today 0.43). Meteor Crater and Pingualuit are then deeper than the law's fresh depth.
- `R_QUIET` against the 16 craters: 1 m/Myr misses by 0.18 on the fit set, 4 by 0.19, 8 by 0.21, 20 by 0.23. They prefer
  slow, as expected: the ones still visible sit on the slowest ground.

**An alternative I do not recommend: speed from the relief round the crater.** Hergarten and Kenkmann's own law is
erosion = `s` x relief in a 10 km window. It has the better source and needs no belt weight. But quiet land round the
app's craters has a median 10 km relief of 265-557 m on the four 800 km worlds, which would mean about 80-170 m/Myr
and would leave almost no craters anywhere.

---

## 5. Limits

- **Survivorship.** We see only craters that lasted, so real average wear is faster than this sheet says.
- **Burial against erosion.** About a third of confirmed craters are hidden: 184 confirmed, 125 exposed (Hergarten and
  Kenkmann 2015 P). Burial can hide a crater, or save it for later (Brent). The engine has no burial.
- **Small, uneven sample.** 16 craters, five with contested ages, and many depths from secondary sources. No dated crater
  lies in an active mountain belt. The data cannot separate the regional-wear factor from a flat share; that
  factor rests on erosion studies.
- **"Now + fill"** understates the original depth, so the real share kept is a little lower.
- **Climate** is not known at S9, so desert, rain forest and ice share one speed. The sources differ by a factor of five.
- **Rock age.** A crater can still be older than the ground it sits on, and the sea floor gets craters: 426 of the 607 in
  the six sample worlds, 70 %. The rule uses the quiet speed there, with no source. Left for a later row.
- **The rim law** is an extrapolation checked on six rims, one of which (Zhamanshin) fails it badly.

---

## 6. What it would move in app worlds, and the bars for C-6b

**Measured** on six worlds from `params::defaults()`, sea level 0.42 before the archetype solve: 4242, 246371 and 314159
Earth-like at 800 km, 483920 Classic at 800 km, 12345 Earth-like at 3 200 km, 4242 Earth-like world map. All at 2 048 cells
across. The craters are the ones the app really draws (`app_world_craters.txt`). "Today" includes the slider's shallowing
(0.5). The proposal's columns are computed from the rule, not generated.

| World | Craters | On land | In a belt | Today: median kept, land | Proposal: median kept, land | Land craters over a quarter: proposal | Drawn / real fresh depth, median |
|---|---|---|---|---|---|---|---|
| 4242, 800 km | 97 | 29 | 12 | 0.57 | 0.06 | 4 | 3.9 |
| 246371, 800 km | 103 | 22 | 15 | 0.47 | 0.00 | 1 | 3.7 |
| 314159, 800 km | 95 | 22 | 11 | 0.68 | 0.07 | 3 | 3.5 |
| 483920, 800 km | 75 | 41 | 7 | 0.55 | 0.14 | 14 | 1.4 |
| 12345, 3 200 km | 121 | 30 | 3 | 0.80 | 0.27 | 16 | 2.1 |
| 4242, 40 075 km | 116 | 37 | 0 | 0.77 | 0.39 | 36 | 1.2 |

- **181 land craters:** 48 in belts, 13 between, 120 on quiet ground. One is younger than 1 Myr, 11 younger than 5 Myr.
- **Quiet ground, 800 km:** median 18 % kept, about **40 m** of a real fresh 221 m. Today's finished map shows 113 m.
- **Later stages shrink craters.** The finished map held about half to two thirds of the stamped depth at 800 km, so a
  corrected depth can end up shallower again. C-6b must measure depth in the finished map, not at the stamp.
- **Lakes.** Shallower bowls mean fewer crater lakes, above all in belts. Not measured here.
- **If quiet ground is set otherwise** (share of quiet land craters keeping over a quarter): 1 m/Myr 100 %, 2: 83 %,
  **4: 58 %**, 8: 37 %, 20: 17 %.

**Bars proposed for C-6b**

1. **This sheet's rows.** The built function gives the proposal column within 0.01 for all 16 craters, and an RMS miss
   of at most 0.21 against the observed column (today 0.47).
2. **Setting.** On the six worlds, at most 10 % of land craters at belt weight 0.5 or more keep over a quarter of their
   depth (2 of 48 here); 45-70 % of those under 0.1 do (58 % here).
3. **Order.** Kept never rises with age or with speed, never passes 1, and rises with size at equal age.
4. **Young stays sharp.** At `surface_age_myr` 0.01, a 1.2 km crater keeps at least 80 % of its bowl and 99 % of its rim.
5. **Depth (if question 4 is yes).** The same crater has the same depth in metres within 10 % at 2 048, 4 096 and 8 192
   cells, and is never deeper in the finished map than `H(D)`, except where other terrain lowers it.
6. **Nothing else moves.** Count, position and size are identical, and the switch off is byte-identical.
7. **Crater lakes** before and after on the 20 baseline worlds, reported by belt and quiet ground.
8. **CO-10.** On a map with no belt, crater depth survives the land levelling, and the height curve stays in its bar.
9. **Frames** at four zooms: one belt, one quiet lowland, one large old crater, and one world with a young surface.

---

## 7. Sources

Opened as paper text (**P**):
- Collins, Melosh and Marcus 2005, *MAPS* 40:817, eqs 28 and 48. <https://articles.adsabs.harvard.edu/pdf/2005M%26PS...40..817C>
- Cohen et al. 2017, *MAPS* 52:1600 (Rochechouart; the age is from its abstract). <https://eprints.gla.ac.uk/138563/1/138563.pdf>
- Degeai and Peulvast 2006, *Géogr. phys. Quat.* 60:131. <https://www.erudit.org/fr/revues/gpq/2006-v60-n2-gpq1951/016825ar.pdf>
- Earth Impact Database table, NASA ARES copy. <https://ares.jsc.nasa.gov/engagement/activities/resources/crater-comparisons/earth-impact-database.pdf>
- Garvin and Deino 1992 (Popigai); Garvin and Schnetzler 1992 (Zhamanshin, Bosumtwi), LPI Contrib. 790, scanned text.
  <https://ntrs.nasa.gov/citations/19930000950>, <https://ntrs.nasa.gov/citations/19930000951>
- Gottwald et al. 2017, *MAPS* 52(7), postprint (Wolfe Creek, citing Shoemaker et al. 2005). <https://elib.dlr.de/113223/1/gottwald_maps_52_7_2017_postprint.pdf>
- Gurov et al. 1993, LPSC XXIV (Kara-Kul), scanned text. <https://ntrs.nasa.gov/api/citations/19940011739/downloads/19940011739.pdf>
- Guyard et al. 2011, *Quat. Sci. Rev.* (Pingualuit), proof. <https://paleo.ulaval.ca/wp-content/uploads/2011/06/Guyard-ET-AL_JQSR_proof.pdf>
- Hergarten and Kenkmann 2015, EGU2015-3661 abstract. <https://meetingorganizer.copernicus.org/EGU2015/EGU2015-3661.pdf>
- Hergarten and Kenkmann 2019, *Earth Surf. Dynam.* 7:459. <https://esurf.copernicus.org/articles/7/459/2019/>
- Koeberl and Reimold 2005, *Jb. Geol. B.-A.* 145:31 (Bosumtwi). <https://opac.geologie.ac.at/ais312/dokumente/JB1451_031_A.pdf>
- Melles et al. 2011, *Scientific Drilling* 11:29 (El'gygytgyn). <https://sd.copernicus.org/articles/11/29/2011/sd-11-29-2011.pdf>
- Melosh 2011, *Planetary Surface Processes*, ch. 6. <https://sseh.uchicago.edu/doc/Melosh_ch_6.pdf>
- Nienhaus et al. 2026, *MAPS* 61:1386 (Roter Kamm). <https://kups.ub.uni-koeln.de/81107/>
- Palucis et al., *GSA Bull.* 136:1003 (Meteor Crater, citing Shoemaker 1959). <https://par.nsf.gov/servlets/purl/10515277>

Abstract, record, press release or search extract only (**A**): Barrows et al. 2019 and the University of Wollongong
release (Wolfe Creek, Meteor Crater); Phillips et al. 1991; Fudali et al. 1980 and Jourdan et al. 2011 (Lonar);
Schultze et al. 2016 (Tenoumer); Hecht et al. 2008 (Roter Kamm); the NASA technical record for the Pretoria Saltpan
(Tswaing); the University of Vienna record for Yilan; *Frontiers of Earth Science* 2024 (Xiuyan); Gurov et al. 2007 (El'gygytgyn
rim); University of Göttingen release (Ries fill); Bottomley et al. 1997 (Popigai); *Nature* 286:704 and USGS (Goat
Paddock); Portenga and Bierman 2011, *GSA Today* 21(8), read through a page summary:
<https://rock.geosociety.org/gsatoday/archive/21/8/article/i1052-5173-21-8-4.htm>.

Secondary (**S**), primary not opened: NASA Earth Observatory pages (Meteor Crater 210 m, Lonar, Goat Paddock, Ries
"roughly 200 m"); Wikipedia (Ries relief 100-150 m, an uncited sentence; Tenoumer); wondermondo.com (Tswaing);
craterexplorer.ca (Pingualuit, Brent, Deep Bay); Encyclopedia of Saskatchewan extract (Deep Bay ridge).

**Citations the design marked "to verify":** Hergarten and Kenkmann, and Portenga and Bierman, both support "a few metres
per Myr on old quiet ground". "Hundreds in mountain belts" is supported by Portenga and Bierman's active-region mean.
Of the design's example ages, Bosumtwi, Ries and Manicouagan hold; Meteor Crater is now about 61 000 years, not 50 000.

## 8. Files here

- `fit.py`, `fit_out.txt`: the arithmetic behind sections 3 and 4 (`python fit.py`).
- `engine_rows.csv`: the real `crater_degradation_tau` and `stamp_one_crater` on each crater, on five grids. `fit.py`'s
  closed form was checked against its `tau` columns.
- `app_world_craters.txt`: every crater the six worlds drew: centre x and y (cells), radius (cells), age draw 0-1, `tau`.
  `META` lines: sea level with craters, without, peak m, m per height unit, `crater.age`.
- `worlds.py`, `worlds_out.txt`: section 6. The script also needs the height fields, which are not committed (about 180 MB).

The numbers came from the tests' `dev` profile at 2 048 x 1 311 cells (world map 2 048 x 1 024). The throw-away test and
one print line in `stamp_craters` were removed before the commit.
