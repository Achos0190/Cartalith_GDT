# Mountain belt realism study (Ruling KB item 2, 2026-12-13)

Shown before/after frames of the v2.36 thrust-sheet belt (MRB-2, `96dc7516`, switch `tect.thrust_sheet_belt`, held
off), the owner said: *"I'd like you to study real world maps because this doesn't look like anything."* This is that
study: what real collisional and fold-and-thrust belts look like on DEMs, measured with the same code as the port's
own heightmaps, why the port's belts do not read as mountain belts, and a design with numeric bars for the owner to
approve before anything is switched on. **It changes no generation default and no golden.** Research and a proposal,
not a scope: where it is built and how far, read `cartalith-native/docs/STATUS.md`; what is left,
`OUTSTANDING_WORK.md`. Evidence, scripts and every printed number:
`cartalith-native/docs/evidence/mountain-belt-study-2026-12-13/` (its README says how to reproduce each file).

"Measured" below means produced by this study's scripts on 2026-12-13; everything else is quoted with its source.

## 0. In short

**What a real belt looks like on an 800 km map** (six belts measured on DEMs: Zagros, Appalachian Valley and Ridge,
central Himalaya, Alps with the Jura, Bolivian Andes, Canadian Rockies):

- one long arc crossing the whole window (the hand-placed belt lines run 600-1 070 km inside 800 x 512 km), never a
  polygon of short segments;
- a band 92-218 km wide at half its relief, rising 8-52 m per km of distance (median slope per station);
- built of **many short ridges**: 3.0-5.8 crests in any 50 km cross-section, ridge bodies 10-20 km long at the median
  and 39-61 km at the 90th percentile, a ridge ending every 9-14 km of ridge (6.9-11.1 ends per 100 km);
- a ridge pattern that is linear but not ruled: orientation coherence 0.10 (Himalaya) to 0.44 (Zagros) on a 0-1
  scale;
- big rivers (1 000 km^2 or more) crossing the belt line 0.15-0.74 times per 100 km.

**What the port draws at 800 km** (seeds 12345 and 71077345, Earth-like World Structure, MRB-1 shipped and MRB-2):

- belts along the edges of plate polygons, **21-27 junctions in one 800 km window** (`multi-ridge-belts` README
  section 2.3), where Earth's plate graph gives roughly 0.02-0.08 junctions in a window that size;
- a band 61-100 km wide rising **52-144 m per km** (35-38 km wide and up to 219 m/km before the orogen relief stage
  widens it): up to 2.8 times the steepest real belt (the Alps, 52);
- **1.1-1.8 crests per 50 km**, ridge bodies 125-368 km long at the 90th percentile, a ridge ending only every
  23-100 km of ridge (1.0-4.3 ends per 100 km), coherence 0.48-0.64; switching MRB-2 on moves none of these into
  the real range;
- 0-0.17 big-river crossings per 100 km.

**Why** (each cause separated by an ablation or read at its symbol, section 6):

