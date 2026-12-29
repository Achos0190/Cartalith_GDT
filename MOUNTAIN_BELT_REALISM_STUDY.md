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

**Section 11 (owner Ruling KK, 2026-12-14) is the causal pipeline**: the belts rebuilt in causal order behind one
switch, milestones CB-0 to CB-9. It replaces BR-4's and BR-5's designs in section 7.1.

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

**Since owner Ruling KK (2026-12-14), BR-4's and BR-5's rows above are replaced by section 11's causal pipeline**
(trunk rivers routed on the envelope before the folds; the planet envelope with tapers). BR-6 follows it.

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
(`cargo test --release -p cartalith-render --test render_it mrb_belts:: -- --ignored --nocapture`, arms
`b1;b2;b2+nr;b2+nr+ns;b1+nr`) dumps the port's fields; `tools/fetch.py` and `tools/make_windows.py` fetch and
resample the real relief; `tools/run_real.py`, `run_port.py`, `run_synth.py`, `oro_only.py`, `planet.py`,
`x16_real.py` measure; `sheets.py` and `profiles.py` draw.

## 10. The rock under the belt (owner, 2026-12-13)

The owner, on the belt work: *"The belts and how they form I believe their own rock composition below ground also
makes a difference don't it? And we do have something in place for that. Maybe it's also because Earth had major
impact events that rock layers are so different leading to such vastly different mountain ranges and diversity in
them. I feel it's a good idea to check that and based on the findings see if we need to randomise a tad the rock
types in the plates."* This section answers the three parts: what the rock column does to a belt (cited), what the
impacts explain (cited, with a verdict), and what the port's rock model does today (read at its symbols and measured
on today's app worlds, BR-1 on). It ends with a proposal, LB-1 to LB-4, that slots into BR-2 and BR-3, and the
owner's decisions. **It changes no generation default and no golden.** Evidence, scripts and every printed number:
`cartalith-native/docs/evidence/belt-lithology-study-2026-12-13/` (its README says how to reproduce each file).
"Measured" below means produced by that folder's scripts on 2026-12-13.

### 10.0 In short

- **Yes: the rock column shapes a belt**, in four ways the literature pins down. (1) How weak the basal detachment is
  sets the wedge's surface slope, so its width for a given height, and its vergence: in the Zagros the topographic
  slope is 2 deg where the Hormuz salt is missing (the Dezful embayment) and 1 deg over it (Lorestan, Fars); a salt
  detachment allows an "extremely narrow" taper and no dominant vergence. (2) How thick the sedimentary cover is sets
  how wide and how far the belt reaches, segment by segment along strike: Appalachian salients are wider where the
  cover was thicker, and the detachment cuts into basement where it was thin. (3) The thickness of the dominant
  competent layer sets the fold wavelength, about 27 times it. (4) Whether there is a cover at all decides thin-skinned
  folds over thick-skinned, basement-cored arches. Beds that resist erosion stand as ridges and weak beds become
  valleys (the Valley and Ridge).
- **Impacts are not why.** The confirmed structures 20 km or more across cover about 0.08 % of the land (0.15 % with
  the three largest at their original size); their effects are local (an ore body, a preserved basin), and the belts
  deform them, not the other way round. What makes the column differ from belt to belt is plate tectonics and
  climate: the rifted margin a belt closes on, accreted terranes, the fill of old basins (salt where a restricted basin
  dried in an arid belt), the age of the craton (section 10.2).
- **The port has a rock model, and it cannot reach the belt** (sections 10.3 and 10.4):
  - the rock column is built after the belt, from the same boundaries, and nothing that shapes the belt reads it.
    Without the column (no karst or rock carve either) or with the rock-aware processes on, the study's belt metrics
    move by at most 0.015 in coherence, 0.08 crests per 50 km, 7.4 km in width and 0.24 m/km in slope (measured), far
    inside the gap to real belts;
  - along every collision margin the rock is one band: gneiss within one stress-blur radius (57-65 % of land there at
    800 km, 94-97 % at 40 075 km), schist out to three (78-89 %), **no sedimentary cover within one radius and 2-11 %
    within three** (measured), where real fold-and-thrust belts are made of the cover;
  - the band is the same on every margin and every plate: it changes 0-0.23 times per 100 km of margin at planet
    scale, and at 800 km 2.4-3.4 times, only where a volcano, a patch of oceanic crust or another margin type sits on it;
  - its widths are fixed in grid cells (18 cells: about 7 km a side at 800 km, 352 km at 40 075 km);
  - plates differ in their rock mix only by geometry (how much of a plate is near which margin, how much is low
    ground): the derivation reads no attribute of a plate.
- **So: vary the rock, but not per plate.** A random rock type per plate would recolour the rock map and move no
  belt. The variety that matters lies along each margin, in segments a few hundred km long, and it has a cause.
  Recommended: a **foreland column** per margin segment (cover thickness, detachment, competent-layer thickness),
  drawn from a seeded margin history in planet kilometres, which BR-2 reads for slope, width and vergence, BR-3 for
  fold wavelength and style, and the rock column for its units (section 10.5). That is the "tad of randomisation",
  put where Earth has it.

### 10.1 What the rock column does to a belt (literature)

