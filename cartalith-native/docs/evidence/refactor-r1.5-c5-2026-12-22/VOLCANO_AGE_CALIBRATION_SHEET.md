# Volcano ageing: the calibration sheet (R1.5 step C-5, for owner gate OG-2)

2026-12-22. For Ruling LC item 11, CO-1, CO-3 and CO-5. The law is `cartalith_terrain::volcano_age::weathering`, behind
`volc.age_weathering`, which is off everywhere until the owner has seen the frames.

---

## 1. For the owner: one screen

**The rule.** Under 10 000 years a volcano is as built. After that, what is left of it halves again and again, faster for
small things than for big ones. Its gullies start at nothing and deepen quickly at first, then level off.

| Kind | Height left at 0.1 / 0.5 / 3 million years | Crater or caldera still open | Gullies, against today's | How sure |
|---|---|---|---|---|
| Scoria cone | 94 % / 70 % / 11 % | 64 % / 9 % / none | 0.6 / 1.5 / 1.6 | height: fitted to 38 real cones |
| Stratovolcano | 99 % / 94 % / 69 % | crater 22 % / none; caldera 92 % / 64 % / 7 % | 1.4 / 1.6 / 1.6 | stages from a paper; height a middle value |
| Shield | 99 % / 94 % / 69 % | 92 % / 64 % / 7 % | 0.4 / 1.3 / 1.6 | a judgement |
| Lava dome | 97 % / 85 % / - | steep edge 64 % / 9 % | none | a judgement |
| Maar | crater and ring 11 % / none | the same | none | the Eifel's maars |
| Supervolcano (at least 631 000 years old) | its depth stays as it was, its wall is worn back | | 1.6 | a judgement |

**Against real, dated volcanoes** (what the rule says, what is there):

| Volcano | Age, years | Rule | Real | Verdict |
|---|---|---|---|---|
| Sunset Crater, Arizona | 1 000 | as built | as built (300 m high, 1.6 km wide) | fits (used in the fit) |
| 9 young cones, San Francisco field | up to 50 000 | height 97 %, faint gullies | height 100 %, no gullies | fits, gullies slightly early (dry) |
| **Capulin**, New Mexico | 55 000 | height 97 %, crater 80 % | full height for its width; crater 125 m deep | fits (held out) |
| **Lathrop Wells**, Nevada | 77 000 | height 95 %, crater 72 %, shallow gullies | rim 5-9 m lower of 140 m, crater part filled, rills only | fits (held out) |
| 24 cones, same Arizona field | 200 000-700 000 | height 72 % | 70 % | fitted to it |
| 5 cones, same Arizona field | 0.8-3 million | height 25 % | 21-32 % | fitted to it |
| North Sister, Oregon | 45 000 | crater 56 %, gullies 0.8 | inside of the cone exposed | **too fresh**: ice cut it |
| Broken Top, Oregon | 150 000 | crater 10 %, deep gullies | no crater, isolated peaks | **too fresh** in height: ice |
| **Mount Thielsen**, Oregon | about 290 000 | no crater, deep gullies, height 97 % | no crater, cut to its plug | crater fits, height **too fresh**: ice (held out) |
| Kaitake, New Zealand | 575 000 | no crater, height 93 % | ridges only, peak form gone | **far too fresh**: very wet |
| Goat Rocks, Washington | ended 500 000 | height 94 % | about half, from a guessed 3 700 m | **far too fresh**: ice |
| 33 volcanoes, Central Andes | up to 14 million | height 69 % at 3 million | loses 10-20 m per million years | **too worn**: very dry |
| Morne Jacob, Martinique | 1.5 million | height 83 % | 88 % of its volume | fits (held out; volume, not height) |
| Haleakala, Hawaii | 145 000-220 000 | height 97-98 % | summit about 90 % | too fresh: one deep summit valley |
| Kohala, Hawaii | more than 100 000 | gullies about half depth | uplands uncut, valleys 200-400 m on the wet side | fits as an average |
| Crater Lake, Oregon | 7 700 | as built | sharp; 75 m of mud under the lake | fits |
| **Aso**, Japan | 90 000 | caldera 93 % | walls 300-700 m | fits (held out; original depth unknown) |
| Long Valley, California | 760 000 | caldera 51 % | sank 2-3 km, highest wall about 1.2 km | fits (40-60 %) |
| Valles, New Mexico | 1.24 million | caldera 33 % | still a clear basin; its middle rose 1 000 m | not measurable |
| Cerro Pizarro dome, Mexico | 220 000 | height 93 % | "not modified much" | fits (dry) |
| Lassen Peak dome, California | 27 000 | height 99 % | a glacier cut a bowl in it | **too fresh**: ice |
| Ulmen maar, Germany | 10 650 | 98 % | open, a lake | fits |
| **Jungferweiher maar**, Germany | 132 000 | 5 % | 150 m of mud, no ring | fits (held out) |
| Meerfeld maar, Germany | 47 000 | 39 % | half its floor is land, lake 17 m deep | fits roughly |

