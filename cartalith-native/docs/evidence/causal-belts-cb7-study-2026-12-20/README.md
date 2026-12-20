# CB-7's study: the rock drives the structure and the cut, in Python (2026-12-20)

Ruling LA (r) (owner, 2026-12-20): **CB-7's rock types also drive what the tectonics generate (folds against thrust
sheets, their spacing, width, wavelength, vergence), not only how erosion cuts; a short sourced study first.** This folder
is that study. Its draft build specification is the study's section 11.11 (`MOUNTAIN_BELT_REALISM_STUDY.md`), marked
draft, for an independent review.

It covers:
1. a sourced review, each claim with what was read and where (section 2);
2. which structural choices the rock should drive here, each mapped to an engine input and a bar (section 3);
3. the lithology field the engine has, what it must gain, and its stage order under Ruling BH (section 4);
4. the erosion coefficient by rock for CB-8 (section 5);
5. a Python prototype on three worlds, with its frames (sections 6-8);
6. where this touches the CB-6 sheets and CB-8 lanes being built in Rust now (section 9).

Python only; no engine code changed. Nothing here is a ruling. Every number marked measured was produced by this folder's
scripts on 2026-12-20; everything else names its source.

## 1. Answer

**Lithology already drives three of the structural choices in the engine, and should drive two more.** The foreland
column (LB-1) already sets the envelope's taper by detachment (CB-2), the fold spacing by the competent member and salt
(CB-6's `cover_at`), and folds against thrust sheets by whether a cover exists (`Detachment::Basement`). It does not yet
set **vergence** (every CB-6 fold is a symmetric lens; the sheets spec makes every sheet asymmetric, salt included) or
**which rock each fold, syncline and sheet exposes** (under the causal switch nothing reads the column at stage 6:
LB-3's syncline shale is gone there until CB-7, STATUS).

| Finding | Number (measured unless said) | What it means |
|---|---|---|
| The Python port of `column_at`/`beds_at` is exact | 0 column-code mismatches over every cell of three worlds, 0 of 4 000 sampled patch lookups (`lith.py check`) | the prototype cuts the engine's own stack |
| Vergence by detachment reads on the grid at 800 and 1 600 km | forelimb ratio, `verg` over round 4 on the same cells: shale 1.42-1.58, basement 1.55, salt 1.00-1.01; the salt mutant 1.52-1.55 | bar G3 holds and its mutant goes red |
| ...but not at 3 200 km | shale 1.05-1.16 though 91 % of the shale fold cells changed by over 1 m; basement 1.38-1.57 | a fold lens is 4-6 cells wide there: the bar is read at 800 km, as the sheets' forelimb bar should be too |
| Vergence moves no CB-R2 verdict and no coherence outside the draw spread | every flank within 0.5; coherence within 0.04 | a shape change, not a drainage change |
| The intersect puts the competent member on every crest and weak rock in every syncline at stage 6 | CB-C2 (c): crests 0.998-1.000 competent, syncline floors 1.000 weak, three worlds; mutants `RIDGE_SHARE` 1.0 and `t0` dropped read 0.11-0.30 | bar G4 holds and sees both faults |
| After erosion most crests are breached, rock-blind already | crest cells still on the member: 0.17-0.61 blind, 0.11-0.53 at c 0.5, 0.09-0.43 at c 1 | the member (LB-1: 0.19-0.44 km) is thinner than CB-8's crest cut (median 333-472 m blind) |
| Rock-aware erosion lifts relief onto the competent rock | relief on competent cells over relief on weak: 0.58-0.98 blind, 0.89-1.42 at c 1; ridge tops on the member over the member's share: 1.99-2.66 blind, 2.40-2.91 at c 1 | the Valley-and-Ridge signature strengthens |
| ...at c 1, not at c 0.5 | that relief ratio over the same world's rock-blind one: 1.19-1.64 at c 1, 0.91-1.21 at c 0.5 | at the engine's contrast 0.5 the rock barely shows in the relief on two of three worlds (section 11.8's risk) |
| CB-C2 (d) as written cannot be met | Spearman rho of stage-6 kappa against the cut: -0.43 to -0.17 blind, -0.24 to +0.01 at c 1 (permuted controls under 0.007) | the crests are competent and stand highest, so they are cut most: structure confounds the bar. G6 of the study's section 11.11 replaces it inside the belt |
| No binding CB-R2 failure on any arm | 0 on every arm, three worlds | read by Ruling LA (f)'s rule (1.86 binds on 6 or more outlets) |
| 1 600 km 71077345 `1+`, over on 5 since the cell-size round, reads under | 2.05 (5) blind; **1.28 (7)** at c 0.5; **1.38 (8)** at c 1 | rock-aware erosion gives that flank outlets; one world, one flank: not a cure claimed |
| Rock moves erosion from the forearc to the fold belt | the engine's forearc is granite (85-99 % of `FOREARC` land), kappa 0.30 against shale 2.5; at c 1 the p90 cut rises 1.4-2.1x on the belt | the forearc goes smooth in the frames; that is the engine's forearc rock, not CB-7's |
| A sheet-ground edge became a straight scarp | 3 200 km 31337: a straight-edged gap about 27 km wide in the sheet ground, where the flank's half-width dips to 98-108 km (under W0) and the nearest margin cell jumps (`rel` -103 to -9 km between neighbours), read as prism shale against forearc granite | fixed in the prototype by `prism`: the prism's rock covers the outer forearc whatever its width; the sheets are only its structure |

**What CB-7 should build** (section 11.11 of the study, draft): stage 6 intersects the column's beds with the stage-5
surface by the rule of section 6.2, fold and sheet crests on the competent member, synclines in the weak beds, fill
above; folds on shale and basement columns take the sheets' forelimb and folds on salt stay symmetric; CB-8 reads
`(kappa / 0.8) ** c` of the rock at each cell's depth, re-cut at every routing refresh. **The owner decides `c`** (0.5,
the engine's today, or 1, the literature's landscape range) and **whether a forearc is accretionary** (section 10).

## 2. The review: what the literature says, and what was read

Each row says what was opened. "Read" means the source itself was opened and the passage quoted is from it;
"abstract" means only its abstract or a search summary of it was read, and the claim goes no further than that.

### 2.1 What the rock does to the structure

| Control | What it does | Source (what was read) |
|---|---|---|
| **Detachment strength: taper** | A wedge's taper is set by basal against internal strength: for a dry, cohesionless wedge with internal friction 30 degrees, alpha is about one third of (mu_b - 2 beta); "fold-and-thrust belts overlying salt have extremely narrow tapers (alpha + beta of 1 degree or less)"; salt's plastic strength about 1 MPa; Taiwan alpha 3, beta 6 degrees | Dahlen 1990, Annu. Rev. Earth Planet. Sci. 18:55-99 (read: p. 63, pp. 84, 93-94); Davis, Suppe and Dahlen 1983, JGR 88:1153 (the theory, via Dahlen's text) |
| **Detachment strength: vergence** | "Forward-verging thrust faults generally predominate in fold-and-thrust belts not underlain by salt ... Salt-based fold-and-thrust belts, in contrast, generally lack a dominant sense of vergence; they are commonly characterized by broad, relatively symmetric folds (Davis & Engelder 1985) ... a fold-and-thrust belt riding on salt cannot tell from which direction it is being pushed" | Dahlen 1990, p. 95 (read); Davis and Engelder 1985, Tectonophysics 119:67-88 (cited there, not opened) |
| | Over a weak viscous decollement, analogue belts lose the piggy-back sequence; fold vergence and symmetry vary; confined models give symmetric structures | Costa and Vendeville 2002, J. Struct. Geol. 24:1729-1739 (abstract) |
| | Zagros: "broad symmetrical anticlines are cored by diapiric salt" | Dahlen 1990, Fig. 18 caption, p. 95 (read) |
| **Detachment thickness** | Whether shortening goes into detachment folds or thrusts depends on the mobile layer's thickness against the fold core's volume | Stewart 1996, J. Struct. Geol. 18:1271-1274 (abstract) |
| **Competent-layer thickness: wavelength** | Biot's dominant wavelength `Ld = 2 pi H (R / 6)^(1/3)`, "directly proportional to the layer thickness and increases with increasing viscosity ratio R"; m identical layers buckle at `m^(1/3)` times one layer's wavelength (Biot 1961) | Schmalholz and Mancktelow 2016, Solid Earth 7:1417-1465 (read: eq. 13, p. 1422; p. 1434); Biot 1961, GSA Bull. 72:1595-1620, and Ramberg 1963, 1964 (cited there, not opened) |
| | Natural folds: wavelength about 27 times the dominant member | Currie, Patnode and Trump 1962, GSA Bull. 73:655-673 (abstract; already section 10's LB-B4) |
| | Zagros sandbox models: with a shallow intermediate decollement, regular, widely spaced anticlines whose wavelength follows the dominant competent layer; a deep one gives duplexes and several wavelengths; detachment folding first, thrusts later | Sherkati, Letouzey and Frizon de Lamotte 2006, Tectonics, doi:10.1029/2004TC001766 (abstract) |
| **Thin- against thick-skinned** | Basement involved or not; the terms "basement-involved thin-skinned" against "thick-skinned" (whole crust) | Pfiffner 2006, GSA Spec. Pap. 414 (not opened; its definitions as a later paper quotes them) |
| **Trench sediment: forearc accretion** | Accretion where trench sediment exceeds about 1 km and/or convergence is under 7.6 cm/yr; erosion where convergence exceeds 6 cm/yr and sediment is under 1 km; 57 % of active margins erosive; margins with mountainous drainage carry thick trench fill harvested by wedges (Cascadia, Makran, Taiwan). Accretionary wedge widths 45-200 km on 1.2-8 km of sediment (Makran 200 km on 6 km); erosive margins: North Chile 0.3 km, Peru 0.7 km of trench sediment | Clift and Vannucchi 2004, Rev. Geophys. 42, RG2001 (read: abstract, paragraphs 34 and 53, Tables 1 and 2) |
| Prism width from incoming sediment | Barbados: incoming sediment 7 km in the south to under 1 km in the north; alpha 1.5, beta 2 degrees | Dahlen 1990, p. 86 (read) |
| Basin taper | the basement's dip under the basin is linked to thrust-belt geometry and advance | Boyer 1995, Am. J. Sci. 295:1220-1254 (bibliographic record and fragments only: not used) |

### 2.2 What the rock does to erosion

| Claim | Source (what was read) |
|---|---|
| K varies widely with lithology in the stream-power law | Stock and Montgomery 1999, JGR 104(B3), doi:10.1029/98JB02139 (abstract; no value taken from it) |
| Rock resistance to fluvial erosion scales with the square of tensile strength (flume) | Sklar and Dietrich 2001, Geology 29:1087-1090 (abstract) |
| Field: incision rate goes with the square of tensile strength; in rocks weaker than about 3-5 MPa tensile, the slope is set by a thin sediment mantle, not the rock; tensile strengths 0.14-4.33 MPa for siltstone, shale, sandstone, lahar | Stock et al. 2005, GSA Bull. 117:174-194 (read: abstract, Table 1) |
| `K ∝ 1 / UCS²`; intact strength predicts two orders of magnitude of K, the landscape (k_sn) expresses one; fractures cut the range by up to 50 %; deformed, metamorphosed units have a smaller range | Zondervan et al., PRF 2022 abstract (read in full); Zondervan et al. 2020, EPSL 538:116221 (abstract) |
| Field classes of uniaxial strength: R6 over 250 MPa (fresh basalt, chert, diabase, gneiss, granite, quartzite); R5 100-250 (sandstone, limestone, gneiss, granodiorite, tuff...); R4 50-100 (limestone, sandstone, schist, shale); R3 25-50 (claystone, schist, shale, siltstone); R2 5-25 (chalk, rocksalt) | Hoek and Brown 1997, Int. J. Rock Mech. Min. Sci. 34:1165-1186 (read: the field-estimate table) |

## 3. Which structural choices the rock should drive here

| # | Real control | Engine input | Today | Recommendation | Bar |
|---|---|---|---|---|---|
| L1 | Vergence by detachment (2.1) | `foreland::Detachment` at the fold's axis middle | every fold symmetric (`belt::structure`); every sheet asymmetric (S8) | **build**: shale and basement columns' folds take S8's forelimb (`FORELIMB_SHARE` 0.35, S8's front direction); salt columns' folds stay symmetric. The forearc sheets keep S8 (an accretionary prism is not salt-detached) | G3 |
| L2 | Folds against thrust sheets by cover | `Detachment::Basement` (cover under 2 km) and zones 3, 4 | built (CB-6: 2x spacing as sheets) | keep. Stewart 1996's detachment-thickness rule is noted, not proposed: nothing measured asks for it | - |
| L3 | Spacing by the competent member and salt | `competent_km`, salt | built (27 x member x 1.3, x 1.15 on salt) | keep. `WIDE_K` 1.3 is close to Biot's two-layer `2^(1/3)` = 1.26, but it was fitted, and round 2 found salt's wider spacing inside the draw spread: no change without a new reason | LB-B4 |
| L4 | Forearc accretion by trench sediment (2.1) | none: needs a seeded per-patch trench-sediment draw | sheets on every bare forearc flank 110 km wide or more; forearc rock granite | **owner question** (section 10): accretionary margins get the prism (sheets and sediment), erosive ones keep a bare crystalline forearc | - |
| L5 | Taper by detachment | detachment | built (CB-2/LB-2: 17.5 m/km on salt, 34.9 on shale) | keep; Dahlen's "1 degree or less" over salt agrees | CB-2's |
| L6 | Which bed each landform exposes | the bed stack (`beds_at`), the stage-5 ridge, the fill | none under the causal switch | **build**: section 6.2's intersect | G4, G5 |
| L7 | Erodibility by rock (2.2) | `ROCK_PROPS` kappa | rock-blind CB-8 | **build** behind CB-8: `(kappa / 0.8) ** c`, re-cut at each refresh | G6, G7 |

## 4. The lithology field and its stage order (Ruling BH)

**What exists.** `foreland::column_at` (patch attributes) and `foreland::beds_at` (the stack top down: weak, competent,
weak for a thin cover; weak, competent, weak, competent, weak for a thick one; detachment 0.1 of the cover; basement
gneiss; empty on a basement column) are pure functions of planet km and seed (LB-B6). `geology::GeologyColumn` holds
two layers per cell (`rock_top`, `rock_sub`, `contact`), and `cartalith_erosion::stream_power_kernel_rock_refreshed`
already switches to `rock_sub` inside its loop and lifts the contact with uplift.

**What it must gain.**
1. From stage 5, per cell: the lens share `ridge / lens_peak` of the lens that wins the cell (`belt::structure` knows
   each lens's own peak where it draws it; the prototype estimates it with a 25 or 50 km maximum filter, which a
   window crop would move), and the fill depth step 7 added (known exactly there; the prototype recovers it by
   subtraction, which needed `FILL_MIN_M` against float32 rounding).
2. At stage 6 (`intersect_beds`), per cell on fold and sheet ground (and the prism's ground if section 10 says so): the
   stratigraphic depth of the ground, `t0 x min(1, share / RIDGE_SHARE) - fill`, and from it `rock_top`, `rock_sub`
   and `contact` from the patch's stack. Off that ground, LB-4 as today.
3. At stage 7 (CB-8): at every routing refresh, the column re-cut from each cell's depth (the uneroded top, lifted
   with the uplift, minus the surface): two layers are not enough between refreshes on every cell. Measured: the cut
   crosses two or more contacts on 2-3 % of the intersect ground blind and 7-18 % at c 1 (`rockread`).

**Order.** Stage 1 plates and margins; stage 2 the column (`column_at`, `beds_at`); stage 3 the envelope reads its
detachment (built); stage 5 the structure reads its member, salt and basement flag, and now its detachment for
vergence; step 7 the fill; stage 6 the intersect reads the structure and the fill; stage 7 the erosion reads the
intersect. Every input of stages 2 and 6 is a pure function of planet km, seed and the stage-5 fields, so a seed
reproduces it; the only map-dependent piece is the stage-5 geometry the sheets already carry (S1, "Determinism").

## 5. The erosion coefficient by rock (for CB-8)

**Proposal:** CB-8's `net+smooth` coefficient times `(kappa / KAPPA_REF) ** c`, kappa from `geology::ROCK_PROPS`
(Granite 0.30, Gneiss 0.35, Schist 0.80, basalts 0.40, Andesite 0.50, Tuff 2.0, Limestone 0.60, Sandstone 0.80,
Shale 2.5, Unconsolidated 4.0: a labelled judgement column, ordered after Stock and Montgomery 1999 and Sklar and
Dietrich 2001), `KAPPA_REF` = 0.8.

- **Why 0.8.** The belt's geometric mean kappa at stage 6 is 0.67-0.84 on the three worlds (measured: forearc granite
  is 15-47 % of the free belt), so 0.8 keeps the belt's mean coefficient where `net+smooth` was calibrated rock-blind.
  It is fixed, never a per-map mean, which would change with the window. The fold ground alone averages 1.52-1.69, so
  on it the cut rises: the weak beds erode faster, which is the point.
- **Which c.** The literature's landscape range is one order of magnitude across a belt's lithologies (Zondervan
  2022), half the intact rock's in log terms (two orders, `K ∝ UCS^-2`). The engine's table spans 8.3 between granite
  and shale: c = 1 reproduces that order; c = 0.5 gives 2.9. Within the sedimentary stack, shale against sandstone:
  Hoek and Brown's classes put shale at R3-R4 (25-100 MPa) and sandstone and limestone at R4-R5 (50-250 MPa), so
  roughly half the strength, 4x the intact K and about 2x in the landscape; the table gives 3.1^c, 1.8 at c 0.5 and 3.1
  at c 1. **Both values are defensible; c = 1 matches the landscape's range across the whole table, c = 0.5 the shale
  to sandstone step and costs fewer breached crests** (section 7). Owner question 2.
- **Saturation.** Below about 3-5 MPa tensile the slope is set by a sediment mantle, not the rock (Stock et al. 2005): no
  kappa above shale's should be added for weaker beds without that limit in mind. Salt and fill take shale's kappa here.
- **Never** a per-flank or per-map c; never a floor (the engine's `kappa_multiplier` has none, and must not gain one).

## 6. The prototype

### 6.1 Files

- `lith.py`: the port of `cartalith_noise::hash`, `foreland::column_at` and `beds_at`. `check` compares every cell's
  column code with the harness dump (`.col.u8`) and 4 000 sampled patch lookups with `.seg.u32`: 0 mismatches on 3 200 km
  4242 and 31337 and 1 600 km 71077345 (measured; run 2026-12-20).
- `cb7.py`: the folds' vergence (`folds`, `structure`), the intersect and its bars (`stage6`), column 4 built, eroded
  rock-blind or rock-aware and read (`run`), the Valley-and-Ridge reads (`rockread`), the tables (`tab`) and the frames
  (`sheet`). It reuses round 4's folds (saved surfaces), the sheets spec's sheets (`sheets.build`, tip to tip by
  `col4.tip_to_tip`) and CB-8's `net+smooth` (`cb8.run_erosion`); the rock enters through `cb8._incise`'s per-cell
  multiplier, re-cut every step.
- `results/`: `structure.jsonl`, `stage6.jsonl`, `runs.jsonl`, `rockread.jsonl`, `tables.md` (the flank tables).

### 6.2 The intersect rule

Per cell on fold ground (zones 2, 9, 6; `E` over 10 m; land) and on sheet ground: the patch's stack, top down (a
basement column takes LB-4's cap over shale; the detachment is the column's salt or shale; gneiss beneath). The ground's
stratigraphic depth is `t0 x min(1, ridge / (RIDGE_SHARE x A)) - fill`: `t0` the top weak bed, `ridge` the fold or sheet
height, `A` its local amplitude, `RIDGE_SHARE` 0.25 (judgement: the foot of a lens). So the competent member is the
ground across every fold (a whaleback is the member's carapace: the Valley and Ridge's ridges and Zagros whalebacks,
section 10 and LB-3), the top weak bed thickens to its full `t0` in the synclines, and step 7's fill lies above. The cut
then reads deeper beds. A crest is breached once its cut passes the member's 0.19-0.44 km.

### 6.3 Structure: vergence by detachment (`structure`, `results/structure.jsonl`)

Forelimb ratio: the mean slope falling toward the front over the mean slope rising toward it, on fold cells over 1 m
(the sheets spec's bar), read along the direction each field was drawn with. Round 4's folds are symmetric; `verg` draws
shale and basement columns' folds with `FORELIMB` 0.35 and salt columns' symmetric; the mutant draws every fold at 0.35.

| World | Cells (shale / salt / basement) | Round 4 | `verg` | `verg` over round 4 | Salt mutant over round 4 |
|---|---|---|---|---|---|
| 800 km 31337 | 44 586 / 93 / 0 | shale 0.93 | shale 1.48 | **shale 1.58** | (93 salt cells: not read) |
| 800 km 4242 | 1 083 / 68 857 / 16 732 | shale 1.92, salt 1.00, basement 1.46 | 3.04, 1.01, 2.27 | **1.58, 1.01, 1.55** | **salt 1.55** |
| 1 600 km 71077345 | 126 / 40 685 / 0 | shale 1.10, salt 0.95 | 1.56, 0.95 | **1.42, 1.00** | **salt 1.52** |
| 3 200 km 31337 | 15 866 / 3 300 / 1 600 | 0.98, 1.01, 1.18 | 1.03, 0.99, 1.86 | 1.05, 0.99, 1.57 | salt 1.20 |
| 3 200 km 4242 | 19 329 / 18 891 / 13 551 | 1.00, 0.98, 0.97 | 1.15, 0.98, 1.34 | 1.16, 1.01, 1.38 | salt 1.29 |

- **The bar must be relative and read at 800 km.** Round 4's symmetric folds already read 0.93-1.92 on the grid (a lens
  clipped at the belt's toe or by its neighbour reads asymmetric), so the bar is `verg` over round 4 on the same
  cells. At 3 200 km a shale fold is 4-6 cells across and its 0.7 half-width forelimb one or two: 91 % of the shale
  fold cells changed by over 1 m there, yet the ratio moved 1.05-1.16. Basement folds, twice as wide, read 1.38-1.57.
- **The front direction is not the cause.** Drawing the forelimb along the strike's normal (signed by the envelope's
  fall: `vergn`) instead of the envelope's fall (S8) reads within 0.1 everywhere; the two directions differ by 10-13
  degrees at the median, 28-32 at the 90th percentile.

### 6.4 Stage 6: the intersect's bars (`stage6`, `results/stage6.jsonl`)

| World | Crest cells | Crests on the member (CB-C2 (c), at least 80 %) | Syncline floors weak (at least 80 %) | Mutant `RIDGE_SHARE` 1.0 | Mutant `t0` dropped | LB-B5 fold belt sedimentary / gneiss and schist |
|---|---|---|---|---|---|---|
| 1 600 km 71077345 | 27 672 | **0.998** (sheets 0.998) | **1.000** | 0.112 | 0.110 | 1.000 / 0.000 |
| 3 200 km 31337 | 12 108 | **1.000** (sheets 1.000) | **1.000** | 0.193 | 0.186 | 1.000 / 0.000 |
| 3 200 km 4242 | 14 323 | **0.999** (no sheets) | **1.000** | 0.295 | 0.285 | 1.000 / 0.000 |

`verg` reads the same to 0.005. The crest bar is met by construction, which is why it needs its two mutants: both turn
it red. Before `FILL_MIN_M`, half the crests read shale (0.34-0.63, measured): the float32 surface put the crest a
rounding error inside the fill. The Rust should carry the fill depth from step 7, not subtract surfaces.

## 7. Erosion with the rock (`run`, `rockread`, `results/runs.jsonl`, `results/rockread.jsonl`, `results/tables.md`)

Column 4 (round 4's folds, the sheets `sh=110+in=0.5+long=1+fl=0.35` tip to tip, CB-8's `net+smooth`), rock-blind
(`blind`) against `rock=0.5` and `rock=1`, on round 4's folds and on `verg`; `prism=1` adds section 8's fix. Drained
before reading (`cb8.drain`); `stuck` is the share of belt cells whose plain D8 path ended inside the belt before it.
Rock reads are on the fold ground, free cells.

| World | Arm | Binding fails | Coherence (fold; sheets) | Cut p10 / 50 / 90 m | Crests on the member after | Relief competent / weak (m) | Ridge-top lift | Contacts crossed 2+ | `stuck` |
|---|---|---|---|---|---|---|---|---|---|
| 1 600 km 71077345 | blind | 0 | 0.28; 0.51 | 43 / 231 / 770 | 0.61 | 360 / 416 | 2.66 | 2.0 % | 0.57 |
| | rock=0.5 | 0 | 0.26; 0.43 | 27 / 220 / 898 | 0.53 | 442 / 424 | 2.85 | 4.0 % | 0.65 |
| | rock=1 | 0 | 0.58; 0.49 | 17 / 208 / 1 119 | 0.43 | 536 / 378 | 2.79 | 7.0 % | 0.70 |
| 3 200 km 31337 | blind | 0 | 0.43; 0.32 | 49 / 249 / 1 127 | 0.26 | 765 / 785 | 1.99 | 2.3 % | 0.36 |
| | rock=0.5 | 0 | 0.43; 0.31 | 34 / 258 / 1 114 | 0.15 | 928 / 912 | 2.71 | 4.8 % | 0.46 |
| | rock=1 | 0 | 0.38; 0.25 | 20 / 244 / 1 533 | 0.09 | 1 138 / 978 | 2.91 | 12.5 % | 0.51 |
| 3 200 km 4242 | blind | 0 | 0.31; - | 99 / 344 / 977 | 0.17 | 785 / 1 360 | 2.20 | 3.1 % | 0.32 |
| | rock=0.5 | 0 | 0.31; - | 76 / 444 / 1 521 | 0.11 | 787 / 1 498 | 2.52 | 7.9 % | 0.45 |
| | rock=1 | 0 | 0.29; - | 49 / 592 / 2 080 | 0.12 | 974 / 1 089 | 2.40 | 17.5 % | 0.44 |

Flanks that change (ratio, transverse outlets; `^` over 1.86 on 3-5 outlets, judged by eye):

| Flank | blind | rock=0.5 | rock=1 | rock=1+prism=1 |
|---|---|---|---|---|
| 1 600 km 71077345 `1+` bare | 2.05^ (5) | 1.28 (7) | 1.38 (8) | 1.38 (8) |
| 1 600 km 71077345 `0-` bare | 0.86 (4) | 0.39 (7) | 0.59 (8) | 0.55 (10) |
| 3 200 km 31337 `0+` bare | 1.17 (4) | 1.59 (5) | 1.59 (5) | 1.56 (6) |
| 3 200 km 31337 `3+` bare | - | 0.64 (3) | 1.49 (4) | 2.36^ (4) |

- **Vergence changes no verdict.** `verg` against round 4, blind: every flank within 0.44 (31337 `0+` 1.17 (4) to 1.61
  (5), both by eye; the draw-to-draw 90th percentile is 0.36), coherence within 0.04, cut within 1 m at the median.
- **Rock-aware erosion is not a calibration-free change.** At c 1 the p90 cut rises 1.4-2.1x and `stuck` by
  0.12-0.15; at c 0.5 1.0-1.6x and 0.08-0.13. The p50 holds within 10 % except on 4242 (+29 % at c 0.5, +72 % at c 1).
- **Coherence stays in span** (0.18-0.60) on every arm, but 71077345 jumps to 0.58 at c 1: the long contact between
  forearc granite and fold-belt shale erodes into a strike valley (frame `rock_region1600_s71077345.jpg`).
- **CB-C2 (d) fails by its own reading**, at every c: rho of stage-6 kappa against the cut is negative (the member is on
  the crests, which stand highest and are cut most), and rho against the cut the rock added is -0.08 to +0.11. The
  bar measures structure, not rock. G6 replaces it (section 11.11).

## 8. Frames, opened and looked at

`frames/rock_<world>.jpg`: columns blind, rock=1, `verg` with rock=1; rows x1, x4 (the quarter-width window with the most
fold relief), x4 with the rock over the hillshade (limestone cream, sandstone tan, shale purple, fill khaki, gneiss grey,
schist green, granite red). `frames/prism_region3200_s31337.jpg`: blind, rock=1, rock=1+prism=1.

- **4242 (3 200 km):** blind, the fold belt shows tan whalebacks between purple synclines. At c 1 the whalebacks are
  mostly breached to shale: the fold belt reads as finely gullied ground with fewer distinct ridges, and the axial
  core (gneiss) stands out more cleanly. This is the look cost of section 5's c question.
- **71077345 (1 600 km):** at c 1 a continuous dark strike valley follows the forearc-to-fold-belt contact for several
  hundred km, and the forearc granite goes smoother. The cream limestone ellipses (whalebacks) persist on the salt
  belt, fewer and smaller.
- **31337 (3 200 km):** at c 1 a straight north-south scarp crosses the sheet flank where its sheet ground has a gap
  (section 1's table: the half-width under W0 and a nearest-margin jump); with `prism=1` the scarp is gone and only a small triangle of
  granite remains. Vergence is not visible at x4 at this scale (section 6.3).

## 9. Where this touches the Rust lanes (their files untouched)

- **CB-6 sheets (`belt::structure`; built in Rust the same day behind `tect.belt_sheets`, `Structure::sheet_m`,
  `sheet_axes`, `sheet_ground`).** (a) Folds need S8's forelimb code path with a per-fold share chosen by the
  column's detachment at the axis middle (`FORELIMB_SHARE` on shale and basement, 0.5 on salt): the same kernel, one
  more input. S8's "Salt columns are asymmetric too" stays right for the forearc sheets (an accretionary prism). (b)
  `Structure` gains, for folds and sheets, the share of the winning lens's own peak per cell (or the peak itself), so
  stage 6 does not estimate `A` with a window-dependent filter. (c) Step 7's fill depth per cell kept (not recomputed
  by subtraction). (d) The forelimb bars (the sheets' and G3) are read on an 800 km window: at 3 200 km a fold's
  forelimb is one or two cells.
- **CB-8 (`belt_dissect`).** (a) A per-cell coefficient multiplier `(kappa / 0.8) ** c`, rock-blind at c 0 by control
  flow, not by arithmetic identity (`MISTAKES.md`, "Change generated output"); (b) the rock re-cut from the stage-6
  depth plus the cut at every routing refresh (the GF-2 kernel switches `rock_top` to `rock_sub` in-loop; CB-7 supplies
  the next pair at each refresh); (c) the uplift `keep` applies lifts the column with the surface; (d) `stuck` rises
  with rock: CB-8's own fill must absorb it.

## 10. Owner questions (not rulings)

1. **Forearcs (L4).** Should each margin patch draw a trench-sediment load (about 4 in 10 accretionary, the rest
   erosive, after Clift and Vannucchi's 57 % erosive), with sheets and prism sediment only on accretionary margins and
   a bare crystalline forearc elsewhere? It agrees with W0's own reasoning (the real bare flanks that read, Peru and
   Chile, are erosive margins; the wide real forearcs, Makran and Nankai, are prisms), but it would take the sheets
   off some wide bare flanks they now fix (O11). Today the engine's forearc rock is granite everywhere.
2. **The contrast `c`.** 1 (the landscape's one order of magnitude across the table) or 0.5 (the engine's current
   value; fewer crests breached, smaller coherence jump)? Both fix 71077345 `1+` on these worlds.
3. **Breached crests.** With LB-1's member at 0.19-0.44 km and CB-8's crest cut, 39-84 % of crests are breached
   rock-blind already. Is that the maturity wanted (old Valley and Ridge), or should the member be thicker
   (LB-1's range is a judgement) so whalebacks survive (young Zagros)?

## 11. Reproduce

```
set CB5_FIELDS=<harness dumps, arm c0+nf: mrb_belts.rs>      (this run: C:/cw/cb8_scratch/fields)
set CB5_OUT=<own scratch with d3_ and f6_ round-4 files>      (this run: C:/cw/cb7s_scratch/out, copied from CB-8's)
py -3.11 lith.py check %CB5_FIELDS% region3200_s4242_c0+nf region3200_s31337_c0+nf region1600_s71077345_c0+nf
py -3.11 cb7.py folds <stem>                                  # then: structure <stem>
py -3.11 cb7.py stage6 <stem> new+wide+wob=15+stiff=40[+verg]
py -3.11 cb7.py run <stem> new+wide+wob=15+stiff=40 blind rock=1 rock=0.5 rock=1+prism=1
py -3.11 cb7.py run <stem> new+wide+wob=15+stiff=40+verg blind rock=1
py -3.11 cb7.py rockread <stem> <surface> <erosion tag>...
py -3.11 cb7.py tab results/runs.jsonl
py -3.11 cb7.py sheet <name> <stem> <y,x> <saved>...          # windows 463,1310 / 421,227 / 598,894
```

Each erosion run takes 3-5 minutes on 2048-cell worlds. No Rust, no test run: no engine code changed.

## Sources

Dahlen 1990: https://planetarygeoscience.uchicago.edu (the PDF, opened 2026-12-20); Schmalholz and Mancktelow 2016:
https://se.copernicus.org/articles/7/1417/2016/ ; Clift and Vannucchi 2004: doi:10.1029/2003RG000127 (the PDF opened);
Stock et al. 2005: doi:10.1130/B25560.1 ; Zondervan et al. PRF 2022 abstract (GSA-hosted handout); Hoek and Brown 1997:
https://www.rocscience.com/assets/resources/learning/hoek/Practical-Estimates-of-Rock-Mass-Strength-1997.pdf ;
Sherkati et al. 2006: doi:10.1029/2004TC001766 ; Costa and Vendeville 2002, Stewart 1996, Sklar and Dietrich 2001,
Stock and Montgomery 1999, Zondervan et al. 2020, Currie et al. 1962: abstracts through search; Boyer 1995 and
Pfiffner 2006: records only, not used for any number.