| Rock attribute | What it does to the belt | Evidence (source) |
|---|---|---|
| **Basal detachment strength** (salt, shale, none) | A fold-and-thrust belt is a critically tapered wedge whose taper is set by the strength of its base against its interior. A weak base gives a low surface slope, so a wider belt for the same height, folds of both vergences and a front that runs further | Davis, Suppe & Dahlen 1983 (JGR 88:1153), the critical taper; Davis & Engelder 1985 (Tectonophysics 119:67): "a detachment in salt permits a thrust belt to have an extremely narrow cross-sectional taper" and the stress over salt explains the lack of a consistently dominant vergence (abstract, read through search summaries). Zagros: the Dezful embayment, which lacks an effective Hormuz salt detachment, has a topographic slope of 2 deg against 1 deg in the Lorestan and Fars domains (McQuarrie 2004, J. Struct. Geol. 26:519, quoted by Wikipedia, *Zagros fold and thrust belt*); the salt is thick beneath the salients and thin or missing in the embayments (same page). Sandbox models: low-taper wedges with forward and backward thrusts over a ductile base, steeper forward-vergent imbricates over a frictional one (Cotton & Koyi 2000, GSA Bull. 112:351; Bahroudi & Koyi 2003, J. Geol. Soc. 160:719; abstracts). Jura: detached in Triassic evaporites; the very weak detachment gives a broad belt, a narrow taper and many backthrusts (Univ. Fribourg tectonics pages; EGU2019-5931) |
| **Cover thickness** (the passive margin's sedimentary wedge) | Sets how far and how wide the belt propagates, segment by segment along strike, and whether the detachment stays in the cover | Thomas 2006 (GSA Today 16(2):4-11, read in full): the Appalachian-Ouachita thrust belt "propagated to a greater width and farther cratonward in salients than in recesses", which "adapted to the greater thickness of sedimentary cover and to greater depth to crystalline basement rocks beneath foreland basins in the embayments"; on promontories "the décollement cuts down from the thick sedimentary cover in embayments along strike into basement rocks beneath a thinner sedimentary cover". Salients sit at the rifted margin's embayments, recesses on its promontories; the paper names four promontories (St. Lawrence, New York, Virginia, Alabama) and four embayments (Quebec, Pennsylvania, Tennessee, Ouachita). A lower-plate rifted margin has a zone of extended crust over 200 km wide with more than 10 km of synrift sediment; transforms are narrow, about 25 km |
| **Competent-layer thickness and contrast** | Sets the fold wavelength; incompetent layers between competent ones decouple the folds (disharmony) | Currie, Patnode & Trump 1962 (GSA Bull. 73:655, abstract): fold wavelength "approximately equal to 27 times the thickness of the dominant member". Biot 1961 and Ramberg 1964: for a single viscous layer, the dominant wavelength over thickness depends only on the viscosity ratio (search summaries of the theory; the constant was not re-opened here). Zagros: fold wavelength depends on the thickness of the dominant competent layer and on intermediate detachments (Sherkati et al., central Zagros, search summary); Fars wavelength 15.8 +- 5.3 km (Mouthereau et al. 2007, section 1.2) |
| **Basement or cover** (thick- or thin-skinned) | A thick cover over a weak detachment folds; a thin cover over strong basement makes basement-cored arches | Yonkee, Weil & Wells 2014 (GSA Rocky Mountain Section, abstract 238619): "The Sevier belt comprises a western thrust system with large, thick thrust sheets developed in passive margin strata"; "Laramide arches formed in cratonic basement farther east", "beneath thick cratonic lithosphere"; the review is Yonkee & Weil 2015, Earth-Sci. Rev. 150:531 |
| **Resistance of each bed** | Resistant beds stand as ridges, weak ones become valleys: the Valley and Ridge | NPS *Valley and Ridge Province*: the ridges and valleys are the eroded expression of anticlines and synclines in early Palaeozoic sedimentary rock; Wikipedia *Tuscarora Sandstone*: the Tuscarora, Pocono and Pottsville are the main ridge-makers; harder sandstone wears down slowly, shale and carbonate form the valleys (Radford University, *Geology of Virginia*). The study measured the Valley and Ridge at 5.5 crests per 50 km and 558 m of relief (section 5.1) |
| **Inherited structure and accreted terranes** | The older margin's shape templates the belt; accreted blocks make the hinterland a patchwork | Thomas 2006 (above): "The shape of the Iapetan margin, and not the shape of the collider, evidently controlled the orientation of Appalachian-Ouachita foreland structures". Coney, Jones & Monger 1980 (Nature 288:329, abstract): over 70 % of the North American Cordillera is made of "suspect" (accreted) terranes |

URLs: https://en.wikipedia.org/wiki/Critical_taper ; https://pure.psu.edu/en/publications/the-role-of-salt-in-fold-and-thrust-belts/ ;
https://en.wikipedia.org/wiki/Zagros_fold_and_thrust_belt ; https://khazna.ku.ac.ae/en/publications/modeling-of-thrust-fronts-above-ductile-and-frictional-detachment/ ;
https://khazna.ku.ac.ae/en/publications/effect-of-spatial-distribution-of-hormuz-salt-on-deformation-styl/ ;
https://blog.unifr.ch/tectonics/basal-decollement-of-the-alpine-foreland/ ; https://meetingorganizer.copernicus.org/EGU2019/EGU2019-5931.pdf ;
https://rock.geosociety.org/gsatoday/archive/16/2/pdf/i1052-5173-16-2-4.pdf ; https://synapsesocial.com/papers/W2146934490 (Currie et al. abstract) ;
https://studio.m-anage.com/gsa/2014RM/webprogram/Paper238619.html ; https://ui.adsabs.harvard.edu/abs/2015ESRv..150..531Y ;
https://www.nps.gov/articles/valleyandridgeprovince.htm ; https://en.wikipedia.org/wiki/Tuscarora_Sandstone ;
https://www.radford.edu/jtso/GeologyofVirginia/Physiography/PhysioIntro-4.html ; https://www.nature.com/articles/288329a0 (all accessed 2026-12-13).

Not found, and so not used as a bar: a global count of fold-and-thrust belts detached on salt, and a field
compilation of surface slopes by detachment type (Dahlen's 1990 review and Hudec & Jackson's 2007 salt review were
not readable here). The one slope pair used is the Zagros's.

### 10.2 The impact hypothesis

Impacts did make rock: the Earth Impact Database lists 190 confirmed structures (2022; "194+" in 2024), about 50 of them
listed at 20 km across or more. The largest are Vredefort (about 160 km as eroded, about 250-300 km originally, 2.02
Ga), Chicxulub (150-180 km, 66 Ma) and Sudbury (130 km now, about 250 km originally, 1.85 Ga) (Wikipedia, *List of
impact structures on Earth*; Vredefort's original size from the Western Ontario review, Earth-Sci. Rev. 232, 2022,
104112; Sudbury's from search summaries). **Arithmetic** from those diameters: every listed structure of 20 km or more covers about 122 000 km^2, 0.08
% of the land (about 149 million km^2); with the three largest at their original size, 0.15 %, an upper bound since
several lie offshore.

Their effects are local. The Vredefort structure is credited with preserving the Witwatersrand gold basin over its
long history (McCarthy et al., as cited in the Vredefort literature; UCT and Wits theses), and Sudbury's basin today is a tectonically deformed remnant of a near-circular structure: the belts
deform the impacts, not the reverse. The one serious claim of a large-scale role concerns the first continents:
Johnson et al. 2022 (Nature 608:330) read oxygen isotopes in 3.6-3.4 Ga zircons of the Pilbara craton as crust built
after giant impacts. That is an interpretation, three billion years before any of today's belts, and it acts through
a craton's age, not through layers a belt detaches on.

What does make the column differ from belt to belt is in section 10.1's sources: the rifted margin the belt closes on
(Thomas 2006), accreted terranes (over 70 % of the North American Cordillera, Coney et al. 1980), the fill of old
basins, and the craton's age (the Laramide arches in cratonic basement). Salt in particular comes from basin history
and climate: the largest evaporite deposits formed where marginal ocean basins were restricted, most commonly during
rifting or closure, in arid zones (Warren 2010, Earth-Sci. Rev. 98:217, abstract and citing papers).

**Verdict: impacts are a minor, local source of the rock differences that shape belts, and do not need modelling for
this. The decisive difference is the sedimentary column each colliding margin carries, which plate tectonics and
climate build.** GEOLOGY_FIRST_SCOPE §9 Q10's default (impact breccia stays a marker, not a rock type) stands.

URLs: https://en.wikipedia.org/wiki/List_of_impact_structures_on_Earth ;
https://impact.uwo.ca/wp-content/uploads/uwo_earth_science_reviews_232_2022_104112.pdf ;
https://www.nature.com/articles/s41586-022-04956-y ; https://ui.adsabs.harvard.edu/abs/2010ESRv...98..217W (accessed 2026-12-13).

### 10.3 The port's rock model, read at its symbols

- **The column** (`cartalith_terrain::geology::build_geology`, GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4): from the crust's
  sign, the type of and distance to the nearest plate boundary (`labelled_boundary_distance`), structural lows (a wide
  blur's depression), latitude, a facies `fbm` and volcanism. Continental crust near a `COLLISION` boundary is gneiss
  within `W_CORE` (1 x `tect.blur_r` cells) and schist within `W_OROGEN` (3 x); sedimentary cover only where the
  distance to **any** boundary is more than `W_OROGEN`; volcanic overlays where a volcano won the cell. Built in
  every app world (`geology_model`).
- **Plates carry nothing.** `GeologyInputs` has no plate field: a plate enters only through its crust's sign.
  (`GEOLOGY_FIRST_SCOPE.md` §2.1 and §2.4 list plate identity, `plate_id`, among the inputs; the code does not read
  it.) No plate has an age, an origin or a history.
- **Widths in grid cells.** The widths are multiples of `tect.blur_r` in cells (18 in the Earth-like archetype at both
  extents measured), "so belts scale with plate size" (the constants' comment). Since BR-1 a region's plates are a
  window onto planet-sized plates, so that reasoning no longer holds: the band is 7 km a side at 800 km and 352 km at
  40 075 km.
- **Built after the belt.** In `cartalith_engine::generate_terrain` the belt is `build_orogeny_field`, then
  `compute_height`, the orogen relief (`apply_orogen_relief`) and its dissection (`orogen_dissect`, which passes
  `resist: 0.0`: "No rock resistance"); `compute_resistance` follows, and `build_geology` comes after volcanism. Nothing
  that shapes the belt can read the column.
- **What reads rock in the app.** Karst and the rock-dependent carve (`geology_karst`, `geology_carve`, on since Ruling
  IU item 1), the Sample panel and the rock layer. Stream power reads `resistance_field` (0.6 x crust + 0.4 x the
  margin-distance age; per plate before BR-1, per cell since, `resistance_from_crust`); the study found stream power's
  effect on the belt unmeasurable (section 6, "Not causes"). The rock-aware processes (`geology_processes`,
  `relief_model`) are off: they fail B1′ (STATUS, Geology).

### 10.4 Measured

Today's app worlds (`params::defaults`, Earth-like World Structure, BR-1 on, `7ae51c0b`), five seeds (12345, 31337,
4242, 810621, 71077345), at an 800 km region and the 40 075 km world; harness `tools/belt_lith_dump.rs`, measurement
`tools/belt_lith.py`. Under BR-1 an 800 km region holds two plates, and 2 of the 5 windows have a collision margin of
24 points or more (647 and 714 km); the others' margin is ocean-continent or an island arc. The same measurement before BR-1
(`lith_metrics_preBR1.json`, 16 plates in a region) gives the same picture.

**Rock across a collision belt** (share of land by distance from the collision margin's line, in stress-blur radii):

| Band | 800 km (2 margins) | 40 075 km (21 margins) |
|---|---|---|
| 0-1 radius (0-7 km; 0-352 km) | gneiss 57-65 %, andesite and tuff 19-29 %, oceanic basalt 11-14 %; **sedimentary 0 %** | gneiss 94-97 %; **sedimentary 0-1.2 %** |
| 1-3 radii (7-21 km; 352-1 057 km) | schist 78-79 %; sedimentary 1.9-2.6 % | schist 79-89 %; sedimentary 2.7-11.2 % |
| 3-6 radii (21-42 km; 1 057-2 113 km) | sedimentary 69-80 % (limestone 65-76 %), granite 19-31 % | sedimentary 49-88 % |

**Along strike**: the unit at half a radius from the margin changes 2.4-3.4 times per 100 km at 800 km (only at
volcanoes and oceanic patches on the margin) and 0-0.23 times per 100 km at 40 075 km; at two radii, 1.2-1.6 and
0-1.2. The resistance field varies along strike by a coefficient of variation of 0.32-0.49 at 800 km (BR-1's per-cell
crust; 0.007-0.08 before BR-1) and 0.004-0.13 at 40 075 km.

**Per plate**: 2-6 rock types of 1 % or more per plate; granite is 70-83 % of the land more than three radii from any
plate boundary at 800 km and 60-79 % at 40 075 km; the plates' rock mixes differ by a mean Jensen-Shannon distance of
0.09-0.43 (800 km) and 0.30-0.40 (40 075 km), all of it from geometry (section 10.3).

**Does rock reach the belt's shape?** The study's belt metrics (section 4) on three arms of the same worlds: `app`;
`geo0`, no column (so no karst and no rock carve either); `proc`, the rock-aware processes on.

| World | Arm | Coherence | Crests per 50 km | Ridge p90 km | Ends per 100 km | Width km | Slope m/km | RMS height change in the belt (30 km) / on land, m |
|---|---|---|---|---|---|---|---|---|
| 12345 | app | 0.587 | 1.38 | 324 | 1.86 | 132 | 85.9 | - |
| 12345 | geo0 | 0.598 | 1.36 | 324 | 1.86 | 125 | 85.7 | 167 / 67 |
| 12345 | proc | 0.596 | 1.36 | 314 | 2.09 | 132 | 85.9 | 31 / 17 |
| 810621 | app | 0.462 | 1.53 | 67 | 3.07 | 33 | 200.3 | - |
| 810621 | geo0 | 0.469 | 1.45 | 68 | 3.01 | 29 | 200.2 | 317 / 142 |
| 810621 | proc | 0.477 | 1.51 | 73 | 2.85 | 33 | 200.4 | 16 / 11 |
| real range (section 5.1) | | 0.10-0.44 | 3.0-5.8 | 39-61 | 6.9-11.1 | 92-218 | 8-52 | |

The column moves heights in the belt (karst and the carve reshape valleys: up to 317 m RMS), but the belt's form by at
most 0.015 in coherence, 0.08 crests per 50 km, 10 km of ridge p90, 0.22 ends per 100 km, 7.4 km of width and 0.24
m/km of slope: noise beside the gap to real belts. Before BR-1 (four seeds with margins) the same: at most 0.007,
0.01, 30 km (810621's ridge p90, 75 against 45 without the column), 0.58, 0.4 km and 5.4 m/km.

`sheet_rock_maps.png` draws the column for seed 12345 at both extents.

### 10.5 Proposal: the foreland column (LB)

**What a belt should read** (section 10.1), per segment of a collision margin:

| Attribute | Values | Read by |
|---|---|---|
| Cover thickness `H_c` (km) | thick (an old embayment: 8-12 km) or thin (a promontory: 2-5 km); under 2 km, a craton's thin cover | BR-2: belt width and how far the front reaches; under 2 km no fold belt (basement-cored arches) |
| Detachment | salt, shale, or none (thin cover) | BR-2: surface slope (salt about half of shale's), vergence (salt: both; shale: toward the foreland) |
| Dominant competent member `t_c` (km) and its facies | 0.19-0.44 km; carbonate where the latitude band allows (GF-1's `CARBONATE_LAT_DEG` rule), else sandstone; shale between | BR-3: fold wavelength 27 x `t_c` (5.1-11.9 km, inside bar B5); salt gives long whaleback periclines, shale shorter imbricate ridges; crests on the competent member |
| Basement | the plate's crust (granite), gneiss and schist only in the core zone | the rock column (LB-4) |

**How it varies, and where the randomness goes.** Not per plate. Each collision margin is cut, in planet kilometres,
into segments 200-600 km long (a judgement from Thomas 2006's eight promontories and embayments along one margin),
alternately thick and thin cover, with the phase and lengths drawn from the seed. A segment of thick or thin cover is
detached on salt with a probability `p_salt` (owner decision LD2), higher between latitudes 10 and 35 deg as a
stand-in for arid palaeolatitudes (disclosed, as GF-1's carbonate rule is), otherwise on shale. `t_c` is drawn per
segment. Every value is a function of planet km and the seed, so BR-1's windows at any width, the planet world and a
zoomed tile read the same column (zoom gains detail; nothing is re-rolled).

**Why this and not a random rock per plate.** A random rock type per plate would recolour the rock map and move no
belt, because no belt-shaping stage reads rock (section 10.3), and it puts the variety where Earth's is not organised:
real variety runs along a margin in segments with causes. The foreland column is a few seeded draws per margin, read
by two stages that are being rebuilt anyway (BR-2, BR-3). It is the "tad of randomisation", placed where it acts.

**Milestones** (all §7p: the reference has no counterpart; each behind its BR switch or its own hidden switch, on in
`params::defaults`, off in `WorldParams::defaults` and for a save without the key; JS goldens never move):

| Milestone | What | Slots into | Size |
|---|---|---|---|
| **LB-0** | this section: literature, measurement, bars | - | done |
| **LB-1** foreland column | per collision margin, the segments and their four attributes in planet km; data only (read by nothing yet, shown by the harness) | with or before BR-2, which needs it for its types (Ruling KC D2: the type emerges from the margin's tectonics; the detachment is one more input) | small |
| **LB-2** | BR-2's zones read detachment and cover: surface slope, front width and vergence per segment; thin cover gives basement-cored arches instead of a fold belt | inside BR-2 | inside BR-2's size |
| **LB-3** | BR-3's fold field reads `t_c` and the detachment: wavelength 27 x `t_c`, pericline style, crests on the competent member (the Valley-and-Ridge effect by construction, not by the rock-aware processes, which stay off) | inside BR-3 | inside BR-3's size |
| **LB-4** rock follows the belt | `build_geology`'s collision branch takes BR-2's zones in km instead of `W_CORE`/`W_OROGEN` in cells: gneiss and schist in the core, the foreland column's units in the fold belt (competent cap over shale, the contact following the folds), so karst and the carve read the right rock there | after BR-3 | small to medium: moves the rock layer, karst and carve on World Structure worlds with the switch on |

**Bars** (written before any build; read on finished worlds with `belt_lith.py` and the study's `measure.py`; the
study's B1-B13 still apply, with B1-B5 read on fold-belt segments only, since a thick-skinned segment has few folds):

| Bar | Source | Today (measured) | Bar |
|---|---|---|---|
| LB-B1 segments along strike | Thomas 2006 (eight segments along the Appalachian-Ouachita margin); Zagros: Lorestan, Dezful, Fars along about 1 800 km | the band never changes but at volcanoes | segments 200-600 km; 1-3 changes of cover class or detachment per 1 000 km of collision margin, on 4 of 5 seeds at the planet extent |
| LB-B2 slope by detachment | Zagros 1 deg over salt, 2 deg without (McQuarrie 2004) | no detachment exists | median belt slope of salt segments 0.35-0.65 of shale segments' (judgement band around 0.5), all within B7 |
| LB-B3 width by cover | Thomas 2006: wider where the cover is thicker | - | median belt width of thick-cover segments at least 1.3 x thin-cover segments' (judgement) |
| LB-B4 wavelength | Currie et al. 1962: 27 x the dominant member | - | crest spacing over `t_c` within 20-35 per segment (27 +- a quarter, judgement), and inside B5 |
| LB-B5 rock agrees with the belt | fold-and-thrust belts are folded cover | sedimentary 0 % within one radius, 2-11 % within three; gneiss and schist 57-97 % | in BR-2's fold-belt zone, at least 80 % of land exposes limestone, sandstone or shale and at most 10 % gneiss or schist; in the core zone, gneiss and schist at least 50 % |
| LB-B6 window consistency | BR-1's window | - | the column's attributes bit-identical at matched planet km in an 800 km window, a 3 200 km window and the planet world |
| LB-B7 no regression | study B13; GF's own bars | - | B13; Classic worlds byte-identical; karst's B5 and B8 and the carve's B8 (`GEOLOGY_FIRST_SCOPE.md` §5.2) still pass after LB-4 |

Risks: the segments need a margin long enough to hold one (at 800 km a window sees one segment or two, which is
right); `p_salt` has no global statistic behind it (LD2); LB-4 changes what karst and the carve read, so their bars are
re-run, not assumed.

### 10.6 Owner decisions owed

Searched `LARGE_ITEM_RULINGS.md` for each (salt, evaporite, terrane, impact, detachment, lithology per plate): none is
ruled. `GEOLOGY_FIRST_SCOPE.md` §9 Q1 (11 rock types, Ruling BJ) and Q10 (impact breccia: no) bear on LD3 and LD4.

- **LD1. Mechanism.** (a) A random rock mix per plate (the owner's "tad of randomisation"): small; recolours the rock
  map; moves no belt. (b) **The foreland column per margin segment (recommended)**: seeded variety along each margin,
  read by BR-2 and BR-3. (c) Neither: belts stay rock-blind and BR-2's tectonic types carry all the variety. Default if
  unanswered: (b).
- **LD2. How much salt.** The share of collision-margin length detached on salt. No global statistic was found;
  recommended 0.3 (a judgement), weighted toward latitudes 10-35 deg. Later, perhaps a World Structure control.
- **LD3. Evaporite as a twelfth rock type.** Recommended: not now. The detachment is a hidden attribute of the
  foreland column; salt reaches the surface only in diapirs and salt glaciers (Fars), a later item with the rock
  layer's palette.
- **LD4. Impacts.** Recommended: keep them out of the belt work (section 10.2's verdict).
- **LD5. The rock column's belt widths in km from BR-2's zones (LB-4).** Recommended: yes, under the BR switch; it
  moves the rock layer, karst and the carve on World Structure worlds.
- **LD6. Salients and recesses.** Thomas 2006 shows the belt line itself bowing around the old margin's embayments.
  Recommended: later; LB varies width and style first, and the planform is BR-1's.

### 10.7 Reproduce

The evidence README gives the commands: copy `tools/belt_lith_dump.rs` into `cartalith-godot/tests/` and run it with
`BLD_OUT`, `BLD_WORLDS` and `BLD_ARMS`; then `MBS_FIELDS=<dumps> python -I tools/belt_lith.py <out>` and
`tools/rock_maps.py`.

## 11. Causal pipeline (Ruling KK, owner, 2026-12-14)

The owner judged the belts as effects stacked on top of each other, not layers that each follow from the one below.
A read-only audit confirmed it at the symbols; its findings are Ruling KK's text (`LARGE_ITEM_RULINGS.md`). This
section is the design that ruling asks for. It replaces BR-4's and BR-5's designs in section 7.1 and comes before
BR-6. **It is a design: it changes no code, no default and no golden.** How far it is built is
`cartalith-native/docs/STATUS.md`'s.

Opened for this section on 2026-12-14 at `bd105015`: `cartalith_terrain::belt` (`margins`, `section`, `profile`,
`fold_relief`, `build_belt`, `belts_on`, `keep_coast`), `foreland` (`column_at`, `factors_at`), `planet_window`
(`window_plates`, `window_crust`), `orogen` (`belt_weight`, `apply_orogen_relief`, `breach_belt_pits`), `hypsometry`
(`remap_land_heights`), `geology` (`GeologyColumn`, `build_geology`); `cartalith_engine` (`peak_law`,
`tectonic_substrate`, `orogen_dissect`, `generate_terrain_inner`, `RockContext`); `cartalith_erosion`
(`stream_power_kernel_rock`, `stream_power_core`). Also the parked BR-4 branch's note, `C:/cw/br4/RESUME.md`.

**Nothing in this section was measured for it.** Every number is quoted with its source: a section of this study, an
evidence folder, a doc comment, or a paper. A paper marked *recalled* was not opened in this pass; the builder opens
it before pinning a constant on it.

### 11.0 In short

- One hidden switch, **`tect.belt_causal`** (DECISIONS.md section 7p). Off, every world is today's bit for bit.
- Eight stages in Ruling KK's order. Each reads only what earlier stages wrote. No later stage raises what an earlier
  stage cut.
- Three facts from the parked BR-4 run shape the design (`RESUME.md` sections 4 and 7):
  1. The closed basins inside belts come from BR-3's fold field. With the relief stage off, closed basins over
     25 km^2 in the belt go from 24 to 308 and lakes from 354 to 2 248 (3 200 km, seed 12345). Doubly plunging
     periclines close their own synclines.
  2. `apply_orogen_relief`'s gully term re-raised ridges across cut gaps.
  3. A notch cut over finished relief does not capture a river: 0-15 % of gaps carried one (v1), 1 of 16 (v4), even
     when the cut moved the rest of the world by only 16 m RMS.
- So the trunk rivers are routed first, on the smooth envelope, as courses with pinned floors, and the ground the
  folds grow on is that surface. Folds are discrete whalebacks, staggered so that the strips between trunks drain
  along strike through the synclines. Synclines are flat and open.
- **Revised 2026-12-15 after CB-5's prototype** (no-go as the first draft of stage 4 stated it; its evidence
  README, `cartalith-native/docs/evidence/causal-belts-cb5-proto-2026-12-15/README.md`, section 6). Stage 4 and
  stage 5 below are the revised design, and **it is untested**: the prototype run it asks for is section 11.8's
  "next prototype run", and no Rust starts before that run passes. What changed: trunks are pinned floors in km
  vectors, not carved valleys; the 2 m/km tilt is gone; the strips drain along strike by staggered whalebacks;
  CB-R3 is read at CB-6 on the stage-5 surface; CB-5 is judged on delivery and own-course share; no trunk under
  two cells.
- **Run twice since, both no-go (2026-12-15).** The second of them drained stage 3 first (Ruling KQ (a)) and is the
  one to read: `cartalith-native/docs/evidence/causal-belts-cb5-stage3-2026-12-15/README.md`. Stage 3 can be drained by
  filling the belt's own basins; the trunks still collect 0.16-0.44 of their ground (CB-R3b) because the folds decide
  where the water goes. The next step is a question for the owner, section 11.9's O8.
- **A fourth run tried O8's order in Python (2026-12-15): folds first, then the rivers that form.** It meets CB-5's bars,
  and pinning the trunks adds almost nothing to the pattern the folds already make: `cartalith-native/docs/evidence/causal-belts-cb5-o8-2026-12-15/README.md`.
  **Adopted the same day by Ruling KS: folds first, no separate trunk stage.**
- **A fifth run worked on the fold shapes (2026-12-15) and did not settle them** (section 11.8 item 8; the design so far, section 11.10). The
  washboard is fixed; flanks without folds still drain as combs, and the folds still run in step.
- Rock is the bed stack cut by the surface, not paint laid on from the fold's sign.
- Every belt quantity is in kilometres or metres. Section 11.2 lists the seven that are not, and what each becomes.
- Milestones CB-0 to CB-9 (section 11.7). The switch stays off in the app until CB-9, so no saved world is made on
  a half-built pipeline.

### 11.1 Stage order, and what each stage reads and writes

`S0` is the belt-free field: `tectonic_substrate`'s height with the collision and ocean-continent stamps left out.
It exists today as `keep_coast`'s `raw0`. `L` is `S0` after levelling. `E` is the envelope in metres above `L`.

| # | Stage | Symbol (new unless noted) | Reads | Writes | Must never |
|---|---|---|---|---|---|
| 1 | Plates and margins | existing `window_plates`, `compute_stress_typed`, `belt::margins`; new `belt::margin_lines` | planet plates, crust, seed | per margin: a line in planet km with arc length `s`, a strike smoothed along it, the upper plate, convergence across it (cm/yr), obliquity, the plate pair's converging length on the planet `L_s`, and typed ends (junction, coast, margin end) | read the window's size or grid |
| 2 | Bed stack | `foreland::beds_at`, beside `column_at` | planet km, seed | 3-5 beds top down, each with rock, thickness and erodibility; the detachment; the basement | read a grid, a margin or a height; move any value `column_at` draws today |
| 3 | Envelope, with the levelling | `belt::envelope`; existing `remap_land_heights`, called earlier | margin lines, `factors_at`, `S0`, the sea level solved on `S0` | `L`; `E`; zone; per cell its margin, signed distance, arc length and strike. `S3 = L + E` | read a fold or a river; pass belt land through the levelling; move the coast |
| 4 | Trunk rivers | `belt::trunks` | `S3`, zones, margin lines, seed | each trunk as a smoothed line in planet km with a bounded-depth floor pin along it, an outlet and a catchment; a corridor weight per cell. `S4` = `S3` with the floors pinned: no valley sides, no tributaries, no tilt | read a fold; carve a valley shape; cut anything after stage 5 |
| 5 | Structure | `belt::structure_at`, a function of planet km | `E`, strike, the beds, the corridor weight | `fold_m` (whalebacks, never negative), `fill_m` (the weak fill in synclines), `unroof_m` (beds stripped toward the core). `S5 = S4 + fold_m` | be non-zero where `E` is zero; take strike from a distance contour; raise a trunk floor |
| 6 | Geology | `geology::intersect_beds`, called by `build_geology` | the beds, `fold_m`, `fill_m`, `unroof_m`, the surface | `GeologyColumn::rock_top`, `rock_sub`, `contact` | read the fold's sign; add a field to the save |
| 7 | Dissection | engine `belt_dissect`, over `stream_power_core` with rock, pins and refresh together | `S5`, the column, the trunks, `E` | `S7`; the column re-cut at each routing refresh | raise a trunk floor; move the sea or land where `E` is zero; use a mask scaled by a percentile |
| 8 | Volcanoes, ice, carving | existing stages | `S7` | as today, plus the volcanic overlay as a second pass over the column | level land heights again |

**Amended by Ruling KS (2026-12-15): stage 4 (trunk rivers) is dropped.** Stage 3 gains the sediment fill (its item 4 below),
stage 5 builds the folds on `S3` with sediment-floored synclines, and stage 7's erosion carves the rivers that form.
Where the table or a later note names a trunk, a corridor weight or `S4`, read it as the design before that ruling.

The table has the shape Ruling KL (2026-12-14) asks of the refactor's inventory for the whole pipeline: per stage,
what it reads, what it writes, and whether it follows from the layer below. This is the belts' part of it. Notes on
each stage follow.

**Stage 2, the bed stack.** `ForelandColumn` has cover thickness, detachment and one competent member, but no
sequence. `beds_at` adds it, per foreland patch, from new hash draws, so no existing attribute moves:

| Cover | Beds, top down | Below |
|---|---|---|
| 2 km to under 8 km (thin) | weak; competent (`competent_km`, limestone or sandstone by `carbonate`); weak | detachment (salt or shale), basement |
| 8-12 km (thick) | weak; competent; weak; a second competent member; weak | detachment, basement |
| under 2 km (a craton) | no stack: basement arches, as BR-2 | basement |

That is Ruling KK's "weak, competent, weak, detachment, basement". A bed's erodibility is its rock's `kappa` in
`geology::ROCK_PROPS`; no new rock type is added (Ruling KE LD3: salt stays hidden). The mechanical model is the
Zagros column's classic division into a basement, a lower mobile group (the Hormuz salt), a competent group, an
upper mobile group and an incompetent group (O'Brien 1957, *recalled*). Thickness shares of the weak beds are
labelled judgements for CB-1 to set and cite.

**Stage 3, the envelope and the levelling.** Today the belt enters `compute_height` in orogeny units, is
normalised with the map, lifted by 400 m, and then re-levelled per map by `remap_land_heights`. Under the switch:

1. The sea level is solved once, on `S0`.
2. `remap_land_heights` runs on `S0`'s land with today's arguments (Rulings IH, II, IL, KI) and no belt
   protection. This is `L`. A map with no belt is therefore the map it is today.
3. The envelope is added in metres: `S3 = L + E`. Nothing levels it afterwards. The old call site in
   `generate_terrain_inner` is skipped by control flow.
4. **Proposed, tested in Python only (2026-12-15; Ruling KQ (a)): the belt's own basins are filled with sediment.** Each
   closed basin with at least half its area in the belt zones is raised to a surface that falls to its outlet at the
   grades of real foreland rivers (1.5 m/km on the fan beside the front, 0.2 m/km along the axis). The belts' closed
   basins go from 12-93 to 0-4 on the regional worlds and from 61 to 11 on the planet, and ground outside the belt
   zones moves 1.2 m rms at most. Not every basin that touches a belt: on the planet one of them is a continent's
   interior. **The basins come from `L`'s relief, not from the moat**: `E` alone holds at most one on a region. It is not
   built: it was to come with CB-5, which stayed no-go.

`E` at a cell is the section's profile times the along-strike factor `c(s)`:

- **Summit.** Each margin gets its own summit from the existing law's body: `PEAK_BASE_M + PEAK_RANGE_M x
  sat(convergence) x (1 - e^(-L_s / size))`, with the margin's own convergence and its own length `L_s` in place of
  the map's energy and the map's width.
- **Crest.** The envelope's crest is the range's mean crest, not its summits: about 0.6 of the summit, the ratio
  quoted for Earth's 5 km-smoothed belts in the BR-2 evidence README (section 4, option 4). CB-2 re-measures it on
  the study's six DEM windows before pinning it. Summits come from stage 7's relief.
- **Wedge.** The critical-taper slopes stay (17.5 m/km over salt, 34.9 over shale; McQuarrie 2004). The wedge falls
  to the lowland `L`, not to the sea. Its length is `crest / slope`, bounded by 300 km for the whole section
  (plateau apart) and by a third of `L_s`. Where a bound binds, the crest is lowered to `slope x length`. A weak
  base cannot hold a high wedge at a real width: the Fars arc is 250-300 km wide (section 1.2) with 2 329 m of
  relief (section 5.1).
- **Along strike.** `c(s)` is a taper times a culmination term. The taper is section 11.4's. The culmination term
  lowers the crest between high stretches, in arc length. Starting values are a depth of 0.35 over 300 km, a
  labelled judgement; CB-2 replaces them with the along-strike variation of the crest line measured on the six DEM
  windows.
- **Coast.** `keep_coast`'s rule stays: a cell under the sea in `S0` keeps its height unless the crest itself
  stands above the sea there.

**Stage 4, trunk rivers (revised 2026-12-15).** D8 routing on a smooth wedge gives parallel flow lines down the
dip and no trunks, so the outlets are placed by rule and the courses routed to them. What a real fold belt does
with its water is the model for what stages 4 and 5 together must draw:

- **Real belts drain as a trellis.** Long streams run along strike in the synclines, collect from both flanks, and
  leave the belt through a few water gaps that cross the structure at right angles. In Valley and Ridge the main
  stream runs parallel to the valleys and ridges with short tributaries at near right angles (Radford University,
  *Geology of Virginia*, Weathering and Landforms; USGS Ground Water Atlas HA-730-L, ch. L: trellis drainage), and
  the Susquehanna, Lehigh, Delaware and part of the Potomac cut straight across the ridges as superimposed
  streams, the Susquehanna crossing six major ridges in 50 miles above Harrisburg (the Atlas, via a search
  summary; section 1.2). In the Zagros the river network is read as a trellis, with main valleys in the synclines
  and rivers that sometimes cut through anticlines; rivers of Fars mostly run parallel to the folds, the Mand and
  the Kul being the main exceptions (a Zagros river-network paper among the search results, probably Collignon et al.
  2016, `hal-insu-01358818` by its file name; the summary did not tie the sentence to one file and the file would
  not open here). Wind gaps through fold crests, 35 water gaps and 34 wind gaps counted in
  the internally draining part of Fars, are read as an older through-going system abandoned as folds grew (a
  *Geological Magazine* paper on ancestral drainage patterns of Fars, by title and a search summary; its authors
  and year not read). **Every figure in this paragraph is from a search summary: none of the six full texts
  opened (an access wall or a 403), so they are marked recalled and the builder opens them before pinning a
  constant on them.**
- **So the trunks are the few water gaps, and what drains the strips between them is the syncline.** The
  prototype's river overlay showed the failure the other way round: with nothing closing a syncline down-dip, the
  strips between trunks ran straight down the dip in parallel streams and left the belt between outlets
  (prototype section 6). In a real belt that water runs along strike to the next gap. That is stage 5's job
  (staggered whalebacks, below). Stage 4's is to place the gaps and pin their floors.
- **Outlets** stand along the mountain front every `W_fd / 2.1`, where `W_fd` is the front-to-divide distance of the
  section there (Hovius 1996, section 1.2). Positions are seeded in arc length, so every window places them at the
  same planet kilometre. The ratio of 2.1 is the main rivers' (section 1.2); the real belts' big rivers across the
  belt line are 0.15-0.74 per 100 km (section 5.1), so the transverse trunks are few.
- Each outlet owns the catchment between its neighbours, from the front to the divide. One in three starts beyond
  the divide, in the hinterland (antecedent; section 7.1's BR-4, a labelled judgement).
- **The course is a smoothed line in planet km, not a grid path.** A least-cost descent on `S3` plus a low wander
  term (the prototype's: a 25 km wavelength noise) gives the guide; the stored course is that guide smoothed and
  given curvature noise in km. Rasterising it is the sampling rule's (section 11.2), so a finer tile draws the same
  line. The prototype's 8-connected paths ran straight for more than 20 km (longest 52-67 km) with right-angle jogs on 19 to 25 trunks of
  every 3 200 km world, which smoothing ends (bar CB-R5, measured on the polyline).
- **CB-5 pins a floor, at a bounded depth only.** Along the course the floor is a concave long profile (slope
  proportional to `(x + 2 km)^(-1.67 x 0.45)` from the head: Hack's exponent and a concavity of 0.45; concavity is
  0.4-0.6 in the literature, Whipple and Tucker 1999, *recalled*), held under the envelope and never rising
  toward the outlet. **Its depth below `S3` is capped**, at first at half the local fold amplitude (a labelled
  judgement; the re-run sets it, section 11.8). The prototype's uncapped graded floor was 1.4-1.9 km below the
  ground at mid-course and with fixed 250 m/km sides drew a straight planar V-gorge. **No valley sides and no
  tributaries are carved at stage 4.** The valley's shape, width and side streams come from CB-8's dissection
  working on pins, as stage 7 says.
- **No tilt.** The parked branch's 2 m/km tilt toward the trunk is dropped. It cannot turn water off a wedge that
  dips 17-35 m/km: over `W_fd` a stream drifts along strike by `W_fd x tilt / dip`, `W_fd/9` to `W_fd/17`, where
  reaching a trunk takes up to half a spacing, `W_fd/4.2` (arithmetic, prototype section 6). A 10 m/km tilt
  gained 0 to 0.04 on the prototype's capture, and no single structural fix tried gained more than 0.10-0.14.
- **Trunks are kept as vectors in planet km** (the line, its floor profile, its outlet). The harness keeps the
  stage-4 floor for bar CB-C3.
- **No trunk narrower than about two cells** (section 11.2): none at the planet.

The gap is then the local base level and not a notch (`RESUME.md` section 5, step 2). The parked branch's `front_km`,
its head picking and its least-climb search are reusable; `cut_gaps` is not.

**Stage 5, structure.** Folds of the beds, as discrete objects. **Amended by run 5 (2026-12-15, section 11.8 item 8):**
section 11.10 holds the newer fold design and replaces the bullets below on strike, whalebacks, relay gaps and trunks
where the two differ. It is not settled, so neither text is a specification yet.

- **Wavelength** is 27 times the competent member (Currie et al. 1962), 1.15 times wider over salt, as BR-3.
- **Strike** comes from the margin's smoothed direction, not from the distance field. The across-strike coordinate
  is the offset from the nearest margin point projected on the smoothed normal. Past a bend or a margin's end the
  trains run on straight; they cannot close into rings. The smoothing length starts at 150 km, about three long
  whalebacks, a labelled judgement.
- **Whalebacks.** Each train holds a seeded row of whalebacks: lengths lognormal with a median of 25 km and a 90th
  percentile near 50 km (bar B3: 39-61 km; Ramsey et al. 2008: segments of 20-40 km), with relay gaps between them
  and an offset between neighbouring trains. Each is an anticline that plunges to nothing at both noses. Under
  oblique convergence the axes turn as in BR-3.
- **Flat synclines.** Between whalebacks the surface is `S4` itself. It is flat across strike. The fold field is
  never negative, so a syncline cannot be dug below its outlet.
- **Synclines drain along strike, through staggered whalebacks (revised 2026-12-15).** A syncline's water must
  reach a trunk along the syncline, not leave over the next train's relay gap and run down the dip. So the relay
  gaps are staggered, not random: a gap in train `k` is covered in the next train down the dip by a whaleback
  that spans the gap and a nose's length beyond it on each side (a labelled judgement), and the gaps of
  neighbouring trains differ in along-strike phase by at least half a median whaleback, so no chain of gaps lines
  up across more than two trains. A relay gap then drains into the next syncline, and the water walks the
  zigzag of synclines along strike to a trunk's corridor. This is the Valley and Ridge's zigzag of plunging folds
  (section 1.2) read as a drainage rule, and the reverse of BR-3's periclines, which closed their own synclines
  (section 11.0). **There is no tilt to do it.** What gives a syncline floor its fall along strike is `S3`'s own:
  the culmination term lowers the crest between high stretches (section 11.1, stage 3, 0.35 over 300 km), and
  every whaleback plunges at its noses. Whether that is a steady fall to the trunk is the re-run's measure, not an
  assumption (section 11.8). One honest caveat: real synclines are not all open. Fars holds internally draining
  basins, and a numerical Zagros study found transverse drainage only under low uplift rates and low incision
  ratios (both from the search summaries above). CB-R4's "no closed basin" is a choice for a map that must route
  to the sea, not a measurement of the Zagros.
- **Amplitude** is the smaller of `FOLD_RELIEF_PER_KM` times the wavelength and `FOLD_HEIGHT_SHARE` times `E`. It
  is a product with `E`, so it decays toward the foreland and is exactly zero on lowland. It is also multiplied by
  one minus the corridor weight, so a whaleback that would cross a trunk plunges into the valley from both sides.
  That is a water gap by cause: the river is older than the fold (Oberlander 1965 on the Zagros streams,
  *recalled*; Ramsey et al. 2008 on drainage diverted round growing fold noses).
- **Fill.** Beds laid down while a fold grows thin onto its crest and thicken into its syncline (growth strata;
  Suppe et al. 1992, *recalled*). `fill_m` is that weak fill: zero on a crest, thickest on the floor. It is why the
  synclines are flat, and it is what stage 6 reads.
- **Unroofing.** `unroof_m` is zero across the fold belt and grows through the internal zone to the whole cover at
  the core's edge, so deeper beds, then basement, reach the surface toward the core.

`structure_at` reads no cell index. Section 11.2 says how a raster samples it.

**Stage 6, geology.** `intersect_beds` walks the stack down from the folded top by `unroof_m` plus whatever has
been eroded since stage 5, and writes the bed at the surface as `rock_top`, the next bed as `rock_sub` and their
interface as `contact`. On a syncline floor that is weak fill over the competent member; on a crest the member
over the weak bed below; in the core gneiss and schist, as LB-4. `GeologyColumn` and the save keep their format.
The stack is not saved: it is a function of planet km and the seed. The volcanic overlay moves to a second pass
after stage 8's volcanoes.

**Stage 7, dissection.** `orogen_dissect` passes `resist: 0.0` today. Under the switch:

- the kernel reads the column (`kappa` to the power of the contrast, as `RockContext` does);
- trunk floors, the sea and land where `E` is under a threshold in metres are pinned;
- the column is cut again at each routing refresh, so a valley that cuts through one bed meets the next;
- the 400 m lift is gone (the envelope sets heights);
- the gully term runs only in a collision's crystalline core, on a lattice in planet km. Whether it stays there or
  goes entirely is decided on CB-8's sheets (Ruling KK: "only in the crystalline core, or removed").
- `breach_belt_pits` takes its mask from `E`, so it reaches the fold belt. Today's mask misses the 24 basins that
  remain (`RESUME.md` 7.3).

**Stage 8, and the tile path.** Volcanoes, the soft ceiling, climate, the carve, ice and the coast run as today on
`S7`. They may lower a trunk; only deposition and volcanic construction may raise ground, each inside its own
mask. The tile path reads the same functions: `envelope`'s section, `structure_at` and the trunk vectors are all
functions of planet km, so a finer tile evaluates the same whalebacks and the same valleys. Dissection is not a
function of position; fine relief on tiles is BR-6's.

### 11.2 Every quantity in kilometres

**The seven map-sized quantities of Ruling KK:**

| # | Today, at its symbol | Becomes |
|---|---|---|
| 1 | `peak_law`'s width factor, `1 - e^(-map width / size)` | the same factor on the margin's own length `L_s`: the plate pair's converging boundary on the planet grid (`planet_window::PLANET_GW`), the same in every window. `PEAK_SIZE_KM`'s own comment gives the reason ("a range needs a belt ... to hold its relief"). The world's unit anchor `peak_m` is taken at the planet's width, so one seed has one anchor |
| 2 | the crest normalised to the map's strongest margin (`margins`: `peak x amp / amp_max`) | each margin's own convergence through the law, times the crest share. No margin reads another |
| 3 | the per-map remap (`remap_land_heights` fitted after the belts) | fitted on the belt-free land before the envelope (stage 3). Belt heights never pass through it. The lowland fit stays per map, as Ruling IH set it |
| 4 | `FOLD_MIN_CELLS` and `BOX_MIN_CELLS` | a sampling rule, not a belt quantity. The fold function has no cell term. The raster takes each cell's value through a two-cell tent filter, whose response at wavelength `lambda` is `sinc^2(cell / lambda)`: 0.81 at four cells, 0.41 at two, 0 at one. A finer tile gets more of the same fold |
| 5 | the gully lattice clamp (`MIN_LATTICE_CELLS`, and `f0` rounded to the map's width) | the lattice in planet km, a whole number of cells round the planet. Octaves under the footprint fade by the same filter response; the wavelength never changes with the grid |
| 6 | cell-sized stamps on shut-gate maps (`build_orogeny_field` at `tect.blur_r` cells) | the front tier of the same km section (section 11.3) |
| 7 | `belt_weight`'s 99.5th-percentile normalisation | a weight from `E` in metres through fixed thresholds. It masks the dissection and the breach |

Left in grid cells and named, not fixed here: island arcs, rifts and transforms still use the stamps; GF-1's cover
outside belts (`W_LOW_BLUR`, `FACIES_CYCLES`; Ruling KJ puts its 30 degree line after the refactor); and the crust
a window draws is the window's own (`window_crust`), so which stretch of a margin is a collision is not yet a
function of the planet alone.

**Trunks follow the same sampling rule** (owner, 2026-12-15, from CB-5's prototype). A trunk is cut only where its
corridor (floor and its corridor weight's reach) is at least about two cells wide at the raster being drawn; under
that it has no weight. At the planet (19.6 km cells, section 11.4) there are none: the prototype's 724 planet
trunks each notched a one-to-two-cell ridge as a one-cell saw-tooth and made 412 new one-cell pits (383 km^2 a
cell) against 33 without. Whether any trunk survives the rule at 3 200 km under the bounded floor depth is read in
the re-run (section 11.8), because a shallow floor is also a narrow one. A finer tile that is wide enough evaluates
the same vector.

**Size targets, each from a real belt:**

| Quantity | Target | Source |
|---|---|---|
| Belt width at half relief | 92-218 km | section 5.1, six DEM windows |
| Whole section, toe to back foot, plateau apart | 150-300 km | section 1.2: Fars 250-300 km, Lurestan 120-130 km, Himalaya 250-300 km, Alps 150-250 km. Ruling KK's audit read 219-982 km today |
| Belt slope | 8-52 m/km; wedge taper 1 degree over salt, 2 without | section 5.1; McQuarrie 2004 |
| Front-to-divide distance over outlet spacing | 1.91-2.23, median about 2.1 | Hovius 1996 |
| Big rivers across the belt line | 0.15-0.74 per 100 km | section 5.1 |
| Valley spacing at x16 | 1.2-2.6 km | section 2.2, z11 crops (BR-6) |
| Crest mean against summits | about 0.6 | BR-2 evidence README section 4; re-measured in CB-2 |
| Fold wavelength | 27 times the competent member; crest spacing 5.5-10.2 km; Fars 15.8 +- 5.3 km | Currie et al. 1962; section 5.1; Mouthereau et al. 2007 |
| Ridge bodies | median 10-20 km, 90th percentile 39-61 km, 6.9-11.1 ends per 100 km | section 5.1 |
| Land median of a 3 200 km window centred on a belt | 224-1 006 m | KF evidence README section 4, `kf_real_medians.py` |
| Plunge at a belt's end | over about one belt width | section 2.2; section 7.1, BR-1 (b). A labelled judgement on the length |

### 11.3 Small maps: reduced belts, and what Ruling KF's gate becomes

Today a window under 3 200 km that fails `belts_on` falls back to the cell-sized stamps: at 800 km, 14 of 15
measured windows (KF evidence, section 2). Under the switch no framed map draws a collision or ocean-continent
stamp. The gate stops choosing between two models and chooses how much of one section is drawn:

| Tier | When (Ruling KF's thresholds, unchanged) | What is drawn |
|---|---|---|
| Full | the planet; windows of 3 200 km and wider; a narrower window that shows at least 400 km of collision margin and whose belt is at most a third of its width | the whole section |
| Front | every other framed window | the same section with its summit held at `PEAK_BASE_M` (2 000 m, the law's own value for a belt with no convergence left), the narrowest core, no plateau |

The front tier is a fold belt with its front and a low crest: foreland basin, whalebacks, a crest near 1.2 km mean.
The critical taper ties width to height, so a lower crest gives a narrower wedge with no width rule. By arithmetic
from `belt`'s constants that is 25-90 km of wedge in front of a 40 km core and 25-70 km behind it, some 90-200 km
in all, inside KF's third of an 800 km window (267 km). Real belts of this
class: the Jura (about 65 km wide, section 1.2) and the Valley and Ridge (558 m of relief, section 5.1). Every
quantity inside a tier is in km. Only the choice of tier reads the window, and that choice is the owner's rule
("new belts only where the map shows a wide enough stretch of collision margin").

`belts_on` becomes `belt_tier`, still a pure function of the map's geometry. Its cost is stated plainly: the same
planet kilometre can draw a full belt in a 3 200 km window and a front belt in an 800 km one. The cause-only
alternative is to drop the window rule and let section 11.2's bounds alone size each belt. Then one margin draws
one belt in every window, and an 800 km window that sits on a major collision is mostly high ground, as a real
window in Tibet is. That is decision O1 (section 11.9). Ruling KF promised the 800 km question again with sheets;
CB-4 makes them for both.

**Island arcs at the front tier (CB-4b, Ruling KR, built 2026-12-19, behind `tect.belt_causal`).** CB-4's front belt lost
the island chains that the f1 build showed at 800 km seed 2. Two causes, found by dumping the stages: (a) the arc crest
is 1.1 km (`SUMMIT_CREST_SHARE` times the front's 2 000 m summit) but the sea floor under the core, which `join_envelope`
read as `under + E`, stands 2-6 km below the coast in the field's metres (the sea heights are scaled as land, so the
abyssal floor is exaggerated); 9-22 % of core cells emerged; (b) where the boundary turns from ocean-continent to
ocean-ocean (`btype::ARC_OO`, the true island arc, e.g. the Aleutians) `margins()` drew nothing, the crest plunged to
zero over a section width and `ground_under` wiped the old stamp. The fix, front tier only: draw `ARC_OO` margins as arcs
(and drop their old stamps in `S0`, so the old ridge and the new arc are not both drawn: a realism choice, Ruling KR
(c), backed by a render in the evidence README section 9.5); carry per cell an `Arcs` field (an edifice measured from a shelf `ARC_SHELF_M` = 650 m under the coast, not from the
abyssal floor; the fold-free `E`, so no washboard rides the islands); multiply it by an island noise (`arc_isle_noise`,
wavelength `ARC_ISLE_KM` = 30 km after the follow-up, 45 km in the first build) gated to the arc's crest (a Gaussian of `ARC_EDGE_KM` over the core mask), so islands
stand where the noise is high and straits stay where it is low, and no forearc rises; and leave the cells the arc raised
out of the sea-level pool (`belt::arc_islands`), so the plains' coast is the one the map would have without them. The
cost is stated in the evidence README: the islands are land in addition to the archetype's share, and the first build's finding
that counting them in the sea-level solve raised the sea level 100 m and took B13b to -32..-45 % is why they are left out of it.
**Follow-up, 2026-12-19 (Ruling KR (c)):** the first build's islands were up to twice the Aleutians' land per km of arc (16.8
and 14.3 km^2 per km on 800 km seed 4 and 1 600 km 31337 against about 10; B13a +0.0104 and +0.0058). A finer along-arc island
noise (30 km), narrower crest gating, a slightly lower cone and a deeper shelf bring the harness worlds to 4-9 km^2 per km, B13a
within 0.005 on all of them (largest +0.0040) and B13b within the bar wherever it was (seed 1's -15.7 % is CB-4's own); a value
noise of 20 km moves the crest gate's edge so shores are ragged and islands unequal (seed 4's two straight bars of 130 and
155 km are now five islands, the largest 1 756 km^2; seed 2 a chain of four or five). Full tier, planet, collision margins:
unchanged, bit-identical; 800 km held-out seeds 5-10 are in the README (seed 8's B13a of -0.0095 is CB-4's own: -0.0107 with
no islands). The wall fix raised the front tier's whole-land median by 25-117 m on 800 km seeds 1-4 (seed 3 514 to 589 m). Open:
the arc-centred x4 and x16 renderer frames; a few single-peak round islets on the smallest islands.

**Second follow-up, 2026-12-20 (the independent verifier's findings on `0f5bb3fb`; evidence README section 10).** The previous paragraph's
"five islands" and "a chain of four or five" are superseded. Seed 4's west islet was a straight-sided quadrilateral because an island's
*ends* came from the 30 km island noise crossing its narrow band (a value noise's isoline runs along its lattice on a strip about one
lattice wide); the sides had been roughened, the ends not. The island noise is now read at a position warped by up to 25 km and moved
by 0.10 in value (`ARC_WARP_KM`, `ARC_ISLE_JITTER`, both from the edge noise's two octaves), the along-arc wavelength is 24 km
(volcano centres about 50 km apart) and the band (0.56, 0.76): islands are ragged teardrops and hooks in chains (islands of 8 km^2 or
more per 100 km of arc, mean 2.6 to 3.8 over 13 worlds; land per km of arc 3.7-8.9; seed 2 loses its SW chain). B13a is within 0.005 on the
app's own 1 024 x 656 world (seed 2 +0.0064 to +0.0031) and on every harness and held-out world but 800 km seed 8 (-0.0075, its baseline's
bin, not the arcs'); B13b as before (the app world's -15.0 % and -23.0 % on seeds 2 and 7 are CB-4's, plus up to about 20 points from the earlier arc commits on some seeds, per the 2026-12-20 verifier: app-flag seed 8 -5.1 % to +15.5 %, seed 1 +15.6 % to +20.3 % against the pre-arc CB-4 tree). 3 200 km, the planet and
the switch-off digests unchanged. Three tests that could not fail were fixed: the late breach now reads the enclosed sea itself (4 079
deep cells, 530 without the rule), the stamp call is read through `BeltEnvelope::arc_stamps`, and the crest test uses a strip of one cell
over 40 seeds (a 20 km strip can sprout under the edge noise, by design).

### 11.4 Belt ends, coasts and the planet envelope

**Ends.** A margin's crest falls to zero over a plunge length at each of its ends: a junction, the margin's own
end, and the point where its upper plate's crust turns oceanic. The plunge length is the section's own width
there. Width follows the crest through the taper, so the belt narrows as it plunges. It does not stop at a T
(section 2.2). The fold amplitude follows `E`, so the last whalebacks plunge out with it.

**Coasts.** Where a margin runs out to sea along strike, the crest plunges from the coast crossing. Islands stand
where the plunging crest is still above the sea, and `keep_coast` holds every other cell. A belt that runs
parallel to a coast over a trench (an ocean-continent margin) is not an end and does not plunge.

**The planet envelope (what BR-5 was).** At 19.6 km cells the folds and trunks are under a cell and the sampling
rule gives them no weight (trunks included, section 11.2). What the planet shows is the envelope: the crest share, the culminations and the
tapers. The tapers at junctions are what keeps the high ground from closing into one network 18 000-31 000 km
long (section 5.3); the crest share is what brings land above 2 km toward Earth's. So BR-5 needs no design of its
own. It is CB-2 read on planet worlds against B10 and B11.

### 11.5 Acceptance bars

All bars are read on finished worlds unless a stage is named, five seeds (12345, 31337, 4242, 810621, 71077345) at
800, 1 600 and 3 200 km and the planet. The harness is `cartalith-godot/tests/render_it/mrb_belts.rs`, which gains a
`MRB_STAGES` dump of each stage's output. New scripts go in
`cartalith-native/docs/evidence/mountain-belt-causal-2026-12-14/tools/`. Each bar gets a named literal mutant.

**Reused:**

| Bar | Status under section 11 | Script |
|---|---|---|
| B1-B5 (coherence, crests, ridge length, ridge ends, spacing) | stand, read on fold-belt segments | `mountain-belt-study-2026-12-13/tools/measure.py` through `run_port.py`; `mountain-belt-br3-2026-12-14/tools/br3_measure.py` |
| B6, B7 (width, slope) | stand, now at every scale. B7 reads 64-66 m/km at 3 200 km today (STATUS, BR-2 and BR-3) | the same |
| B8 | restated as CB-R1 and CB-R4 | below |
| B9 (junctions per region) | stands as a regression bar on BR-1 | the same |
| B10, B11 (planet) | stand; they are CB-2's planet bars | `mountain-belt-study-2026-12-13/tools/planet.py` |
| B12 (x16 valley spacing) | BR-6's, after section 11 | `x16_real.py` |
| B13 | restated per Ruling KJ as B13a-c | below |
| LB-B1, LB-B2, LB-B4, LB-B5, LB-B7 | stand | `belt-lithology-study-2026-12-13/tools/belt_lith.py`; `br3_measure.py` |
| LB-B3 (thick cover at least 1.3 times as wide) | stands, measured from the zones' toe to the crest. Today's 200 km ruler saturates (the mountain-belt row) | `belt_lith.py`, ruler changed |
| LB-B6 (window consistency) | extended to the bed stack and the margin lines | `belt_lith.py` |

**New:**

| Bar | Number | Script |
|---|---|---|
| **CB-C1** a stage reads only what is before it | change any later stage's switch or constant: 0 cells of an earlier stage's output differ | engine test over the stage dumps; `cb_causal.py identity` |
| **CB-C2** each output is explained by its inputs | (a) across a planet's margins, Spearman rho of convergence against crest mean at least 0.7 (judgement); (b) `fold_m` at most 0.8 of `E` on every cell, and LB-B4; (c) at stage 6, at least 80 % of whaleback crest cells expose the competent member and at least 80 % of syncline floor cells the weak fill; (d) inside the fold belt, rho of the exposed bed's `kappa` against the depth stage 7 cut at least 0.15, with the rock map permuted under 0.05 (B1' in `GEOLOGY_FIRST_SCOPE.md` section 7, read in the belt) | `cb_causal.py explain` |
| **CB-C3** a later stage never re-raises an earlier cut | trunk floor cells inside the belt: 0 raised at the end of stage 7; on the finished world at least 99 % within 2 m above their stage-4 floor. With the switch on, no stage changes a cell outside its declared mask (RMS 0) | `cb_causal.py raise` |
| **CB-C4** kilometres only | (a) the same window at 1 024 and 2 048 cells: `E` at matched km within 25 m RMS, B5-B7 within 10 %; (b) summit, `L_s`, strike and beds bit-identical at matched planet km in an 800 km window, a 3 200 km window and the planet | `cb_window.py` |
| **CB-R1** rivers cross belts | rivers draining 1 000 km^2 or more cross the front 0.15-0.8 times per 100 km, on 4 of 5 seeds at 3 200 km (real 0.15-0.74) | `measure.py`'s crossing count on the flow dump |
| **CB-R2** outlet spacing (**the comb's bar. Ruling KS (e): a miss stops CB-6 and CB-8. Ruling KX (2026-12-19): read as Hovius defined it, CB-6 judged on its folded flanks, flanks without folds at CB-8, and CB-9 not before every flank of every test world passes.** The old reading, front-to-divide distance over the nearest outlet among rivers of 1 000 km2 with the band 1.91-2.23, is retired: no real flank passed it) | per flank: the half-width over the mean spacing of its transverse outlets, at most **1.86** on every flank with 3 or more of them. (Ruling KX's text names the two the other way round; the ratio is Hovius's, half-width over spacing.) The half-width is the front-to-divide distance, the 98th percentile of each 50 km station of the flank's own ground (ground connected to its divide). A transverse outlet drains a catchment of any size that reaches within 0.15 half-widths of the divide, lies at least 0.5 half-widths from it (at the front, not the flank's end), and merges with any within 10 km. A flank is folded when half or more of its own ground is in the zones that carry folds or thrust sheets. Real, by this reader: Himalaya 0.54, Alps 0.74-0.85, Peru 1.67-1.71, Sierra Nevada 1.84-1.86, Chile 1.45-1.67; the Zagros, the Valley and Ridge, Bolivia and the Rockies have 1-2 transverse outlets and no reading. A front across the strike is not judged (Ruling KZ, answering O10) | `causal-belts-cb6-folded-2026-12-19/hk.py` (`world_flanks`; `real` for the real windows) |
| **CB-R3** capture, **judged at CB-6, on the stage-5 surface** (revised 2026-12-15) | at least 0.8 of trunk outlets carry, at the outlet cell of a plain D8 routing of the stage-5 surface (`S3` with the trunks pinned plus whalebacks, before any erosion), half or more of their catchment's area, on every one of the three 3 200 km seeds the prototype ran (12345, 31337, 4242) and on 4 of 5 of the full set. Definition unchanged: the parked build read 0-0.15, and the prototype 0.63, 0.65, 0.82 with a tilt and random relays. Measured at the outlet cell, never along the traced path, which cannot see a course that leaves it (`RESUME.md` 7.4). Section 11.9's O7 is the option that would change the definition; it is not adopted | `cb_rivers.py` |
| **CB-R3a** outlet delivery, judged at CB-5 | at least 0.95 of trunks: the flow at the outlet cell is at least 0.95 of the most flow anywhere on the course (the prototype read 1.00 on every world, so the courses and their pinned floors deliver what they collect) | `cb_rivers.py` |
| **CB-R3b** own-course share, judged at CB-5 | median over trunks of the share of a catchment's area whose water first meets its own course is at least 0.8. A labelled judgement: CB-R3's number carried over; the prototype read 0.46-0.51 with a tilt, so the first re-run says whether it is reachable, and an unreachable number returns to the owner. It is read on the CB-5 surface plus the prototype's staggered whalebacks until CB-6 exists, and the Rust CB-5 prints it on the smooth `S4`, where it is expected to read low (nothing there yet closes a syncline) | `cb_rivers.py` |
| **CB-R6** bounded floors | a trunk floor lies below `S3` by at most the cap of section 11.1 stage 4 (half the local fold amplitude at first; the re-run fixes it) at every course cell, and no trunk is cut under two cells' width | `cb_rivers.py` |
| **CB-R4** open synclines | closed basins over 25 km^2 inside the belt: at most 30 on the stage-5 surface of a 3 200 km world, before any dissection (BR-3's field: 308); 0 on the finished world | `br4_basins.py`, copied from the parked branch |
| **CB-R5** no ruler trenches | on the stored polyline, no trunk runs straighter than one cell of deviation for more than 20 km, at every scale where a trunk is cut (none is at the planet); median sinuosity 1.05-1.4 (judgement; the prototype's grid paths read 1.06-1.15 and failed the run rule on all four worlds). Frames at x1, x4 and x16 opened | `cb_rivers.py`; sheets |
| **CB-F1** no folds on lowland | `fold_m` is 0 on every cell where `E` is 0 (count 0) | `cb_rings.py` |
| **CB-F2** no rings | at least 95 % of fold crest cells lie within 35 degrees of the smoothed strike; closed crest loops: 0. Read on 3 200 km seed 12345 (the ring of collision cells in BR-3's first sheets) and on the 1 600 km bends | `cb_rings.py` |
| **CB-S1** section width | toe to back foot, plateau apart, median per world 150-300 km on 4 of 5 seeds | `br2_measure.py`, ruler from the zones |
| **CB-S2** crest against summits | the belt's 5 km-smoothed crest mean over its 99.9th-percentile height: 0.5-0.7 | `cb_causal.py` |
| **B13a** land share | within 0.005 of the switch-off arm; Classic worlds byte-identical; coast dimension within BR-1's range | `coast_detail.rs`; `kf_split.py` |
| **B13b** land with no belt | the median of land where `E` is 0 within 15 % of the same cells of the belt-free world | `kf_split.py`, split on `E` |
| **B13c** belt-centred maps (Ruling KJ) | where `E` covers 20 % or more of the land: land median inside 224-1 006 m at 3 200 km, the span of the six real belt windows | `kf_real_medians.py`; `kf_split.py` |
| **CB-T** time | generation at most 1.5 times the switch-off arm (the multi-ridge README's B2.5 rule): median of 5 with min and max, harness alone | `mrb_belts.rs` timing lines |

B13c's 800 km span is an open number: STATUS quotes 314-3 073 m for the real 800 km windows, and CB-3 re-derives
it with `kf_real_medians.py` before it is a bar.

### 11.6 Re-baselining

**What never moves.** The JS goldens and the parity path (`WorldParams::defaults`: switch off). Classic worlds (D4:
later). A save without the key. The app's worlds, until CB-9 flips the switch.

**Per milestone.** The switch-off arm is proved bit-identical: `coast_detail`'s digests, the `mrb_belts` harness
lines against BR-3's rebased record, and the engine's two belt-switch tests.

**At the flip (CB-9).** Every World Structure map with a planet frame moves: region windows and planet worlds.
The pinned set is derived, not guessed: flip the switch in `params::defaults` on a scratch tree, run
`python -I cartalith-native/tools/par_test.py`, and sort each failure into a pinned app-world baseline (re-pinned
with its reason in the same commit) or a bug. Expected in the first group: the parameter count, the `NOT_OFFERED`
list and the absent-key row in `params_mapping`; `param_catalogue`; the project round trip's restore list; any
committed fixture world generated under World Structure. The BR-2, BR-3, LB-4 and KF evidence lines become the
"before" column. Karst's and the carve's bars (LB-B7) are re-run, because stage 6 changes the rock they read.

**Rulings IE to KI's height bars.** `peak_refit_harness`'s measurements default to Classic worlds; Ruling KI's
constant says so in its doc comment. Classic worlds do not move, so those acceptances stand as measured. What is
re-measured is a World Structure arm, which `measure_lowland_remap_il` already has and the others gain:

| Ruling | What the owner accepted | Harness function | Re-measured as |
|---|---|---|---|
| IE | summits by map width, and the cold land that came with them | `measure_peak_refit` | summit and land below 0 C per width, switch off against on |
| IH | land median on 420.5 m | `measure_height_distribution` | median of land with no belt, and of all land |
| II | lake area kept; no wall at a plateau's foot | `measure_lowland_lakes` | lake area and count; seeds 83744 and 51203 watched |
| IJ | the lowland climate constants (its base shift is off since Ruling IL) | `measure_lowland_climate` | printed only |
| IL | desert, savanna and frozen guides at a quarter keep share | `measure_lowland_remap_il` | the same guides |
| KI | frozen land about 15 % above Ruling II's | `measure_frozen_ki` | the same share |
| KJ | median land 0.82-0.91 km; a separate target for belt maps | - | B13b and B13c |

Each is run with the switch off and on, five seeds, at 800, 1 200, 2 400 and 3 200 km and the planet, with land
split into belt (`E` above 0) and no belt. Two terms can move land that has no belt: the planet unit anchor
(section 11.2, row 1), through Ruling IL's keep share and under Ruling KI's cap; and the sea level solved before
the volcanoes instead of after. CB-3 prints both. No constant is re-fitted unless a guide fails; a re-fit states
which switches were on (`MISTAKES.md`, *Fit a constant*). The owner re-accepts the table at CB-9 (Ruling KK item 2).

### 11.7 Milestones

One switch, `tect.belt_causal`: hidden (`params::NOT_OFFERED`), off in `WorldParams::defaults`, off for a save
without the key. **It was also off in `params::defaults` until CB-9, which turned it on with the sheets and rock on
2026-12-21 (`cartalith-native/docs/evidence/cb9-switch-2026-12-21/`)**, and each milestone was measured through a
harness arm. A world saved on a half-built pipeline would regenerate differently one milestone later; BR-2 and
BR-3 avoided that with a key each, and Ruling KK asks for one switch. On, it takes the causal branch whatever
`tect.belt_zones` and `tect.belt_folds` say; those two stay for worlds saved before the flip.

Every milestone lands alone: code, tests with named mutants, a harness arm, the switch-off arm bit-identical,
frames at x1, x4 and x16 opened beside this study's real sheets, and the doc comments Ruling BK asks for.

| Milestone | What | Stage | Size | Needs |
|---|---|---|---|---|
| **CB-0** the cheap first step | the switch. With it on, `apply_orogen_relief` weighs the gully term by zone (zero in the fold belt, the internal zone, the retro wedge, the foreland basin and the arches), drops the lift where a zone is drawn, and `breach_belt_pits` takes the zones into its mask | 7, in part | small | - |
| **CB-1** bed stack | `foreland::beds_at`; data only, printed by the harness | 2 | small | - |
| **CB-2** envelope | `margin_lines`; `envelope` in metres with each margin's summit, the crest share, culminations, tapers and the coast plunge; joins the field after normalisation, not through `compute_height`. Planet bars B10 and B11 (what BR-5 was) | 1, 3 | large | - |
| **CB-3** levelling and height target | the remap runs on the belt-free land before the envelope; the old site is skipped; the planet unit anchor; B13a-c; section 11.6's table, first pass | 3 | medium | CB-2 |
| **CB-4** tiers | `belt_tier` replaces `belts_on`; the front tier replaces the stamps; 800 km sheets for O1 | 3 | small to medium | CB-3 |
| **CB-5** trunk rivers (**dropped by Ruling KS, 2026-12-15; kept as the record**) | `trunks`: outlets, catchments, courses as smoothed lines in planet km, bounded-depth floor pins, the corridor weight. No tilt, no valley sides, no tributaries, none under two cells. Judged on CB-R3a, CB-R3b, CB-R5, CB-R6 and the whole-world RMS, not on CB-R3. Reuses the parked branch's `front_km`, head picking and search. **Starts only after the revised prototype run passes (section 11.8)**; it has failed, and failed again on a drained stage 3. With the folds first it passes, but that is O8's order, not this one, so the row waits on O8 (section 11.9) | 4 | medium | CB-2; the prototype run |
| **CB-6** structure | **First, by Ruling KS: take `fold_relief` out of the envelope, then stage 3's sediment fill and sediment-floored synclines (prototype: `causal-belts-cb5-o8-2026-12-15`); no trunks to plunge into. Its Rust has not started. After four Python rounds the specification is section 11.10's round 4; O10 is answered (Ruling KZ, 2026-12-19), so it may be built.** `structure_at`: whalebacks with staggered relay gaps (synclines drain along strike), flat synclines, smoothed strike, plunge into trunks and coasts, the sampling rule. Replaces `fold_relief` under the switch. **The kill gate of section 11.8, and where CB-R3 and CB-R4 are judged** | 5 | medium to large | CB-1, CB-4 |
| **CB-7** geology | `intersect_beds`; the volcanic overlay as a second pass; LB-B5 and LB-B7. **Ruling LA (r): the rock also drives the structure. Study 2026-12-20 (section 11.11, draft for an independent review): vergence by detachment, the bed intersect, the coefficient by rock for CB-8; owner questions on `c` and forearcs** | 6 | medium | CB-6 |
| **CB-8** dissection | **By Ruling KS the rivers that form are carved here: show that erosion keeps them and that they hold still between resolutions; pinned courses are the fallback.** `belt_dissect`: the rock kernel with trunks pinned and the column re-cut, which is where a trunk valley gets its shape, width and tributaries; the lift gone; the gully decision on sheets. **Python round 2026-12-20 (section 11.10, "CB-8 in Python"): no erosion passes every bare flank yet. The best, network growth with the folds kept, passes the folded flanks and brings coherence into span on 17 of 20 surfaces. It fails four bare flanks 117-239 km wide; O11 (section 11.9) comes first. Thrust sheets on wide flanks (2026-12-20) fix two of the four and push one held-out flank over; O11 is parked for the owner. Column 4 is the target and the erosion is made independent of cell size first (Ruling LA (e), (f)): the drainage area on a fixed 1.5625 km network grid cuts as deep at every scale (section 11.10, "CB-8's cell size"); 71077345 `1+` and 12345 `2+` stay over** | 7 | medium to large | CB-7 |
| **CB-9** order, bars, flip | volcanoes after dissection and the breach mask (stage 8); the tile path's entry points; every bar at every scale; section 11.6's re-baseline; owner acceptance; the switch on in `params::defaults`; STATUS, DECISIONS section 7p, `GENERATION_PARAMETERS.md` | 8 | medium | all |
| **BR-6** | x16 detail in the tile path, reading `structure_at`, the beds' dip and the trunk vectors (B12; `LOD_DETAIL_SCOPE.md`) | - | medium | CB-9 |

Order: CB-0 and CB-1 first, and they can run side by side (`orogen` against `foreland`). CB-2 to CB-9 are serial:
nearly all of them edit `belt` and the engine's substrate. Agents: Opus at xhigh, or an Ultracode workflow where a
milestone needs one (owner, 2026-12-06).

**Why CB-0 is first.** It is a few lines, and it answers two questions before anything large is built: whether
BR-3's folds read as ridges once the gullies stop burying them (B2-B5 before and after), and how many of the 308
closed basins the dissection and the wider breach mask drain without the gullies. The second number sizes CB-5
and CB-6.

### 11.8 Risks, and what to measure early

| Risk | Measure early | Kill or change if |
|---|---|---|
| **Rock-aware erosion does nothing.** GF-2's processes fail B1' on 5 of 5 seeds, on worlds with no structure (STATUS, Geology: rho 0.023-0.114 against 0.15). **Run 2026-12-20 on 3 200 km 4242 (section 11.10, "CB-8 in Python"), with a stand-in rock map whose contacts follow round 4's folds: not met for carbonate cover.** CB-C2 (d) reads 0.18 with limestone crests and 0.125 with sandstone at the engine's contrast 0.5, and 0.39 at 1.0; every permuted control is under 0.005. CB-8 may be rock-aware, with its contrast set against this bar. **CB-7 study 2026-12-20 (section 11.11): with the real bed stack and `net+smooth`, CB-C2 (d) reads negative at every contrast (-0.43 to +0.01): the member is on the crests, which are cut most, so the bar measures structure. G6 (relief on competent over weak rock against rock-blind) replaces it in the belt: 1.19-1.64 at c 1, 0.91-1.21 at c 0.5** | at CB-7, before CB-8 is built: run the existing rock kernel inside today's `orogen_dissect` on one 3 200 km world and read CB-C2 (d) | rho stays under 0.15 with bed contacts that follow the folds. Then CB-8 ships rock-blind with trunks pinned, and the belt reads from stage 5 alone. Stage 6 still gives the rock map |
| **Whalebacks dam drainage**, as BR-3's periclines do | at CB-6: CB-R4's count on the stage-5 surface, and CB-R3 on a plain D8 routing of it, before any erosion | more than 30 closed basins, or capture under 0.8. Fix the structure (the relay staggering, the syncline floors' fall along strike), not the breach and not a tilt |
| **It still does not look like a belt** (the owner's test) | at CB-6: sheets at x1 and x4 beside the real Zagros and Valley and Ridge, with B1-B5 | the sheets read as contour lines or as rings, as two of BR-3's earlier builds did (its evidence README, section 2) |
| **A day in Python saves a week in Rust** | **done once, 2026-12-15: no-go as first drafted** (CB-R3 0.63, 0.65, 0.82; basins 13-42 on the stage-5 stand-in, 4242 over 30; trenches; evidence README above). The revised design is read through the prototype again before CB-5's Rust: the brief below | the re-run fails CB-R3 on 2 of 3 seeds, or CB-R4 on any: stop, and bring O7 and the sheets to the owner |
| **The prototype's surface is not the engine's.** It ran on CB-4's finished world low-passed, because the engine's `S3 = L + E` is not dumped | the re-run reads the engine's own `S3` once the harness dump below exists | CB-R3 or the own-course share moves by more than 0.1 on any seed between the stand-in and `S3` |
| **Own-course share at CB-5 reads low on a smooth `S4`** | **read, 2026-12-15: 0.16-0.44 on a drained `S3` plus staggered whalebacks, five worlds of five under 0.8.** Filling and tilting the synclines as well lifts it to 0.23-0.58 | the Python reading is under 0.8 on any seed: **it is**, so CB-5 stops here and O8 goes to the owner. With the folds first (run 4 below) the share is 1 by construction; on ground fixed beforehand it reads 0.15-0.37, where the Zagros reads 0.44 and the Valley and Ridge 0.60, so 0.8 is above both real belts |
| **The levelling move shifts lowlands and climate** on World Structure regions (the unit anchor) | at CB-3: section 11.6's table on two seeds at 800 and 2 400 km | frozen land or the land median leaves the owner's accepted bands. Fallback: keep the map's own anchor and take O3 to the owner |
| **The sea level solved before the volcanoes** adds volcanic islands to the land share | at CB-3: B13a | over 0.005. Fallback: take the level again after the volcanoes and re-fit `L` only |
| **Tapers move coasts** | at CB-2: `coast_detail`'s metrics | coast dimension leaves BR-1's range |
| **Trunk valleys draw as trenches** | at CB-5: CB-R5 on the polyline, CB-R6 and x4 frames. The prototype's grid paths with uncapped graded floors failed (19-25 straight runs over 20 km per 3 200 km world; 1.4-1.9 km deep) | any straight run over 20 km, or a floor below its cap |
| **The whole world moves**, as the parked v1 did (RMS 95-340 m, half of all cells) | at CB-5: RMS and share of cells moved where `E` is 0 | over 20 m RMS (the parked v4 held 16 m by cutting after the levelling) |
| **Cost** | CB-T at every milestone; time the planet for any loop sized in km (`MISTAKES.md`, *Write a loop whose size is in metres*) | over 1.5 times |
| **The refactor waits on this** (Ruling KG) | - | CB-0 to CB-9 are ten lanes, mostly serial. If CB-6's gate fails twice, stop and return to the owner with the sheets |

**The next prototype run (the revised brief, 2026-12-15; Python, no Rust).** Run `cb5_proto.py`'s successor (a
new script in the same evidence folder, or a sibling folder dated for the re-run) on the same three 3 200 km seeds
(12345, 31337, 4242) and the planet seed 12345, plus 1 600 km seeds 12345 and 31337 (the prototype skipped 800
and 1 600 km). It is cheap (the prototype took 20-60 s a world), so it is the next step before any Rust. Changes
to the prototype:

1. **Courses** are smoothed polylines in km with curvature noise, rasterised for routing; the grid path is the guide
   only. **Floors** are pins at a capped depth, swept over three caps (an eighth, a quarter and a half of the
   local fold amplitude) and the uncapped graded floor kept as the comparator. **No valley sides, no tilt.**
2. **Structure arms** on the same `S3` (all with trunks): `rand` (today's random relays, no tilt, the baseline),
   `stag` (relay gaps staggered as stage 5 states), and `stag_fall` (`stag` with the syncline floors' along-strike
   fall from the culmination term made explicit and measured). The old tilt arms, the terrace and the rim are
   not repeated.
3. **Measure**: CB-R3 on a plain D8 of each stage-5 surface (the definition unchanged), CB-R3a and CB-R3b, the
   share meeting any course, CB-R4's count on the stage-5 surface (the whaleback field alone broke it on 4242 with
   61), CB-R5 on the polylines, CB-R6, the whole-world RMS where `E` is 0, and the share of syncline-floor cells
   whose fall along strike reaches a trunk monotonically. Trunks narrower than two cells are dropped, and the
   number dropped is printed per scale. Frames at x1 and x4, with the river overlay, **opened and judged against
   the real Zagros and Valley and Ridge sheets**: a trellis reads as long strike-parallel streams joined by a few
   right-angle crossings, and a comb of parallel down-dip streams is the failure.
4. **Go**: CB-R3 at least 0.8 on all three 3 200 km seeds; CB-R3a at least 0.95; CB-R3b at least 0.8; CB-R4 at
   most 30 on every seed with the trunks in; the planet and any world with no trunk wider than two cells: no new
   closed basin against no trunks. **No-go on 2 of 3 seeds**: do not start CB-5's Rust. Bring the sheets and O7
   (section 11.9) to the owner.
5. **Harness dump, proposed** (not made; `mrb_belts.rs`, beside the `.env.f32` dump of `BeltEnvelope::env_m`): write
   `BeltEnvelope::ground` (`L`, in the field's units) as `<stem>.ground.f32` in metres above the sea with the same
   `sea` and `mpu` the sidecar carries for `.height.f32`, so Python takes `S3 = L + E` exactly as stage 3 forms it
   and no longer low-passes CB-4's finished world. Also write `BeltEnvelope::lines` (the margin lines) as `<stem>.lines.json`.
   **Correction (2026-12-15, the re-run `e4fe871c`):** `cartalith_terrain::belt::MarginLine` carries no points in
   planet km and no strike, so the dump holds only the struct's fields and the prototype still cuts the margins from
   `btype` cells; giving the engine's margins as km lines is a change to `MarginLine` itself. Both are values `belt_envelope(&p)` already returns; the dump adds no engine code.
   Two limits of the prototype go with them: the strips there are cut on `E`'s crest over a low-passed ground, so
   part of a strip drained to the other side and counted against capture; and the prototype could not say how
   much of its 27-40 % loss that was. On `S3 = L + E` the divide is `E`'s crest by construction.

6. **Run 3, 2026-12-15: stage 3 drained, then the trunks again.** No-go on 5 of 5 regional worlds, on CB-R3b on every
   one and on CB-R4 on all three 3 200 km seeds (106, 101, 210). It also found that **run 2's `S3` was not `L + E`**: the dump
   held BR-3's folds, which `tect.belt_folds` still adds to the envelope under the switch. Without them `S3` holds
   45 / 93 / 93 closed basins at 3 200 km, not 148 / 194 / 292. And run 2's staggered whaleback rows ran out inside the
   belt, so its lowest basin counts are not the structure's. CB-6 must take `fold_relief` out before it adds its own
   folds.
7. **Run 4, 2026-12-15: O8's order, the last prototype round on this idea** (`cartalith-native/docs/evidence/causal-belts-cb5-o8-2026-12-15/README.md`,
   same worlds, drained stage 3). Folds first, sediment on the syncline floors, then the trunks taken from the rivers that
   form. Nothing is adopted by it.
   - **Every gap chosen by the rivers (arm A) meets every bar CB-5 is judged on**, on all five regional worlds: closed basins
     1 / 4 / 3 and 1 / 0, CB-R3a 0.98-1.00, CB-R5 sinuosity 1.19-1.32 with no straight run, CB-R6 0 cells, RMS outside
     the belts 3-7 m. CB-R3b is 0.99-1.00 **by construction**, and the basins are gone because the fill removes them
     (sediment on 4-8 % of the belt, 17-35 m thick at the median).
   - **Against the Zagros and the Valley and Ridge, read by one code on one grid:** channels along strike 0.45-0.52 at 3 200 km
     (real 0.50, 0.51), junction angles 58-68 degrees at the median (real 59, 72), rivers over 1 000 km^2 across the
     belt 0.67 / 0.40 / 1.03 per 100 km (real 0.74, 0.50; CB-R1's limit 0.8). **Short of real:** the belt's water
     gathers into big rivers 0.13-0.34 (real 0.35, 0.61), and CB-R2 reads 2.7-5.0 where Hovius's band is 1.91-2.23.
   - **Older rivers across the folds (arm B; about one in three, and about one in two) change the pattern little.** They
     collect 0.26-0.60 of their own ground and read as scratches. No source gives their share; one in three is a judgement.
   - **Pinning the trunks changes the pattern little too**: the folds and the filled synclines make it before a trunk is cut.
   - **Frames:** seed 4242 reads as a trellis beside the Zagros. One flank of 31337 is a comb. The whalebacks are no
     longer equal pills, but on 12345 and 31337 they read as contour lines, which is CB-6's kill sign above.
   - **The grid chooses too.** On cells twice as wide, 54-64 % of the big rivers at 3 200 km leave by the same gap. Placed
     trunks do not have this fault (section 11.2).
8. **Run 5, 2026-12-15: CB-6's fold shapes, two rounds, not settled**
   (`cartalith-native/docs/evidence/causal-belts-cb6-shapes-2026-12-15/README.md`; five tuning worlds, two held-out seeds, the
   five 800 km worlds, the planet). The stop rule was two rounds, and the comb and the contour look both survive it.
   - **The washboard is fixed.** It was `fold_relief` drawn on the forearc. Folds only in the fold belt, internal and retro zones
     end it, and RMS outside the belts falls from 3-7 m to under 1 m.
   - **The comb on 31337's western flank is halved, not gone:** 28 rivers before, 12-15 after; CB-R2 9.63 before, 2.31-4.37 after. What
     helped: strike across the fall of `E`, and placing the longest ridges first.
   - **Bare flanks comb, and the new design has more of them.** On the five 3 200 km worlds 39 of 42 flanks are over CB-R2's limit (old
     prototype 12 of 14). After a stand-in for erosion it is 32 of 36 against 9 of 14: the new design is worse there, because its forearcs
     carry no folds. The engine's own dissection does not cure a comb on smooth ground.
   - **The contour look stays.** Coherence reads 0.74-0.90 on the surface before erosion (real 0.18-0.60) whatever the constants; after
     the stand-in it reads 0.30-0.43.
   - **No real belt lies inside CB-R2's limit** when one code reads them: Zagros 6.91, Valley and Ridge 3.02, Andes 2.48,
     Rockies 1.70, Himalaya 1.59, Alps 1.56. Only the Alps have the 8 outlets the bar asks for. The limit was not moved.
   - The held-out seeds behave as the tuned ones. On cells twice as wide, 72-90 % of the big rivers at 3 200 km now leave by the same gap
     (57-76 % before).

### 11.9 Owner decisions owed

- **O1. Ruling KF's gate.** Keep the two thresholds as the choice between the full and the front tier
  (recommended until CB-4's sheets exist: it is the standing rule), or drop the window rule so one margin draws
  one belt in every window, and accept that an 800 km window on a major collision is mostly highland.
- **O2. The belt-map height target** (Ruling KJ left it to this row): a land median of 224-1 006 m for a
  3 200 km window centred on a belt, from the six real belt windows. The 800 km span follows in CB-3.
- **O3. The planet unit anchor.** Taking `peak_m` at the planet's width moves metres on World Structure region
  maps outside the belts too, inside Ruling KI's cap. Ruling KK item 2 allows a re-baseline of the height bars;
  this confirms it covers land with no belt.
- **O4. One flip.** The switch stays off in the app until CB-9 and goes on once, with one re-baseline and one
  acceptance, where the usual practice is on at each landing.
- **O5. Gullies in the crystalline core.** Kept in km, or removed: decided on CB-8's sheets (Ruling KK leaves both
  open).
- **O6. The lowland's levelling stays fitted per map** (Ruling IH's rule, recommended), or becomes one curve per
  planet. Belt heights are free of it either way.

- **O11. Bare flanks wider than any real bare flank: what judges them? (New 2026-12-20, CB-8 in Python.)** Evidence:
  `cartalith-native/docs/evidence/causal-belts-cb8-erosion-2026-12-20/README.md` sections 1, 3, 4 and 8, and the frames
  `frames/cb8_12345_worst.jpg` and `frames/cb8_outlets_region1600_s71077345_1plus.png`.

  Network growth with the folds kept passes every bare flank narrower than 117 km. It fails four that are 117-239 km wide:
  3 200 km 12345 `2+`, 3 200 km 31337 `0+`, 800 km 71077345 `0-` and 1 600 km 71077345 `1+`. They read 2.0-2.47 against 1.86.

  On the real side, by the same reader:
  - the bare flanks that read are 97-107 km wide (Peru, the Sierra Nevada, Chile);
  - every real flank wider than that is folded or thrust. The Zagros, the Valley and Ridge and Bolivia drain along strike to
    1-2 gaps and have no reading; the Himalaya (167 km) reads 0.54 on 3 outlets (round 4's `real_fixed.jsonl`).

  A wide bare flank dissects into many short coastal catchments, and the few that reach the divide sit on one part of the
  front. The options:
  1. CB-2/CB-3 give a bare flank no more than the real bare width, about 110 km, so a wider envelope carries folds or thrust
     sheets.
  2. Stage 5 puts thrust sheets or piggyback basins on any flank wider than that, so it drains along strike like real wide
     flanks.
  3. CB-R2 reads only flanks within the measured real width, and wider bare flanks are judged by eye. This changes Ruling
     KX (c).

  Recommended: 2, which keeps every flank under the bar and follows what real wide flanks are. A miss stops CB-8 (Ruling KS
  (e)), so it is yours.

  **Fable's advice (2026-12-20, advice pending the owner, not a ruling): option 2,** thrust sheets on wide flanks in CB-6,
  with no ruling changed.
  - Why: Hovius's and Talling's belts are under about 100 km half-width. A flank widens past that only by stacking thrust
    sheets, whose wedge-top basins turn the drainage along strike (DeCelles and Giles 1996; the critical taper of Davis,
    Suppe and Dahlen 1983). Castelltort and Simpson 2006: the spacing is set early.
  - Caveats: the 117 km threshold is post hoc (3 of the 7 wide bare flanks pass; two failures are at 117 and 118 km).
    1 600 km 71077345 `1+` is a regression the candidate causes (0.91 to 2.41), not a width effect, and stays CB-8's.
    Option 2 was untested on the four failing flanks.
  - Confidence: high on the direction, medium on the threshold.
  - If sheeted flanks still read over 1.86, park it for the owner; the owner sees the sheets before CB-8's Rust.

  **Option 2 tried in Python, 2026-12-20 (section 11.10, "Thrust sheets on wide bare flanks"): it does not pass every flank,
  so O11 is parked for you.** Sheets on the outer half of bare flanks wider than 110 km fix the two failures that are about
  width: 3 200 km 31337 `0+` (2.15 to 1.17) and 800 km 71077345 `0-` (2.0 to 1.64, on all three surfaces), at a threshold
  of 90, 110 or 130 km. Three bare flanks stay over:
  - 3 200 km 12345 `2+` (2.46): 11 of its 16 transverse outlets drain into seas enclosed by land. That is nearer Ruling
    KZ's case than a width question.
  - 1 600 km 71077345 `1+` (2.26-2.41): CB-8's own regression. The candidate keeps the drainage of the ground it starts
    from; letting 75 % of the rise stand from the start reads 0.89. CB-8's, as Fable said.
  - 1 600 km 483920 `0+`, held out, draw 1: 1.15 becomes 2.99. The sheets take away the one catchment of its wide stretch
    that reached the divide, and the 4 outlets left cluster on its narrow stretch.

  So the four failures O11 put down to width are three different things. The question for you is now which of these to
  take, per failure: sheets for the two width failures (option 2 there); option 3 or Ruling KZ's eye for a front on
  enclosed seas; and the held-out regression, which no option above covers.

  **Early uplift (`pre`) on column 4, every flank, 2026-12-20 (Ruling LA (c); section 11.10, "Early uplift"): no value
  passes both ways.** `pre` 0.75 fixes 71077345 `1+` (0.89 on all three surfaces) but takes 800 km 12345 `0-` and `1-`
  over 1.86 (1.93, 1.99). `pre` 0.25 is clean and leaves `1+` at 1.93-2.19. These are the numbers your two open points
  need, not a decision on them (`cartalith-native/docs/evidence/causal-belts-cb8-pre-2026-12-20/`, README section 6):
  - **Exempting 12345 `2+`** (2.46-2.72 on 12-14 outlets; 10-12 of its 15-17 transverse outlets drain into enclosed
    seas) passes the tuning worlds in column 4 and at `pre` 0.25. Held out, it still fails 71077345 `1+` at `pre` up to
    0.5 and 483920 `0+` draw 1 (2.25 on 5 outlets) at every `pre`. Ruling KZ's wording (a front across the strike) does
    not cover it as written.
  - **A minimum outlet count before a flank is read:**
    - 4 removes no failure, and loses the Himalaya's reading (3 outlets on the same reader).
    - 6 removes 71077345 `1+` and 483920 `0+` at `pre` 0.25 (5 outlets each), but also the southern Alps' reading (5) and
      half of ours.
    - At `pre` 0 alone, 5 removes 483920 (4 outlets).

  **Fable's advice after the early-uplift sweep (2026-12-20, under the owner's night rule), and the owner's answers
  (Ruling LA (e) and (f), the same day).** The advice was:
  1. fix CB-8's cell-size dependence first (at half the cell size it cut 0.55-0.75 as deep);
  2. adopt no `pre` now, and re-test it after (1);
  3. keep 1.86, binding only from 6 outlets, with 3-5 judged by eye;
  4. 1 600 km 71077345 `1+` stays a CB-8 failure to fix;
  5. 12345 `2+` judged by eye for now, not folded into Ruling KZ;
  6. the sheets may get a build specification behind a switch, their CB-R2 verdict deferred to CB-8.

  **Ruled (LA (e)):** column 4 is the target (stage 5 + thrust sheets on wide bare flanks + the CB-8 erosion), and the
  sheets may be specified behind a switch with their CB-R2 verdict deferred to CB-8 (item 6).
  **Ruled (LA (f)):** (1) the scale-independent erosion comes first, before anything else is tuned; (2) **CB-R2's 1.86
  binds only on flanks with 6 or more transverse outlets; 3-5 are judged by eye** (item 3).
  **Not accepted:** setting early uplift aside (item 2), and judging 12345 `2+` by eye as item 5 put it.
  **Ruled later the same day (LA (h) and (i)):**
  - (h) 12345 `2+`, the front on seas enclosed by land, **is judged by eye, temporarily**, until the lake and basin work
    shows whether the comb or the enclosed seas are what is unrealistic. It is not a Ruling KZ exemption.
  - (i) early uplift **is re-tested after the scale-independent erosion**. Done in the cell-size round below, with
    `net+smooth`: 0.75 no longer fixes `1+` and takes two flanks over; 0.25 takes one over and fixes nothing. So `pre` is
    not adopted.

  **The cell-size round (2026-12-20, `cartalith-native/docs/evidence/causal-belts-cb8-cells-2026-12-20/`; section 11.10,
  "CB-8's cell size"):**
  - **Depth is fixed.** Drainage area found on a fixed 1.5625 km network grid (`net`) cuts 0.99-1.015 as deep at half the
    cell size on four real worlds (the candidate: 0.50-0.58), and 1.01-1.03 on the synthetic flank.
  - **`1+` is not fixed.** It falls from 2.26-2.41 on 6 outlets to 2.20-2.32 on 6 under `net`, and to 1.96-2.05 on 5 under
    `net+smooth`. Under (2) the latter is judged by eye: one outlet fewer, not a cure.
  - **Early uplift, re-tested after the fix:** 0.75 no longer fixes `1+` (1.34-2.40). It and 0.25 each take an 800 km flank
    over (4242 `0+`; 71077345 bare `0-` at 0.75).
  - **12345 `2+` is unchanged** (2.46 on 12 outlets; judged by eye for now, Ruling LA (h)); its frame with the enclosed seas marked is that folder's
    `frames/seas_region3200_s12345_2plus.png`.
  - **The cost:** at 800 and 1 600 km the erosion draws the 3 200 km map's network, so no channel narrower than 1.5625 km
    is placed. Erosion detail below that must come from another pass (BR-6, `LOD_DETAIL_SCOPE.md`). **That is yours.**

- **O10. Does CB-R2 apply where a flank's front is a coast across the strike? Answered 2026-12-19 as Ruling KZ: no; CB-R2
  does not judge a front that cuts across the strike, such flanks are judged by eye on the frames, and CB-6 may be built
  from section 11.10 round 4 (option 1 below). (New 2026-12-19, CB-6 round 4.)** Evidence:
  `cartalith-native/docs/evidence/causal-belts-cb6-folded-2026-12-19/README.md` section 5, and the sheet
  `frames/worst_region1600_s12345.jpg`. Every folded flank passes CB-R2 except one: 1 600 km 12345's flank `0+`. Its folded
  share is 0.59, it has 3-5 outlets, and it reads 1.52-3.74 against 1.86 on both designs, over in 1-2 of 4 draws. Its front
  is a bay coast that cuts the belt across the strike, so the synclines reach the sea one per fold spacing. Without folds
  the same flank reads 1.60, and 3.28 after the erosion stand-in.
  1. CB-R2 skips the outlets of a front that runs across the strike. Real coasts that cut a fold belt across its strike
     drown the synclines the same way (a ria coast; textbook geomorphology, not measured here). Hovius measured linear belts
     whose fronts run along the strike. The angle that counts as "across" would be set on the real windows first.
  2. Keep it. CB-6 then takes another round, for example folds that plunge out before such a coast (section 11.7's CB-6 row
     already names plunge into coasts).

  Recommended then: 1, which the owner chose.
- **O9. How is the river comb judged? Answered 2026-12-19 as Ruling KX: Hovius's reading, limit 1.86; CB-6 is judged on
  its folded flanks; the comb on bare flanks moves to CB-8. (New 2026-12-15.)** Evidence:
  `cartalith-native/docs/evidence/causal-belts-cb6-flanks-2026-12-19/README.md` sections 1, 2 and 4, and the sheet
  `frames/real_bare_flanks.jpg`.
  - **(a) Real flanks without folds drain as parallel rivers.** Peru's Pacific side, the Sierra Nevada's west side and central
    Chile's Andean flank each send 13-19 rivers of 1 000 km2 or more side by side, one every 41-56 km. So "no comb on any flank"
    can only mean "no closer together than real flanks have them", not "no parallel rivers". Agree? Recommended: yes.
  - **(b) Which reading judges it?** CB-R2 as written puts all nine real flanks read by our code outside 1.91-2.23: the three bare
    flanks at 2.50-5.80, the six belts at 1.56-6.91. Its metric is not Hovius's, in two ways. It divides by the nearest outlet where
    he used the mean spacing. It counts only rivers of 1 000 km2, which misses most of a comb's teeth. Its band is also narrower
    than this code's own spread on real belts. The options:
    1. Hovius's own reading: half-width over the mean spacing of the catchments that reach the divide, of any size. Real bare flanks
       read 1.45-1.86 on it; the limit would be 1.86. Its half-width must first be fixed for flanks that end in a prong.
    2. The same half-width over the mean spacing of big rivers. Real flanks read 1.22-2.50; the limit would be 2.50. It is simple, but
       it is blind to small teeth: 31337's comb without folds reads 2.41 on it.
    3. Keep CB-R2 as written. No real flank passes it.

    Recommended: 1, with the frames.
  - **(c) May the comb on flanks without folds become CB-8's?** Neither highs and lows in `E` nor the engine's own erosion gather a
    flank without folds (round 3). The proposal: CB-6 is judged on its folded flanks, and the comb on bare flanks moves to CB-8,
    if a network-growth erosion is shown in Python to gather them. This changes Ruling KS (e).
- **O7. Would you change what CB-R3 counts? (New, 2026-12-15, from CB-5's prototype. Not adopted: CB-R3 stands as
  written, and nothing is asked unless the re-run in section 11.8 fails.)** The option: place outlets denser than
  Hovius's main rivers, and count the strips between the trunks as small front catchments that real belts have.
  CB-R3 would then take only trunk catchments above a size (a tenth of the median trunk catchment, a labelled
  judgement), and the small ones would be excluded from its denominator by definition. Capture would pass
  easily, because the strips would drain to their own short outlets.
  - **For, on realism.** Real fronts shed water by many short streams as well as a few big ones: the Hovius ratio
    is a statement about the main outlets (section 1.2), and small front catchments between them are ordinary
    (recalled, not read here). Counting them as such would be honest about the structure, would need no tilt and no
    contrived whaleback staggering, and would put the bar on the trunks it was written for. It is also the
    cheaper design.
  - **Against, on realism.** The owner's goal is trellis drainage: along strike in the synclines, then across at a
    water gap. Denser outlets with short down-dip streams are the comb of parallel streams that the prototype's
    river overlay shows as its failure, and they are what the Zagros's strike-parallel Fars rivers and the Valley
    and Ridge's superimposed rivers are not (section 11.1, stage 4, with its sources marked recalled). It would
    also turn CB-R3 from a test of drainage integration into a test of where small outlets are defined, make it
    pass on a comb, and dilute CB-R2, which reads main outlets only. The structure route (staggered whalebacks) is
    the one that makes the belt look like the real ones.
  - **Recommendation, not a ruling.** Keep CB-R3 and test the structural route first. If the re-run fails on 2
    of 3 seeds, this is the choice to put to the owner, with the sheets.

- **O8. Should the rivers choose the gaps? Answered yes by Ruling KS (2026-12-15), as recommended below. (From CB-5's
  third prototype run; tried in Python the same day, section 11.8's run 4.)** Today the
  trunks are placed first, by Hovius's spacing, and the folds grow round them (Ruling KK's order). Three runs have
  now shown that the folds send the water elsewhere. The option: build the folds with sediment-floored synclines,
  route the water on that surface, take the trunks from the largest rivers that form, and pin their floors as now.
  - **For, on realism.** Real rivers leave a fold belt round fold noses and through its low places, and the synclines
    are the valleys (section 11.1, stages 4 and 5, sources marked recalled). With no trunk placed, the folds and filled
    synclines already gather half of a belt's water into 6-21 outlets, where the rule places 13-95 trunks.
  - **Against, on realism.** Some great rivers are older than the folds and cut straight across them (the Susquehanna;
    section 11.1). This order would give few of those, unless one in three is still placed as an antecedent river.
  - **What it costs.** It changes Ruling KK's order, and CB-R3b would hold by construction, so CB-R1, CB-R2, CB-R3a,
    CB-R4, CB-R5, CB-R6 and the frames would judge it.
  - **Measured (2026-12-15, section 11.8's run 4).** It meets CB-5's bars, and its drainage pattern is close to the Zagros
    and the Valley and Ridge by angle and direction. It gathers the water about half as well, and its rivers depend on the
    grid they are found on. Older rivers kept across the folds, and the trunks' own pins, both changed the pattern little.
  - **Recommendation, not a ruling.** Say yes to the order and make it simpler: the folds and their sediment first, no
    separate trunk stage and no fixed share of older rivers, and CB-8's dissection carves the rivers that form. Two
    things it must then show: that erosion keeps those rivers (the prototype stops before erosion; its pinned trunks are
    the fallback), and that they stay put when the map is zoomed (find them once on one grid and keep them as lines).
  - **The sheets:** `cartalith-native/docs/evidence/causal-belts-cb5-o8-2026-12-15/frames/real_region3200_s4242.jpg`
    (beside the two real belts) and `arms_region3200_s4242.jpg` (with and without older rivers); the weakest world is
    `real_region3200_s31337.jpg`.

Standing and not re-asked: Classic worlds later (Ruling KC D4); no new rock type (Ruling KE LD3); GF-1's 30 degree
line after the refactor (Ruling KJ).

### 11.10 CB-6's fold design: the build specification is round 4's; O10 answered as Ruling KZ (2026-12-15, round 4 2026-12-19)

From run 5 (section 11.8 item 8). `folds.py` in `cartalith-native/docs/evidence/causal-belts-cb6-shapes-2026-12-15/` is the reference
implementation. **The build specification is this table with round 4's rows (the end of this section) in place. O10 is answered as
Ruling KZ (2026-12-19), so CB-6's Rust may start.** Under `tect.belt_causal` only; the switch-off arm stays bit-identical.

**Order inside the stage.** (1) Stop `belt::fold_relief` from adding to the envelope under the switch. (2) Fill stage 3's own basins with
sediment. (3) Choose where ridges stand. (4) Strike and spacing. (5) Place the whalebacks once. (6) Draw them. (7) Fill the synclines. No
river is placed or pinned.

| # | What | Rule or constant | Source | Measured |
|---|---|---|---|---|
| 2 | Stage 3's fill | priority flood from the sea; a filled cell stands at least `grade x distance` above the cell it drains to. Grade 0.2 m/km along the axis, rising to 1.5 m/km where `E` reaches 200 m (smoothstep), 0.02 outside the zones, times 0.4-1.6 of km noise; only basins with at least half their area in belt zones | Po bed 0.11-0.28 m/km; gravel fans 1-2 m/km over 10-40 km (Dingle et al. 2020); the half and the noise are judgements. Run 3's numbers, unchanged | 0-4 closed basins a regional world, 11 on the planet |
| 3 | Where folds of the cover stand | zones fold belt, internal and retro, where `E` > 10 m, off the sea, over a detachment of shale or salt | structure: a forearc, a trench, a foreland basin and a plateau carry no fold train | ends the washboard (Ruling KR (b)); leaves forearcs bare, and they comb |
| 3 | Where thrust sheets of the basement stand | the crystalline core, the basement arches, and the three zones above where the column has no cover | judgement | helps 4242 only |
| 4 | Spacing `lambda` | 27 x the competent member, x 1.15 over salt; x 2 for thrust sheets; each whaleback's own is `lambda x N(1, 0.21)`, clipped to 0.5-1.6 | Currie et al. 1962; BR-3; the 2 is a judgement bounded by the crystalline belts' spacing (75th percentile 14-17 km); 14 +- 3 km in Fars (search summary) | 1, 1.5 and 3 read like 2 |
| 4 | Sampling rule | no ridge where `lambda` is under two cells of the map being drawn | section 11.2 | no ridge on the planet |
| 4 | Strike | across the fall of `E` (smoothed at 8 km), averaged as a direction (double angle) over 40 km; in the core and the plateau, where `E` is flat, the margin's normal with the weight of a 20 m/km slope. Not the margin's distance contour | a wedge moves down its own slope. 40 km, 8 km and the weight are judgements | without it 31337's west has 23-24 outlets, not 12-15. 15 and 80 km read like 40; 150 km does not |
| 5 | Candidates | one per 2 km square of a lattice in planet km, its draws hashed from (seed, lattice row) | lattice width a judgement: about 45 candidates to a median fold's place | - |
| 5 | Length | a chain of 1 to 12 whalebacks, each lognormal with median 20.2 km and 90th percentile 61 km, clipped to 6-200 km; each linked to the next with chance 0.7; a chain is at most 200 km | the study's Zagros ridge bodies; Kabir Kuh about 200 km (search summary); 0.7 and 12 are judgements | 0.5 and 0.85 read like 0.7 |
| 5 | Placing | longest first. Each is traced both ways from its middle in 0.5 km steps, along the strike turned by its own `N(0, 6 degrees)`, until it has its length, leaves its ground, or comes within 0.85 of the mean of the two spacings across strike (0.45 tip to tip) of a ridge already placed. One shorter than 6 km or 1.5 spacings is dropped | placing lines one at a time at a set distance: Jobard and Lefer 1997 (abstract, search). 0.85 is set so that ridges stand about one spacing apart (0.71-1.26 measured); the rest are judgements | the largest gain on the comb |
| 5 | Place once | on a grid of its own, 3.125 km, and keep the axes as lines in km. Every raster and every finer tile draws those lines | placed again from a grid twice as coarse, 17-19 % of the fold cells agree at 3 200 km | 72-90 % of big rivers keep their gap |
| 6 | Cross-section | `cos^2(pi d / 2w)`, half-width `w` 0.18-0.32 of the spacing, uniform; height times the nose `sin(pi t)^0.7` along the axis, width times its square root | runs 3 and 4, unchanged | **too narrow**: 2.5-3.1 km at the median, real belts 2.9-7.5 |
| 6 | Links | at each link the height falls to 0.35-0.65 over a 3 km Gaussian half-width | judgement | - |
| 6 | Amplitude | `min(110 m/km x lambda of the cover, 0.8 E)`, times 0.5-1.0, times `min(1, length / 2.5 spacings)`. Sheets take the cover's `lambda` here | BR-3's two constants; Zagros fold relief "typically reaches 1000 m" (Mouthereau and Yamato 2011) | 0 cells over 0.8 `E` |
| 6 | Narrow ridges | where the half-width is under one cell, draw it one cell wide and lower it in proportion | `cos^2` at a half-width of one cell sums to 1 across any grid | crests stop breaking into beads |
| 7 | Syncline fill | stage 3's fill again at 0.5 m/km, on basins with at least half their area in the zones | the Kosi megafan runs 0.8 to 0.06 m/km; run 3's grade | 0-4 closed basins |

Where ridges overlap the highest wins. `fold_m` is never negative. **Must never:** read a river; stand where `E` is 0 or in a forearc; be
placed again on a finer grid; dig a syncline below `S3`.

**Round 3 (2026-12-19), not settled either.** Scripts and sheets: `cartalith-native/docs/evidence/causal-belts-cb6-flanks-2026-12-19/`.
Step 1 measured real flanks without folds; they drain as parallel rivers and fail CB-R2 as written (O9). Two rounds of changes followed,
with the held-out seeds run once the design was frozen:

| Idea | Kept | Result |
|---|---|---|
| Wider ridges: spacing x 1.3, half-width 0.30-0.45 of the spacing, the amplitude cap unchanged | **yes**: replaces rows 4 (spacing) and 6 (half-width) above | ridges 4.4-6.1 km wide at the median (real 2.9-7.5), 12.5 km apart (real 10.9-14.1), 603-668 m high (real 138-694). No change to the comb or the contour look |
| Highs and lows of `E` along the margin's arc length, one low each 64 km, 0.10 of `E` at the divide rising to 0.29 at half-flank (medians of nine real windows) | no | the arc length jumps at concave bends and drew creases |
| The same as noise in km drawn out along the fall of `E`, no seam; also with lows spaced at half-width / 2 | no | helped the tuning worlds' bare flanks, made the held-out ones worse; with folds, inside the spread between draws |

The engine's own finished world combs as much as the smooth surface: on 31337's west, 26 big rivers against 15.

**Open, in the order to try:**

1. **O9** (section 11.9): which reading judges the comb, and whether the comb on flanks without folds becomes CB-8's. Answered as
   Ruling KX; round 4 below.
2. **The comb on flanks without folds** (CB-8's since Ruling KX (c)). Neither folds, highs and lows in `E`, the stand-in nor the engine's erosion gather it.
   Network growth was tried in Python on 2026-12-20 ("CB-8 in Python", the end of this section). It gathers every bare flank
   narrower than 117 km, and fails four that are 117-239 km wide, wider than any real bare flank measured. O11 (section 11.9).
   Thrust sheets on the wide flanks fix two of the four and leave two ("Thrust sheets on wide bare flanks", the end of this
   section); O11 is parked for the owner.
3. **The contour look.** It is unchanged by width and by the envelope. All folds take their direction from one smooth strike field.
   Erosion brings coherence into the real range (0.28-0.40 after the stand-in). Round 4 below turns the strike by smooth noise and stiffens the axes.

**Tried and dropped, do not repeat without a new reason:** folds that end together at cross-strike zones, outer folds buried by sediment,
uneven heights, wider spacing over salt (round 2's README, section 4); highs and lows of `E` by the margin's arc length or as noise
drawn out along the fall line, at 64 km or at half the half-width (round 3's README, section 3).

**Round 4 (2026-12-19): the build specification.** Scripts, tables and sheets:
`cartalith-native/docs/evidence/causal-belts-cb6-folded-2026-12-19/`. Under Ruling KX, CB-R2 is read by Hovius's ratio on
folded flanks, with the reader fixed (section 11.5's CB-R2 row). Two rounds of changes followed, then the held-out seeds.
CB-6 passes on its folded flanks except one: 1 600 km 12345 `0+`, a front across the strike, which Ruling KZ (answering O10)
takes out of CB-R2. Coherence reaches the real span only after dissection, so it is CB-8's (B1 is read on finished worlds).

**Rows that replace or join the table above:**

| # | What | Rule or constant | Source | Measured (four draws on the tuning worlds, two on the held-out) |
|---|---|---|---|---|
| 4 | Spacing `lambda` | 27 x the competent member x **1.3**, x 1.15 over salt; x 2 for thrust sheets; each whaleback's own `lambda x N(1, 0.21)`, clipped to 0.5-1.6 | Currie et al. 1962 and BR-3; the 1.3 is round 3's, which brought 7.8-10.9 km into the real 10.9-14.1 | 12.5 km at the median (per world 9.4-16.4) |
| 4 | Strike, turned | row 4's strike, then turned at every point by `15 degrees x n / (26/35)`, `n` clipped to `+-2 x 26/35` (so at most 30 degrees). `n`: unit normal values on a 30 km lattice in planet km, eased by `t^2 (3 - 2t)` between them, hashed from the world seed, salt 93 and the lattice | 15 degrees and 30 km: judgements from round B (25 degrees is wormy; a 120 km strike runs straight across bulges). 26/35 is the standard deviation of that noise. The prototype divided by the map's own, 0.727-0.743; the constant draws the same strike on every window. The clip keeps CB-F2's 35 degrees | CB-F2 0.991-0.999 of crest cells within 35 degrees of the strike before the turn; 0 rings |
| 5 | Placing | row 5's, except the axis no longer takes the local strike at each 0.5 km step: it turns toward it by `0.5 / 40` of the angle between them (a 40 km relaxation). Each fold's own `N(0, 6 degrees)` stays | 40 km: judgement (round A, round B). A fold is a gently curved whaleback that does not bend in step with its neighbours | ridge length 18.9 km at the median, 58.3 at the 90th percentile (the Zagros: 20.2 and 61). **Stale (corrected 2026-12-20):** read on the prototype whose fold numbering ran backwards, on surfaces not drained. Drained, on today's dumps: 18.4 / 69.4 km as committed, 20.4 / 72.3 km numbered tip to tip (`cartalith-native/docs/evidence/causal-belts-cb6-rust-2026-12-20/README.md` section 2) |
| 6 | Cross-section | `cos^2`, half-width **0.30-0.45** of the spacing, uniform | round 3; real widths 2.9-7.5 km | 4.55 km at the median (per world 3.6-5.5) |
| 6 | Amplitude | `min(110 m/km x the cover's lambda before the 1.3, 0.8 E)`, then as row 6: the cap does not grow with the wider spacing | BR-3's two constants, round 3 | 322-616 m at the median per world (real 138-694); 0 cells over 0.8 `E` |

Not kept, do not repeat without a new reason: `env`, `lic` and `licw` (round 3; `lic` also drew round 3's dashed seam on 31337
and the S-swirl in 71077345's core: round 4's README section 4); a stop where the axis has turned 30 degrees; each fold's own
turn at 12 degrees; the strike averaged over 120 km; the turn at 25 degrees.

**What the Rust must meet,** on `mrb_belts.rs`'s stage-5 dump (`MRB_STAGES`), at 3 200 and 1 600 km on the seeds of section
11.5, each bar with a named literal mutant. The Python is the reference for the design, not a cell-for-cell oracle: its
random draws are numpy's, so the Rust is judged on the bars and the frames.

| Bar | Number | Prototype | Mutant that must turn it red |
|---|---|---|---|
| CB-R2 | every folded flank with 3 or more transverse outlets at most 1.86 by `hk.py` (section 11.5); a front across the strike is not judged (Ruling KZ) | held out 0 of 14 over; tuning 1-2 of 46-48, all on 1 600 km 12345 `0+` | fold amplitude 0 (the bare belt: 6 of 13 folded-ground flanks over) |
| CB-R4 | at most 30 closed basins over 25 km2 inside the belt on stage 5 at 3 200 km | 5 at most | the syncline fill (row 7) skipped |
| CB-F1 | 0 fold cells where `E` is 0 | 0 | the `E` > 10 m test dropped |
| CB-F2 | at least 95 % of crest cells within 35 degrees of the strike before the turn; 0 closed crest loops | 0.991-0.999; 0 | the turn's 15 degrees to 45 |
| CB-C2(b) | `fold_m` at most 0.8 `E` on every cell | 0 cells over | 0.8 to 1.2 |
| CB-C3 | stage 5 changes no cell outside fold ground and the basins its fill takes | the folds add 0-1.8 m RMS outside the belts to stage 3's own fill (0-14.3 m) | the ground test dropped |
| B3, B5, width | pooled over the tuning worlds: ridge width 2.9-7.5 km and spacing 10.9-14.1 km at the median; ridge length within 25 % of 20.2 km at the median and 61 km at the 90th percentile (the 25 % is a judgement) | 4.55, 12.5, 18.9 and 58.3 km (the last two stale: drained 18.4 / 69.4 km, 20.4 / 72.3 km numbered tip to tip; CB-6 Rust README section 2) | spacing factor 1.3 to 1.0 (round 2: 7.8-10.9 km); half-width 0.30-0.45 to 0.10-0.15 |
| CB-R3 | as section 11.5 | not read in round 4 | as section 11.5 |
| B1 | coherence 0.18-0.60 on finished worlds, after CB-8 | stage 5: 0.68-0.90. After the stand-in: 0.32-0.60 tuning, 0.29-0.72 held out (0.66-0.72 on 1 600 km 483920, where the stand-in cuts half as far; the cause is the D8 router on slopes where the flow has not gathered, not area counted in cells: "CB-8 in Python" below; half of it, channels one cell wide are the other half: "CB-8's cell size" below) | CB-8's |
| Determinism | the same seed draws the same axes on every window and grid: the noise in planet km, the axes placed once on the 3.125 km grid (row 5) | - | the noise anchored to the map's corner |

The mutants are proposals. One that stays green means the bar cannot see that fault: choose another and say so.

**Switch-off identity.** With `tect.belt_causal` off, every output is bit-identical to today's on every test world and scale (the
harness's switch-off arm, every dump hashed). With it on and the folds left out (a harness arm), stage 5 equals stage 3's filled
surface bit for bit.

**Where it goes.** `belt::structure_at` and the stage-5 call, after the arc-core lane's `belt.rs` has landed (they edit the same
file). Opus at xhigh.

**CB-8 in Python (2026-12-20): no erosion passes every bare flank; the best is the starting point, and O11 comes first.**
Scripts, tables and frames: `cartalith-native/docs/evidence/causal-belts-cb8-erosion-2026-12-20/` (`cb8.py`, `cells.py`,
README). The question was round 4's "Next" item 2 above. Does an erosion that grows a drainage network gather a smooth bare
flank into Hovius's spacing (CB-R2 at most 1.86), and bring coherence into 0.18-0.60 at 800, 1 600 and 3 200 km? Two
rounds were run on the tuning worlds, then the held-out seeds 71077345 and 483920 at every scale, two draws each.

Every surface was drained (an ε priority flood) before it was read. This stands in for the engine's late `breach_belt_pits`.
Without it, 2-55 % of a belt drains into pits and the reader does not count that ground. Round 4's readings had that
fault: its folded-flank verdict holds once drained (0 over after the stand-in), but some bare readings move a long way.
1 600 km 12345 `0+` on the bare belt reads 0.66 before the stand-in and 0.90 after, not 1.60 and 3.28.

| Erosion (round 4's folds) | Bare flanks over, tuning + held out | Folded over | Coherence | Seen |
|---|---|---|---|---|
| none (stage 5) | 7 / 25 | 2 / 37 | 0.48-0.89 | straight D8 rivers on the filled flats |
| the stand-in (`orogen_dissect`) | 7 / 24 | 0 / 36 | 0.25-0.77 (5 of 12 held out over 0.60) | keeps the folds; hatches steep flanks with straight parallel gullies |
| stream power in km, no uplift | 4 / 10 (tuning) | 0 / 17 | 0.26-0.53 | a comb of radial trenches |
| network growth, the folds rising with the belt | 2 / 7 (tuning) | 5 / 18 | 0.22-0.55 | dendritic, but it cuts across the folds |
| **network growth, the folds kept** (`grow+K=2+D=0.5+keep=1`) | 6 / 23 | 1 / 34 (Ruling KZ's flank) | 0.24-0.69 (17 of 20 in span) | the folds kept, trellis between them, dendritic valleys on the coastal flanks |

**The candidate.** Stream power `dh/dt = U - K A^m S + D lap h`, with area in km² and lengths in km, n = 1 (implicit, Braun
and Willett 2013), and m = 0.5, so `K t` (2) and `D t` (0.5 km²) mean the same at every scale. The rules:
- routing is a priority flood rebuilt every step, over 120 steps;
- every free cell starts on the belt-free ground and is lifted back to its surface over the run (Castelltort and Simpson
  2006; Willett et al. 2014), with the folds and the syncline fill standing from the start;
- no cell is cut below `min(S, 10 m)` (`OrogenTuning::floor_m`).

**What it does not do:**
- **Four bare flanks, 117-239 km wide, stay over** (2.0-2.47). Every bare flank narrower than 117 km passes. Real bare
  flanks that read are 97-107 km wide, and every wider real flank is folded and has no reading. That question is O11.
- **One bare flank it breaks:** 1 600 km 71077345 `1+`, from 0.91 to 2.41. The southern half drains in short coastal streams
  that stop short of the divide, so the counted outlets cluster on the inner bay.
- **It is not grid-independent, and neither is any erosion tried, the stand-in included.** On a synthetic flank, half the
  cell size cuts 0.55-0.75 as deep. At m = 0.5 the coefficient is scale-free even in cells. The cause is the router: a
  cell on a slope where the flow has not gathered drains a strip one cell wide. Round 4's "counting in cells" names the
  wrong cause. Multiple flow directions do the same (0.58-0.59 at the median, 2026-12-20, "Thrust sheets on wide bare
  flanks" below): any router gives such a cell its own width.

**Rock (section 11.8's row):** CB-C2 (d) reads 0.18 with limestone crests, 0.125 with sandstone and 0.39 at contrast 1.0;
the permuted controls are under 0.005. The kill condition is not met for carbonate cover.

**Next, in order:**
1. O11.
2. Then, by its answer, the width rule in CB-2/CB-3 or thrust sheets on wide flanks in CB-6. Either is a Python round first,
   re-read with this candidate. Thrust sheets: run 2026-12-20, below.
3. A router that spreads flow on hillslopes (multiple directions or D-infinity), measured with `cells.py` before CB-8's
   Rust. Multiple directions: run 2026-12-20, below; it moves neither the grid dependence nor `1+`.
4. CB-8's contrast, set on CB-7's real rock map.

CB-8 has no build specification yet. The candidate's constants above are its starting point.

**Thrust sheets on wide bare flanks in Python (2026-12-20): two of the four failures fixed, three flanks over 1.86, O11
parked for the owner, no build specification.** Scripts, tables and frames:
`cartalith-native/docs/evidence/causal-belts-cb6-sheets-2026-12-20/` (`sheets.py`, `why1.py`, `fronts.py`, README). It
tests Fable's advice on O11 (option 2, section 11.9).

The sheets are round 4's whalebacks at twice the cover's spacing (row 4's thrust sheets), with lengths scaled by the same 2
(median 40.4 km, at most 400). They are placed on a bare flank's own ground from half its half-width out to the front,
where the half-width is at least 110 km, and never on ground round 4 already folds. `o8.syncline_fill` between them is the
wedge-top basin (DeCelles and Giles 1996). Then CB-8's candidate (`grow+K=2+D=0.5+keep=1`) erodes them, and every surface
is drained before it is read. With the sheets off, the build rebuilds round 4's surface (bit for bit on the bare surface,
within one float32 step on a folded one) and reproduces CB-8's reading.

| Flank | CB-8's candidate | With the sheets |
|---|---|---|
| 3 200 km 31337 `0+` | 2.15 | **1.17** (1.16-1.66 at a threshold of 90-130 km) |
| 800 km 71077345 `0-`, three surfaces | 2.0-2.01 | **1.64** (1.71-1.81 at 90 and 130 km) |
| 3 200 km 12345 `2+` | 2.47 | 2.46 |
| 1 600 km 71077345 `1+`, three surfaces | 2.41 | 2.26-2.41 |
| 1 600 km 483920 `0+`, held out, draw 1 | 1.15 | **2.99** |

- **The rest:** every other bare flank that reads stays under 1.86. Three lose their reading (fewer than 3 transverse
  outlets). No folded flank's reading changes. B13a and B13b are 0 on every line.
- **Coherence:** unchanged on the fold ground. On the sheets after erosion it reads 0.27-0.35 at 3 200 km, 0.24-0.52 at
  1 600 km, and 0.42-0.75 at 800 km, over 0.60 on two 800 km worlds.
- **12345 `2+`:** 11 of its 16 transverse outlets drain into seas enclosed by land, and 59 % of its outer half is already
  folded or sheeted.
- **The `1+` regression is inherited drainage.** The candidate ends with the outlets of the ground it starts from (crest
  outlets at 391-448 km of a 755 km flank, against 82-741 at stage 5). Letting 75 % of the rise stand from the start
  (`cb8.py`'s new `pre=0.75`) reads 0.89; 25 % reads 2.34. `pre` was run on that flank only.
- **Multiple flow directions (Freeman 1991, `cb8.py`'s new `mfd=1.1`)** read `1+` at 2.21. In `cells.py` half the cell
  size still cuts 0.58-0.59 as deep at the median, against D8's 0.55. On a slope where the flow has not gathered, the area
  per cell scales with the cell size under any router.
- **Width does not separate the failures:** three bare flanks 124-168 km wide at their outlets pass under the candidate.

Frames, opened (README section 7): on 31337's west the sheets stay as long ridges along strike after erosion, with a
trellis between them where the candidate drew straight coastal streams. On 12345's worst and the held-out 483920 they are
low and hard to see.

**Next:** O11, with this round's split of the four failures (section 11.9). `pre` is a CB-8 item, to run on every flank
before it is taken.

**Early uplift (`pre`) on column 4, in Python (2026-12-20, Ruling LA (c)): no value fixes 71077345 `1+` without
regressing a passing flank; no build specification.** Scripts, tables and frames:
`cartalith-native/docs/evidence/causal-belts-cb8-pre-2026-12-20/` (`pre.py`, README, `results/tables.md`). Column 4 is
stage 5 + the sheets (`sh=110+in=0.5+long=1`) + CB-8's candidate. `pre` 0.25, 0.5 and 0.75 were each applied to every
flank: the eight tuning worlds first, then the held-out 71077345 and 483920 at three scales on three surfaces.

| | column 4 | `pre` 0.25 (chosen on the tuning worlds) | 0.5 | 0.75 |
|---|---|---|---|---|
| 1 600 km 71077345 `1+`, three surfaces | 2.26-2.41 | 1.93-2.19 | 1.95-2.05 | **0.89** |
| 3 200 km 12345 `2+` | 2.46 | 2.72 | 2.62 | 2.55 |
| 1 600 km 483920 `0+`, held out, draw 1 | 2.99 (4 outlets) | 2.25 (5) | 2.25 (5) | 2.25 (5) |
| passing flanks taken over 1.86 | - | none | 3 200 km 31337 `0+` (2.18), 800 km 12345 `1-` (1.99) | 800 km 12345 `0-` (1.93) and `1-` (1.99) |

- **`pre` 0.75 fixes `1+`** but takes two folded 800 km flanks over the bar. Both were already near it in column 4 (1.76 and
  1.82), on 4-6 outlets.
- **`pre` 0.25 regresses nothing** and fixes nothing held out. The value was chosen by a rule written before the held-out
  seeds were read.
- B13a and B13b are 0 everywhere. Coherence on the fold ground stays in span on every tuning surface and on 15-16 of 18
  held-out ones.
- 12345 `2+` keeps 10-12 of 15-17 outlets on enclosed seas at every `pre`.
- **Asymmetric sheets** (forelimb 0.35 of the width, the engine's `belt::FORELIMB_SHARE`; a fault-bend fold's forelimb is
  the steeper, Suppe 1983) change no verdict at `pre` 0.25. 800 km sheet coherence stays at 0.68-0.77.
- **That coherence follows the erosion's depth:** `K t` 4 at 800 km (a median cut of 210 m against 72 m) reads 0.42, with
  no CB-R2 change on that world. That is CB-8's grid dependence, not the sheets' shape.
- **The straight ruled river strokes in the frames are the frames' D8 over planar ground**, mostly off the belt, not
  valleys in the surface. On the eroded belt the few left are channels the erosion's D8 cut.

The numbers for the owner's two open points are in section 11.9 (O11).

**CB-8's cell size, and column 4 re-read with it, in Python (2026-12-20, Ruling LA (e) and (f)): the depth is fixed, `1+`
is not; no build specification for CB-8.** Scripts, tables and frames:
`cartalith-native/docs/evidence/causal-belts-cb8-cells-2026-12-20/` (`cellsize.py`, `col4.py`, `spread.py`, `seas.py`,
README, `results/tables.md`); the new erosion options are in `causal-belts-cb8-erosion-2026-12-20/cb8.py`. Ruling LA (f)
put the scale-independent erosion first and made CB-R2's 1.86 bind only on flanks with 6 or more transverse outlets
(3-5 by eye).

**Why the candidate depends on the cell** (the synthetic flank of `cells.py` at 1.5625, 0.78 and 0.39 km):
- On slopes where the flow has not gathered, a D8 cell drains a strip one cell wide. On a plane the candidate cuts 0.72
  and 0.70 as deep at each halving; a floor on the area of a strip `lam` km wide brings the plane to 1.005 and 0.97.
- With noise the flow gathers into channels one cell wide, so a river's volume per km grows with the cell. `lam` alone
  reads 0.70 and 0.69. Perron, Dietrich and Kirchner (2008)'s length `(D/K)^(1/(2m+1))` is 0.5 km for this erosion, at
  or under every map cell (0.39-1.56 km), so the grid sets where valleys stand.
- A channel-initiation threshold in km² (Montgomery and Dietrich 1988, 1992) leaves the ratio at 0.78 and 0.86 with a cut
  of about 10 m.

**The fix: the drainage area found on a fixed 1.5625 km network grid** (`net`, the 3 200 km map's cell, anchored to the
map's cell 0; the identity at 3 200 km). Each fine cell takes its block's area; the cut uses the fine slope. `smooth`
interpolates `A^m` between block centres.

| At half the cell size | Candidate | `net` | `net+smooth` |
|---|---|---|---|
| Median cut ratio, bar 0.9-1.1 (synthetic; four real worlds) | 0.52-0.56; 0.50-0.58 | 1.01-1.03; 0.99-1.015 | 0.98-1.07; 0.92-1.04 |
| Coherence change, tolerance 0.06 (the draw-to-draw 90th percentile) | 0.05-0.16 | 0.01-0.06 | 0.01-0.08 |
| CB-R2 change within 0.36 (the same percentile), flanks | 12 of 13 | 10 of 12 | 9 of 12 |

The candidate's network already agrees between cell sizes about as well as two draws do; what depends on the cell is the
depth, and coherence with it. Rejected: `lam`, a valley-floor filter, sharing the block's area by the cells' own, the
threshold (README section 3).

**Column 4 re-read** (sheets numbered tip to tip; tuning worlds, then 71077345 and 483920 held out). `net+smooth` is named
the round's erosion, chosen on the tuning worlds and the frames before `net` was read held out; `net` is reported beside
it:

| | Committed column 4 | `net` | `net+smooth` | with `pre` 0.25 | with `pre` 0.75 |
|---|---|---|---|---|---|
| 1 600 km 71077345 `1+`, three surfaces | 2.26-2.41 (6) | 2.20-2.32 (6) | 1.96-2.05 (5) | 1.94-2.05 (5) | 1.34-2.40 (6-7) |
| 3 200 km 12345 `2+` | 2.46 (12) | the same (identity) | the same | 2.72 (13) | 2.55 (14) |
| Binding fails on the tuning worlds, bare + folded | 1 + 0 | 1 + 1 (800 km 12345 `0-`, 2.11 on 6) | 1 + 0 | 1 + 1 (800 km 4242 `0+`, 1.96 on 8) | 1 + 1 (4242 `0+`, 2.25 on 9) |
| Binding fails held out at 800 and 1 600 km | 3 (`1+`) | 5 (`1+`; 800 km 71077345 `0-`, 1.87 on 9, twice) | 0 (4 over on 4-5 outlets, for the eye) | 0 | 3 (incl. 800 km 71077345 bare `0-`, 1.93 on 11) |

- **`1+` is not fixed.** Its kept outlets sit within 391-450 km of a 755 km flank on every arm (spread 0.07-0.08): only
  the middle bay's catchments reach the divide. Under `smooth` it has 5 outlets, so it is judged by eye.
- **`pre`, re-tested after the fix, is still not adoptable.** 0.75 no longer fixes `1+` (before the fix: 0.89 on all
  three surfaces).
- **12345 `2+`** keeps 9-11 of its 14-16 transverse outlets on seas enclosed by land (`frames/seas_region3200_s12345_2plus.png`).
- **Coherence at 800 km comes into span with the depth.** On the sheets, 31337 reads 0.74 to 0.39; held out, 0.43-0.71
  to 0.29-0.41. B13a and B13b are 0.
- **The sheets' forelimb (0.35)** changes no binding verdict.
- **Real outlet spread** by our reader: 0.65-0.98 on the flanks that read (Peru 0.98, the Sierra Nevada 0.85, Chile
  0.81, the Himalaya 0.74, the southern Alps 0.65 or 0.39 by its own front line). Ours: passing median 0.80, failing
  0.07-0.18.

**The cost, for the owner:** at 800 and 1 600 km the erosion draws the 3 200 km map's network. No channel narrower than
1.5625 km is placed; `net` draws steps at its blocks' edges and `smooth` the coarse D8 trunks as straight trenches
(`frames/zoom_region800_s31337.png`). Erosion detail below 1.5625 km must come from another pass (BR-6, `LOD_DETAIL_SCOPE.md`).

**Next:** the owner's choice between `net` and `net+smooth` and on the detail pass; `1+` stays open (O11). 12345 `2+` is
judged by eye for now (Ruling LA (h)). Under that ruling `net+smooth` has no binding failure on any design surface, tuning
or held out. The one left at 3 200 km is 71077345 `2-` on the `none` control (2.02 on 8, every arm, the committed column 4
too). Early uplift was re-tested here as Ruling LA (i) asked, and is not adopted.

**Thrust sheets on wide bare flanks: the build specification (draft, 2026-12-20; written under Ruling LA (e), its content
reviewed in the owner's place, Ruling LA (o); forearc accepted, Ruling LA (p)).** Fable's advice item 6 (section 11.9, O11); Ruling LA (e) confirmed column 4 and
let the sheets be specified behind a switch. **The CB-R2 verdict is deferred to CB-8**: the sheets are judged here on structure, and the bare flanks' CB-R2 is read on
the finished world once CB-8's erosion is settled. The design is `sh=110+in=0.5+long=1+fl=0.35`
(`cartalith-native/docs/evidence/causal-belts-cb6-sheets-2026-12-20/sheets.py`, with the forelimb of
`../causal-belts-cb8-pre-2026-12-20/`), numbered tip to tip.

**The prototype's numbering fault is fixed in this lane's copies.** `k6._place2`, which places the sheets, numbers each axis's
forward half backwards (the CB-6 Rust lane's finding, `cartalith-native/docs/evidence/causal-belts-cb6-rust-2026-12-20/tools/tfault.py`).
The cell-size round (`cartalith-native/docs/evidence/causal-belts-cb8-cells-2026-12-20/col4.py`) swaps in that lane's fixed
`drv.fixed_place2` before any sheet is placed, so every sheet it reads is drawn tip to tip. The Rust `belt::structure::place`
already numbers that way. The committed sheet rounds (`causal-belts-cb6-sheets-2026-12-20/`, `causal-belts-cb8-pre-2026-12-20/`)
keep the old numbering. Tip to tip moves one reading there: 3 200 km 31337 `0+` reads 1.61 on 5 outlets, not 1.17 on 4; with the design's forelimb, 1.17 on 4 (still
under 1.86); no verdict changes.

**Where it goes.** `belt::structure`, as step 5b: after the folds are placed (step 5) and before the syncline fill (step 7),
which then runs over folds and sheets together. Behind a new hidden §7p switch under `tect.belt_causal` (name the build's
choice), off at both boundaries until the owner says. Read only when `tect.belt_causal` and `tect.belt_folds` are both on. **Built 2026-12-20 as `tect.belt_sheets`** (hidden, `params::NOT_OFFERED`; `StructureInputs::sheets` carries it). `StructureInputs` gains `boundary_type: &[u8]`. `Structure` gains `sheet_m: Vec<f32>`, `sheet_axes: Vec<AxisPoint>` and `sheet_ground: Vec<bool>` (S3's mask, the one a finer tile reads under "Determinism"; all three empty with the switch off). `fold_m` and `axes` stay the folds' alone, so CB-6's CB-F2 and loops read as today. `mrb_belts` dumps `<stem>.sheet.f32` (arm suffix `+sh`, e.g. `c0+sh`), with `<stem>.sheetground.u8`, the sheets' traced lengths `<stem>.sheetlen.json` and stage 5 in the field's own units `<stem>.s5u.f32` for bit-for-bit comparisons between arms (`cartalith-native/docs/evidence/causal-belts-sheets-rust-2026-12-20/README.md`). CB-7 reads sheet ground as thrust sheets through `BeltEnvelope::structure.sheet_m`. CB-8's `keep` lifts the folds-off stage 5, so the sheets stand from the start like the folds.

| # | What | Rule or constant | Source |
|---|---|---|---|
| S1 | A flank | each belt cell (`E` > 1 m, `flank.geometry`'s `p1.E_MIN_M`, on land) takes its nearest margin cell (KD tree in cells, east-west wrap on a world). Margins: the 8-connected pieces of `btype` COLLISION (1) and SUBDUCTION_OC (2) cells with at least 8 cells (ARC_OO carries no flank and no sheets). Arc length `s`: geodesic distance in km (8 neighbours, diagonal √2·c) from the piece's cell farthest from its first cell in row-major order. Normal: the principal axis of the piece's cells within max(6 cells, 75 km), turned a quarter turn and oriented so the tangent follows increasing `s`; (0, 1) with fewer than 3 cells. `d` is the cell's offset from that margin cell projected on its normal, in km. Station `b = floor(s / 50 km)`. Divide: per station with 5 cells or more, the median `d` of the cells whose `E` is at least 0.9 of the station's highest; other stations take `np.interp` by station index (constant past the ends); the divide is constant within a station. `rel = d − divide`; `rel == 0` is on neither side. Own ground: the piece's cells connected (8 neighbours, wrap joins the edges) through the piece's cells to a cell with `|rel| < c`. Half-width: per station and side, the 98th percentile of `|rel|` over own ground (5 cells or more), stations over 2 cells kept, interpolated linearly at `s/50 − 0.5` (constant past the ends). Sheet ground (S3) additionally needs `E > 10 m`. Bar: the Rust sheet ground agrees with `sheets.ground` on the same stage-3 dump on at least 99 % of the union of the two (no random draws, so it is an oracle); mutant: the divide taken over all of a station's cells. | the reader's own geometry (`flank.geometry`, `hk.geometry`), so a sheet stands on the ground CB-R2 reads. A port of about 100 lines of Python |
| S2 | A bare flank | under half its own ground in the zones where stage 5 places ridges (`FOLDED` and `SHEETS`) | the reader's rule (`cb8.shares`, `k6.main`) |
| S3 | Sheet ground | a bare flank's own ground where its half-width is at least **W0 = 110 km**, from **0.5** of the half-width off the divide out to the front; `E` > 10 m, off the sea, never in `FOLDED` or `SHEETS` | W0: a judgement just above the real bare flanks that read (97-107 km), between the real bare flanks that read (≤ 107 km) and the failing flanks (≥ 117 km); 31337 `0+` reads 1.16–1.66 at 90–130 km; the threshold is post hoc (Fable). The outer half: a judgement, the wedge grows at its front (Davis, Suppe and Dahlen 1983). Sheet ground is 99–100 % FOREARC on 31337 (3 200 and 800 km), 483920 and 71077345 at 1 600 km, and 66 % NONE on 3 200 km 12345 (review 2026-12-20). This departs from round 4 row 3 (no fold train on a forearc) on purpose (Ruling LA (p)): imbricate thrust sheets of a subaerial accretionary prism (Makran, the Olympic Mountains; Davis, Suppe and Dahlen 1983), not a foreland belt. Ruling KR (b) is read by bar "Low ground" below |
| S4 | Spacing | `SHEET_K` (2) x `WIDE_K` (1.3) x BR-3's wavelength (27 x the competent member), each sheet's own `x N(1, SPACING_SD)` clipped to `SPACING_CLIP`: the basement sheets' rule, unchanged | round 4's row 4 |
| S5 | Length | `LEN_MED_KM`, `LEN_P90_KM`, `LEN_KM`, `CHAIN_KM` and `MIN_KM` times `SHEET_K`: median 40.4 km, 90th percentile 122 km, clipped to 12-400 km, a chain at most 400 km, the shortest kept 12 km. `ASPECT_MIN` and the aspect lowering (`o8.FULL_ASPECT`) are in spacings, so unchanged | a sheet is a fold scaled `SHEET_K` times in plan and keeps the fold's aspect (sheets round 2); the Lewis thrust sheet runs about 450 km along strike (section 2.1) |
| S6 | Strike, candidates, placing | the folds' strike field (row 4, turned by row 4's wobble), lattice, relaxation and closest approach, unchanged; a second greedy pass over candidates on sheet ground only, with its own draw salt (the prototype's `folds.draws` salt 66 + 20 + k against the folds' 66 + k); numbered tip to tip. The sheet pass is a separate `whalebacks` call: its packing set starts empty (folds are not obstacles) and its ground is the S3 mask sampled at the placing grid's pick cells. Rust salt `SHEET_CANDIDATE_SALT = 86` (arbitrary; the prototype's 66 + 20 at draw 0). Unscaled: `LATTICE_KM` 2, `STEP_KM` 0.5, `TURN_DEG` 6, `RELAX_KM` 40, `SADDLE_KM` 3, `PACK`, `TIP_GAP`, `ASPECT_MIN`, `FULL_ASPECT` | round 4's rows 4 and 5 |
| S7 | Cross-section and height | round 4's row 6: `cos^2`, half-width 0.30-0.45 of the sheet's spacing, height `min(110 m/km x the cover's wavelength before the 1.3, 0.8 E)` times 0.5-1.0 and the nose | round 4 |
| S8 | Forelimb | per sheet, the unit fall `u` of `E` smoothed by a Gaussian of `FRONT_KM` (the engine's `gauss_blur` at 1.6 × the standard deviation, as the strike uses), read at the axis point's cell. A cell at offset `p` from the axis point has `s = p·u` and distance `sqrt(|p|² − s² + (s/k)²)`, with `k = 2·FORELIMB_SHARE` where `s > 0` and `2(1 − FORELIMB_SHARE)` otherwise; reach 1.3 half-widths. Where `|∇E_s| ≤ 1e-9`, symmetric. Salt columns are asymmetric too. | judgement (`belt::FORELIMB_SHARE`, labelled judgement); Fable's 'steep front limb' note, Ruling LA (c); Suppe 1983. |
| S9 | Joining | the sheet field is clipped to the sheet ground; with the folds, the higher wins; then step 7's syncline fill over both, unchanged | sheets round 1 |

**Must never:** read a river; stand on fold ground, on a folded flank, where `E` is 10 m or lower, or on the sea; lower a cell;
change a cell outside sheet ground and the basins step 7's fill takes; be placed again on a finer grid; run on the parity path.

**What the Rust must meet,** on `mrb_belts.rs`'s stage-5 dump, at 800, 1 600 and 3 200 km on section 11.5's seeds and the
held-out 71077345 and 483920, each bar with a named literal mutant:

| Bar | Number | Prototype | Mutant that must turn it red |
|---|---|---|---|
| Switch-off identity | the sheets' switch off: stage 5 bit-identical to today's; `tect.belt_causal` off: every output bit-identical (par_test) | `sheets.py`'s `off` rebuilds round 4's surface (bit for bit bare, within one float32 step folded) | the sheets' switch ignored (sheets built whenever the folds are). The `tect.belt_causal`-off half needs no mutant: `build_structure` is unreachable there |
| No sheet on fold ground | 0 sheet cells in `FOLDED` or `SHEETS`, on a folded flank, at `E` of 10 m or lower, or on the sea | 0 | the ridge-zone exclusion dropped |
| CB-F1 | 0 sheet or fold cells where `E` is 0 | 0 | the 0.8 E cap removed from the sheet height and S9's clip dropped together. The `E > 10 m` test cannot reach `E = 0` (0 cells on three worlds): its mutant belongs to "No sheet on fold ground" (E ≤ 10 clause: 25–338 cells) |
| CB-C2(b) | sheet and fold height at most 0.8 `E` on every cell | 0 cells over | 0.8 to 1.2 |
| CB-R4 | **as restated by Ruling LA (u), 2026-12-20:** the area of the closed basins over 25 km2 touching sheet ground, sheets on minus sheets off, at most 0 (a sheet that splits a basin passes; a new hollow fails); 12345 judged by eye (Ruling LA (ad)). As first written: their count at most 0; the belt-zone count stays at most 30 | 0 on 3 200 km 31337, 483920, 71077345; 34 vs 36 on 12345; belt-zone count 1–4 | the sheets joined after step 7's fill (27 / 93 / 67). The belt-zone reader cannot see the sheets (zones 2, 9, 4, 6, 5, 3 only) |
| Forelimb | **as restated by Ruling LA (t), 2026-12-20: on cells where `sheet_m` is over 50 m** (lower sheets are invisible on the map); 12345 judged by eye (Ruling LA (ad)). As first written: on the sheet field (`sheet_m` before the fill), cells over 1 m with a fall: the mean of −∂h/∂u where it is negative over the mean of ∂h/∂u where it is positive, `u` as in S8, at least 1.25 per world (judgement between the prototype's 1.41–1.55 and the symmetric mutant's 0.91–0.97, review 2026-12-20) | 1.41–1.55 | `FORELIMB_SHARE` 0.35 to 0.5 |
| Sheet ground | where W0 decides it: 800 km 12345 `1+` (median half-width 91 km) has sheet ground at W0 90 and none at 110 | `results/grounds.jsonl` of the sheets round | W0 110 to 90 |
| The sheets exist | sheet-ground cells within 1 % of the prototype (3 200 km 31337, 44 603; 800 km 31337, 73 800; 1 600 km 483920, 109 390); sheets placed within 25 % (62 / 9 / 41–44); placed length median and 90th percentile pooled within 25 % of the prototype's (per world 36.5–53.5 and 85–164 km); CB-F2 on sheet crests at least 95 % within 35° | the prototype's counts as listed | `SHEET_K` 2 to 1; the length scaling dropped |
| Low ground | sheet cells over 20 m where `E` < 100 m: report per world (prototype: 3 200 km 12345, 786; 31337, 16 at 3 200 km and 0 at 800 km), judged on the frames under KR (b) | as listed | S3's `E > 10 m` test dropped |
| CB-C3 for the sheets | stage 5 changes no cell outside sheet ground, fold ground and step 7's basins | 0 | S9's clip dropped (587–1 356 cells over 50 m) |
| Clip edges | report the land-edge pairs where a sheet stands over 100 m (prototype 406–531 per world, p99 287–750 m) and frame them at x4; S9's clip leaves cut lenses, not plunging noses (a known look cost, open) | as listed | - |
| B13a, B13b | B13a within 0.005 and B13b within 15 % of the sheets-off arm with the folds on. Structural: the sheets stand on land only | 0 and 0 on every line | S9's clip and the sea guard both removed |
| CB-R2 | **deferred to CB-8**: every bare flank read on the finished world | column 4 with CB-8's candidate: see "CB-8's cell size" above | - |
| S8's reach (a guard, 2026-12-20) | on a synthetic flank at an 800 km map's cells, no backlimb cell beside a cell no lens reaches stands over 3 % of the tallest sheet (a judgement: a lens of 10 cells' half-width ends at most 1.5 % of its crest) | - | the reach as 1 (`reach1`) |
| S9's join (a guard, 2026-12-20) | where a fold's and a sheet's lenses overlap, stage 5 stands exactly the higher over the folds-off surface, never under it | - | the sum (`join_sum`) |
| S1's wrap (a guard, 2026-12-20) | on a world map, a flank moved across the seam keeps its sheet ground cell for cell | - | the margin's images across the seam dropped (`world_wrap`) |

**Outside the belts.** With the switch on, stage 5 changes only sheet ground and fill basins. The finished world changes farther out through the sea-level solve, the levelling and the rivers (CB-6 verifier 2026-12-20: far land ×0.9994, sea level 0.4–0.8 m, 414–568 cells crossing the coast within 1 m, 430–1 398 river cells). This is expected, read only through B13 and reported, not barred.

**Determinism.** Sheet ground is per map. S1 reads the map's own raster, so a window that crops a margin moves its stations and its sheets. Round 4's 'same axes on every window' holds for the candidates' draws only. A finer tile draws the map's sheet axes and its ground mask (nearest); it never re-runs S1–S3.

**Built 2026-12-20** (`cartalith-native/docs/evidence/causal-belts-sheets-rust-2026-12-20/README.md`, 15 worlds): S1 agrees with `sheets.ground` on 99.57-100 % of the union; every other bar is met except two, as written, on worlds the prototype figures above did not cover: the Forelimb on 12345 (0.951 at 3 200 km, 0.991 at 1 600 km; the prototype on the same dumps 0.98 and 1.126), where the sheets stand low on flat zone-NONE ground, and CB-R4 +1 on 1 600 km 31337 (a lake basin split in two, its area down). The 800 km 31337 ground figure above (73 800) was read on an older stage 3; the prototype on today's dump reads 88 611. S2's share is compared unrounded (`cb8.shares` rounds to two decimals; no flank of the 15 lies between). Both bars are the owner's to keep or restate. **The owner restated both the same day** (Ruling LA (t), (u), (ad); the sheets README section 4). Under them every world but 12345 passes. The forelimb on sheets over 50 m reads 1.348-1.524, and 3 200 km 12345 reads 1.02-1.11 (the prototype 1.108). The basin area on sheet ground does not grow, except on 1 600 km 12345 (+70 km², two zone-NONE basins merge). 12345 is judged by eye on the frames. **Three guards were added after the verifier** (2026-12-20; the rows above): S8's reach, S9's join and S1's wrap. Before them, the mutants `reach1`, `join_sum` and `world_wrap` were green against every test, and each now turns red alone.

The mutants are proposals; one that stays green means the bar cannot see that fault: choose another and say so. The Python is the
reference for the design, not a cell-for-cell oracle (numpy's draws). **Opus at xhigh; reviewed in the owner's place, Ruling LA (o); forearc accepted, Ruling LA (p).**

**CB-8's build specification, rock-free (2026-12-20; Ruling LA (e), (f), (h), (i), (l)-(n)).** Written from the text of the
rounds above ("CB-8 in Python", "CB-8's cell size") and their READMEs, not from their arithmetic:
`cartalith-native/docs/evidence/causal-belts-cb8-erosion-2026-12-20/` (`cb8.py`'s `grow`, `net_area`) and
`../causal-belts-cb8-cells-2026-12-20/`. The erosion is the candidate `grow+K=2+D=0.5+keep=1` with the drainage area found on
the fixed network grid, smoothed between blocks (`net=1.5625+smooth=1`, Ruling LA (l)). CB-7's rock is later: no rock term.

**Where it runs.** In the orogen relief stage (`generate_terrain_inner`, after the substrate, before volcanism), only where
`tect.belt_causal` is on, a causal belt is drawn and `tect.orogen_relief` is on (the `+nr` ablation stays "no relief stage").
Off, every statement is today's by control flow. On:
1. The relief's gully term is held off every drawn zone (CB-0 held it off the folded and flat zones only): the core, the
   plateau and the forearc lose it too. Every Python reading was taken on surfaces with no gully term; O5 (gullies in the
   crystalline core) stays the owner's, to judge on this build's frames, and keeping them is one line (the zone code the
   relief reads).
2. Today's dissection (`orogen_dissect`, the stand-in) is pinned on every cell a causal zone covers. It still dissects the
   belts the causal pipeline does not draw (rifts, transforms, full-tier island arcs), as before.
3. CB-8 (`belt::dissect`) erodes the causal belt's ground. It replaces the stand-in there; it does not extend it. Its
   ground is the drawn zones and a fade `FADE_KM` (20 km) wide beyond them (D12, Ruling LA (ac)). Steps 1 and 2 stay on
   the zones, so in the fade band the gully ramp and the stand-in act as before and CB-8's fading cut lies over them.

The late breach (`breach_belt_pits`) still drains what is left; the Python's ε fill stood in for it.

| # | What | Rule or constant | Source |
|---|---|---|---|
| D1 | Ground it moves | D12's share over 0 (under `FADE_KM` from a drawn zone cell and, since 2026-12-21, under `FADE_KM` from a cell with `E` over `E_TOE_M` (10 m): the toe's fall, D12's row), at or above the relief stage's sea level, never the first or last row, nor the first or last column unless the map wraps. Every other cell is fixed and drains nothing into the run. **Changed 2026-12-21** (owner "Fix both now", the CB-8 evidence README's section 15): `E` over 10 m was the gate, and the carving stopped dead at the toe inside the zones (the foreland basin and trench have `E` 0), a median 66 m escarpment on 800 km 71077345; and the edge cells, the run's outlets, are now open to the creep (a rim cell over the sea with a share is read as the cell itself) and take their inward neighbour's cut after the run (`dissect::edges`) | the stand-in's pins in the Python (`cb8.free_mask`); the wrap is this build's (the Python never ran a world map); the fade's bound is Ruling LA (ac) |
| D2 | The law | `dh/dt = U - K A^m S + D lap h`, area `A` in km², slope `S` and the step to the receiver in km, `n` = 1 solved implicitly in downstream order, `m` = 0.5, so `K t` is a pure number and `D t` is in km². **The receiver's base level** is its height, except a fixed receiver under the sea (the ocean, as D13 leaves it), which stands at the sea: `max(h_r, sea)` (2026-12-20) | Howard 1994; Perron, Kirchner and Dietrich 2009; Braun and Willett 2013 (README section 2); the base level is Ruling LA (ag) (1): the sea floor's depth pulled coastal cells to D10's floor even at a fade of 0.01 (on 1 600 km 4242, rows 719-720, column 819: the cut changed by 182 m across the 20 km line, a 172 m step; README section 13) |
| D3 | `K t`, `D t`, steps | 2, 0.5 km², 120 equal steps | 2 and 0.5: rounds 1 and 2 on the tuning worlds (judgement, frozen before the held-out seeds); 120: the synthetic flank cuts the same at 480 (judgement) |
| D4 | Routing, every step | a priority flood (Barnes et al. 2014) from the fixed cells that touch the ground, ties first in first out; each cell drains to its steepest strictly lower neighbour on the filled surface (diagonals at √2), else to the cell it was flooded from | `cb8._route` |
| D5 | Where it rises from (`keep`) | each cell starts at its stage-5 height less its rise and is lifted back at a steady rate, `rise / 120` before each step. The rise is the stage-5 surface with the folds left out (stage 3 filled) less the belt-free ground, never negative; the belt-free ground is the join with no envelope where the join stands a cell on its ground (`belt::join_envelope`'s ground cells), elsewhere the cell's own surface, which then only erodes. So the folds, their syncline fill (and later the thrust sheets) stand from the start and only what the envelope and stage 3's fill added rises | Castelltort and Simpson 2006; Willett et al. 2014 (`grow`, `keep=1`; README section 3, round 2) |
| D6 | Early uplift | none (`pre` 0) | Ruling LA (i): re-tested after the scale fix, not adopted |
| D7 | The network grid (`net`) | the drainage area is found on blocks of `k` x `k` cells, `k = round(1.5625 km / cell)`, anchored to the map's cell 0, where `k` > 1: each block's height the mean of its cells, free where more than half its `k²` cells are; blocks routed as D4 (not wrapped) and summed at `(k cell)²` km² a block | Ruling LA (l); the 3 200 km map's cell, so it is the identity there and on any coarser map (the planet's 19.6 km cells) |
| D8 | Between blocks (`smooth`) | `A^m` interpolated bilinearly between block centres (a cell at `(y + 0.5) / k - 0.5` in block rows, clamped to the outer centres); a block off the ground first takes its nearest free block's value | `cb8.net_area`'s `smooth`; owner's choice (Ruling LA (l)) |
| D9 | Creep | explicit, 4 neighbours, a neighbour off the map counting as the cell itself, in sub-steps of at most 0.2 of `D dt / cell²`. A neighbour off the ground under the sea (the ocean) is read at the sea, as D2's receiver is (2026-12-20) | 0.2: under the explicit scheme's 0.25 stability limit (judgement) |
| D10 | Floor | no cell ends a step under `min(its stage-5 height, sea + 10 m)` | `OrogenTuning::floor_m` (the stand-in's): the land mask does not move |
| D11 | Detail under 1.5625 km | none: at 800 and 1 600 km the erosion draws the 3 200 km network; finer valleys come from a later detail pass | Ruling LA (m) |
| D12 | The fade at the zones' edge (2026-12-20) | each cell's weight `w = 1 - smoothstep(0, FADE_KM, d)` (the cubic `3t² - 2t³`), `d` the Euclidean distance in km from the cell's centre to the nearest cell of any drawn zone (zone code not `NONE`), read across the seam on a world map. `w` multiplies `K` in the implicit step and `D` in the creep, cell by cell, the creep in the **cell-weight form** `h_i += D dt w_i lap h_i` (the updated cell's own weight), not a flux form `div(w D grad h)` that would weight each face and conserve mass across the fade; since 2026-12-21 `w` is that fall times the same fall from the belt's ground (`E` over `E_TOE_M`), so the carving also fades over `FADE_KM` past the envelope's toe (D1's row); on the belt's ground in a zone `w` is 1, so such a cell's own step is unscaled (~~the zones erode bit for bit as without D12~~: corrected 2026-12-20, they do not, because the ground shrank and the routing and areas into them changed). **`FADE_KM` = 20 km** | Ruling LA (ac): the verifier's frame of 800 km 4242, where D1's `E` over 10 m alone reached up to 212 km beyond every zone and ended in straight seams. 20 km: a judgement, twice `orogen::ZONE_RAMP_KM` (10 km; its three box passes give the zone masks an edge of about σ 10 km), so the relief stage's terms are back to about 98 % of their value outside the zones where CB-8 stops. The coefficients are scaled rather than the carved and uncarved surfaces blended after the run: the implicit step always moves a cell toward its receiver, and a blend could raise a valley floor above the cell it drains to and dam it |
| D13 | Inland hollows (2026-12-20) | a cell under the relief stage's sea that is not the ocean is a lake: routed with the ground (in D4's flood, so it is filled to its spill and drains on to the cell it was flooded from), held each step at the level the flood filled it to (found again every step as its outlet is cut), never stepped, crept, floored or written. **The ocean** is `cartalith_civ::build_water_bodies`'s: the 4-connected components under the sea; on a region every one touching the map's edge, or the largest where none does; on a world map the largest alone. It reads `sea0` on the relief stage's surface, before volcanism, the late erosion, the hypsometry remap and the final sea solve, so a hollow here may stand over the finished sea or join the ocean there, and the reverse | Ruling LA (ae): on 1 600 km 483920 D4 drained a valley network into three hollows under the sea that are not the ocean (1, 100 and 15 cells, to -178 m), and the finished world pooled the carved valleys as one 3 703 km² dendritic lake. Filled to its spill and only for the routing (a judgement): the hollows are not raised, so no cell changes between land and sea and the finished world keeps its own lakes (filling them for good would have raised a 1 721-cell hollow at -792 m on that world); filled to `sea0` the ground around them would still be graded to `sea0`, under their spill, and pool |

**Must never:** read a river; read the rock; move a cell outside D1's ground other than an edge cell beside it (taking
its inward neighbour's cut after the run, 2026-12-21), so never one `FADE_KM` or more from every drawn zone, nor a cell under the sea (D13's lakes are routed, never written); lower a cell under D10's floor; place the network on a grid finer than 1.5625 km; read anything but its inputs or the host's libm (`+ - * /` and `sqrt`, so a seed
erodes the same on every platform); run on the parity path.

**What the Rust must meet,** each bar with a named literal mutant:

| Bar | Number | Python | Mutant that must turn it red |
|---|---|---|---|
| Switch-off identity | `tect.belt_causal` off: the 18 `coast_detail` digests unchanged, no golden moved, `par_test` green | - | CB-8's call reached with the switch off |
| Python against Rust | on the same stage-5 surfaces (the engine's, `mrb_belts` with `MRB_STAGES`), drained and read by `hk.py`: the same binding CB-R2 verdicts and coherence within the draw-to-draw 0.06 | the cell-size round's `net+smooth` | - |
| CB-R2 | over 1.86 on 6 or more transverse outlets fails (Ruling LA (f)); 3-5 by eye; 3 200 km 12345 `2+` and 1 600 km 71077345 `1+` by eye (Ruling LA (h), (n)) | no binding failure on any design surface | `K t` 2 to 0.5 |
| Depth at half the cell | the median cut on cells half as wide over the native one, 0.9-1.1 (synthetic flank in a test; real worlds in the harness) | 0.92-1.04 real, 0.98-1.07 synthetic | the block area `(k cell)²` as `cell²` |
| Coherence | 0.18-0.60 on the eroded fold ground | 11 / 12 held out in span | `K t` 2 to 0.5 |
| B13a, B13b | as section 11.5, switch on | 0 on every line | - |
| Ground | 0 cells outside D1's ground differ from the input; with D12, 0 cells 20 km or more from every drawn zone (a far upland's envelope changed leaves the run bit-identical); a cell exactly at the sea is ground (the verifier's V1) | - | D1's toe test dropped; D12's weight dropped from D1's ground (`fade_ground`); D1's `>=` the sea as `>` |
| Sea base level (D2, 2026-12-20) | one cell with a share of 0.5 draining to a corner at 0 m and at -2 000 m ends at the same 49.41 m (worked by hand); on 1 600 km 4242 the change in cut across the 20 km line by the coast falls (182 m at rows 719-720, column 819, a 172 m step) | - | the ocean read at its floor, by the step or by the creep; the share squared (`K x w^2`, the verifier's survivor) |
| Inland hollows (D13, 2026-12-20) | no land pooled with an inland hollow after the run that was not before it (a test's bowl); on 1 600 km 483920 the 3 703 km² dendritic lake gone; the finished world's lake cells against the build without CB-8 on the design worlds; the ocean as `build_water_bodies` picks it (a test) | - | no hollow routed; the lake read at its floor; the ocean 8-connected; no largest-pool fallback; a world map read as a region |
| The fade (D12) | the weight worked by hand at 1.5625, 9.375, 18.75 and 20.3125 km, at a (3, 4) offset and across a world map's seam (a test); on a synthetic flank, the cells at 20 km or more bit-identical and the last cell under 20 km moving under 2.5 % of the zone's median cut (5 % until 2026-12-20, tightened when the sea's base level made `D` unscaled pass it) | - | `K` or `D` left unweighted (`fade_k`, `fade_d`); `FADE_KM` 20 to 40; the fade linear; the seam not padded |
| Far field (D12) | on the finished world, the share of land cells over 20 km from every zone that move over 1 m against the same build without CB-8: about what the folds' switch moves there on that build (`c0` against `c0+nf`), with 0 cells moved by CB-8 itself (stage 5 against CB-8's surface) | - | (the Ground and fade mutants) |
| No seams (D12) | across the 20 km line, the change in cut between neighbours at most a few metres (p99), against tens to hundreds of metres at the first build's ground edge; frames of 800 km 4242 opened | - | (the fade mutants) |
| Call-site wirings | in a test of the relief stage: the gully held off the zones, the stand-in pinned on them, CB-8's floor at the relief stage's sea + `floor_m` | - | the relief zones read as CB-0's; the stand-in unpinned; the floor at the sea |
| Determinism | the same seed and map give the same surface bit for bit, run twice and on another thread count | - | - |
| Cost | the generation time on the 3 200 km and planet worlds against the switch-off arm (CB-T, at most 1.5 times), median with min..max and the machine's load stated | - | - |

**CB-8 as built in Rust (2026-12-20).** `cartalith_terrain::belt::dissect` (`dissect`, `rise`) is called from the relief
stage as steps 1-3 above. Evidence: `cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/README.md`.

- **Rust against Python.** On the same stage-5 surfaces the coherence and the median cut are the same on all 28
  world-arms read, on 14 worlds at 3 200, 1 600 and 800 km. CB-R2 is the same on every flank of 27 of them.
  - At 800 and 1 600 km the prototype's window pads its blocks with copies of the window's edge. D7 averages a block's
    cells on the map, and the Rust does that.
  - The Python run on the whole map matches the Rust to a max of 0.036 m.
  - On the 28th world-arm (800 km 4242 `0+`, folds off) the Python finds no reading and the Rust reads 2.28 on 7.
- **D8's nearest free block** is the exact Euclidean feature transform, with scipy's tie order (`nearest_free`). A first
  build used a Dijkstra, which resolved ties beside the ground otherwise and moved river mouths at 1 600 km.
- **D1's wrap on world maps** is the build's own; the Python never ran a world map.
- **CB-R2, folds on:** one binding failure. 800 km 71077345 `0-`, a bare flank 141 km wide, reads 2.15 on 7, in the
  Python too. It is O11's class of flank, which the thrust sheets address. Three flanks are judged by eye:
  - 3 200 km 12345 `2+`, 2.09 on 9;
  - 1 600 km 483920 `0+`, 3.23 on 4;
  - 800 km 12345 `1-`, 1.93 on 3.
- **The other bars:**
  - depth at half the cell: 0.923-1.044;
  - coherence: 0.28-0.47 (stage 5: 0.50-0.89);
  - B13a within 0.0042, and no B13b line moved over 15 %;
  - switch-off digests: 18 of 18 identical;
  - the mutant `K t` 0.5 turns CB-R2 and coherence red.
- **Cost (CB-T)** is at its edge: 1.34-1.46 on the least loaded repeats at 3 200 km, 1.50 as the median under heavy
  load. It is to be re-measured on a quiet machine.
- **Outside the zones (corrected 2026-12-20).** The first build's far change was CB-8's own. D1's ground (`E` over 10 m)
  reached up to 212 km beyond every zone: 5 343-108 444 cells per world more than 20 km out, read on stage 5 against
  CB-8's surface. Its edge, the envelope's 10 m toe, drew straight seams. The sea solve and the later stages only carried
  that on; this bullet first named them as the cause, unablated. Ruling LA (ac) bounded the ground (D12, below).

**D12 as built (2026-12-20; README section 12).** `dissect::fade` with `FADE_KM` 20, `DissectInputs::zone`. The relief
stage's CB-8 block is `orogen_relief_stage`, so a test reads its three wirings: the gully held off the zones, the stand-in
pinned on them, and CB-8's floor. Against the first build, with the same seeds, at 800, 1 600 and 3 200 km:

- CB-8 moves no cell 20 km or more from every zone, against 5 343-108 444 per world before.
- Across the 20 km line the change in cut between neighbours is a p99 of 0.12-0.48 m at 800 and 1 600 km (the first
  build: 20-43 m). At 3 200 km, where the fade is 12.8 cells, it is up to a p99 of 9.2 m on 12345.
- Far land moving over 1 m against the base build is 2.6 % and 13.9 % at 800 km (the first build: 46.8 % and 53.1 %).
  Flipping the folds' switch on the base build moves 3.0 % and 11.6 %.
- On the four design worlds CB-R2, coherence and the depth at half the cell are unchanged: 12345 `2+` stays 2.09 on 9, by
  eye; two flanks gain a passing reading.
- The switch-off digests are identical.
- The 1 600 km 483920 dendritic lake is byte-identical in both builds. CB-8 drains that network into small hollows under
  the sea that are not the ocean, and the finished world pools the carved valleys. The fix is the owner's: route D4 only
  to the ocean-connected sea, or fill such hollows first.
- The 13 named mutants of this round are each red alone.

**D13 and the sea's base level as built (2026-12-20; Ruling LA (ae), (ag); README section 13).** `dissect::inland`, D2's
`max(h_r, sea)` (and D9's for an ocean neighbour), and `erode` split from `dissect` so a test sets the fade by hand. No
new constant. On 1 600 km 483920 the lake cells fall from 15 611 to 8 335 (base 11 097) and the dendritic lake is gone;
land and lakes together stay within 0.0004 of base on five worlds; the coastal step at 1 600 km 4242 falls from 172.5 to
25.5 m. 3 200 km 12345 `2+` reads 2.75 on 11 (2.09 on 9 before), judged by eye (Ruling LA (h)).

Ruling LA (ag) (2), the warped outline, was built as briefed (a seeded noise warp of where D12 reads the zones, 10 km on
each axis, 50 km wavelength, both judgements) and then with the rise read through the same warp, measured and **not
landed**: on 800 and 1 600 km 4242 the carved texture still stops where it stopped. The stop is the stage-5 front, not
the fade: the cut follows the rise (on 1 600 km 4242 a median of 1 035 m of rise 20-30 km inside a zone, 207 m in its
last 5 km, 85 m in the first 5 km out, 28 m at 5-10 km), and the envelope's fall runs parallel to the straight outline;
no read of CB-8's can carve 100 m lowland as deep as a 1 000 m front. Bending it means warping the zones and `E` where
the belt draws them (as CB-7's G-R10 (b) does for zone 3's edge, Ruling LA (af) (4)), which moves stage 5: the owner's
to schedule.

### 11.11 CB-7: the rock drives the structure and the cut (Ruling LA (r)): **reviewed, ready to build** (2026-12-20; Ruling LA (af)'s answers studied, README section 13)

Ruling LA (r) asked that the rock types also drive what the tectonics generate, not only the erosion, with a short
sourced study first. The study, its prototype and every number below are in
`cartalith-native/docs/evidence/causal-belts-cb7-study-2026-12-20/` (README sections 2-10; "measured" means produced
there on 2026-12-20). This section is the build specification it proposes. It was drafted for an independent review;
the owner's answers (Ruling LA (v) to (af)) are now in it, and it is built and tuned in Rust (Ruling LA (ah)).

**Review (2026-12-20, independent; README section 12).** The owner has since chosen: `c` = 1 (Ruling LA (w)); forearcs
by trench sediment, about 4 in 10 accretionary (LA (v)); LB-1's member 1.3 times its draw with the fold spacing coupled
(LA (z), (aa)); and asked for Fable's four faults (LA (ab)) to be fixed, 71077345 at least as good as its rock-blind
version (LA (y)). This section now carries those settings (G-R4 and G-R6 revised, G-R9 to G-R14 new), the gaps a builder
would have hit from the draft's text (`t0` undefined, G-R4 against the built LB-3, G4 only true with the level at zero),
and a bar with a literal mutant per fix (G9 to G13). Prototype `cb7r.py`, frames `frames/review_*.jpg`, every number
`results/review.jsonl`. **The review's verdict: not ready to build** (answered below). Fault 1 (the knife-edge strike valley) is fixed by the isograd
band but the band fails LB-B5 on 71077345; fault 2 (speckle) is fixed and the member now crops out round the noses and
in the synclines, but it stands proud on 4242 only, and at 1 600 km its one-cell rings read as etched lines; fault 3 is
fixed for the rock's own straight edges but not for the basement arch's (a zone edge the prototype cannot move); fault 4
is fixed in part (forearc relief 259 to 301 m against blind's 376). By eye 71077345 is not yet clearly as good as
rock-blind. Four owner questions followed (answered below).

**Wider-outcrop study and zone warp (2026-12-20, Ruling LA (af); README section 13).** The owner answered the review's
four questions: LB-B5 counts gneiss only (G5 restated), `F` = 0.5 (G-R14), study a wider outcrop, and warp the basement
arch's zone lookup. The etched lines were not a narrow outcrop: the member crops out as wide as the folds' own limbs (about
18 degrees) make it, two cells at 1 600 km, and drawing it at that dip changed nothing seen. They were the erosion
resolving a 3-8x kappa step cell by cell, finer than CB-8's own 1.5625 km network. G-R15 reads the rock factor at the
network's resolution, the operator CB-8 already applies to the drainage area: on 1 600 km 71077345 the band edge's
roughness goes from 1.79 to 1.25 times rock-blind's and the fold ground's from 1.31 to 1.16, the member stays on the
ridges and the knife-edge valley stays fixed (44 m, blind 289), with no binding CB-R2 failure; on 3 200 km 4242 it is the
identity, bit for bit. G-R10 (b) moves zone 3's edge (framed). G6 was red on the reviewed design and is restated
(`lift`); G14 and G15 are new. Frames `frames/wide_*.jpg` and `frames/zwarp_*.jpg`, numbers `results/wide.jsonl`.
**Verdict: reviewed, ready to build.** 71077345 reads at least as well as rock-blind (LA (y)); the one line left, along
the fold belt's outer edge, is CB-8's carve edge (rock-blind has it too, fainter), which LA (ac)'s fade and LA (ag) (2)'s
outline warp address in Rust (G15).

**What the literature gives** (README section 2: Dahlen 1990 read in full; Clift and Vannucchi 2004, Schmalholz and
Mancktelow 2016, Stock et al. 2005, Hoek and Brown 1997 and Zondervan et al.'s 2022 abstract read; the rest abstracts).
A belt on shale or basement verges toward its foreland; a belt on salt "generally lack[s] a dominant sense of vergence"
and carries "broad, relatively symmetric folds" (Dahlen 1990, p. 95). The competent member sets the wavelength (Biot;
Currie et al. 1962), the detachment the taper (Davis, Suppe and Dahlen 1983; over salt alpha + beta of 1 degree or
less), the trench's sediment whether a forearc accretes (over about 1 km) or erodes (Clift and Vannucchi 2004). Resistant
beds hold the ridges, and the landscape spreads K by one order of magnitude across a belt's lithologies, half the
intact rock's two (`K ∝ UCS^-2`; Zondervan et al.).

**What the engine already has.** The foreland column (LB-1) drives the taper (CB-2), the fold spacing (27 x the member x
1.3, x 1.15 on salt) and folds against sheets (`Detachment::Basement`). Missing: vergence (CB-6's folds are symmetric,
the sheets spec makes every sheet asymmetric) and the rock each landform exposes (nothing reads the column at stage 6
under the causal switch).

**Measured on three worlds** (3 200 km 4242 and 31337, 1 600 km 71077345; vergence also at 800 km 31337 and 4242):
- vergence by detachment reads at 800 and 1 600 km: forelimb ratio over round 4's on the same cells, shale 1.42-1.58,
  basement 1.55, salt 1.00-1.01, the salt mutant 1.52-1.55; at 3 200 km a fold lens is 4-6 cells and shale reads only
  1.05-1.16. Vergence moves no CB-R2 verdict and coherence by at most 0.04;
- the intersect below puts the member on 99.8-100 % of crest cells and weak rock on 100 % of syncline floors at stage 6;
  after CB-8's `net+smooth`, 17-61 % of crests are still on the member rock-blind (the member, 0.19-0.44 km, is thinner
  than the crests' median cut of 333-472 m), 9-43 % at c 1;
- with the rock in the erosion, relief stands on the competent rock: relief on competent over weak cells, against the
  same world rock-blind, 1.19-1.64 at c 1 and 0.91-1.21 at c 0.5; CB-C2 (d) as written reads negative at every c
  (-0.43 to +0.01: the member is on the crests, which stand highest and are cut most), so it measures structure;
- no binding CB-R2 failure on any arm; 1 600 km 71077345 `1+`, over on 5 outlets since the cell-size round, reads 1.28
  on 7 at c 0.5 and 1.38 on 8 at c 1; coherence stays in span (0.24-0.58); the p90 cut rises 1.4-2.1x at c 1;
- the engine's forearc is granite (85-99 % of `FOREARC` land): rock-aware erosion moves the cut from the forearc to the
  fold belt, and a straight-edged gap in the sheet ground became a straight scarp until the prism's rock was given to the
  whole outer forearc (`prism`).

**Where it goes.** Stage 5 (`belt::structure`): vergence by detachment for the folds, and two exports. Stage 6
(`geology::intersect_beds`, new): the depth rule. Stage 7 (CB-8): the coefficient by rock, re-cut each refresh. Behind a
new hidden §7p switch under `tect.belt_causal` (name the build's choice), off at both boundaries until the owner says,
read only when `tect.belt_causal` is on. Every row below, G-R9's member included, reads that switch: off, every output is
today's bit for bit. The volcanic overlay runs after the intersect as its second pass, unchanged.

| # | What | Rule or constant | Source |
|---|---|---|---|
| G-R1 | Vergence | each fold drawn with S8's forelimb kernel at a share chosen by the column's detachment at its axis middle: `FORELIMB_SHARE` (0.35) on shale and basement columns, 0.5 (symmetric) on salt; S8's front direction. Sheets unchanged (S8) | Dahlen 1990 p. 95; Davis and Engelder 1985 (via Dahlen); Costa and Vendeville 2002 (abstract); `FORELIMB_SHARE` is the engine's labelled judgement |
| G-R2 | Structure exports | `Structure` gains, per cell, the share of the winning lens's own peak (folds and sheets), and step 7's fill depth | the prototype estimated the peak with a 25/50 km maximum filter (window-dependent) and the fill by subtraction (float32 rounding put half the crests in the fill before `FILL_MIN_M`) |
| G-R3 | The stack | `foreland::beds_at` at the cell's planet km; a basement column takes LB-4's cap (`competent_km`, the patch's facies) over shale to the cover's base; then the detachment (shale, or salt read as shale's kappa: no evaporite `Rock`), then gneiss | LB-1, LB-4 (built) |
| G-R4 | Depth of the ground | on fold ground (zones 2, 9, 6; `E` > 10 m; land), sheet ground and prism ground, the stratigraphic depth (km) `d = t0 x min(1, share / RIDGE_SHARE) + t0 x level - fill`: `t0` the thickness of the stack's first bed when that bed is weak, 0 when the stack starts with the member (so the member's top is at depth `t0`; 0.0-2.7 km, p50 2.25 km on 4242's fold ground); `share = ridge / A`, `A` G-R2's peak; **`RIDGE_SHARE` = 0.25**; `fill = S5 - (S3 + ridge)` where over `FILL_MIN_M` = 1 m, else 0; `level` G-R13 (0 without it); negative `d` is fill (weak; shale's kappa). Under the switch this replaces LB-3's syncline contact (LB-3 puts the member one `competent_km` below a syncline floor, G-R4 `t0` below it; LB-3's "the syncline is shale" still holds) | judgement (a lens's foot); the whaleback is the member's carapace (section 10, LB-3) |
| G-R5 | Stage 6 output | `rock_top` the bed at that depth, `rock_sub` the next, `contact` its depth; elsewhere LB-4 as today | `GeologyColumn`'s two layers |
| G-R6 | Prism ground by trench sediment (Ruling LA (v)) | each subduction margin cell draws a trench fill `T` (km) from `n = vnoise(X / 500, Y / 500, seed ^ 0x7E5C1D07)` at its planet km (`TRENCH_LATTICE_KM` 500): below **`ACCRETE_AT` = 0.5433** (the noise's 57th percentile, measured over 400 000 planet points on 40 seeds) `T` runs log-linearly from 0.3 to 1.0 km, above it from 1.0 to 8.0 km. A forearc (zone 7) cell takes the prism (the column's stack, and the sheets' ground) only on the outer `PRISM_SHARE x r` of its flank, `PRISM_SHARE` 0.5, `r = clamp((T - 1) / (T_FULL_KM - 1), 0, 1)` at its nearest margin cell, `T_FULL_KM` 3; the sheets' ground on zone 7 is cut to the same share (`ground_sed`: a forearc cell is kept where its distance from the divide, `hk.geometry`'s `|rel|`, is at least `(1 - 0.5 r)` of its flank's divide-to-foot width `wfd`, with `r` read at the cell from its nearest subduction-margin cell). Elsewhere the forearc keeps LB-4's granite | Clift and Vannucchi 2004 (57 % of margins erosive; accretion over about 1 km of fill; North Chile 0.3 km; Makran 6-7.5 km, rounded to 8); the 500 km lattice and `T_FULL_KM` are judgements. Measured: the share accretionary 0.43; 71077345's forearc sheets 126 332 to 42 108 cells |
| G-R7 | Erosion coefficient | CB-8's coefficient x `(kappa / KAPPA_REF) ** c`, **`KAPPA_REF` = 0.8**, kappa `ROCK_PROPS`'; rock-blind at `c` = 0 by control flow; never floored, never per map | 0.8: the belt's measured geometric mean, 0.67-0.84; `c` = 1 (Ruling LA (w)) |
| G-R8 | Re-cut | at every routing refresh, each cell's pair re-read from its stage-6 depth plus the cut (the uneroded top lifted with the uplift `keep` applies, minus the surface) | measured: the cut crosses two or more contacts on 2-3 % of the ground rock-blind, 7-18 % at c 1, so two layers between refreshes are not enough |
| G-R9 | The member 1.3 times (Ruling LA (z), (aa)) | under the switch `foreland::column_at`'s competent member is 1.3 times its draw (0.25-0.57 km). Every reader moves with that one constant and none is re-scaled on its own: `structure::cover_at` (fold spacing 27 x member x 1.3, x 1.15 on salt, so folds widen 1.3 times), the sheets' spacing (they widen 1.3 times too), the amplitude cap `FOLD_RELIEF_PER_KM x cover` where it binds, LB-4's cap depth and `beds_at`. The prototype also widened its own window for reading a fold's amplitude (`cb8.FOLD_KM`, 12.5 km) by 1.3; the engine has no such window | the owner's pick on the frames (LA (z)); "widen folds too" (LA (aa)) |
| G-R10 | Contacts not ruler-straight (fault 3) | the point every rock lookup reads is displaced by `(wx, wy)`, each the sum over two octaves of `40 km x share x (2 vnoise(X / lattice, Y / lattice, seed ^ salt) - 1)` (y with `salt + 1`): (lattice 120 km, share 1.0, salt 0x5A3C0001) and (30 km, 0.25, 0x5A3C0003). (a) The lookups: `foreland::factors_at` and `column_at` at a cell (the patch's facies, its cap, its stack) and GF-1 step 3's carbonate latitude. (b) **Zone 3's edge** (Ruling LA (af) (4)): in `build_belts`' per-cell loop (`belt.rs`, where `Section::basement` is set from `p_basement[k]`), `basement` is read from `p_basement` bilinearly at the box position `(rx + wx / cell_km, ry + wy / cell_km)`, `(wx, wy)` (a)'s displacement at the cell's planet km (`inp.frame.km`), y clamped to the box, x wrapped on a world map (its box is whole rows) and clamped otherwise; where any of the four cells under that point has `src == u32::MAX`, the cell's own `p_basement[k]`. `p_basement` is built as today: its margin points' `factors_at` reads are not displaced (displacing them too would move the edge twice; the prototype did not). That one value feeds the zone test (`b >= 0.5` draws zone 3), the thin-thick height blend and `FoldAt::basement`, so zone, heights and folds move together; the stage-6 rock follows the zone as LB-4 reads it (zone 3 is not a `belt_rock_zone`). The structure's own points (folds, sheets) are not displaced | judgement: a lattice edge runs straight for 100+ km, a real facies boundary does not. (b): zone 3's edge is the Voronoi line of the margin points (each cell takes its nearest margin point's share), straight across the belt wherever the margin crosses a patch edge, so displacing `factors_at` slides the value along the margin and leaves the line straight. Measured (`zcheck`; `warped_zone` samples the dumped zone at the displaced point, exact for where the 0.5 contour goes whatever `b`'s ramp): 4242's zone 3 gains 1 252 and loses 2 214 of 63 656 cells, its edge against the thin profile 305 to 376 cells; 71077345's loses 761 of 15 251. One warp for rock and zone: 40 km (80 km framed, irregular) |
| G-R11 | Isograds (faults 1 and 3) | (a) a collision core's gneiss edge, today `GNEISS_HALF_KM` (20 km) from the margin, moves outward by `GNEISS_HALF_KM x (n - 0.5)`, `n = vnoise(X / 80, Y / 80, seed ^ 0x150C0A02)`; (b) cover land (zones 2, 9, 6) within `ISO_KM x 2 x (0.7 n1 + 0.3 n2)` km of the core (zone 4), **`ISO_KM` = 15** (so 0-30 km), `n1` on an 80 km lattice (salt 0x150C0A01), `n2` on 20 km (salt 0x150C0A02, the prototype's: it equals (a)'s salt on another lattice), is schist at every depth of its stack. Why: granite (kappa 0.30) against shale (2.5) is an 8.3x step at a mask edge, and the trunk river locks onto it | judgement (Barrovian zones grade over tens of km); measured: strike-valley depth at the core's edge 339 to 56 m on 71077345 (blind 289). LB-B5 counts gneiss only (Ruling LA (af) (1), G5): the band's schist, 31.3 % of 71077345's fold-belt land, is metamorphosed cover |
| G-R12 | The member's outcrop (fault 2) | on the intersect ground a cell takes the competent member (limestone or sandstone) when a member slot `[top, bottom)` of its stack overlaps the cell's depth span `[(d + d_min) / 2, (d + d_max) / 2]`, `d_min` and `d_max` over its 3 x 3 on the intersect ground; the first such slot wins; otherwise the bed at `d` | judgement: the member (0.25-0.57 km) is thinner than the depth a cell spans on a limb, so reading the cell's centre alone leaves dots; measured: speckle 0.114 to 0.003 on 4242. A wider outcrop was studied (README 13.1): the member already crops out as wide as the folds' own limb dip (p50 17.4-17.9 degrees, `limb`) makes it, p25 1.43 km at 1 600 km; widening the depth rule's steep tail to that dip (`dip=18`) changed nothing seen, so the rule stays; the etched look was the erosion's (G-R15) |
| G-R13 | Structural level (fault 2) | `level = vnoise(X / 250, Y / 250, seed ^ 0x1E7E1001)` (0..1) at planet km (`LEVEL_LATTICE_KM` 250), added as `t0 x level` in G-R4. At 1 the synclines' axes sit at the member's top and the crests one top bed deeper (an inverted belt: synclinal ridges, breached anticlinal valleys); at 0 the crests sit at the member's top (a young whaleback belt); between, the member's outcrop closes round plunging noses | culminations and depressions along a belt's strike (structural judgement); NPS "Valley and Ridge Province" (plunging folds; sandstone holds the ridges, shale and limestone the valleys); Hack 1960 (Fable's citation, not opened). Why needed: at level 0 a syncline exposes the top of a `t0` = 2.25 km weak bed and the cut (p50 0.74 km) never reaches the member |
| G-R14 | Fractured crystalline rock (fault 4) | in zones 3, 4, 7 and 9, granite and gneiss erode with `KAPPA_REF^F x kappa^(1-F)`, **F = 0.5** (Ruling LA (af) (2)); they are still reported as granite and gneiss | Zondervan et al. (fractures narrow the landscape's K range by up to half); Molnar, Anderson and Anderson 2007 (tectonics acts on erosion by fracturing); measured: 71077345's forearc relief p50 259 (erosive margin, F 0) to 301 m (blind 376) |
| G-R15 | The rock factor at the network's resolution (Ruling LA (af) (3)) | at every routing refresh, G-R7's factor `f = (kappa / KAPPA_REF) ** c` (with G-R14; re-cut by G-R8) enters CB-8's incision as `exp(L)`: `L` the mean of `ln f` over the ground cells of each `k x k` block, `k = round(NET_KM / cell_km)`, blocks anchored to the map's cell 0 (`belt::dissect::Net`'s blocks); a block with no ground cell takes the value of its nearest block that has one (Euclidean feature transform, as `nearest_free`; `Net`'s own free test, more than half ground, is not this one); then bilinear between block centres, a cell at `(y + 0.5) / k - 0.5` block rows and likewise columns, clamped to the outer centres (`Net::sqrt_area`'s `at`). It multiplies `K` beside D12's fade (`kdt x w x f x am / step`); creep is not scaled. `k` 1 or less (3 200 km, cell 1.5625 km): `f` itself, bit for bit. Only the coefficient is read so; the stage-6 and stage-7 rock the map shows is not smoothed | the drainage area is already read at `NET_KM` (Ruling LA (l)) and detail finer than it on 800 and 1 600 km maps is a later pass's (LA (m)); a kappa step resolved cell by cell etched a one-cell line along every contact. Measured on 71077345 (p95 \|h - 3 x 3 mean\| after stage 7): the band's outer edge 82.4 to 57.6 m (rock-blind 46.0), fold ground 53.8 to 47.5 m (41.1); 4242 bit-identical. Tried and not kept: a gaussian of `ln f` in km (`ks`: at 1 km it acts under one cell on 4242 and halves the member's relief there, 32 to 16 m; at 0.5 km it half-cures 71077345). The prototype's block grid covers the erosion's window (the free cells' box plus one), so its clamp is at the window's outer blocks; the map's grid agrees wherever a cell's four blocks lie in the window |

**Must never:** change a column draw with the switch off (LB-1's values and LB-B6; G-R9's 1.3 is the switch's alone);
re-scale one reader of the member apart from the others; displace the structure's own points (G-R10 moves the rock
lookups and zone 3's basement read only); displace `p_basement`'s margin-point reads; smooth the rock the map shows (G-R15 smooths only the coefficient); build G-R15 on `crate::gauss_blur` (it returns its input under one cell's radius); read a river; put a rock contact where the structure does not change (a mask edge); normalise by a
per-map mean; floor kappa; run on the parity path.

**Bars**, on `mrb_belts.rs`'s dumps at 800, 1 600 and 3 200 km on section 11.5's seeds and the held-out 71077345 and
483920, each with a named literal mutant (proposals: a mutant that stays green means the bar cannot see that fault):

| Bar | Number | Prototype | Mutant that must turn it red |
|---|---|---|---|
| Switch-off identity | CB-7's switch off: stage 6 bit-identical to today's; `tect.belt_causal` off: every output bit-identical | `verg`'s symmetric redraw rebuilds round 4 within 0.06 mm | the switch ignored |
| G3 vergence | forelimb ratio (the sheets' bar) of the folds over the switch-off folds on the same cells, read at 800 km (and 1 600 km): at least 1.25 on shale and on basement cells, 0.9-1.1 on salt cells, per world with 500 or more such cells | 1.42-1.58; 1.55; 1.00-1.01 | the salt share 0.5 to 0.35 (1.52-1.55) |
| G4 CB-C2 (c) at stage 6 | **with G-R13's level at 0 and outside G-R11's band**: crest cells (lens share at least 0.5) on the competent member at least 80 %; syncline floors (fill over 1 m) weak at least 80 % (with both on, 4242 reads 0.514 and 0.639 by design; G12 reads the level) | 0.998-1.000; 1.000 | `RIDGE_SHARE` 0.25 to 1.0 (0.11-0.30); `t0` dropped (0.11-0.29) |
| G5 LB-B5 (restated, Ruling LA (af) (1)) | fold-belt land (zone 2) cover at least 80 % (sedimentary, or schist inside G-R11's band: metamorphosed cover), **gneiss** at most 10 %, at stage 6 and after stage 7 | 71077345 1.000 / 0.000 and 0.996 / 0.004 (schist 0.313); 4242 1.000 / 0.000 at both (schist 0.072) | the cut read in metres as km: gneiss 0.997 and 1.000 |
| G6 rock in the relief (replaces CB-C2 (d) in the belt; restated 2026-12-20) | `lift`: the competent member's share of ridge-top cells (the 5 x 5 maximum, standing over 1 m above the 5 x 5 minimum) over its share of all cells, on the intersect ground CB-8 carves, after stage 7: at least 1.25 per world (judgement, between rock-blind's 1.02-1.07 and the pick's 1.53). The review's ratio (median 9 x 9 relief on competent over weak cells against rock-blind's, at least 1.15) is red on the reviewed design (0.81 on 71077345, 0.96 on 4242): G-R13's level puts the member on syncline floors and plateaus too, so relief by rock no longer measures it | 71077345 1.53, 4242 1.74 (A without G-R15 2.28, 1.74) | `c` 1 to 0: 1.02, 1.07 |
| G7 no regression | binding CB-R2 failures not above CB-8 rock-blind's; coherence 0.18-0.60; B13a within 0.005, B13b within 15 %; `stuck` reported | 0 against 0; 0.24-0.58; 0, 0; `stuck` +0.08 to +0.15 | - |
| G8 contacts | (a) rock contacts across a mask edge where the ridge is under 1 m on both sides: report per world and frame at x4; (b) a unit test that the patch, cap and latitude a cell reads are those at its displaced point (G-R10), and frames at x4 of 3 200 km 4242 and 31337 with no straight rock edge over 50 km except a zone's, reported | the 31337 scarp, gone with G-R6; 4242's limestone trapezoid gone with G-R10. Two numeric reads were tried and see nothing (contact straightness over 12 and 30 km: 0.000-0.031 on every arm; contacts on un-displaced patch edges against chance: 0.85 before and after), so (b) is a test and a frame, not a number | (a) G-R6 dropped; (b) the 40 km amplitude to 0 (the review's before column) |
| G8 (c) zone 3's edge | a unit test that a cell's `Section::basement` is `p_basement` bilinear at its displaced box position, and its own value where a corner is unreached; frames of 3 200 km 4242's arches at x4 and the zone map, the edge no longer a ruled line across the belt | 4242: zone 3 +1 252 / -2 214 cells, edge against the thin profile 305 to 376 cells; `frames/zwarp_zones_region3200_s4242.jpg`, `frames/zwarp_crop_region3200_s4242.jpg` | the amplitude 40 km to 0 (`ZAMP`): 0 / 0 cells, edge 305 |
| G9 trench sediment (v) | over 400 000 planet points on 40 seeds, the share with `T` over 1 km in 0.38-0.48 | 0.43 | `ACCRETE_AT` 0.5433 to 0.0: 1.0 |
| G10 strike valley (fault 1) | at the crystalline core's edge (zone 4 against cover land, profiled across strike in 1 km bins over 100 km pieces, 3 or more pieces), the strike valley's median depth after stage 7 at most 0.5 of rock-blind's on the same world (`cb7r.valley`) | 71077345 56 / 289 m (0.19), with G-R15 44 / 289 (0.15); 4242 77 / 225 m (0.34), on G-R10 (b)'s zones 82 (0.36) | `ISO_KM` 15.0 to 0.0: 239 / 289 m (0.83) |
| G11 speckle (fault 2) | on fold ground after stage 7, the share of member cells in bodies of 3 cells or fewer at most 0.02 (`cb7r.speckle`) | 0.003 (4242), 0.001 (71077345); before 0.114, 0.031 | G-R12's span collapsed to the cell's own depth: 0.096, 0.041 |
| G12 structural level (fault 2) | stage-6 syncline floors (fill over 1 m) weak at most 0.85 per world | 0.639 (4242), 0.742 (71077345) | `level` to 0: 0.933, 0.948 |
| G13 forearc (fault 4) | on a world with 10 000 or more forearc land cells, the median 9 x 9 relief on forearc land after stage 7 at least 0.75 of rock-blind's | 71077345 301 / 376 m (0.80) | the fractured granite's kappa back to granite's: 247 / 376 m (0.66) |
| G14 etched lines (Ruling LA (af) (3)) | on a map whose network block is 2 cells or more (800 and 1 600 km), the p95 of \|h - 3 x 3 mean\| after stage 7, over rock-blind's on the same cells: at most 1.35 on cover land within one cell of G-R11's band's outer edge and 1.25 on fold ground (judgement: under `ks` 0.5 km's 1.38, which the frames show half-cured, over the pick's 1.25 and 1.16) | 71077345 1.25, 1.16 (800 km owed on the build) | G-R15's `k` forced to 1 (`RNET_K`): 1.79, 1.31 |
| G15 carve edge (proposed) | on the edge cells of CB-8's carved ground, the p50 step from the cell up to its highest uncarved 3 x 3 neighbour, CB-7 on over CB-7 off: at most 1.5 (judgement) | not run: this prototype has no LA (ac) fade and reads 61 / 17 m (3.6) on 71077345 | D12's fade weight forced to 1 wherever it is over 0 |
| LB-B7 | karst's and the carve's bars re-run | not run | - |
| LB-B6 | the stage-6 rock identical at matched planet km on an 800 and a 3 200 km window, away from the window's edge by more than the structure's reach | not run | the lens peak taken from a maximum filter |

**Hooks into the sheets and CB-8** (their files untouched by this study; CB-8 now carves only inside the belts with an
edge fade, Ruling LA (ac): G-R7 and G-R8 act where it carves, and G13 reads only belt ground). The sheets, built in Rust the same day behind
`tect.belt_sheets` (`Structure` gains `sheet_m`, `sheet_axes`, `sheet_ground`): G-R1 reuses S8's kernel for the folds
with one more input; G-R2's exports; G-R6 can take its flank geometry from `flank::sheet_ground`'s; S8's "salt
columns are asymmetric too" stays right for forearc sheets; forelimb bars are read at 800 km (the Rust build's own
forelimb bar is not met on 12345 at 3 200 and 1 600 km, for its own stated cause). CB-8: G-R7 and G-R8 (the GF-2 kernel already switches `rock_top` to `rock_sub` in its
loop; CB-7 supplies the next pair at each refresh), and its own fill must absorb the extra `stuck`.

**The review's questions, answered** (Ruling LA (af); studied in README section 13): (1) LB-B5 counts gneiss only (G5);
(2) `F` = 0.5 (G-R14); (3) the wider outcrop: G-R15 (the outcrop's width was not the cause; `dip` and `ks` tried and not
kept, G-R12 and G-R15); (4) zone 3's edge: G-R10 (b), framed (G8 (c)). Tried and not kept: `lim` (a smoothed cut raised the speckle, 0.114 to 0.13-0.16) and grading
the band's kappa toward shale's (a valley came back inside it: 174 m on 71077345, 262 m on 4242). **The questions
answered** (Ruling LA (v), (w), (z), (aa)), kept for the record: (1) forearcs by trench sediment, about 4 in 10 accretionary with sheets and prism
rock, the rest a bare crystalline forearc (the real bare flanks that read are erosive margins; it would take sheets off
some wide flanks O11's fix covers); (2) `c` 1 (the literature's landscape range; G6 passes on all three worlds) or 0.5
(the engine's; G6 fails on two of three; fewer crests breached); (3) whether 39-84 % of crests breached rock-blind is the
maturity wanted, or LB-1's member (a judgement) should be thicker. **Opus at xhigh to build, in Rust (Ruling LA
(ah)): G15 and the 800 km read of G14 are the build's first checks.**