1. **The belt cross-section is a set of continuous stripes.** Stamped along a real 1 700 km-radius arc with no plate
   network (ablation A1), MRB-2's profile still reads coherence 0.92, ridge bodies 199 km at p90 and 1.8 ends per
   100 km. The sheets never end along strike (each sheet's vigour never falls below 0.55 of its mean), never relay,
   and all run parallel to the margin.
2. **The plate network is the planet's network shrunk into the window.** The plate count is fixed by
   `fragmentation` alone (`world_structure_derived`: 16 plates for Earth-like), whatever the map's width, so an 800
   km map holds a whole planet's plate graph: margins 130-335 km long meeting at T-junctions. That is what draws
   belts as polygon outlines, and it is why §6b.2 could not anchor the belt at a real width (550 km of belt on a
   161 km margin, §6b.2's own figures).
3. **The belt is too narrow for its height.** The half-belt is 13.4 km at 800 km (`orogen_belt_half_width`); with
   relief of 1.9-4.9 km, slopes run 52-144 m/km (up to 219 with the relief stage off). Widening alone (ablation A2, the 125 km half-belt §6b.2 tried) gives
   four broad stripes, not a belt.
4. **The belt's vergence is set by the tracer's walk direction**, not by the plates: the collision profile reads the
   signed distance `de`, whose sign is the side of the polyline (read at `build_orogeny_field`; not run).
5. **Little drainage crosses it**: 0-0.17 crossings per 100 km against 0.15-0.74; with the relief stage off, the valleys
   between MRB-2's sheets hold closed lakes (frames `region800_*_b2+nr_x4`).

**Not the cause**: erosion (stream-power off changes nothing measurable: land p99 5 872 against 5 873 m) and the
renderer at fit and x4 (a neutral hillshade of the same heightmaps shows the same ribbons, sheet
`sheet_800km_real_vs_port.jpg`). At x16 the shipped renderer's uniform emboss texture stands where real relief has a
valley every 1.2-2.6 km (measured on 50 km DEM crops); that is a render-and-LOD matter, routed in section 7.

**At planet scale** the share of land above 2 km is 1.5-1.9 times Earth's, and the high ground is **one network
18 000-31 000 km long** (13-20 million km^2 above 2 km) where Earth has separate systems, the largest 5 280 km long
(Tibet-Himalaya, 3.9 million km^2), the next the central Andes (4 100 km).

**Recommendation**: do not switch MRB-2 on. It passes its own crest-count bar (B2.2) but moves none of the measures
above into the real range. Build the belt anew in kilometres (section 7, BR-1 to BR-6), against the bars in
section 7.2, after the owner's decisions in section 8. A throw-away Python prototype of the proposed cross-section
lands inside the measured real range on 9 of the 11 fold- and belt-scale measures in section 5.1. Its crest spacing,
10.9 km, sits just above the measured 10.2 (the quoted Fars wavelength is 15.8 +- 5.3 km). Its p90 ridge length, 28
km, falls short of 39-61. So the bars are reachable. The prototype is not the engine.

## 1. Data and sources

### 1.1 Elevation data (measured from)

| Data | Used for | Resolution used | Licence and credit |
|---|---|---|---|
| Terrain Tiles on AWS, terrarium PNG (`registry.opendata.aws/terrain-tiles`, accessed 2026-12-13) | every real measurement and sheet | z8 (~0.53 km/px at 28 deg N) resampled to the port's 0.390625 km region grid; z11 (~0.07 km) for the 50 km crops; z3 (~19.6 km at the equator) for the planet | per source, from `github.com/tilezen/joerd/blob/master/docs/attribution.md`: SRTM, GMTED2010 and 3DEP courtesy of the U.S. Geological Survey (public domain); ETOPO1 courtesy of NOAA (public domain); Europe: produced using Copernicus data and information funded by the European Union, EU-DEM layers; Austria: offene Daten Oesterreichs, DGM (CC BY 3.0 AT); Canada: contains information licensed under the Open Government Licence - Canada. Derived images carry this credit in the evidence README |
| Copernicus GLO-30, GEBCO | not used | - | GLO-30 (30 m) is the better source for a later x64 pass; GEBCO for sea floors |

37 MB of tiles were downloaded to a scratch folder and are not committed; the sheets and the metrics are.

### 1.2 Literature (quoted)

| Source | What it gives |
|---|---|
| Hovius 1996, *Regular spacing of drainage outlets from linear mountain belts*, Basin Research 8:29-44 | in 11 mountain belts the spacing ratio (front-to-main-divide distance over outlet spacing) sits in 1.91-2.23 for most linear belts (median about 2.1), so outlets come every half-width / 2.1; the Nepal Himalaya is the exception. Read through search summaries of the abstract and citing papers (Talling et al. 1997, Basin Research 9; Fox et al. 2020, GRL); the full text was not readable here |
| Bendick & Bilham 2001, *How perfect is the Himalayan arc?*, Geology 29(9):791-794 | the Himalaya fits a small circle of radius 1 696 +- 55 km |
| Mouthereau et al. 2007, Tectonics 26, TC5006 | Fars (Zagros) fold wavelength 15.8 +- 5.3 km |
| Ramsey, Walker & Jackson 2008, Basin Research 20:23-48 | Zagros (Fars) fold segments typically 20-40 km long; cited by later work for fold segments that lengthen along their axes and link into long folds, with drainage diverted as they grow |
| Zagros: Wikipedia, *Zagros fold and thrust belt* (secondary) | belt about 1 800 km long, 250-300 km wide in Fars, 120-130 km in Lurestan; whaleback anticlines often over 100 km long |
| Davis, Suppe & Dahlen 1983, JGR 88:1153-1172 | a fold-and-thrust belt is a critically tapered wedge: its surface slope rises toward the hinterland at a steady taper |
| USGS Ground Water Atlas HA-730-L; NPS *Valley and Ridge Province* | Valley and Ridge up to 80 miles (about 130 km) wide in Pennsylvania; plunging folds give zigzag ridges; trellis drainage; water gaps (Delaware, Susquehanna, Potomac) |
| Himalaya: Wikipedia *Geology of the Himalaya* (secondary) | arc about 2 400 km long, 250-300 km wide; Sub-Himalaya (Siwaliks) 10-25 km wide; Tethyan Himalaya about 100 km |
| Baby et al. (Subandean Bolivia, IRD), McQuarrie et al. 2005 Tectonophysics | Subandean zone 100-140 km wide at 19-22 deg S; shortening 8-10 mm/yr |
| Jura: search summaries of the Jura literature (secondary) | an arc about 300-350 km long turning about 90 deg, up to about 65 km wide (about 75 km on its central transect), detached in Triassic evaporites |
| Canadian Rockies: search summaries (secondary) | the Lewis thrust sheet about 450 km along strike; the foreland belt about 180 km wide, up to 200 km of shortening |
| Bird 2003, *An updated digital model of plate boundaries*, G-cubed 4(3):1027 | 52 plates (14 large, 38 small); a trivalent plate graph on a sphere has about 2P - 4 junctions, so 24-100 over 510 million km^2 (an estimate from that formula, not a count) |

Quoted figures from secondary sources (Wikipedia, abstracts) are marked so in the tables; the decisive numbers in this
study are the measured ones.

## 2. What real belts look like

### 2.1 Per belt (quoted, then measured)

| Belt | Quoted: size and structure | Measured at 800 km: crest spacing, ridge bodies, belt width, slope |
|---|---|---|
| Zagros (Fars arc) | 1 800 km long, 230-300 km wide; whaleback anticlines, segments 20-40 km, chains over 100 km; wavelength 15.8 +- 5.3 km; plateau behind | spacing 10.2 km; ridge median 20 km, p90 61 km; width 160 km; slope 28 m/km; coherence 0.44 (the most linear real belt) |
| Appalachian Valley and Ridge | up to 130 km wide; plunging folds, zigzag ridges; trellis drainage and water gaps | spacing 6.2 km; 5.5 crests per 50 km; ridge median 10 km, p90 39 km; relief only 560 m; slope 8 m/km |
| Himalaya (Nepal) | 2 400 km arc, radius 1 696 km; 250-300 km wide; zones Siwalik (10-25 km), Lesser, Greater, Tethyan (about 100 km); Tibet plateau behind | spacing 5.5 km (dissection, not folds: coherence 0.10, only 15 stations coherent enough to profile); width 218 km at half relief, relief 5 475 m, slope 51 m/km; 4 big rivers cross the crest in 830 km |
| Alps and Jura | Alps: an arc roughly 1 200 km long and 150-250 km wide (common figures, not checked against a source here); Jura a 300-350 km arc turning 90 deg | spacing 6.6 km; coherence 0.14; width 92 km at half relief (deep longitudinal valleys cut the half-relief band); slope 52 m/km |
| Bolivian Andes | Subandean belt 100-140 km wide; the Altiplano plateau behind | spacing 7.0 km; width 160 km; relief 3 342 m; foreland half-width 133 km against 26 km toward the plateau |
| Canadian Rockies | foreland thrust belt; Lewis thrust sheet about 450 km along strike, up to 200 km shortening (secondary) | spacing 7.4 km; ridge median 13 km, p90 43 km; width 97 km; slope 26 m/km; 1 big river across the belt line in 650 km |

### 2.2 What they share, and how it changes with scale

- **Planform.** Every window shows one belt crossing it edge to edge as a gentle arc (Himalaya radius 1 696 km; the
  tightest, the Jura, 90 deg over 350 km). Belts end by plunging and narrowing, not at a T-junction.
- **Cross-section.** A foreland basin; a frontal belt of folds or thrust sheets 40-150 km wide whose relief rises
  inward (the critical wedge); a high core (crystalline in the Himalaya and Alps, absent in the Valley and Ridge);
  in the largest belts a plateau behind (Tibet, the Altiplano, the Iranian plateau). The side toward the foreland is
  the wide one where a plateau stands behind (Zagros 121/33 km, Andes 133/26 km).
- **Along strike.** Ridges are segments: 10-20 km at the median, 40-60 km at p90, en-echelon, doubly plunging. Long
  continuous ridges exist (Valley and Ridge, Canadian Rockies) but zigzag or are cut by gaps.
- **Drainage.** Longitudinal valleys between ridges feed transverse outlets; big rivers cross the whole belt every
  140-670 km of strike; outlets along the front come every half-width / 2.1 (Hovius).
- **With scale.** At 800 km (0.39 km/cell) single folds and ridges resolve (5-16 cells per wavelength). At 3 200 km
  (1.6 km/cell) only the largest folds do. At planet scale (19.6 km/cell) a belt is an envelope: high ground 300-1 400 km
  wide (Earth's bodies above 1 km: Asia 692 km wide, the Andes 319 km, measured), plateaus, and its arc; the folds
  are a texture the eye only meets on zooming in (Ruling K: zoom must gain them). At 50 km (x16) real relief is a
  valley every 1.2 km (Zagros fold flanks) to 2.6 km (Himalaya), measured on z11 crops.

## 3. The sheets (owner-facing)

All in `cartalith-native/docs/evidence/mountain-belt-study-2026-12-13/`; real relief on the left, the port before
(MRB-1, shipped) in the middle, MRB-2 on the right, all at the same km scale with a scale bar:

| File | What it shows |
|---|---|
| `sheet_800km_real_vs_port.jpg` | 800 x 512 km: Zagros and the Himalaya against seeds 12345 and 71077345; one renderer for all six |
| `sheet_800km_more_belts.jpg` | the Andes, Valley and Ridge, Alps and Jura, Canadian Rockies; ablation A1 (the port's profile on a real arc) and the proposal's prototype |
| `sheet_200km_real_vs_port.jpg` | x4 (200 x 128 km) inside the belts |
| `sheet_50km_real_vs_port.jpg` | x16 (50 km): real at z11 against the app's own x16 frames |
| `sheet_planet_real_vs_port.jpg` | Earth against the 40 075 km worlds, with masks of land above 1 and 2 km (largest bodies coloured) |
| `sheet_profiles_real_vs_port.png` | belt cross-sections at the same km and height scale |

## 4. Method

One measurement (`tools/measure.py`) runs on real windows and port heightmaps alike, in km and metres, never cells:

- **Residual relief**: height minus its 15 km Gaussian (keeps the ridge and fold scale). **Belt mask**: where the
  residual's 10 km rms is at least 0.35 of its land p99.
- **Coherence**: the structure tensor of the residual's gradient smoothed over 10 km, (l1 - l2)/(l1 + l2), median over
  the belt (1 = ruled parallel lines).
- **Cross-strike crests**: on a 10 km grid of belt stations with coherence 0.25 or more, the residual sampled +-25 km
  across strike; a crest is a local maximum with prominence at least 40 m and 0.2 of the profile's p95-p5 range;
  spacing between neighbours, count per 50 km.
- **Ridge bodies**: residual above half its local rms inside the belt, 8-connected; per body (4 km^2 or more) the PCA
  length 4 sqrt(l1) and width 4 sqrt(l2); ends per 100 km = 2 x bodies / total length.
- **Belt scale**: along the belt line every 20 km, the 5 km-smoothed height across +-200 km; relief above the
  profile's p10, width above half that relief, slope = relief / half width, foreland (lower side) and hinterland
  half-widths.
- **Drainage**: priority flood and D8 on a 0.78 km grid; big rivers (1 000 km^2 or more) crossing the belt line.
- **Planet**: land above 1, 2, 3, 4 km within 60 deg of the equator (cos-latitude weighted for Earth); bodies above 1
  and 2 km, width 4 x mean distance to the body's edge (exact for a strip), length area / width; for the port's
  collision margins, length and corners.

The belt line is the port's own collision margins (24 points or more); for real belts it is hand-placed on the
window's hillshade (`tools/belts.py`), which affects only the belt-scale profiles and the river crossings. Caveats:
thresholds are relative and the same for every input, so the numbers compare across inputs, not with other studies;
the Himalaya's fold-scale numbers rest on 15 coherent stations; the planet comparison treats the port's world grid
as equirectangular, which is how it is drawn.

## 5. Results

### 5.1 800 km, real against port (measured)

Arms: `b1` MRB-1 (shipped), `b2` MRB-2; `+nr` the orogen relief stage off (`tect.orogen_relief`, Ruling CU);
`+ns` no stream-power erosion (`stream.iters` 0). A1/A2 and the prototype are section 6's study artefacts.

| World | Coherence | Crest spacing km, median (IQR) | Crests per 50 km | Ridge bodies: length median / p90 km | Ends per 100 km of ridge | Belt relief m | Belt width km | Belt slope m/km | Big rivers across the belt line per 100 km |
|---|---|---|---|---|---|---|---|---|---|
| Zagros | 0.44 | 10.2 (6.2-15.6) | 3.0 | 20.2 / 61 | 6.9 | 2 329 | 160 | 28 | 0.74 (5 in 680 km) |
| Valley and Ridge | 0.32 | 6.2 (3.9-9.4) | 5.5 | 9.8 / 39 | 11.1 | 558 | 142 | 8 | 0.50 (3 in 597 km) |
| Himalaya | 0.10 | 5.5 (3.9-8.6) | 5.8 | 10.5 / 45 | 9.7 | 5 475 | 218 | 51 | 0.48 (4 in 829 km) |
| Alps and Jura | 0.14 | 6.6 (4.7-9.8) | 4.9 | 11.7 / 41 | 9.9 | 2 407 | 92 | 52 | 0.28 (3 in 1 068 km) |
| Bolivian Andes | 0.28 | 7.0 (5.1-10.5) | 4.9 | 12.2 / 45 | 9.7 | 3 342 | 160 | 44 | 0.50 (5 in 1 010 km) |
| Canadian Rockies | 0.16 | 7.4 (4.7-10.9) | 4.8 | 13.3 / 43 | 10.5 | 1 213 | 97 | 26 | 0.15 (1 in 653 km) |
| **Real range** | **0.10-0.44** | **5.5-10.2** | **3.0-5.8** | **9.8-20.2 / 39-61** | **6.9-11.1** | 558-5 475 | **92-218** | **8-52** | **0.15-0.74** |
| port 12345 b1 | 0.64 | 9.0 (7.0-13.3) | 1.1 | 268 / 368 | 1.0 | 4 677 | 61 | 124 | 0 (0 in 586 km) |
| port 12345 b2 | 0.60 | 7.4 (6.4-8.6) | 1.4 | 203 / 352 | 1.1 | 4 925 | 62 | 144 | 0.17 |
| port 12345 b2+nr | 0.69 | 7.4 (6.6-8.6) | 1.3 | 266 / 386 | 0.9 | 4 282 | 35 | 184 | 0.17 |
| port 12345 b2+nr+ns | 0.71 | 7.0 (6.2-8.6) | 1.3 | 266 / 386 | 0.9 | 4 280 | 35 | 184 | 0.34 |
| port 12345 b1+nr | 0.72 | 9.8 (7.4-15.6) | 1.1 | 262 / 370 | 1.0 | 3 900 | 27 | 219 | 0 |
| port 71077345 b1 | 0.48 | 7.6 (6.6-15.3) | 1.3 | 24 / 170 | 2.9 | 2 504 | 100 | 52 | 0 (0 in 942 km) |
| port 71077345 b2 | 0.57 | 7.0 (6.2-8.2) | 1.8 | 12 / 125 | 4.3 | 3 034 | 84 | 72 | 0 |
| port 71077345 b2+nr | 0.71 | 6.6 (6.2-7.8) | 1.6 | 16 / 197 | 3.5 | 1 892 | 38 | 83 | 0.21 |
| port 71077345 b2+nr+ns | 0.71 | 6.6 (6.2-7.4) | 1.6 | 16 / 197 | 3.5 | 1 894 | 38 | 83 | 0.21 |
| port 71077345 b1+nr | 0.72 | 7.4 (6.2-8.2) | 1.2 | 14 / 243 | 2.8 | 1 588 | 38 | 65 | 0 |
| A1: MRB-2 profile on a real arc | 0.92 | 7.0 (6.2-7.8) | 3.0 | 26 / 199 | 1.8 | 3 008 | 23 | 265 | 0.37 |
| A2: as A1, 125 km half-belt | 0.89 | - (too few crests) | 0.6 | 109 / 853 | 0.8 | 5 157 | 65 | 148 | 0 |
| prototype, Zagros type | 0.44 | 10.9 (7.8-14.8) | 3.1 | 12 / 28 | 10.6 | 3 361 | 154 | 43 | 0.37 |
| prototype, Himalaya type | 0.68 | 9.4 (7.0-13.0) | 3.3 | 9 / 45 | 10.0 | 8 695 | 227 | 76 | 0.62 |

Ablation B, the engine's smoothed orogeny field alone (the stamp on the port's own plate graph, scaled to 5 km at
p99.9): coherence 0.69-0.73, 1.3-2.1 crests per 50 km, ridge bodies 179-268 km at p90, 2.1-3.1 ends per 100 km,
16-26 km wide (`oro_metrics.json`).

### 5.2 The plate graph (measured, and quoted from the MRB harness)

| | Junctions | Area | Junctions per million km^2 | Collision margins longer than 100 km |
|---|---|---|---|---|
| port, 800 km region (5 seeds, `multi-ridge-belts` README section 2.3) | 21-27 | 0.41 million km^2 | 51-66 | 131-156 km (12345), 171-335 km (71077345) |
| port, 40 075 km world (5 seeds, same source) | 24-46 | 803 million km^2 as drawn | 0.03-0.06 | 547-13 368 km |
| Earth (Bird 2003, 2P - 4 estimate) | 24 (14 large plates) to 100 (52 plates) | 510 million km^2 | 0.05-0.20 | Alpine-Himalayan and Andean systems thousands of km long |

The world extent's plate graph has Earth's density; the 800 km region has 250 to 1 300 times it.

### 5.3 Planet scale (measured, latitudes within 60 deg)

| | Land above 1 / 2 / 3 / 4 km | Largest body above 2 km | Next bodies above 2 km |
|---|---|---|---|
| Earth | 0.213 / 0.063 / 0.034 / 0.022 | 3.88 million km^2, 5 280 km long, 736 km wide (Tibet-Himalaya) | 1.25 M km^2, 4 097 km (central Andes); 0.49 M (Rockies); 0.28 M (Mexican plateau) |
| port 12345 b1 / b2 | 0.230 / 0.117 / 0.087 / 0.047; 0.264 / 0.092 / 0.058 / 0.039 | 20.5 M km^2, 30 284 km long / 14.5 M km^2, 31 472 km | 1.9, 1.6 M / 2.3, 2.0 M |
| port 71077345 b1 / b2 | 0.217 / 0.096 / 0.058 / 0.031; 0.309 / 0.097 / 0.056 / 0.032 | 13.7 M km^2, 18 017 km / 13.3 M km^2, 19 779 km | 0.7, 0.6 M / 1.9 M |

## 6. Diagnosis: why the port's belts "don't look like anything"

Each cause is named with the ablation that separates it, or marked as read at its symbol (`MISTAKES.md`, *Attribute
a number to a cause*).

**C1. The cross-section is a set of continuous parallel stripes (cause, measured by ablation).** On a real arc with
no plate network (A1), MRB-2's own profile keeps coherence 0.92 (real 0.10-0.44), ridge bodies 199 km at p90 (real
39-61) and 1.8 ends per 100 km (real 6.9-11.1). In `build_orogeny_field` each sheet's vigour is `0.55 + 0.9 * fbm`,
so a sheet never falls below 0.38 of its own peak and never ends; one bend is shared by every sheet and each sheet's
deviation is 0.38 of the spacing, by design (§6b.2: "what stops a sheet closing the gap"), so sheets never relay
en-echelon. The stamp alone on the port's graph (ablation B) has the same signature (0.69-0.73, 179-268 km).

**C2. The region map carries the planet's plate graph (cause, measured).** 21-27 junctions in 800 x 512 km against
Earth's 0.05-0.20 per million km^2 (section 5.2), margins 130-335 km long. This draws belts as polygon outlines with
T-junctions and corners (`sheet_800km_real_vs_port.jpg`); it also bounds the belt's width, since a belt cannot be
wider than a fraction of its margin (§6b.2's reverted anchor: 550 km of belt on a 161 km margin). A1 shows that
removing it is not enough on its own (C1 remains). `build_plates(gw, gh, seed, n, ...)` takes no km; n is
`round(4 + 24 * fragmentation)`.

**C3. The belt is too narrow and steep for its height (cause, measured).** Half-belt 13.4 km at 800 km; stamp alone
16-26 km wide; finished belt 61-100 km (35-38 km with the relief stage off) against 92-218 km, slope 52-144 m/km
(65-219 off) against 8-52. The orogen relief stage
(Ruling CU) widens it (b2+nr 35 km -> b2 62 km on 12345) and lowers coherence (0.69 -> 0.60), but cannot segment
it. Widening alone (A2, 125 km half-belt) yields four broad stripes 853 km long at p90.

**C4. Vergence follows the tracer, not the plates (read at the symbol, not run).** The collision branch evaluates
its profile on `de`, the signed distance whose sign is `ex * dy - ey * dx` for the nearest segment, so the plateau
and the foreland basin fall on the left or right of the walk; `ocean_sign` steers only subduction and arcs. Two
pieces of one margin walked in opposite directions put the plateau on opposite sides.

**C5. Little drainage crosses the belts (measured, weaker).** 0-0.17 big-river crossings per 100 km of margin on the
shipped arms (up to 0.34 with the relief stage and erosion off) against 0.15-0.74. With the relief stage off, the valleys between MRB-2's sheets hold closed lakes (frames
`region800_s71077345_b2+nr_x4.png`); the shipped relief stage breaches them.

**Not causes.** Erosion: `+ns` against the same arm without it moves land p99 by 1 m and coherence by 0.02. The
renderer at fit and x4: the study's neutral hillshade of the port's heightmaps shows the same ribbons as the app
(`sheet_800km_real_vs_port.jpg` against the `multi-ridge-belts` frames). **At x16** the app's frames show a uniform
emboss over smooth forms, where real relief has a valley every 1.2-2.6 km: a tile-path matter (`LOD_DETAIL_SCOPE.md`,
Ruling K), not the belt's. The large flat-topped radial cone in seed 12345's frames reads as a volcano, not a belt, and is
outside this study.

**At planet scale** the cross-section is not resolvable (the half-belt floors at 8 cells, §6b.2), so C1 and C3 do not
show; C2's mirror image does: every collision margin is high ground and the margins join, so the land above 2 km is
one body 18 000-31 000 km long (section 5.3).

## 7. Proposal: mountain belts built in kilometres (BR)

The milestones are named BR (belt realism) to keep them apart from MRB-1 and MRB-2, the multi-ridge port.

All of it is a deliberate departure (DECISIONS.md §7p): the reference has no counterpart past v2.36's sheets. Each
milestone is a hidden switch, on in `params::defaults`, off in `WorldParams::defaults` and off for a save without the
key; JS goldens never move. **MRB-1 stays as built and on. MRB-2 was deleted** (owner Ruling KC D3, 2026-12-13; it
was never on in the app).

### 7.1 Milestones

| Milestone | What | Exact or §7p | Size |
|---|---|---|---|
| **BR-0** (this study) | real numbers, the measurement, the sheets, the bars | measurement only | done |
| **BR-1** belt planform | D1 (a): region maps take their plates from a planet-scale layout, so an 800 km window sees 0-2 margins crossing it as arcs; or D1 (b): keep the graph, stamp belts only on margins long enough for their real width, taper them to nothing over one belt width at junctions and margin ends | §7p | (a) large: changes every World Structure region world's land layout; (b) small to medium |
| **BR-2** belt envelope in km | the cross-section as zones in km from the margin: foreland basin, frontal fold belt (40-150 km), core (40-110 km), plateau where convergence is high; vergence from the plates (the overriding plate is the hinterland), fixing C4; relief from the existing peak law | §7p | medium |
| **BR-3** fold field | inside the frontal belt, fold trains every lambda (6-16 km), each cut into doubly plunging, en-echelon periclines (lognormal length, median 20-30 km), steeper forelimb; written as a function of km coordinates and the seed, so the tile path can evaluate finer folds when zoomed (zoom gains detail) | §7p | medium |
| **BR-4** drainage across belts | transverse outlets every half-width / 2.1 along the front (Hovius) cut as water gaps before routing, one in three crossing the core (antecedent); no closed basins between folds | §7p | medium |
| **BR-5** planet scale | the envelope and plateau only (folds are sub-cell); belts taper toward junctions so the high ground does not close into one network | §7p | medium |
| **BR-6** x16 detail | the fold field's fine wavelengths and flank gullies in the tile path, against real valley spacing at 50 km | §7p, tile path | medium, with `LOD_DETAIL_SCOPE.md` |

Order: BR-1 and BR-2 first (without them nothing reads as a belt at fit), then BR-3, BR-4, BR-5, BR-6. Each
batch: the harness (`mrb_belts.rs` with `MRB_FIELDS`, then this study's `tools/run_port.py`) on five seeds at 800 km
and the world extent, frames at x1, x4, x16 opened and compared with this study's sheets, a named mutant per bar,
and the stamp's time no more than 1.5 times MRB-1's (README B2.5's rule). Agent: Opus at xhigh (owner, 2026-12-06).

### 7.2 Bars (written before any build; all in km or metres)

| Bar | Real, measured | Port now (b1 / b2) | Prototype (Zagros type) | Bar |
|---|---|---|---|---|
| B1 coherence in the belt | 0.10-0.44 | 0.48-0.64 / 0.57-0.60 | 0.44 | 0.10-0.45 on 4 of 5 seeds |
| B2 crests per 50 km across strike | 3.0-5.8 | 1.1-1.3 / 1.4-1.8 | 3.1 | 3-6 |
| B3 ridge bodies, p90 length | 39-61 km | 170-368 / 125-352 | 28 (fails) | 35-70 km |
| B4 ridge ends per 100 km of ridge | 6.9-11.1 | 1.0-2.9 / 1.1-4.3 | 10.6 | 6-12 |
| B5 crest spacing, median | 5.5-10.2 km | 7.6-9.0 / 7.0-7.4 | 10.9 | 5-12 km |
| B6 belt width at half relief | 92-218 km | 61-100 / 62-84 | 154 | 90-220 km where the margin is at least 3 belt widths long |
| B7 belt slope | 8-52 m/km | 52-124 / 72-144 | 43 | at most 55 m/km |
| B8 big rivers across the belt line | 0.15-0.74 per 100 km | 0 / 0-0.17 | 0.37 | 0.15-0.8; no closed basin of more than 25 km^2 inside the belt |
| B9 junctions in an 800 km region (BR-1 (a)) | Earth 0.05-0.20 per million km^2 | 51-66 | - | at most 2 per region on 4 of 5 seeds |
| B10 planet: land above 2 / 4 km within 60 deg | 6.3 % / 2.2 % | 9.2-11.7 % / 3.1-4.7 % | - | 4-8 % / at most 3 % |
| B11 planet: largest body above 2 km | 3.9 M km^2, 5 280 km | 13.3-20.5 M km^2, 18 000-31 500 km | - | at most 6 M km^2 and 8 000 km long; at least 3 bodies of 0.25 M km^2 |
| B12 x16 valley spacing (tile path) | 1.2-2.6 km (z11) | not measured (the app adds it in the tile path) | - | 0.8-3 km, measured on the tile path's heights |
| B13 no regression | - | - | - | land share within 0.005; land p50 within 15 %; Classic worlds byte-identical |

The bars come from the measured real range, widened a little where the quoted literature is wider (B5: Fars 15.8 +-
5.3 km), never to admit the prototype. The prototype (`tools/prototype.py`), Zagros type, meets B1, B2, B4-B7 and
B8's crossing count (closed basins were not measured on it) and fails B3: its periclines' tail is too short (p90 28
km). Its Himalaya type fails B1 (0.68) and B7 (76 m/km): noise is not dissection, so the core's relief must come from the engine's dissection pass (Ruling CU), not
from a texture. The prototype is a feasibility check in Python with value noise, crude to look at, and not a
design to port line by line.

### 7.3 Cost and risks

- BR-1 (a) moves where land is on every World Structure region world (the plates drive base height and stress, not
  only belts); it needs its own re-baseline and the New World preview to follow (`preview::land_mask` shares the
  substrate). BR-1 (b) touches the orogeny field only.
- Per-belt geometry in km means a loop whose window is in km: clip it to the raster and time the 40 075 km case
  (`MISTAKES.md`, *Write a loop whose size is in metres*).
- Plate polarity (C4) needs a per-margin overriding plate: from relative velocity and crust age or density at the
  margin; a choice to make in BR-2, stated in its scope.
- The relief stage (Ruling CU), the late breach and the hypsometry remap (Rulings IE-II) all act on the belt;
  BR's bars are read on finished worlds, never on the stamp alone. MRB-2 passed its own bar (B2.2: 0.68-0.84 of belt
  stations with 4 or more crests) and still reads as stripes: a crest count across strike says nothing about how
  ridges end along it, which is why B3 and B4 are bars here.

## 8. Owner decisions owed

**Answered by Ruling KC (2026-12-13, `LARGE_ITEM_RULINGS.md`):** D1 (a), a window onto a planet; D2, named types that
are not picked from a list but emerge from each margin's own tectonics; D3, remove MRB-2 (done); D4, later; D5, the
bars in section 7.2 stand. How far BR has got is `cartalith-native/docs/STATUS.md`'s.

- **D1. Planform.** (a) scale-aware plates: a region is a window onto a planet's plate layout (recommended: C2 is
  the main reason a belt reads as polygon outlines, and real widths need long margins), or (b) keep the plate graph
  and stamp belts only on long margins, tapered at junctions. Default if unanswered: (b), as it moves no land.
- **D2. Belt types.** One belt whose zones scale with convergence (recommended), or named types (Zagros-like fold belt
  and plateau; Himalaya-like narrow fold belt, high core, plateau; Andes-like over subduction).
- **D3. MRB-2.** Keep it off and leave it as the reference-exact arm (recommended), or remove it.
- **D4. Classic worlds** (the MRB README's Q1). Classic worlds build no orogeny field; extend BR to them only after
  the World Structure version is accepted. Default: no.
- **D5. The bars** in section 7.2 as the acceptance test for BR-1 to BR-6.

## 9. Reproduce

Commands, file by file, are in the evidence README. In short: `MRB_FIELDS=<dir>` on the ignored harness
(`cargo test --release -p cartalith-godot --test mrb_belts -- --ignored --nocapture`, arms
`b1;b2;b2+nr;b2+nr+ns;b1+nr`) dumps the port's fields; `tools/fetch.py` and `tools/make_windows.py` fetch and
resample the real relief; `tools/run_real.py`, `run_port.py`, `run_synth.py`, `oro_only.py`, `planet.py`,
`x16_real.py` measure; `sheets.py` and `profiles.py` draw.