Bold names were held out: the law was fixed before I compared them.

**The honest limit.** Climate and ice matter more than age: in the Andes alone the measured wear runs from 7 to 112 m per
million years. The app shapes volcanoes before it knows the climate, so the rule is the middle: too gentle for icy or very
wet places, too strong for deserts. The rivers and ice that run afterwards add some of the difference back.

**What you will not see.** Old stratovolcanoes and shields are **not** much lower than today; many stand a little higher.
Today's rule takes up to half of any old volcano's height, and real ones lose far less. They now look old by gullies, a
missing crater and a blunt top.

---

## 2. Sources and how far I trust them

**P** = read in the paper's own text. **A** = abstract, agency page or search extract. **S** = secondary (Wikipedia, press).
**NV** = not verified.

| What | Source | Mark |
|---|---|---|
| Cone height over width 0.179 / 0.125 / 0.038, group ages, slopes, no gullies at 50 000 years, 60 m per Myr late retreat | Wood 1980, J. Volcanol. Geotherm. Res. 8, tables 1-2, figs. 8-13 | P |
| The older group's 0.058 | `VOLCANO_APPEARANCE_RESEARCH.md` §2.3 (table 2 of the paper gives the slope of the fit as 0.038; both are inside "less than 0.06") | P / as cited there |
| Capulin 55 000 ± 2 000 years, 396 m, 6.4 km round, crater 125 m | US National Park Service pages | A |
| Lathrop Wells 77 000 years, 140 m, 700 m mean base, rim lowered 5-9 m, rills 1-2 dm | Valentine et al. 2007, J. Volcanol. Geotherm. Res. 161 | P |
| North Sister 120-45 ka, Broken Top 300-150 ka | USGS Three Sisters pages | A |
| Mount Thielsen: no crater, a horn | encyclopedia pages; **its age (290 000) was not confirmed** | S / NV |
| Kaitake 575 000 years, 684 m, peak form unknown | encyclopedia pages | S |
| Goat Rocks 2.5-0.5 Myr, once 3 700 m, now 2 494 m | USGS (age) and Forest Service (former height, an estimate); its base (about 1 100 m) is my reading | A / NV |
| Andes 10-20 m per Myr, young cones 66-112 | Karátson et al. 2012, abstract, via `VOLCANO_APPEARANCE_RESEARCH.md` | A |
| Morne Jacob: 18 km³ off about 145 km³ in 1.5 Myr | Germa, Lahitte, Quidelleur and others, conference abstracts and university records | A |
| Haleakala: 11 200 ft restored against 10 023 ft | USGS Volcano Watch | A |
| Kohala's valleys and uplands | Lamb et al. 2007 and encyclopedia pages | A / S |
| Crater Lake's 75 m of sediment, Aso's walls, Long Valley's 2-3 km | USGS; Geological Survey of Japan; USGS | A |
| Long Valley's highest wall, 1 200 m | a student paper, Indiana University | S |
| Valles 1.24 Myr, Redondo Peak 1 000 m | US National Park Service | A |
| Cerro Pizarro 220 000 ± 60 000 years, hardly eroded | Riggs and Carrasco-Núñez, extracts | A |
| Lassen Peak 27 000 years, cirque | USGS | A |
| Ulmen, Jungferweiher, Meerfeld ages; fill about a tenth of the width | the ELSA drilling project, Quaternary 2024, 7(2), 21 | P (first 100 000 characters) |
| Stages of a composite cone | Davidson & De Silva 2000, via `VOLCANO_APPEARANCE_RESEARCH.md` §2.3 | A |

## 3. The constants

`share left = exp(-(years - 10 000) / tau)`; `gully = 1.64 x (1 - exp(-(years - 10 000) / tau))`.

| Kind | Height tau, Myr (range) | Depression tau, Myr (range) | Gully tau, Myr (range) |
|---|---|---|---|
| Scoria cone | 1.35 (1.2-1.7), **fit** | 0.2 (0.1-0.4) | 0.2 (under 0.0001 in the wet tropics, to 0.5 in a desert) |
| Stratovolcano | 8 (1.5-50) | crater 0.06 (0.03-0.15); caldera 1.1 (0.7-2) | 0.05 (0.02-0.15) |
| Shield | 8, the stratovolcano's | 1.1, the caldera's | 0.3 (0.1-1) |
| Dome | 3 | steep edge 0.2 | - |
| Maar | 0.04 (0.02-0.06) | the same | - |
| Supervolcano | - | 1.1, counted from 631 000 years for its depth | 0.05 |

- Only the scoria cone's height is a fit. Every other value is a labelled judgement inside its range.
- 1.64 makes a stratovolcano of the default world's median age (57 000 years) keep today's gully depth.
- Fitted together with Ruling CX's kept share (`CINDER_KEPT_SHARE` 0.45), not on top of it: that share sizes the fresh cone,
  and the law scales the cone it sized. `README.md` has the ratios measured in finished worlds.
