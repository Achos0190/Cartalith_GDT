# CB-7's study: the rock drives the structure and the cut, in Python (2026-12-20)

Ruling LA (r) (owner, 2026-12-20): **CB-7's rock types also drive what the tectonics generate (folds against thrust
sheets, their spacing, width, wavelength, vergence), not only how erosion cuts; a short sourced study first.** This folder
is that study. Its build specification is the study's section 11.11 (`MOUNTAIN_BELT_REALISM_STUDY.md`); the
independent review of 2026-12-20 (section 12 here) revised it and found it not yet ready to build (owner questions in
12.5); the owner answered them (Ruling LA (af)), and the wider-outcrop study and the zone warp (section 13) closed them:
**reviewed, ready to build** (in Rust, Ruling LA (ah)).

It covers:
1. a sourced review, each claim with what was read and where (section 2);
2. which structural choices the rock should drive here, each mapped to an engine input and a bar (section 3);
3. the lithology field the engine has, what it must gain, and its stage order under Ruling BH (section 4);
4. the erosion coefficient by rock for CB-8 (section 5);
5. a Python prototype on three worlds, with its frames (sections 6-8);
6. where this touches the CB-6 sheets and CB-8 lanes being built in Rust now (section 9);
7. the independent review: the owner's settings, Fable's four faults, frames and owner questions (section 12);
8. the answers' study: the wider outcrop (the rock factor read at the erosion network's resolution), the basement arch's
   zone warp, the restated bars (section 13).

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

## 12. Independent review (2026-12-20): the owner's settings and Fable's four faults

Brief: bring section 11.11 in line with Ruling LA (r), (v), (w), (y), (z), (aa) and (ab), prototype a fix for each of
the four faults Fable named (ab), frame 3 200 km 4242 and 1 600 km 71077345 before and after, and mark the spec ready
only if all four are fixed in the frames. Tool: `cb7r.py` (imports `cb7.py`; `lith.py` gained `COMP_SCALE`, default 1,
so sections 1-11 reproduce unchanged). Every number below is in `results/review.jsonl` (one line per run or read,
tagged; scratch paths shown as `<scratch>`). **Verdict: not ready to build.** Faults 1 and 2 are fixed in the frames with
side effects, 3 and 4 only in part, and 71077345 is not yet clearly as good as rock-blind; section 12.5 lists the owner
questions.

### 12.1 Settings, and what the draft lacked for a builder working from its text alone

The chosen settings: `c` = 1 (`rock=1`, LA (w)); LB-1's competent member 1.3 times its draw (0.25-0.57 km, `COMP_SCALE`,
LA (z)) **with the spacing coupled**: `w.tc`, which every spacing reads, is scaled before round 4's folds and the sheets
are drawn (`folds.stage3` patched), so folds and sheets widen 1.3 times and the amplitude cap
`FOLD_RELIEF_PER_KM x cover` rises with them where it binds; `cb8.FOLD_KM` (the prototype's window for a fold's
amplitude, 12.5 km) is widened 1.3 times too. Rebuilt folds: 4242 96 719 fold cells (p50 154 m), 71077345 88 823 (p50
114 m). In Rust one constant moves all of it (`foreland::COMPETENT_KM`: `structure::cover_at`, the sheets' spacing, the
cap, LB-4's cap depth, `beds_at`); the draft said none of this.

Gaps a builder would have hit (fixed in section 11.11's revision):
- **`t0` was undefined.** It is the stack's first bed's thickness when that bed is weak, 0 when the stack starts with the
  member (`stacks`: 0.0-2.7 km; p50 2.25 km on 4242's fold ground). The member's top is at depth `t0`.
- **G-R4 contradicts the built LB-3.** LB-3 (`geology::build_geology`) puts the member one `competent_km` below a
  syncline floor; G-R4 puts it `t0` below. Under the switch G-R4 governs; LB-3's own test (the syncline is shale) still
  holds.
- **G-R6 is replaced** by LA (v) (12.2, fault-4 row), and **G4 holds only with the new level term at zero and outside
  the isograd band** (with both: crests on the member 0.514 at stage 6 on 4242, 0.088 on 71077345).
- **The two `share`s.** G-R4's share is `ridge / A` against `RIDGE_SHARE x A`; `A` is the winning lens's own peak (G-R2),
  which the prototype estimates with a maximum filter: the Rust must export it, not re-estimate it.

### 12.2 The faults: cause, fix, and each fix read alone

Arms: **blind** (rock-blind), **before** (`rock=1+prism=1`, the draft at the chosen settings), **after**
(`rock=1+prism=1+sed=1+warp=40+iso=1+frac=0.5+sub=1+strip=-1.0`). A mutant is one literal of `cb7r.py` changed in a copy
(`mutant`), the source untouched. Runs tagged `c_` in `results/review.jsonl` carry `strip=-1`, which a sign error at the
time read as level 0: they are the level-off arms, and are labelled so below.

| Fault | Cause found | Fix (option) | Read: blind / before / after | Fix removed |
|---|---|---|---|---|
| 1 knife-edge strike valley at the core's edge (71077345) | kappa steps 8.3x at a mask edge (granite 0.30 to shale 2.5 at `c` 1); the trunk river locks onto the step | isograds (`iso`): the core grades into its cover through a schist band `ISO_KM x 2 n` wide (0-30 km), the collision core's gneiss edge moved by `GNEISS_HALF_KM x (n - 0.5)` | strike-valley depth p50 at the core's edge 289 / 339 / **56 m**; 4242 225 / 66 / 77 m | `ISO_KM` 15.0 to 0.0: **239 m**; band 10 km (`isokm=5`) 159 m, 16 km 158 m |
| 2 speckle, no paired limbs, no synclinal mountains (4242) | the member (0.25-0.57 km) is thinner than one cell's depth span on a limb, so sampling cell centres leaves dots; and `strat0` exposes one structural level only (crests at the member's top, synclines `t0` = 2.25 km above it, cut p50 0.74 km): synclines can never reach the member | `sub` (the member wherever its slot overlaps the cell's depth span) and `strip=-1.0` (a structural level `t0 x n`, value noise on 250 km: culminations and depressions along strike) | speckle share 0.081 / 0.114 / **0.003** (71077345 0.025 / 0.031 / 0.001); stage-6 syncline floors weak 4242 0.639, 71077345 0.742; member proud of its 3 x 3 (m) 4242 11.4 / 18.2 / **32.1**, 71077345 2.8 / 9.3 / **2.8** | `sub`'s span collapsed (`d_hi, d_lo = d, d`): speckle 0.096 and 0.041; the level to 0: syncline floors weak 0.933 and 0.948 |
| 3 ruler-straight contacts | the rock reads its patch and latitude at the cell's own point: patch edges and the carbonate row are straight; the basement arches (zone 3) are a structural zone with the same straight edge | `warp=40`: the patch and latitude read at a point displaced by two octaves of value noise (120 km x 1.0, 30 km x 0.25 of 40 km) | frames only: the straight-edged limestone trapezoid on 4242 is gone; **the zone-3 arch's edge stays straight** (the prototype reads zones from the harness dumps and cannot move them) | `warp=0` is the before column |
| 4 blank granite forearc (71077345) | granite's kappa (0.30, 0.375 of the reference at `c` 1) leaves the stage-5 forearc almost uncut; (v) makes it worse (an erosive margin keeps bare granite: relief p50 259 m) | `frac=0.5`: crystalline rock in the active belt (zones 3, 4, 7, 9) erodes as fractured rock, `kappa_ref^F kappa^(1-F)` (Zondervan et al.'s range halved; Molnar, Anderson and Anderson 2007) | forearc 9 x 9 relief p50 376 / 335 / **301 m**; `frac=0.8` 336 m | the fractured-granite literal to granite's own kappa: **247 m** |

Tried and not kept: `lim` (the cut smoothed before the rock is read) raised the speckle (static sweep on before's
surface: 0.114 at 0, 0.130 at 2 km, 0.138 at 4, 0.160 at 7); a structural-relief factor (`sk`) and stripping only the
synclines (`unroof`) changed nothing useful and were removed; `grade=1` (the band's schist eroding from schist's kappa at
the core to shale's at its edge) softened the band's edge but brought a valley back inside the band (71077345 174 m, 4242
262 m).

**Side effects found.** The schist band puts gneiss and schist on 31.6 % of 71077345's fold-belt land (LB-B5 allows 10 %;
4242 7.2 %); every band width that fixes the valley fails LB-B5 (16 km 17.9 %, 10 km 11.8 %). The band's outer edge, a
schist-shale step of 3.1x, draws a thin bright ridge along its length. The member's outcrop is one cell wide, so at
1 600 km its rings read as etched lines.

**No regression found** (`col4.LIMIT` 1.86, `col4.BIND` 6): no binding CB-R2 failure on either world in any arm;
71077345 `1+` reads 1.54 on 6 outlets after (before 1.07 on 6, blind 2.17 on 5); coherence 0.28 and 0.35 after (blind
0.31 and 0.38, before 0.28 and 0.58); B13a 0; `stuck` 0.511 on 4242 and 0.682 on 71077345 (blind 0.441 and 0.583,
before 0.501 and 0.720).

**Sediment rule (v).** `noise`: over 400 000 planet points on 40 seeds the margin is accretionary (trench fill over 1 km)
on 0.43; the mutant `ACCRETE_AT` 0.5433 to 0.0 reads 1.0. 71077345's margin reads 0.672 accretionary (one draw);
`sed` cut its forearc sheets from 126 332 to 42 108 cells and its prism from 46 950 to 10 803.

### 12.3 Frames, opened and looked at

- `frames/review_region3200_s4242.jpg` (blind, before, after; x1, x4 from 598,894, x4 rock). After: the limestone
  trapezoid is gone; the gneiss and schist ribbons vary in width; the fold belt's member is continuous rings closing
  round the folds' noses instead of orange dots; a broad sandstone plateau where the level is high on the outer belt.
  The relief at x4 is close to before's; the straight edge of the basement arch (red against the cover, top centre)
  remains.
- `frames/review_crop_region3200_s4242.jpg` (cells 660-780 x 1190-1370, 3x; plain and member-tinted). Before: member
  dots; after: rings with strike-parallel ridges along them, at the 1.56 km cell's limit.
- `frames/review_region1600_s71077345.jpg` (window 463,1310). After: the knife-edge at the granite contact is gone; the
  schist band (green) lies between the arc and the fold belt; the forearc is cut by dendritic valleys like blind's, where
  before's was smooth; limestone replaces sandstone in the forearc's lows (the carbonate line read at the warped point).
- `frames/review_crop_region1600_s71077345.jpg` (cells 540-720 x 1380-1640). Before: a narrow trench along the red
  contact. After: no strong contact at the core's edge and no trench; new thin bright lines (the band's outer edge, the
  member's rings). Blind is smoother and rounder than after.

**Judgement (LA (y)).** 71077345's after is not clearly as good as its rock-blind version: the knife-edge is fixed, but
the band's edge and the member's rings add etched lines blind does not have. 4242's after is better than before
(speckle, trapezoid) and close to it in relief.

### 12.4 Reproduce

```
set COMP_SCALE=1.3                (cb7r.py sets it by default)
set CB5_FIELDS=<harness dumps>    CB5_OUT=<scratch with round 4's d3_ and f6_ files, rebuilt by `fold` and `surf`>
set CB7R_SED=1                    (for `fold`, `surf` and `run` on a sed arm; its own CB5_OUT)
py -3.11 -I cb7r.py fold <stem> && py -3.11 -I cb7r.py surf <stem>
py -3.11 -I cb7r.py run <stem> <arm>                  # 3-5 minutes per arm on 2048 cells
py -3.11 -I cb7r.py frame review_<world> <stem> 598,894 <out_a>:blind <out_a>:rock=1+prism=1 <out_b>:<after arm>
py -3.11 -I cb7r.py mutant ISO_KM "ISO_KM = 15.0 " "ISO_KM = 0.0 " run <stem> <after arm>   (its own CB5_OUT)
py -3.11 -I cb7r.py noise
```

### 12.5 Owner questions from the review (answered: Ruling LA (af); section 13)

1. **The isograd band against LB-B5.** The band fixes the knife-edge (339 to 56 m; blind 289) but puts schist on 31.6 %
   of 71077345's fold belt (LB-B5: at most 10 %), and no width tried fixes one without failing the other. Keep the
   band and let LB-B5 count gneiss only (a fold belt's inner edge next to an arc is metamorphosed in real belts), or
   keep LB-B5 and look for another way to soften the contact?
2. **Fractured crystalline rock, `F`.** 0.5 (Zondervan et al.'s halving; forearc relief 301 m against blind's 376 and
   before's 335) or 0.8 (336 m; past the cited range, a judgement)?
3. **The member's one-cell outcrop.** At 1 600 km the member's rings and the band's edge read as thin etched lines.
   Accept them as hogbacks at this scale, or widen the outcrop (a gentler implied dip than `t0` over the fold's half
   width), which needs another study round?
4. **The basement arch's straight edge** (fault 3) needs the warp inside `foreland::factors_at` and `column_at`, so
   `belt::foreland`'s basement test moves with the rock; only a Rust build can show it. Build that first and frame it,
   or accept the edge?

## 13. The wider-outcrop study and the zone warp (2026-12-20, Ruling LA (af))

Brief: Ruling LA (af) answered section 12.5: (1) LB-B5's 10 % counts gneiss only, (2) `F` = 0.5, (3) **study a wider
outcrop** (on 1 600 km 71077345 the member's one-cell rings and the isograd band's edge read as etched lines; the owner's
pick there was rock-blind, LA (y)), (4) warp the basement arch's zone lookup in Rust, framed. Tool: `cb7w.py` (imports
`cb7r.py`, untouched). Every number below is in `results/wide.jsonl` (77 lines, tagged `run`; scratch paths shown as
`<scratch>`). **Verdict: ready to build** (section 13.5). LA (ah) (the same day) moves CB-7's build and tuning to Rust:
this is the last Python round for it.

### 13.1 What made the etched lines (item 3)

The member's outcrop is not too narrow. The rule the brief named first, outcrop width = true thickness / sin(dip), was
measured against the depth rule: on fold ground the drawn folds' own mean limb dip, `atan(2 t0 / L)` with `L` = 27 x the
member (x 1.3), is p50 17.4 deg on 4242 and 17.9 deg on 71077345 (`limb`; `t0` p50 2.25 and 2.62 km, the member p50 0.36
and 0.46 km), and a 0.46 km member at 18 deg crops out 1.5 km wide: two cells at 1 600 km, which G-R12 already draws
(outcrop width p25 1.43 km, one-cell share 0.021). The depth rule's own dip on member cells is mostly gentler than that
(|grad d| p50 0.13 on 71077345 and 0.21 on 4242, against tan 18 deg = 0.32) with a steep tail (over 1, 45 deg, on 11 % and
8 %); widening that tail to the 18 deg width (`dip=18`: p25 1.43 to 2.34 km) moves nothing the eye sees (below). **What etches is the erosion**: a 3-6x kappa
step (member 0.4-0.8 or the band's schist 0.8 against shale 2.5, `c` 1) resolved cell by cell, while CB-8's network,
which sets how hard each place is cut, resolves 1.5625 km (`net`, Ruling LA (l)), and detail finer than that on 800 and
1 600 km maps is a later pass's (LA (m)). The cure was tested on the case that failed (71077345), not only reasoned.

### 13.2 Options, numbers

Arms on the review's after arm `A` = `rock=1+prism=1+sed=1+warp=40+iso=1+frac=0.5+sub=1+strip=-1.0` (README 12.2):
- `dip=18`: a member slot also wins where the cell's depth is within `(tc / 2) x max(1, |grad d| / sin 18 deg)` of the
  slot's middle (the outcrop drawn at the folds' own limb dip; `dip_member`).
- `ks=<km>`: the erosion's rock factor averaged in log over a gaussian of `ks` km (0.5, 1, 2; block armour, Glade,
  Anderson and Tucker 2017, abstract opened: "The hard layer releases resistant blocks that then armor the underlying
  rock from weathering").
- `rnet=1`: the rock factor read at the network's resolution: its log meaned over CB-8's 1.5625 km blocks and
  interpolated bilinearly between block centres, the operator `cb8.net_area` already applies to `A^m` under `smooth`
  (`rock_on_net`). On a 3 200 km map a block is one cell, so it is the identity there **by construction** (measured:
  4242's eroded surface bit-identical to `A`, max |dh| 0).

Reads (`wread`, `rockread`, `cb7r.reads`, `cb7.cmd_run`): the p95 of |h - its 3 x 3 mean| on fold ground and on the
isograd band's outer edge (cover land within one cell of it), the member's 3 x 3 relief against weak cells (`proud`),
`lift` (the member's share of ridge-top cells over its share of all cells, intersect ground), speckle (G11), the strike
valley at the core's edge (G10), CB-R2, coherence, B13a, `stuck`, forearc relief.

**1 600 km 71077345** (blind / A / dip=18 / ks=0.5 / ks=1 / **rnet**; the mutant `RNET_K` below reproduces A bit for bit):

| Read | blind | A | dip=18 | ks=0.5 | ks=1 | **rnet** |
|---|---|---|---|---|---|---|
| p95 \|h - 3x3\| band edge, m (x blind) | 46.0 | 82.4 (1.79) | 78.7 (1.71) | 63.3 (1.38) | 54.0 (1.17) | **57.6 (1.25)** |
| p95 \|h - 3x3\| fold ground, m (x blind) | 41.1 | 53.8 (1.31) | 53.9 (1.31) | 49.4 (1.20) | 46.8 (1.14) | **47.5 (1.16)** |
| member proud of 3x3, m | -0.8 | 2.8 | 2.8 | 2.2 | 0.9 | **1.4** |
| `lift` (member on ridge tops) | 1.02 (a) | 2.28 | 2.21 | 1.91 | 1.37 | **1.53** |
| outcrop width p10 / p25 / p50, km; one-cell share | 0.78 / 1.43 / 2.34; 0.034 | 1.43 / 1.43 / 4.16; 0.021 | 1.43 / 2.34 / 4.16; 0.019 | 1.43 / 1.43 / 3.91; 0.023 | 1.43 / 1.43 / 3.91; 0.024 | **1.43 / 1.43 / 3.91; 0.023** |
| speckle (G11) | 0.025 | 0.001 | 0.001 | 0.000 | 0.001 | **0.000** |
| strike valley at the core's edge, m (G10, blind 289) | 289 | 56 | 49 | 60 | 35 | **44** |
| CB-R2 `1+` (outlets, ratio); binding fails | 5, 2.17; 0 | 6, 1.54; 0 | 6, 1.54; 0 | 6, 1.54; 0 | 6, 1.10; 0 | **6, 1.53; 0** |
| coherence on sheet ground; B13a | 0.45; 0 | 0.47; 0 | 0.45; 0 | 0.50; 0 | 0.54; 0 | **0.49; 0** |
| `stuck`; forearc relief p50, m | 0.583; 376 | 0.682; 301 | 0.681; 302 | 0.642; 302 | 0.652; 296 | **0.637; 302** |

(a) Read on the `c` 0 arm (`rock=0`, rock-blind by control flow, eroded on the same stage-5 surface as the rock arms:
its flanks, valley, outcrop and roughness reads equal blind's). The review's blind surface on 71077345 was built before
`sed` moved the forearc's sheet ground, so its own `lift` reads 0.84 on that ground.

**3 200 km 4242** (rnet is A, bit for bit; the `c` 0 arm reads blind's numbers to the digit):

| Read | blind | A = rnet | dip=18 | ks=0.5 | ks=1 |
|---|---|---|---|---|---|
| p95 \|h - 3x3\| band edge / fold ground, m | 467.9 / 308.4 | 458.5 / 309.5 | 453.9 / 309.1 | 459.2 / 308.0 | 457.9 / 301.2 |
| member proud, m; `lift` | -2.4; 1.07 | 32.1; 1.74 | 32.4; 1.71 | 31.6; 1.73 | **15.7; 1.39** |
| speckle; strike valley (G10), m | 0.081; 225 | 0.003; 77 | 0.003; 73 | 0.003; 81 | 0.002; **153** |
| CB-R2 binding fails; coherence; B13a; `stuck` | 0; 0.31; 0; 0.441 | 0; 0.28; 0; 0.511 | 0; 0.29; 0; 0.511 | 0; 0.28; 0; 0.511 | 0; 0.29; 0; 0.474 |

`ks=2` and `dip=18+ks=1` are in `results/wide.jsonl` (ks=2: 71077345 band edge 51.4, proud 0.0; 4242 proud 3.3, valley
210 m).

**Pick: `rnet`** (section 11.11 G-R15). It takes 71077345's band-edge roughness from 1.79 to 1.25 times rock-blind's and
the fold ground's from 1.31 to 1.16, keeps the member on the ridges (`lift` 1.53, blind 0.84), the knife-edge valley
fixed (44 m, blind 289), no binding CB-R2 failure, coherence 0.49, B13a 0; and it leaves 4242, the world the owner liked
rock-aware, exactly as it was. Not kept: `dip` (no visible change: the outcrop was already as wide as the folds' dip makes
it); `ks` (a gaussian in km cures 71077345 as well at 1 km, but on 4242, where it acts below one cell, it halves the
member's relief, 32 to 16 m, takes `lift` from 1.74 to 1.39 and moves G10's median from 77 to 153 m; at 0.5 km it leaves
4242 alone and half-cures 71077345, 1.38 at the band's edge). G10's median on 4242 is a bimodal read (per-piece depths
10-640 m over 10-14 pieces) and the stacked profile shows no valley in any arm, so the 153 m is a fragile number; it is
reported, not explained away, and `rnet` does not move it.

### 13.3 What the frames show (opened)

- `frames/wide_crop_region1600_s71077345.jpg` (cells 540-720 x 1380-1640, 3x; rows blind, A, dip=18, ks=0.5, ks=1,
  rnet; plain and member-tinted with strong contacts red): A's bright-dark wire pairs along the member's rings and the
  band's edge are gone in ks=1 and rnet, fainter in ks=0.5, unchanged with dip=18; rnet reads as rock-blind does, with
  strike ridges along the member and the member plateau's edge as one continuous scarp (a cuesta: its rock is the
  member's broad outcrop where the structural level is high).
- `frames/wide_region1600_s71077345.jpg` (window 463,1310; columns blind, A, dip=18, ks=1, rnet; x1, x4, x4 rock): at x4
  rnet's fold belt is dissected like blind's; one thin straight line remains along the fold belt's outer edge in every
  rock column **and faintly in blind**. It is CB-8's carve edge, not the rock's: across the edge of CB-8's carved ground
  (`cb8.free_mask`) the step is p50 17 m (p90 70) rock-blind, 61-62 m (p90 240-252) with rock, A and rnet alike (shale's
  kappa cut 3x deeper inside the edge). Ruling LA (ac)'s soft fade (CB-8's D12, `belt::dissect::fade`) and LA (ag) (2)'s
  warped outline are CB-8's Rust and are not in this prototype; G15 reads it on the build.
- `frames/wide_crop_region3200_s4242.jpg`, `frames/wide_region3200_s4242.jpg` (window 598,894): 4242's x4 look is the
  same in A, rnet (identical), dip and ks=0.5; ks=1 is slightly smoother.

### 13.4 The zone warp (item 4)

**Why zone 3's edge is straight.** `belt.rs` draws zone 3 where `Section::basement` is 0.5 or more; per cell that value
is `p_basement`, each cell's nearest margin point's basement share (`factors_at` at the margin point) spread over
`SECTION_BLUR_KM`. Every cell takes its nearest margin point's value, so where the margin crosses a patch edge the 0.5
contour runs straight out from the margin across the belt (the Voronoi line of the margin points). Warping
`factors_at`'s own lookup (G-R10) slides that point along the margin but leaves the line straight: the lookup that must
move is the cell's read of `p_basement`.

**The rule (G-R10 (b)):** in the per-cell loop, `Section::basement` is `p_basement` read bilinearly at the cell's box
position displaced by G-R10's warp at its planet km, `(rx + wx / cell_km, ry + wy / cell_km)`, clamped to the box; if
any of the four cells under that point is unreached (`src == u32::MAX`), the cell's own value. That one value feeds the
zone test (`b >= 0.5`), the thin-thick height blend and `FoldAt::basement`, so the zone, the heights and the folds move
together, and no seam can form (a continuous field read at a continuously displaced point).

**Prototype** (`zwarp`, `warped_zone`): since `{p : b(p + w(p)) >= 0.5}` is `{p : p + w(p) in zone 3}` whatever `b`'s
ramp, the prototype samples the dumped zone at the warped point (exact for where the edge goes; rebuilding `p_basement`
from the margins in Python agreed with the dumped zone 3 on only 0.89 of 4242's belt cells, so it was dropped). A
thin-profile cell (zones 1, 2, 6, 9) whose warped point is zone 3 turns 3; a zone-3 cell whose warped point is a
thin-profile zone takes the thin profile's zone of its nearest thin-profile cell; the stage-6 rock of a changed cell is
its nearest cell's of its new kind; round 4's folds and the sheets were rebuilt on the warped zones (`zfold`, `zsurf`:
96 719 to 97 687 fold cells) and the after arm eroded on them. The heights' blend across the edge is the Rust's alone.
Measured: zone 3 gains 1 252 and loses 2 214 of its 63 656 cells on 4242 (71077345: loses 761 of 15 251); its edge
against the thin profile grows from 305 to 376 cells (99 to 119); the mutant `ZAMP` (`amp_km` 40 to 0) moves nothing
(0 and 0, 305 to 305). On the warped zones 4242 reads: no binding CB-R2 failure, coherence 0.28, B13a 0, `stuck` 0.525
(0.511 unwarped), speckle 0.003, the member proud 32.2 m, G10 82 m.

Frames: `frames/zwarp_zones_region3200_s4242.jpg` (cells 560-960 x 1050-1600: dumped, warped at 40 km, warped at 80 km)
and `frames/zwarp_crop_region3200_s4242.jpg` (cells 590-760 x 1060-1260, A above, A on the warped zones below; plain and
rock): the arch's two edges, ruled lines across the belt today, bend by up to the warp's 50 km and kink at its 30 km
octave; at 40 km the right arch's west edge still reads as a gentle curve over its 150 km, at 80 km as an irregular one.
**40 km is kept**: one warp for every rock and zone lookup, so the arch's rock and its patch's columns move together.

### 13.5 The other answers, and the bars they needed

- **LB-B5 (G5), Ruling LA (af) (1):** restated as fold-belt land (zone 2) **cover at least 80 %** (sedimentary, or schist
  inside G-R11's band: metamorphosed cover) and **gneiss at most 10 %**. Measured (`lbb5`, after arm and rnet alike):
  71077345 cover 1.000 / 0.996 at stages 6 / 7, gneiss 0.000 / 0.004 (schist 0.313, the band); 4242 1.000 / 1.000, gneiss
  0.000. Its mutant, the cut read in metres as km (the read multiplies the cut by 1 000, as dropping a `/ 1000.0` would),
  puts gneiss at 0.997 and 1.000: red.
- **F = 0.5** (Ruling LA (af) (2)): G-R14 and G13 carry it (forearc relief 301-302 m in every arm above; blind 376).
- **G6 was red on the reviewed design and is replaced.** CB-C2 (d)'s successor, relief on competent over weak cells
  against rock-blind's, read with the study's own `rockread` on the after arm: 71077345 (423 / 388) / (502 / 374) = 0.81
  against the `c` 0 arm, 4242 (1175 / 1457) / (1180 / 1405) = 0.96, both under its 1.15 (the draft's 1.19-1.64 were read at
  the draft's settings, before G-R12 and G-R13). The level term (G-R13) puts the member on synclines'
  floors and broad plateaus as well as on ridges, so the median relief of competent cells no longer measures "the member
  holds the relief". The study's `lift` does: the member's share of ridge-top cells (5 x 5 maxima standing over 1 m above
  the 5 x 5 minimum) over its share of all cells, on the intersect ground: rock-blind 1.02 and 1.07, A 2.28 and 1.74,
  rnet 1.53 and 1.74, ks=1 1.37 and 1.39. G6 is now `lift` at least 1.25 per world (judgement, between rock-blind's
  1.02-1.07 and the pick's 1.53); its mutant, `c` 1 to 0 (arm `rock=0`), reads 1.02 and 1.07: red.
- **Etched lines (G14, new):** on a map whose network block is 2 cells or more (800 and 1 600 km), the p95 of
  |h - 3 x 3 mean| after stage 7 at most 1.35 times rock-blind's on the band's outer edge and 1.25 times on fold ground
  (judgement: under ks=0.5's 1.38, which the frames show half-cured, over the pick's 1.25 and 1.16 with room for the
  build's own rounding). The literal mutant `RNET_K` (`k = int(round(...))` to `k = 1`) reproduces A bit for bit (1.79,
  1.31): red on both. Read on 71077345 only; the 800 km read is owed on the Rust build.
- **Carve edge (G15, new, proposed, read on the build):** on the edge cells of CB-8's carved ground, the p50 step from the
  cell up to its highest uncarved 3 x 3 neighbour, CB-7 on over CB-7 off, at most 1.5 (judgement). This prototype has no
  fade and reads 61 / 17 m (3.6), so it is not run here. Its mutant: D12's fade weight forced to 1 wherever it is over 0
  (the carve without its fade, as here), which must turn it red.

**Judgement (LA (y)).** With `rnet` 71077345 reads at least as well as rock-blind in the crops and at x4: the etched
rings and the band's edge line are gone, the knife-edge valley stays fixed (44 m against blind's 289), the forearc is
keeps 0.80 of rock-blind's relief (302 m against 376, G13), and the member holds strike ridges as rock-blind's whalebacks do not; what is left is the
carve edge's line, which rock-blind has too and CB-8's own fade and warp (LA (ac), (ag)) address in Rust. 4242 is
unchanged. Section 11.11 is marked **reviewed, ready to build**; no owner question is owed. G15 and the 800 km G14 read
are the build's first checks.

### 13.6 Reproduce

```
set CB5_FIELDS=<harness dumps>  CB5_OUT=<scratch holding section 12.4's out_b files>  CB7R_SED=1
py -3.11 -I cb7w.py run <stem> <A>+rnet=1        (and +dip=18, +ks=0.5, +ks=1, +ks=2, +dip=18+ks=1; and the G6 mutant,
                                                  <A>+rnet=1 with rock=1 written rock=0)
cb7.cmd_rockread(<stem>, cb7r.ROUND4, <erosion>+<arm>)   (from Python, after cb7r.set_opts(<arm>): `lift`)
py -3.11 -I cb7w.py wread <stem> <A> <out_a>:blind <out_b>:<arm>...
py -3.11 -I cb7w.py lbb5 <stem> <out_b>:<A>
py -3.11 -I cb7w.py limb <stem>...   ;   py -3.11 -I cb7w.py zcheck <stem>
py -3.11 -I cb7w.py crop wide_crop_<world> <stem> <y0,y1,x0,x1> <out_a>:blind <out_b>:<arm>...
py -3.11 -I cb7w.py frame wide_<world> <stem> <y,x> <out_a>:blind <out_b>:<arm>...
set CB7W_ZWARP=1 (own CB5_OUT with d3_ and f6_..._none):  cb7w.py zfold <stem> ; cb7w.py zsurf <stem> ; cb7w.py run <stem> <A>
py -3.11 -I cb7w.py rockbox zwarp_crop_<world> <stem> <box> <out_b>:<A> z:<out_z>:<A>
py -3.11 -I cb7w.py zframe zwarp_zones_<world> <stem> <box> 40 80
py -3.11 -I cb7w.py mutant RNET_K 'k = int(round(float(cb8.parse(cb7.EROSION)[1]["net"]) / cc))' 'k = 1' run <stem> <A>+rnet=1   (own CB5_OUT)
py -3.11 -I cb7w.py mutant ZAMP 'def warped_zone(w, amp_km=40.0):' 'def warped_zone(w, amp_km=0.0):' zcheck <stem>
```

Each erosion run takes 3-6 minutes on 2048 cells (eight ran side by side). No Rust, no test run: no engine code changed.

## Sources

Dahlen 1990: https://planetarygeoscience.uchicago.edu (the PDF, opened 2026-12-20); Schmalholz and Mancktelow 2016:
https://se.copernicus.org/articles/7/1417/2016/ ; Clift and Vannucchi 2004: doi:10.1029/2003RG000127 (the PDF opened);
Stock et al. 2005: doi:10.1130/B25560.1 ; Zondervan et al. PRF 2022 abstract (GSA-hosted handout); Hoek and Brown 1997:
https://www.rocscience.com/assets/resources/learning/hoek/Practical-Estimates-of-Rock-Mass-Strength-1997.pdf ;
Sherkati et al. 2006: doi:10.1029/2004TC001766 ; Costa and Vendeville 2002, Stewart 1996, Sklar and Dietrich 2001,
Stock and Montgomery 1999, Zondervan et al. 2020, Currie et al. 1962: abstracts through search; Boyer 1995 and
Pfiffner 2006: records only, not used for any number.
Review (section 12): Molnar, Anderson and Anderson 2007, JGR 112, F03014, doi:10.1029/2005JF000433 (search summary only:
tectonics acts on erosion through fracturing); US National Park Service, "Valley and Ridge Province"
(nps.gov/articles/valley-and-ridge-province.htm, read: plunging folds, resistant sandstones and conglomerates hold the
ridges, limestones and shales the valleys, trellis drainage, water gaps); Hack 1960 (Fable's citation for synclinal
mountains) not opened.
Section 13: Glade, Anderson and Tucker 2017, "Block-controlled hillslope form and persistence of topography in rocky
landscapes", Geology 45(4), 311-314, doi:10.1130/G38665.1 (the PDF refused automated fetching; the 2016 GSA abstract was
read: "The hard layer releases resistant blocks that then armor the underlying rock from weathering"; no distance taken
from it); limb dip and outcrop width (true thickness / sin dip) are textbook structural geometry, measured here on the
folds themselves rather than taken from a source.
