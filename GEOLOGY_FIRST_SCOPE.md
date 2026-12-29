# GEOLOGY_FIRST_SCOPE.md — lithology, layering and age drive every landform process

> **RR-5, 2026-12-29:** the model is always on: `geology_model` and `geology_carve` are gone, and so are `golden_parity_pipeline.rs`, `geology_gf6.rs` and the
> replay arms of `gf0_geology_harness.rs` that ran on the HTML's order of the surface processes. What they measured stands below as dated numbers.
> `geology_processes`, `relief_model` and `geology_karst` are still switches.

> **Lean since 2026-11-29 (Ruling IG).** The full original (the measured findings of GF-0 to GF-8, the GF-10 NO-GO,
> the stream-power refresh and every as-built "measured" section, 5 610 lines) is frozen verbatim as
> `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`. Every section number and heading below is kept, so a citation
> such as `§4.11` or `§7 "GF-5 measured and built"` still resolves; a heading whose body was cut says so and points
> to the original. Status is `cartalith-native/docs/STATUS.md`, never this file.

**What this is.** The scope for owner **Ruling BH** (2026-09-27, `LARGE_ITEM_RULINGS.md`, *"geology first; every
landform process reads it"*): a pre-erosion lithology model (11 rock types, Ruling BJ), an explicit caprock-over-substrate
column, a reordered stage graph, each landform process's rock-dependent formula, a two-arm measurement with numeric bars,
and milestones **GF-0 to GF-13**. It was amended by Rulings BJ (painting, a simple geological clock), BM and BN (relief by
construction, rift terms, coastline may move under construction) and BY (GF-12, the uplift-driven stage, dropped). The
owner questions in §9 were answered by those rulings and by Rulings CG, CH and EA.

**What is open.** GF-9: re-measure every switch-on bar (§5.2) on today's app worlds and switch on what passes
(Ruling EA item 5), with GF-8's Rock drafts saved alongside (`OUTSTANDING_WORK.md`, Geology). The processes ship built and
off in the app (`geology_processes`, `relief_model`, `geology_karst`, `geology_carve`).

**What this is not.** It does not track progress. A ruling on any owner question in §9 is recorded in
`LARGE_ITEM_RULINGS.md`, not here. Symbols are named instead of line numbers, because line numbers drift. No timing or
landform figure in §1-§4 was measured when written; the measured figures are in the archived §5.4-§5.11 and §7, each
with its command. **Order with Ruling BG** (landslips and pinnacles): BG builds on this model; §10 lists what it gets.

---

## 1. Today's pipeline, read at its symbols

### 1.1 Stage order of `cartalith_engine::generate_terrain`

The stage order of `cartalith_engine::generate_terrain` as read on 2026-09-27 (world-structure overrides, continentality, tectonics, heights, the light erosion pass, evolve cycles, sediment fill, glacial, coastal, channels, carve, lakes, deltas, climate) is superseded by §3.1, which gives the order the build follows, and by the function itself. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 1.2 Every field that encodes geology

Which `WorldState` fields encode geology on 2026-09-27 (`resistance_field`, the seven-class legacy lithology, tectonic regime, uplift proxies) is read from the symbols and from §2.5, which gives the column that replaced them as the rock source. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 1.3 Every shaping process: does it read rock today?

The audit of whether each shaping process read rock on 2026-09-27 (none did beyond `resistance_field`) is now §4.1-§4.11, one process each, with the rock-dependent formula it takes. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 1.4 What `archive/EROSION_GEOLOGICAL_TIME_SCOPE.md` provides

Ruling BJ answered this section: it asked whether geological time is a clock, and the answer was a simple clock (§4.12), not the retired scope's iterated landscape-evolution model. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 1.5 Where rock already reaches the product

Where rock reaches the product on 2026-09-27 (the resistance field behind erosion, the legacy lithology colour, three landmark kinds) is the starting point the column replaces; `STATUS.md` says what reads it now. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

## 2. The lithology model

### 2.1 Principles

1. **Computed before any erosion, from causes only.** The inputs are:
   - plate crust (`crust_field`) and plate identity;
   - the boundary type and distance to it (a labelled distance transform, §2.4);
   - convergence stress;
   - margin distance (`age_field`, used under its real meaning);
   - volcanic intensity and **setting**;
   - the pre-erosion surface (structural lows collect sediment);
   - latitude;
   - a seeded facies field.

   **No input is a product of erosion or of present climate.** This removes
   the legacy circularity, where "limestone" meant "wet post-erosion lowland".

   **As built (read at `geology::GeologyInputs`, 2026-12-13):** plate
   identity, convergence stress, shear and `age_field` are **not** inputs.
   `build_geology` reads the crust, the boundary mask and type, the volcanic
   field and trace, the pre-erosion field and sea level, the rows' latitude
   and the blur radius; the margin distance is its own labelled distance
   transform over the boundary mask. The list above is the design; where it
   and the struct disagree, the struct is what runs. LB-4
   (`MOUNTAIN_BELT_REALISM_STUDY.md` §10) would add BR-2's belt zones.
2. **The column has explicit layers** (§2.5). A caprock over a substrate is
   recorded as such, with the contact's elevation.
3. **Properties come from one table**, indexed by rock type (§2.3). No
   per-property raster is stored. Each process looks up the rock exposed at
   the cell.
4. **Never encode "no value" as a plausible value** (`MISTAKES.md`). A
   single-layer cell has *no* contact. It is not a contact at `0.0` or `−1`,
   because both are valid normalised elevations. Readers go through an
   accessor that returns `Option`.

### 2.2 Rock types (11; Ruling BJ answered §9 Q1)

| # | Rock | Where it comes from (setting) | Projects to legacy class (civ, render) |
|---|---|---|---|
| 0 | **Granite / granitoid** | Old continental interior (high margin distance); batholith belts behind continental arcs | 0 Granite |
| 1 | **Gneiss** | High-grade core of a collision orogen (continental `COLLISION`, high stress, small margin distance) | 6 Metamorphic |
| 2 | **Schist / slate** | Flanks of an orogen, and sheared `TRANSFORM` zones on continental crust | 6 Metamorphic |
| 3 | **Plateau (flood) basalt** | Hotspot and rift provinces on continental crust. Layered lava, often over sediment: **the Trotternish case** | 1 Basalt |
| 4 | **Oceanic basalt** | Oceanic plates; `ARC_OO` basement | 1 Basalt |
| 5 | **Andesite** | Arc volcano cores (`SUBDUCTION_OC`, `ARC_OO`, and the `Arc` setting) | 2 Andesite |
| 6 | **Tuff / volcaniclastic** | Arc volcano flanks and aprons (outer edifice radius) | 2 Andesite |
| 7 | **Limestone** | Sedimentary cover in structural lows at low latitude (warm shallow seas), by facies field | 3 Limestone |
| 8 | **Sandstone** | Sedimentary cover, coarse facies; rift-basin fill | 4 Sandstone |
| 9 | **Shale / mudstone** | Sedimentary cover, fine facies. The default **substrate** under a sedimentary or volcanic cap | 5 Shale |
| 10 | **Unconsolidated** (alluvium, talus, marine sediment) | Not a pre-erosion rock. It is **regolith** written by deposition during generation (§2.5) | 5 Shale (a lossy projection, and disclosed) |

Impact breccia (from `impact_field`), evaporite and dolomite are left out of the
first build (§9 Q1, Q10).

### 2.3 Properties per rock type

**Most per-rock numbers below are judgements.** A literature ordering or range
constrains each one, and each is tuned by a GF-0 measurement. The columns:

- **s** — normalised strength, 0–1. It is read by the relief metric, landslip
  susceptibility (BG) and the landmark rules. It is taken from the midpoint of
  the indicative Selby rock-mass-strength class: very weak < 26, weak 26–50,
  moderate 51–70, strong 71–90, very strong 91–100 (Selby 1980). The class per
  rock is a **judgement**, from typical intact strength and joint spacing.
  Selby's score is site-specific and is not a property of a rock name.
- **κ** — the stream-power `K` multiplier. The ordering follows Stock &
  Montgomery (1999), whose calibrated `K` spans several orders of magnitude
  across lithologies: granitoids and metamorphics lowest, volcaniclastics and
  mudstones highest. It also follows Sklar & Dietrich (2001), whose abrasion
  experiments give erosion rate ∝ (rock tensile strength)⁻². The values are a
  **judgement**, compressed to a 0.3–4 range (13×) so that 9 iterations stay
  stable and legible. §4.1's contrast exponent tunes the spread.
- **θc** — the critical (threshold) hillslope angle in degrees. It is a
  **judgement** anchored to Selby's strength-equilibrium relation between
  rock-mass strength and slope angle (Selby 1980, 1993). For loose debris it is
  the angle of repose, about 30–40° in the standard texts (e.g. Carson & Kirkby
  1972). Verify that figure at the source before pinning it.
- **γ** — the glacial erodibility multiplier (abrasion plus quarrying).
  Quarrying is controlled by fracture spacing: Dühnforth et al. (2010); in NW
  Scotland, Krabbendam & Glasser (2011). Abrasion follows Hallet (1979). The
  values are a **judgement**.
- **ρ** — the cliff-retreat multiplier. Sunamura (1977, 1992) makes retreat
  rate depend on wave force relative to rock compressive strength, with
  retreat rates spanning roughly four orders of magnitude from crystalline
  rock to unconsolidated deposits. The values are a **judgement**, compressed.
- **σ** — solubility class. Carbonate dissolution is the karst process (Ford &
  Williams 2007).
- **P** — permeability class, following the hydraulic-conductivity ranges in
  Freeze & Cherry (1979), Table 2.2. It lowers surface runoff and so drainage
  density (Carlston 1963).
- **J** — the jointing and layering class.

| Rock | Selby class (s) | κ | θc (°) | γ | ρ | σ | P | J (jointing / layering) | Hoek–Brown `mi` (Marinos & Hoek 2000) |
|---|---|---|---|---|---|---|---|---|---|
| Granite | strong–very strong (0.85) | 0.30 | 60 | 0.5 | 0.10 | 0 | low (fractured: moderate) | massive; widely spaced sheeting joints | 32 |
| Gneiss | strong (0.80) | 0.35 | 55 | 0.6 | 0.15 | 0 | low | foliated; moderate spacing | 28 |
| Schist / slate | moderate (0.60) | 0.80 | 40 | 1.2 | 0.50 | 0 | low | foliated; close spacing, anisotropic | 12 |
| Plateau basalt | strong (0.75) | 0.40 | 60 | 1.3 | 0.20 | 0 | high (vesicular, jointed) | columnar; flow-layered, so **bedded** | 25 |
| Oceanic basalt | strong (0.75) | 0.40 | 45 | 1.0 | 0.20 | 0 | high | pillowed, blocky | 25 |
| Andesite | moderate–strong (0.70) | 0.50 | 45 | 1.0 | 0.30 | 0 | moderate | blocky | 25 |
| Tuff | weak (0.35) | 2.0 | 35 | 1.5 | 3.0 | 0 | moderate | bedded, weak | 13 |
| Limestone | moderate–strong (0.70) | 0.60 | 55 | 1.0 | 0.30 | **1** | high (karst) | bedded; jointed | 9–10 |
| Sandstone | moderate (0.60) | 0.80 | 50 | 1.1 | 0.60 | 0 (calcareous cement: low) | moderate | bedded; widely jointed | 17 |
| Shale / mudstone | weak (0.30) | 2.5 | 30 | 1.8 | 1.5 | 0 | very low | fissile, thinly bedded | 6 (mudstone 4) |
| Unconsolidated | very weak (0.10) | 4.0 | 33 | 3.0 | 10 | 0 | high (sand, gravel); low (clay, till) | none | n/a |

Where a value is a literature figure rather than a judgement, it is the
Hoek–Brown `mi` column, and the Selby class boundaries. **Before GF-1 pins
them, GF-1's lane opens the cited table and checks each figure.** It replaces
any figure it cannot verify, and says so. The bibliography is in §11.

### 2.4 Derivation rules (GF-1)

**Inputs.** All of these exist before erosion (the design; §2.1 says which
`build_geology` reads as built, which are fewer: no `plate_id`, stress, shear
or `age_field`):
- `crust_field`, `plate_id`
- `boundary_mask`, `boundary_type`, `stress_field`, `shear_field`
- `age_field`, the **margin distance**, named as such in the new code
- `volcanic_field`, plus a new per-cell `volcanic_setting` raster. It is the
  setting of the edifice that won the `max` in the stamper. Today the setting
  is discarded; storing it is plumbing, not new classification.
- the pre-erosion normalised `field`, and `sea_level`
- latitude, from `climate.lat_n` and `climate.lat_s`
- a seeded low-frequency facies noise (`fbm`, `pfbm` under world-wrap)

**Steps.**

1. **Labelled boundary distance.** A two-pass chamfer transform, like
   `build_age_field`'s, that also carries the **type** of the nearest boundary
   cell, and the crust sign on that side. It gives `(d_margin, nearest_type)`.
   It wraps in x for world maps. `build_age_field` does not wrap, and its
   golden pins that. The new transform is a separate function, so the golden
   is untouched.
2. **Basement** (the deepest unit):
   - Oceanic plate → oceanic basalt.
   - Continental, nearest type `COLLISION` and `d_margin < w_core` → gneiss.
     Between `w_core` and `w_orogen` → schist.
   - Continental, nearest `SUBDUCTION_OC` (continental side) within the arc
     belt → granite (the batholith).
   - Continental, nearest `TRANSFORM` within `w_shear` → schist.
   - Continental, nearest `RIFT` within `w_rift` → sandstone and shale basin
     fill over basement. That is a two-layer column.
   - Otherwise → granite, the old interior.

   The widths `w_*` are fractions of `tect.blur_r` in cells. That is the same
   scale the stress blur already sets, so belts scale with plate size. Their
   values are **judgements**, tuned in GF-1 by the rock-type-share report
   (§5, bar B10).
3. **Sedimentary cover.** This applies to continental cells in **structural
   lows**, where the pre-erosion height is below its own wide blur by more
   than a threshold, and more than `w_orogen` from an active margin:
   - Cover thickness is proportional to depression depth, times the facies
     noise.
   - Cap facies: limestone where |latitude| is below a carbonate band
     (**judgement**, since present latitude stands in for palaeolatitude, and
     this is disclosed); otherwise sandstone.
   - The cover's lower unit is shale.
   - So a thick cover is a two-layer column, strong cap over weak shale.
   - A thin cover leaves basement exposed.
4. **Volcanic overlay.** This applies where `volcanic_field > v_th`:
   - Hotspot or Rift setting → a **plateau basalt cap** over whatever was on
     top. The previous top becomes the substrate. Sediment under basalt is the
     Skye stratigraphy.
   - Arc setting → andesite at the edifice core, tuff at the outer radius.
   - Cap thickness is proportional to volcanic intensity × edifice height.
5. **Formation age.** A relative ordinal per unit, with no years:
   basement < cover < volcanic < regolith. It is what "age layers" means here.
   The §4.12 clock does not change it: the clock scales how long the processes
   have run, not when each unit formed.

### 2.5 The column

Per cell:

| Raster | Type | Meaning |
|---|---|---|
| `rock_top` | `u8` | Uppermost bedrock unit (the cap, or the only unit) |
| `rock_sub` | `u8` or `NO_LAYER` | The unit beneath the contact. `NO_LAYER` (a named constant, never a valid rock index) means a single-layer column |
| `contact` | `f32` | **Absolute** normalised elevation of the cap/substrate contact. Meaningful only where `rock_sub != NO_LAYER`. Every reader goes through `Column::substrate(i) -> Option<(Rock, f32)>` |
| `regolith` | `f32` | Thickness of unconsolidated material on bedrock, in normalised units. `0.0` is a real value: bare rock |

**The exposure rule**, used by every process, is:

```
exposed(i) = Unconsolidated          if regolith[i] > R_EXPOSE
           = rock_top[i]              if single-layer, or field[i] ≥ contact[i]
           = rock_sub[i]              otherwise
```

*Amended for Ruling BJ.* The threshold was `regolith > 0`. The clock (§4.12)
adds weathered mantle everywhere, a few metres thick, and at `> 0` that would
hide every bedrock cell under "unconsolidated". `R_EXPOSE` is **5 m**,
converted to normalised units by `(1 − sea) / peak_m`. It is a **judgement**:
it sits above the weathering mantle's largest value at the clock's maximum
(2.7 m, arithmetic in §4.12), so weathering alone never hides the rock, and
below the thickness of the deposits that should (alluvium, talus aprons and
marine sediment, which at map scale are tens of metres and more). GF-2 reports
the share of land where `regolith` lies between 0 and `R_EXPOSE`.

Erosion strips regolith first, then the cap. Once the cap is breached, the
substrate is exposed. Nothing else is needed for scarps to emerge: the weak
substrate lowers faster (κ), and the cap edge keeps a steep face (θc).
Layered-landscape modelling shows the same behaviour: Forte et al. (2016);
Perne et al. (2017).

Contact geometry is horizontal, plus a gentle low-frequency warp so that the
outcrop line is irregular. Dip is §9 Q8.

**Memory**, by arithmetic: 1 + 1 + 4 + 4 = 10 B per cell, plus 1 B per cell for
`volcanic_setting`. At 2048 × 1311 that is 29.5 MB. The painting provenance
mask (§4.13) adds 1 B per cell when anything has been painted, which makes 32.2
MB. It is stored in the save, as §2.6 specifies.

### 2.6 The save format (GF-1 writes it; GF-8 adds the painted mask)

Ruling BJ requires the painted layer to persist and the change to be backward
compatible, so the format is specified here rather than left to GF-1. It
follows `SAVEFILE_COMPAT.md` §8.3's substrate set in every rule. It is a
**separate set with its own manifest member**, not a new version of the
substrate member. §8.3 says a reader MUST refuse a substrate `version` it does
not know, so bumping that version would make every older build drop the flow
and channel grids of a new save. A separate member costs an older build
nothing.

| Path | Element | Meaning | Present when |
|---|---|---|---|
| `rasters/rock_top.u8` | u8 | Uppermost bedrock unit, `0 … 10` (§2.2's index). A reader MUST refuse the set if a value is above 10 | the set is written |
| `rasters/rock_sub.u8` | u8 | The unit beneath the contact, `0 … 10`, or **255 = no second layer** (`NO_LAYER`). Any other value: refuse the set | the set is written |
| `rasters/rock_contact.f32` | f32 | Absolute normalised elevation of the contact. A writer MUST write **NaN** where `rock_sub` is 255, so a reader that forgets the gate reads NaN, never a plausible elevation. A reader MUST ignore it there, and MUST refuse the set if a two-layer cell's contact is NaN | the set is written |
| `rasters/regolith.f32` | f32 | Unconsolidated thickness, in the heightmap's normalised units. `0.0` is a real value: bare rock | the set is written |
| `rasters/volcanic_setting.u8` | u8 | `0` none, `1` arc, `2` rift, `3` hotspot, `4` unclassified (`setting_code::UNCLASSIFIED`, a `stamp_volcanoes_simple` placement; §5.5 found this table had no code for it, and GF-8 added it). Anything else: refuse the set | the set is written |
| `rasters/rock_painted.u8` | u8 | `1` where the user painted any of rock, substrate or cap (§4.13); `0` where the column is as generated | `geology.painted` is true |
| `rasters/structural_surface.f32` | f32 | GF-11's `Construction::Built` surface. Added in GF-8: the painted window's re-erosion branches on whether the world was constructed, so the record must survive a reopen (`SAVEFILE_COMPAT.md` §8.4) | `geology.construction` is `"built"` |

**The manifest member.** `project.json`'s top-level `geology`:

```json
"geology": {
  "version": 1,
  "grid_width": 2048,
  "grid_height": 1311,
  "age": 1.0,
  "painted": true,
  "construction": "off"
}
```

(`grid_width`, `grid_height` and `construction` were added when GF-8 built the
set: the grid lets a reader refuse a set spliced into another world's archive by
name; `construction` is `"off"`, `"skipped"` with `construction_skip`, or
`"built"`. The normative text is `SAVEFILE_COMPAT.md` §8.4.)

- `version` is this set's own version. A reader MUST refuse any it does not
  know, and then opens the world as having no column.
- `age` is the clock value (§4.12) the column and the terrain were produced
  with. It belongs here for the reason `integrated_drainage` belongs in the
  substrate member: it is a property of these grids, and the parameter may
  since have moved. The parameter itself is also saved with the other
  generation parameters (`params.rs` `PARAMS` and `JS_PATHS` rows).
- `painted` says whether `rock_painted.u8` is present. **Absent is recorded
  absent**: a world nobody painted writes no mask, and a reader MUST NOT
  substitute an all-zero one on re-save.

**Writer obligations.** Write the member and every raster it promises in one
save, or neither. A world with no column (opened from an older save, or an
import before GF-1's single-layer import column) writes neither. It does not
invent a column.

**Reader obligations.** Treat the set as complete only when the member is
present, its `version` is known, and every raster it promises was read at the
right length and in range. Anything less is **no column**:
- every rock reader is dashed with the reason *"saved before geology"*;
- civ falls back to `build_lithology`, as GF-1 specifies;
- the Rock paint target (§4.13) is disabled with the same reason.

**Backward compatibility, both directions.** `format_version` stays 2, on
§8.3's own reasoning: the change is additive.
- **An old save in a new build** has no `geology` member, so it opens with no
  column, as above. Its clock is read as **1.0**. That is not a guessed
  default: τ = 1 reproduces the pre-clock pass counts by control flow (§4.12),
  so 1.0 is exactly the value that world was generated with. It is the loader
  convention `integrate_drainage` already set: an absent key reloads the world
  as it was.
- **A new save in an old build**: the old reader finds the new `rasters/`
  names, carries them as foreign entries (§6.2) and reads the terrain as
  before. Its re-save keeps the rasters but not the member. A new reader then
  sees rasters with no member and treats the world as having no column. That
  is §8.3's safe direction: a world may lose its paint in an old build, but it
  is never read wrong.
- A round-trip test is built from a **real prior-format archive**
  (`git show <sha>:` of a save written before GF-1), not from an empty fixture
  (`MISTAKES.md`, *"Write a backward-compatibility test"*). It asserts that
  the archive opens, reads as having no column, and re-saves with no
  `geology` member and no `rock_*` rasters.

`SAVEFILE_COMPAT.md` §8.4 carries this table; GF-1 did not write it, and GF-8
built the whole set, `rock_painted.u8` included (§7, "GF-8 measured: the save
slice").

---

## 3. The new stage order

### 3.1 Dependency graph

```
plates ─ assign ─ stress ─┬─ flexure ─┐
   │                      ├─ age (margin distance) ─ heterogeneity ─┐
   │                      └─ boundary_type, shear                   │
   └─ crust (base_raw) ─ base_field ────────────────────────────────┼─ height ─ normalize
                                                                    │
volcanism (+ setting kept) ─ craters ─ clamp ─ sea level ◄──────────┘
        │
        ▼
 ┌──────────────── GEOLOGY (new, GF-1) ────────────────┐
 │ labelled boundary distance → basement → cover       │  reads only the
 │ → volcanic overlay → column (top, sub, contact)     │  above; no climate,
 │ → regolith = 0                                      │  no erosion output
 └─────────────────────────────────────────────────────┘
        │
        ▼
 priming flow(area) → temperature → weather → correctors (→ currents)
        │
        ▼
 ┌──────────────── LANDFORM PROCESSES (each reads exposed rock) ──────────┐
 │ stream power (κ; contact switch in-loop) → rebound (moves the column)  │
 │ → threshold hillslope (θc, extent-scaled)                   [new, GF-3]│
 │ → karst dissolution (σ, runoff)                             [new, GF-5]│
 │ → glacial (γ) → rebound                                  [moved, GF-4] │
 │ → coastal (ρ)                                                   [GF-4] │
 │ → [velocity, hillslope diffuse, evolve cycles, sediment fill, tidal]   │
 │   deposition → regolith                                                │
 └────────────────────────────────────────────────────────────────────────┘
        │
        ▼
 routing → channels (flow uses permeability-reduced runoff, GF-5)
 → Strahler → trace → intensity → carve_channel_network (half-width ω, GF-6)
        │
        ▼
 climate refresh (flow_discharge, temperature, weather, correctors)
        │
        ▼
 outside generate_terrain: civ affordances read the stored column
 (projected to the 7 legacy classes) instead of build_lithology
```

### 3.2 What moves, and why

1. **The geology stage is inserted after volcanism, craters and sea level, and
   before the first flow.** Every input is final by then. No climate or erosion
   output is available to it, by construction.
2. **Every landform process runs before the final hydrology trace.** Today, in
   the app, glacial erosion runs after the channels are traced (§1.1). Moving
   it, and the other `passes.*`, ahead of `build_channels_routed` means the
   network and carve describe the final surface.
   - The light stream-power pass stays gated by `carve_rivers`, as today.
     Changing that gate would change `carve_rivers = false` worlds, which is
     outside this ruling.
3. **Weathering and erosion of the cap expose the substrate** through the
   exposure rule. It is re-evaluated after every process, and *inside* the
   stream-power solve (§4.1).
4. **Rebound lifts the column.** `isostatic_rebound` adds `0.8·blur(...)` to
   `field`. GF-2 adds the same increment to `contact` and to the bedrock
   surface. Otherwise rebound would re-bury an exposed substrate, or expose one
   that erosion never reached.
5. **Deposition becomes regolith.** Stream power's internal deposition,
   `route_sediment`, the tidal flats, the marsh bump and the talus moved by the
   threshold hillslope all write their net height gain to `regolith`.
6. **`dynamic_lithology` is superseded.** The explicit column replaces the
   exhumation heuristic. §9 Q9 asks the owner to confirm removing the toggle
   (§7p).
7. **The clock scales pass counts; it adds no stage** (§4.12, Ruling BJ). At
   its default of 1.0 every pass count is today's, by control flow. §4 adds
   passes where it says so, and GF-0's B9 measures their cost.
8. **Ruling BM adds two stages, behind their own switch** (§4.16 gives the
   full order). *Construction* (§4.14) runs right after the geology stage and
   before the priming flow, so climate, rain and the first flow already see
   the rock-shaped surface. *The uplift-driven stage* (§4.15) replaces the
   light pass's stream power and rebound, and GF-3's threshold hillslope
   still follows it before the trace.

---

## 4. Per-process changes, with formulas

**One mechanism applies throughout.** Each kernel gains an **optional**
per-cell coefficient slice. `None` takes the existing arithmetic, by control
flow. So every kernel golden stays bit-identical by construction, not by
coincidence (`MISTAKES.md`: *"identity by control flow beats identity by
arithmetic"*).

### 4.1 Stream power (GF-2)

Today:

```
Cc_i = K·g·max(0.05, 1 − 0.7·resist·R_i)·(1 + 2·ck·rain_i)·dt·A_i^m / L_i
```

It becomes:

```
Cc_i = K·g·κ(exposed_i)^c ·(1 + 2·ck·rain_i)·dt·A_i^m / L_i
```

- `c` ∈ 0–1 is the **rock contrast**. `c = 0` gives uniform rock. The existing
  "Rock resistance" control (`tect.resist`) is repurposed as `c`, so the GUI
  gains nothing new (§9 Q5).
- **The contact switch inside the implicit loop.** The kernel precomputes
  `Cc_cap` and `Cc_sub`. After it updates `fld[i]`, if the column has a
  substrate and `fld[i] < contact[i]`, it sets `Cc[i] ← Cc_sub[i]`.
  - Receivers, drainage area and the fill stay as they are: they are frozen
    before the iterations today.
  - The cost is one comparison per cell per iteration.
  - Without the switch, a cap breached in iteration 3 would erode at cap
    rates until the next process, because the default path calls the kernel
    once.
- `tile_erode` (EF-3) takes the same slice, resampled the way its test
  resamples `resist` today, whenever EF-3 gains a production caller.
- **GPU.** `GPU_STREAM_POWER_SCOPE.md` (SP-G) must take the κ slice and the
  contact switch. Its per-cell `Cc` phase already runs per cell.

### 4.2 Isostatic rebound (GF-2)

```
field += 0.8·b
contact += 0.8·b
```

The bedrock surface moves with it, where `b = blur(max(0, pre − field))`. The
kernel's own output is unchanged. The column update runs in the caller.

### 4.3 Threshold hillslope (GF-3; a new generation stage)

This is `erode_thermal`'s rule with a per-cell threshold. It is physically
scaled, which fixes the extent-blindness §1.3 notes, for this use.

```
talus_i = tan(θc(exposed_i)) · cell_m · (1 − sea) / peak_m
```

- `cell_m = map_width_km·1000/gw`.
- Excess over `talus_i` moves downslope as in `erode_thermal`: `0.5·0.25` of
  the excess, split by excess share.
- **The moved mass becomes regolith** where it lands, which is the talus
  apron.
- The number of passes, `N_h`, is a **judgement**. GF-3 measures it against
  the cap-edge bar (B4) and the cost bar (B9).
- The scalar `erode_thermal` stays the manual Erode op's kernel. Its golden
  (`golden_parity_thermal.rs`) is untouched, because the per-cell form is an
  `Option`.

**What to expect.** At 800 km over 2048 cells, a cell is about 390 m wide
(arithmetic). A cell-mean slope above about 40° is then a steep feature, so
the threshold binds mainly at cap edges and at finer extents. GF-0 measures the land slope
distribution at 80, 800 and 8 000 km before GF-3 fixes any value.

### 4.4 Glacial (GF-4)

```
e_i = kg · γ(exposed_i)^c · g · Q_i^mg · S_i · 0.001
```

The flanking `u_factor` and the cirque `0.6` terms scale with the same `e_i`.

### 4.5 Coastal (GF-4)

```
wave cut:  Δ_i = − wave_str · exposure · 0.002 · ρ(exposed_i)^c
debris:    +wave_str · exposure · 0.0005 · ρ(exposed_i)^c  to each land neighbour, written to regolith
estuary:   cut_i × ρ(exposed_i)^c
```

The coastal pass is **off at both boundaries** today. Rock-aware cliff
retreat, and BG's sea stacks, need it on in the app. **Ruling BJ confirms the
default of §9 Q7: GF-4 turns it on in `cartalith_engine::params::defaults()`**
(`p.passes.coastal = true`), in the same change that makes cliff retreat read
rock, so hard headlands and soft bays follow the geology. It stays off in
`WorldParams::defaults`, like glacial under Ruling AU. Its measured cost is
disclosed in `GENERATION_PARAMETERS.md`'s *"The six deliberate divergences"*,
which becomes seven.

### 4.6 Karst and permeability (GF-5)

```
dissolution:  Δz_i = − k_k · σ(exposed_i) · rain_i        (land cells only)
runoff:       rain_eff_i = rain_i · (1 − φ · P(exposed_i))
```

- `rain_eff` is used for the **channel network's** flow.
- `k_k` and `φ` are **judgements**, tuned by B5 and B8. The rate is
  proportional to runoff, which is the standard control on carbonate
  denudation (Ford & Williams 2007).
- The dissolution pass may leave closed depressions (dolines). With
  `integrate_drainage` on they route through the fill, which is correct for
  karst: the water goes underground.
- **Spring line.** Where a permeable cap sits over an impermeable substrate and
  the contact outcrops, GF-5 records the cell as spring-line potential. The
  landmark *spring* reads it.

### 4.7 River carve (GF-6)

```
half_w = min(4·width_k, (0.8 + 0.5·(o − 1))·width_k) · ω(run)
```

- `ω` is the median over the run of a per-rock valley-width factor: narrower
  in strong rock, wider in weak. Bedrock-channel width varies with rock
  resistance (Montgomery & Gran 2001). The values are a **judgement**.
- The per-step `drop = 0.0006`, `CARVE_LAND_MARGIN` and `CARVE_KEEP_LAKE_DEPTH`
  **do not change.** They are the hydrological guarantees RV-1 measured.
- **Knickpoints.** Where a run crosses from cap to substrate, a waterfall
  landmark candidate is recorded.
- RV-3's smooth valley cut, when built, uses the same `ω`.

### 4.8 Volcanism and craters (GF-1)

These stay producers:
- **Volcanism** additionally writes `volcanic_setting`, and the §2.4 step 4
  overlay. `volcanic_field` is unchanged, which keeps the pipeline and
  province goldens bit-identical.
- **Craters** keep `impact_field` as it is. It is not a rock type in the
  first build (§9 Q10).

### 4.9 Sediment routing and deposition (GF-2 and GF-4)

The kernels do not change. The caller adds `max(0, field_after − field_before)`
to `regolith` for each deposition step. When a deposit is eroded, regolith is
consumed before bedrock.

### 4.10 LOD detail (GF-6)

```
amp_i = detail_amp · α(exposed_i)
style = ridged        where J is massive or columnar
        terraced      (a small height quantisation) where J is bedded and
                      the cell is within one coarse cell of a cap edge
        fbm           otherwise
```

- `α` and the terrace step are **judgements**, tuned by eye against the
  owner's reference photograph.
- There is also a numeric bar: a terrace may never move the coastline. The
  existing `refinement_never_moves_the_coastline_in_either_direction` test
  applies to it.
- This ties into `LOD_DETAIL_SCOPE.md` EF-9 and BG's pinnacles.
- Built 2026-10-18 with three departures, each read on frames (ridging
  gated to grid slopes from 4 to 12 degrees, terraces band-passed in screen
  pixels, ledges added on top of the fine relief rather than cut through
  it). See §7, "GF-6 measured: rock-styled LOD detail, §4.10".

### 4.11 Landmarks (GF-6)

- *Rock formation*: `ROCK_FORMATION_MIN_RESISTANCE` reads **s** instead of
  `resistance_field`.
- *Cave*: becomes buildable on soluble rock that karst has lowered. Its
  `not_built` reason is removed in the same change.
- *Spring*: reads the spring line.
- *Waterfall*: reads the knickpoints.

`DECISIONS.md` §7q already exempts landmarks from parity.

### 4.12 The geological clock (GF-7; Ruling BJ)

**What the owner asked for.** *"Scope a geological-time parameter that scales
how far each process runs."* Simple, and not the geological-time scope's
larger design, which the owner declined on 2026-09-02.

**The parameter.** One number, **geological age τ**, dimensionless:
- range 0.25 to 4.0, step 0.05, default **1.0**;
- `WorldParams::geo_age`, the same default at both boundaries. It is **not a
  divergence**: at 1.0 every process takes today's expressions by control
  flow (`if τ == 1.0 { today } else { scaled }`), so neither boundary's output
  moves and no golden can;
- `params.rs`: a `PARAMS` row (`geo.age`, group `erosion`, `Kind::Float`, unit
  `×`, no reference control) and a `JS_PATHS` row.

**Why dimensionless, not millions of years.** The pipeline has no calibrated
time. `archive/EROSION_GEOLOGICAL_TIME_SCOPE.md` §8 Q2 (a second self-referential
anchor) is unruled, and the owner declined that design. A slider labelled in
Myr would claim a calibration nothing supports. τ is *relative* age: 2.0 means
"the processes have run twice as long as a default world's". The UI says so.

**How it acts: on pass and iteration counts, never on rate constants.** That
is the geological-time scope's stability wall (§1.4, point 2): explicit
kernels cannot take a larger coefficient, so duration means more passes.
Each process `p` has a response `f_p(τ)` with `f_p(1) = 1`:

```
N_p(τ) = N_p(1)                            if τ == 1.0   (by control flow)
       = max(N_min_p, round(N_p(1) · f_p(τ)))  otherwise
```

where `N_p(1)` is the count the process runs today.

**Two response shapes, chosen per process by whether the kernel already
contains the physics that slows the process down.**

- **Linear, `f(τ) = τ`**, where the kernel's own dynamics already saturate, or
  where the column bounds the process. Imposing a second saturation on top
  would count the slowdown twice.
- **Saturating, `f_sat(τ) = (1 − e^(−kτ)) / (1 − e^(−k))`, with `k = 0.5`**,
  where the real process decelerates for a reason the kernel does not model.
  - `k` is a **judgement**. It gives `f_sat(0.25) = 0.30`, against 0.25
    linear, and `f_sat(4) = 2.20`, against 4 linear (arithmetic).
  - B12 measures whether the kernels' own output still grows with τ under
    it (§5.2).

| Process | What τ scales | Today at τ = 1 | Response | Why that shape | Literature |
|---|---|---|---|---|---|
| **Incision depth** (stream power, light pass and `evolve_cycles`/`sediment_fill`) | the iteration count: `max(4, round(iters·0.6·τ))` for the light pass, `iters·τ` for the sediment fill | 9 iterations (arithmetic from `iters: 15`) | **linear** | Detachment-limited stream power with no uplift lowers channels toward base level. As they lower, their slope falls, so the lowering rate falls with it: the saturation is *in the kernel*. The geological-time scope measured it as equilibration past about 360 iterations (§1.4, point 3). A second saturation would double-count it | Whipple & Tucker (1999) on response time; Baldwin, Whipple & Tucker (2003) on post-orogenic decay timescales |
| **Threshold hillslope** (§4.3) | `N_h` passes | GF-3's measured `N_h` | **linear** | It moves only the excess over the critical slope. Once slopes fall below `θc` it moves nothing, so it saturates by construction | Roering, Kirchner & Dietrich (1999); Selby (1993) |
| **Karst dissolution fraction** (§4.6) | the dissolution budget: `Δz = −min(k_k·σ·rain·τ, soluble thickness above the next insoluble contact)` | `k_k·σ·rain` | **linear, bounded by the column** | Carbonate denudation is proportional to runoff, so it is constant under a fixed climate. The limit is how much soluble rock there is: once a limestone cap is consumed, the substrate is exposed and `σ = 0`. The column supplies that limit, so time needs none | Ford & Williams (2007) |
| **Cliff retreat** (§4.5) | coastal passes | 4 (`coastal_passes`) | **saturating** | A retreating cliff leaves a widening shore platform, and waves spend their energy crossing it before they reach the cliff. Retreat therefore slows toward an equilibrium platform width. `coastal_process` has no platform term | Sunamura (1992); Trenhaile (2000) |
| **Glacial depth** (§4.4) | glacial passes | 8 (`glacial_passes`) | **saturating** | A trough's cross-section tends toward a steady U-form, and long-profile overdeepening decelerates as the trough deepens. `glacial_kernel` runs a fixed per-pass abrasion law with neither effect | Harbor (1992); MacGregor et al. (2000) |
| **Regolith production** (new with the clock) | the weathered mantle added to `regolith` on land where bedrock is exposed | `h(1) = h₁` | **logarithmic**: `h(τ) = h₀ · ln(1 + τ·(e^(h₁/h₀) − 1))` | Soil production decays exponentially with soil depth, `P = P₀·e^(−h/h₀)`. With no erosion, integrating it gives `h(t) = h₀·ln(1 + P₀t/h₀)`: logarithmic growth. Anchoring the curve at `h(1) = h₁` absorbs the unknown `P₀·t` into a judgement | Heimsath, Dietrich, Nishiizumi & Finkel (1997) |

- **Regolith constants.** `h₀ = 0.5 m` is Heimsath et al.'s e-folding depth
  for soil production. It is a literature value and is **verified at the
  source before GF-7 pins it**, as §2.3 requires of every table value. `h₁ =
  2 m` is a **judgement**. With both, `h(0.25) = 1.33 m` and `h(4) = 2.69 m`
  (arithmetic). That is why §2.5's `R_EXPOSE` is 5 m.
- **Floors.** `N_min` is 4 for stream power (today's own `max(4, …)` floor) and
  1 for every pass. At the default `iters: 15` the light pass runs
  `max(4, round(9·τ))` iterations, so any τ below 0.5 runs 4 (arithmetic:
  `round(9·τ)` is at most 4 there, and the floor lifts anything lower). The
  rounding is `js_round`, as today's expression uses. The UI says when the
  floor binds; the clamp is not hidden.
- **Rebound** is not scaled separately. It follows each erosion call, as it
  does today, so it follows the scaled counts.
- **The clock does not touch** the priming climate, the hydrology trace, the
  river carve (RV-1's guarantees are per-geometry, not per-time), volcanism or
  craters. Crater degradation already has its own `crater_degradation_tau`,
  and the clock does not feed it. Feeding it is left as an open question
  (§9 Q11), not done silently.
- **Cost.** Linear in the stream-power iterations. At τ = 4 the light pass
  runs 36 iterations instead of 9 (arithmetic). B9's bar is set at τ = 1. GF-7
  measures and discloses the cost at 0.5, 2 and 4, as a median with min..max,
  and gates nothing on it: choosing an old world is choosing its cost.
- **Interaction with the existing counts.** τ multiplies them; it does not
  replace them. The Erosion stage's own iteration and pass controls keep
  their meaning ("iterations at τ = 1"), and the effective counts are shown
  beside them.

**The UI**, derived from the DCC vocabulary:
- Stage **06 Erosion**'s key controls (`DCC_SHELL_SPEC.md` §5.1) gain one row
  at the top of the stage, above the per-process groups, because it scales all
  of them. It is written the way that table writes its other multipliers
  ("drift ×1.00"):
  **`geological age ×1.00`** — a slider, 0.25 to 4.00, step 0.05.
- Its readout line underneath shows the effective counts, e.g. *"stream power
  9 it · glacial 8 passes · coastal 4 passes · mantle 2.0 m"*. It updates as
  the slider moves, and a floored count is marked as floored.
- Its tooltip: *"How long the landscape has been eroding, relative to a
  default world. Higher is older: deeper valleys, wider bays, deeper glacial
  troughs, thicker weathered mantle. Not in years: the generator has no
  calibrated time."*
- It is a generation parameter, so moving it marks the world stale like any
  other stage-06 control (header correction #2 of `DCC_SHELL_SPEC.md`: the
  product regenerates; it does not re-run a single stage).
- `archive/DCC_CONTROL_INDEX.md` gains its row in GF-7. The phone and tablet sheets
  take it wherever they list stage-06 controls (`ANDROID_UI_SPEC.md`,
  `TABLET_UI_SPEC.md`).

### 4.13 Lithology painting (GF-8; Ruling BJ)

**What the owner asked for.** *"Hand-painting rock types (like biome painting)
is part of BH, not a later GF-8. Erosion responds to the painted rock."* (The
ruling's "GF-8" is the *old* deferred number; this scope's GF-8 is this
milestone, in this build.)

**What exists to build on, opened 2026-09-27:**
- `cartalith_spatial::paint`: `PaintStamp` (a categorical disc over a `u8`
  grid, with a caller's exclusion mask and the `with_falloff` edge),
  `PaintLayer` (`0` = unpainted, else a 1-based palette index), and
  `encode_sparse`/`decode_sparse`.
- `cartalith_godot::paint_bridge::PaintEditor`: one
  `PassBuffer<PaintStamp>` draft per layer, `commit_all`/`discard_all`, one
  shared `DirtyTracker`.
- `WorldGen::paint_commit`: it records a **non-reversible** ledger row
  (`EntryKind::Recorded`), then `mark_and_recompute(PipelineStage::Civ, …)`.
- `DCC_SHELL_SPEC.md` §4.5.2's Biome-paint tool, whose target selector lists
  exactly three targets (biome, terrain, splat). It says soil and lithology
  have "no override array behind them, so offering them would be inventing a
  feature". Ruling BJ makes it one. That sentence is updated in GF-8.

**What does not exist, checked at the symbols.** No edit re-runs erosion
today:
- `sculpt_commit` pushes a height undo, then `mark_and_recompute(Height)`,
  which re-runs hydrology and climate but **not** erosion
  (`DCC_SHELL_SPEC.md` header correction #1).
- Erosion after generation is the manual **Erode** op
  (`erode_bridge::run_erode_with_recompute`). It runs `recompute_stale`, then
  the op, then marks `Height` changed over the whole map, then
  `recompute_stale` again.
- `cartalith_erosion::tile::tile_erode` re-erodes a window with a pinned
  boundary ring and seeded upstream area. It **has no production caller**.

So "the same way it does after other edits" is read as **the Erode op's
pattern**, because that is the one edit path that runs erosion. GF-8 is
`tile_erode`'s first production caller.

**The tool.**
- Biome & Terrain Paint's target selector gains a fourth target, **Rock**.
  - The tool-options row, in §4.5.2's grammar: `PAINT · ROCK` · layer
    (**Surface** / **Beneath** / **Cap thickness**) · value swatch from the
    11-rock legend (Beneath adds **none — single layer**) · thickness *m*
    (Cap thickness only) · radius · hardness · softness · land only ·
    ✓ Commit.
  - The right dock shows the painted-cell count, the rock legend with painted
    counts per class, the re-erosion window's size, and Commit / Discard.
- **Three new `PaintLayer`s** in `PaintEditor`, drafted and committed with
  the other three by the same `commit_all`/`discard_all`, so a layer switch
  never drops a draft:
  - `rock_top` (value = rock index + 1);
  - `rock_sub` (value = rock index + 1, or **255 = none, single layer**);
  - `rock_cap`: the thickness in **10 m classes**, value `k` ∈ 1 … 255 meaning
    `10·k` m, so 10 m to 2 550 m. Reusing the `u8` categorical layer keeps one
    brush, one sparse encoding and one falloff. The 10 m step and the 2 550 m
    ceiling are **judgements**: a flood-basalt pile can reach about 2 km,
    which fits, and 10 m is well under one cell's relief at the default
    extent. Painting a cap thickness is a categorical write of a class; no
    two thicknesses are ever blended, which is `paint.rs`'s own
    categorical-blending rule.
- **Erase (⇧) is disabled for the Rock target**, with the reason on the
  control: *"a committed rock is reverted with Undo; the column has no
  unpainted state to fall back to"*. Discard still drops an uncommitted
  draft. This is because the commit **bakes** the paint into the column, as a
  sculpt commit bakes into the heightmap, rather than keeping an override over
  a stored generated column. Baking keeps one column, one save set and one
  undo mechanism.

**The commit** (`WorldGen::paint_commit`, the Rock branch). It is refused while
the world is finalized, like every height edit (`bake.check(HeightEdit)`), and
refused with the §2.6 reason when the world has no column.
1. **Undo first.** Push one undo step holding the field **and** the column:
   `rock_top`, `rock_sub`, `contact`, `regolith` and `rock_painted`. Record one
   ledger row, `subsystem: "geology"`, label *"Rock paint commit"*,
   `EntryKind::HeightSnapshot`.
   - `undo::HeightUndo` gains an optional column snapshot on a step, charged
     to the same byte budget (`DEFAULT_BUDGET_BYTES`, 256 MiB). A step is
     4 + 11 = 15 B per cell, 40.3 MB at 2048 × 1311 (arithmetic).
   - `undo_one` and `redo_one` restore both, or neither.
   - The redo tail carries the column the same way.
   - A step without a column (every existing kind) is unchanged, so the
     existing undo tests are untouched.
2. **Bake.**
   - Painted `rock_top` and `rock_sub` cells overwrite the column's.
   - A painted cap thickness `t` sets `contact = bedrock_surface − t·(1 −
     sea)/peak_m`, where `bedrock_surface = field − regolith` at commit time.
     So the contact is **absolute**, as §2.5 requires, and later lowering
     breaches it.
   - A thickness dab on a cell whose effective `rock_sub` is none is
     **skipped and counted** (`stamps_skipped`, which `CommitSummary` already
     reports). A cap needs something beneath it, and inventing a substrate
     would be a silent choice.
   - Painting `rock_sub = none` makes the cell single-layer, and its contact
     becomes NaN, per §2.6.
   - Every baked cell sets `rock_painted = 1`.
3. **Re-erode, differentially, over a padded window.** Let `W` be the
   bounding box of the committed dabs' dirty tiles, padded by `P` cells on
   each side, and clipped to the map.
   - Run the rock-reading landform chain on `W` **twice**: once with the
     pre-commit column (`E_before`) and once with the baked column
     (`E_after`).
   - Add `E_after − E_before` to `field` inside `W`.
   - The chain is stream power through `tile_erode` with the κ slice; then
     the threshold hillslope; then karst. Glacial and coastal join it when
     their passes are on and `W` holds ice or coast. Every count is the
     generation's, scaled by the world's own τ (§4.12), so the painted rock
     has eroded for the same geological age as its surroundings.
   - **Why differential.** Re-running erosion on an already-eroded surface
     would erode everything in `W` a second time. The difference cancels that
     to first order, keeps every earlier sculpt and Erode edit, and leaves
     exactly the response to the rock change.
   - A rock painted to be the same as the rock already there gives
     `E_after = E_before` bit for bit, so the field moves by zero bytes. That
     is identity by control flow, and B11 asserts it.
   - `P` is a **judgement**, set in GF-8 from `tile_erode`'s own measured ring
     lip (`ef3_tile_erosion.rs`, which holds it under 2 % of relief). It is
     reported in the right dock.
4. **Refresh.** Mark `Height` changed over `W`'s tiles, and `Civ` over the
   painted tiles (lithology feeds soil and resources). Then
   `mark_and_recompute`, as the Erode op does. Every consumer of rock reads
   the new column on its next read: the Sample panel, render, civ and
   landmarks.

**Persistence.** The baked column is the column, so it persists in §2.6's
rasters with no new mechanism. `rock_painted.u8` and `geology.painted` record
provenance, so the Sample panel can say *"Granite (painted)"* rather than pass
paint off as generated. The three draft layers persist in `drafts/paint.json`
beside the existing three, as more sparse `[index, value, …]` lists under new
keys (`rock_top`, `rock_sub`, `rock_cap`):
- An older reader ignores keys it does not know. GF-8 checks that it does,
  against `project_bridge.rs`'s reader, before relying on it.
- A document whose `gw`/`gh` are not the world's is refused, as
  `SAVEFILE_COMPAT.md` already requires of `paint.json`.

*As built (GF-8's save slice, 2026-10-18):* the column, the mask and the
construction record persist (`SAVEFILE_COMPAT.md` §8.4). **The three Rock draft
layers do not**: an uncommitted Rock dab is lost on save, as an uncommitted dab
of every other target is (`drafts/paint.json` holds committed layers only), and
the shell's save note says "commit it before saving". Persisting the drafts is
left as written above for the owner to schedule; it needs no format change
beyond the three keys.

*Answered 2026-11-01 (Ruling EA item 6, "Tie it to the switch-on"):* the
drafts are saved, as written above, as part of the GF-9 switch-on, and the
work is dropped if the switch-on never comes. The ruling checked the premise:
`WorldGen::rock_paint_gate` refuses while `geology_processes` is off, which is
the app default (`params::defaults()`), so no user can make a Rock draft today.

**Regeneration** replaces the column and the paint together, as it replaces a
sculpted heightmap. The shell already asks before a regenerate that would
discard hand-authored work (`_authored_inventory()`, which lists sculpt
stamps and paint among others). GF-8 adds painted rock to that inventory.

*Amended for Ruling BM.* When the relief switch (§4.16) is on, the painted
window's chain gains the §4.14 construction delta and runs the §4.15 stage
in place of the light stream-power call. The construction delta needs the
lowering budget, which is recomputable from stored fields (`stress_field`,
`boundary_mask`, `crust_field`; flexure is `compute_flexure` of the first
two), and the structural surface, which is **not** stored today. GF-11
decides whether to store the structural surface or the construction depth
(4 B per cell either way, arithmetic), and discloses the memory. GF-8 is built
after GF-12, so it inherits whichever chain exists.

*Decided at GF-11 (2026-10-12).* The **structural surface** is stored, as
`GeologyColumn::construction = Construction::Built { structural_surface }`,
only on a world construction lowered; every other world carries `Off` (or
`Skipped` with a reason) and pays nothing. The surface rather than the depth,
because the depth stops being recoverable once later passes move the field,
while the surface is what §4.14 reads. Measured by `_memlane_peak` at
2048 × 1311, seed 483920, processes on, relief off against on: 10.24 MiB
resident (the arithmetic 4 B per cell), whole-run peak 805.76 → 816.06 MiB.

### 4.14 Rock-aware construction (GF-11; Ruling BM, part 1)

**How the height is built today, read at its symbols.** In
`generate_terrain_inner`:
- `compute_warp` displaces the noise coordinates by up to
  `0.18·tect.warp·gw` cells (arithmetic at the default `warp = 0.45`: 0.081 of
  the map width).
- `compute_height` writes, per cell,
  `0.5 + α·(0.40·base + 0.50·t) + fwt·flex + hwt·hetero + β·(n − 0.5)·(0.25 + 0.75·rug)`,
  where `base` is the blurred plate base, `t` is `stress_field` (or, with
  world-structure on, `oro + min(σ, 0)`), `flex` is `compute_flexure`,
  `hetero` is `compute_heterogeneity`, `n` is ridged or fBm noise at
  frequency `5·terrain_detail_k`, and `rug = exp(−age·(1 + 6·age_inf))`.
  The defaults are α 0.85, β 0.22, `flexure` 0.20, `hetero` 0.08 and
  `age_inf` 0.6 (`WorldParams::defaults`).
- Orogeny (`build_orogeny_field`, `smooth_orogeny`) runs only with
  world-structure on, which is off at both boundaries. **The app has no
  orogeny.**
- `normalize_field` stretches the result min-max to 0–1. Volcanism and
  craters are stamped on it, it is clamped to 0–1, and sea level is fixed.
  Only then does `build_geology` derive the column from this surface.

Two properties of that formula matter here:
- **Nothing in it reads rock.** Its only lithology-like input is `age`,
  which is margin distance, and it enters as roughness damping. At the
  default `age_inf` the noise term's multiplier falls from 1.0 at a margin to
  `0.25 + 0.75·e^(−4.6)` = 0.258 at the most distant cell (arithmetic). That
  is where §5.4's negative B1 comes from: `compute_resistance` and §2.4's
  granite both mark the old interior as strong, and the formula makes the old
  interior smooth.
- **The column is derived from its output.** The cover's structural lows and
  its contact (`surface − CAP_FRACTION·cover`), the rift cap
  (`surface − RIFT_CAP_M`) and the volcanic caps (`surface − vf·h`) are all
  measured from this surface (`build_geology`). So any rock term applied
  *before* `build_geology` would change the surface the column is read from:
  the circularity the ruling warns of.

**The options, and the choice.**
1. *A multiplicative relief term inside `compute_height`*, scaling the noise
   amplitude by strength. **Rejected.** It would write "relief ∝ strength"
   into the surface directly, so B1 would pass by fiat, the same flaw §5.1
   found in using `build_lithology` as a baseline. Noise amplitude is not the
   relief a rock holds up. It would also need the column before the surface
   it is derived from, so only the basement (which `build_geology` could
   derive from plates alone) would be available, without caps.
2. *An additive term by strength*, `z −= D·f(s)`. **Accepted in a
   specific form**: as a lowering, not a raising; applied *after* the column;
   and read through the layers, which is option 3.
3. **A caprock-plateau construction through the column.** **Chosen.** It is a
   stripping model: a rock-blind budget of denudation is spent through the
   column at each unit's own erodibility. A cap is lowered slowly until it is
   gone; then the substrate beneath goes fast.

**The construction.** For each land cell `i` (structural surface
`z₀(i) > sea`), with a lowering budget `B(i)` in metres (below), `k_t =
κ(top)^c`, `k_s = κ(sub)^c` (§4.1's contrast `c`), and cap thickness
`h(i) = z₀(i) − contact(i)` in metres:

```
single-layer:                         D = B·k_t
two-layer, cap survives  (B·k_t ≤ h): D = B·k_t
two-layer, cap breached  (B·k_t > h): D = B·k_s        (the cap is gone)
z(i) = z₀(i) − m_to_norm(D)
```

- **At `c = 0` every `k` is 1 and `D = B` everywhere**, whatever the rock.
  That is the rock-blind control arm of §5.1, exactly: the same budget, the
  same surface, no rock. Every relative bar compares against it.
- **Where the cap survives, the surface is lowered uniformly and stays a
  plateau.** Where it is breached, the whole budget is spent at the
  substrate's rate. The breach line is where `h` crosses `B·k_t`, and the
  surface steps down across it by `B·(k_s − k_t)` (arithmetic): that is the
  scarp, and its height is set by the budget and the contrast, not chosen.
  With sandstone over shale at `c = 0.5`, `k_s − k_t = 1.581 − 0.894 = 0.687`
  (arithmetic from §2.3's κ), so a 100 m budget gives a 69 m step: 10° across
  one 390.6 m cell at 800 km.
- **Why "breached means all of it at the substrate's rate", a judgement.**
  The obvious vertical rule, `D = h + (B − h/k_t)·k_s` once the cap is
  spent, is **continuous at the breach line** (both branches give `D = h`
  where `h = B·k_t`, arithmetic), so it makes a slope break and no scarp. A
  real cap edge retreats laterally, undermined as the weak rock beneath it is
  removed, much faster than it is lowered from above; the cells behind the
  retreating face have spent most of their history as substrate. Treating
  that retreat as instantaneous against the budget is the modelling
  simplification. GF-10 measures both rules, so the choice is evidence, not
  assertion.
- **The contact is never written.** Construction is erosion in the past, and
  erosion does not move a contact (§4.2). So `build_geology`'s column is read
  exactly as derived, the exposure rule (§2.5) reads the new surface
  correctly, and a breached cap reads as its substrate with no further
  bookkeeping. **This is how construction and column stay consistent**: the
  column is derived once, from the structural surface; construction reads the
  column and never re-derives it; nothing downstream re-derives it either.
  The order structure → column → construction is also the geological order:
  deposit, then denude.
- **Arc edifices are exempt** (§9 Q17). Where the exposed rock is andesite
  or tuff, `D = 0`. Their relief is the stamper's, and young. Plateau basalt
  is not exempt: flood-basalt provinces are dissected (the Trotternish case
  is one).
- **The coast may move** (§9 Q14; **Ruling BN** reversed the default "land
  stays land"). There is no floor at sea level. A land cell may end below
  sea, but only where the fill below leaves it there, which is exactly where
  it is joined through below-sea cells to the ocean: a new bay or inlet. An
  inland cell lowered below sea is a closed depression like any other and is
  filled back to its spill point. So construction moves the coast and still
  makes no inland pit. A hard headland stands because strong rock is
  lowered least, with no rule of its own. The share of land that goes under
  is reported, beside the share the old 1 m floor would have caught.
  - **How it changes this section.** Under the old default the fill could
    use the routing rule, which treats every below-sea cell as an outlet.
    That rule cannot be used here: an inland cell pushed below sea would read
    as an outlet rather than a pit. So the fill is seeded only at the
    structural surface's **ocean** cells (`build_water_bodies` class 1) and
    the map's real outlets (its non-wrapping edges). It joins cells
    **4-connected**, the way `build_water_bodies` joins below-sea water, so
    a bay the fill leaves open is one the classifier calls ocean. An
    8-connected fill would pass a diagonal-only mouth that the classifier
    calls a lake.
  - **Consequences.** The land share falls where weak rock meets the sea.
    Every coastal consumer (the coastal pass at GF-4, settlement siting, the
    classifier) sees a new coast, and B8's ocean-on-paths guarantee now runs
    on a moving sea (it is re-checked on every arm, §5.10).
- **No new closed depression.** Differential lowering of a weak patch inside
  strong rock would make a pit, and pits are what B8 counts. So both
  surfaces are priority-flood filled from the ocean (the coast bullet above),
  giving a fill depth `f(z) − z` per cell. Wherever the lowered surface's fill depth
  exceeds the structural surface's, the cell is raised by the excess, and
  **the raise is added to `regolith`**: a basin that differential erosion
  opens is a basin that fills with sediment (alluvium, lake beds).
  Depressions that already existed on `z₀`, today's lakes among them, keep
  their depth. So construction creates no new depression by construction
  (B14). One pass is not guaranteed to be enough, because raising one pit can
  change another's spill point; GF-11 repeats it until no excess remains and
  reports the pass count.
- **Scarp sharpness comes from jointing, through θc, and nothing new.**
  §2.3's θc column already carries jointing (massive granite and columnar
  basalt 60°, bedded sandstone 50°, foliated schist 40°, fissile shale 30°).
  GF-3's threshold hillslope, which runs after both BM stages (§4.16), sheds
  anything steeper than the exposed rock's θc. A cap face stands at θc(cap)
  and the slope below it at θc(sub): the free face over a debris slope of a
  cliff-and-slope scarp. No second jointing constant is added; bedded
  benches below cell scale are GF-6's LOD terrace (§4.10).

**The budget `B(i)`.** Denudation follows uplift, so the budget is the same
uplift pattern §4.15 derives, spatially smoothed:

```
B(i) = τ · D₁ · clamp(Ū(i) / mean_land(Ū), w_min, w_max)
```

- `Ū` is §4.15's uplift field, blurred at `3·tect.blur_r` (the flexure
  blur's scale), so the budget varies over the plate-scale and the rock map
  supplies all the short-wavelength contrast.
- `w_min = 0.25`, `w_max = 4`: **judgements**, so that no land is exempt from
  denudation (cratons strip their covers too) and no belt gets an unbounded
  budget.
- **`D₁` is pre-registered, not tuned against the bars:** the median land
  cap thickness `h` over two-layer cells on the world's own column. At
  `c = 0` that breaches about half the caps where `Ū` is average, which
  maximises the breach lines B4 needs, and it scales itself with GF-1's cover
  constants. It is a **judgement** of the rule, not of a number. GF-10 prints
  the cap-thickness distribution; the arithmetic floor is 10 m
  (`CAP_FRACTION · COVER_MIN_M`) for cover caps and 150 m (`RIFT_CAP_M`) for
  rift caps.
- **τ scales it linearly**, bounded by base level (the sea floor above, and
  the fill): §4.12's rule for a process the kernel does not saturate but a
  limit does.

**Scale awareness (80, 800, 8 000 km).**
- `B` and `D` are **metres**, converted by `m_to_norm`, so the lowering is
  the same physical depth at every extent. A step of `D` metres across one
  cell is a slope of `atan(D / cell_m)`: at 390.6 m cells (800 km over 2 048,
  arithmetic) a 100 m step is 14°; at 39 m cells (80 km) it is 69°, which
  GF-3's threshold then spreads over several cells at θc; at 3 906 m cells
  (8 000 km) it is 1.5°. That is the right behaviour: the same scarp is a
  cliff on a local map and a gentle break on a continental one.
- **The rock map itself is extent-blind.** §2.4's belt widths are multiples
  of `tect.blur_r` in cells, so a collision belt is the same fraction of the
  map at every extent (at the default 18 cells, `W_OROGEN` is 54 cells: 2.1 km
  at 80 km, 211 km at 8 000 km, arithmetic). Construction does not change
  that; it is GF-1's property, disclosed here because it sets the wavelength
  of every rock-controlled step.
- B4 is therefore expected to pass at 800 km, is reported at 80 km, and is
  not expected at 8 000 km, where a cap edge is sub-grid (§5.2).

### 4.15 Uplift-driven erosion (GF-12; Ruling BM, part 2)

**Dropped by Ruling BY (2026-10-10): GF-12 and this stage do not exist.** It proposed an uplift field from the existing tectonics (with a signed rift term, Ruling BN) and an implicit stream-power stage run toward the steady state where relief is set by uplift over erodibility (Whipple and Tucker 1999). Relief by construction (§4.14) is the only BM remedy built. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 4.16 How the two combine, and in what order (Ruling BM)

**Why both, and not one.** The steady state forgets its starting surface: at
`T → ∞` the stage's output depends only on `U`, `κ` and base level. Where `U`
is small, which is every craton, that steady state is near base level, so
running erosion alone long enough to make rock show would erase the plate
structure the tectonic surface built. So:
- **Construction supplies the big shapes where uplift is slow**: stripped
  plateaus, breached caps, weak-rock lowlands on the cratons. Rock shows there
  as a transient that the budget, not a steady state, sets. Cuesta and
  scarpland country is this kind of landscape.
- **The uplift-driven stage supplies the detail and the active belts**:
  graded, drainage-integrated relief whose steepness follows `U/K`, with θc
  capping the slopes where uplift is fast.

**They agree by sharing their inputs.** Both use the same `U` (construction
through its smoothed `Ū`), the same `κ^c` from §2.3's table, the same
exposure rule and the same column. Construction lowers weak rock further;
the stage then keeps weak rock gentler under uplift. Both push the same way,
so the second refines the first instead of undoing it.

**The order:**

```
structure: compute_height → normalize → volcanism → craters → clamp → sea level   (unchanged)
GEOLOGY (GF-1): the column, from the structural surface                           (unchanged)
CONSTRUCTION (GF-11): layer-through lowering by B(i); fill → regolith              [BM]
priming flow → temperature → weather → correctors (→ currents)                     (reads the constructed surface)
UPLIFT-DRIVEN STAGE (GF-12): N_BM implicit steps, U, κ, routing refreshed           [BM; replaces light SP + rebound]
threshold hillslope (GF-3)                                                          (unchanged; sets scarp angles)
routing → channels → Strahler → trace → intensity → carve (RV-1)                    (unchanged)
climate refresh; passes (glacial + its rebound, …)                                  (unchanged)
```

**The switch.** `WorldParams::relief_model`, off in `WorldParams::defaults`
and in `cartalith_engine::params::defaults()` until GF-13 decides; a
`PARAMS` and `JS_PATHS` row; a save without the key reloads off; no GUI
control (like `geology_processes`). It acts only when `geology_model` **and**
`geology_processes` are on too. With it off, every call is today's by control
flow.

**The clock under BM.** τ scales the construction budget and the stage's
model time, both linearly (§4.14, §4.15). GF-3's threshold hillslope and the
glacial and coastal passes keep §4.12's count laws. So under BM, **τ = 1 is
not identity**: it is the calibrated default age of a BM world. §4.12's
identity-at-τ-1 rule, and B12's first half, still hold for every world with
the switch off.

---

## 5. Measurement proving landforms now track rock

### 5.1 The harness (GF-0)

A Rust test-side harness, run `--ignored` and alone, prints each metric per
seed and extent. It is `crates/cartalith-godot/tests/params_it/gf0_geology_harness.rs`.
It lives in `cartalith-godot` because it needs `params::defaults()`, which it
pulls in by `#[path]`, as `params_mapping.rs` does. The commands are in §5.4.

- **Seeds:** 483920, 24601 and 71077345, which are `_riverzoom_probe` (since deleted)'s and
  the RV-1 measurement's. Plus 12345 and 314159, the golden seeds.
- **Extents:** 80, 800 and 8 000 km at the app's default grid.
- **Parameters:** `cartalith_engine::params::defaults`.

**Two arms, on one binary.**
- **Control.** The geology stage runs and the column is stored, but every
  process ignores it: `c = 0` and no new stages. This is the correct "before".
  The legacy `build_lithology` **cannot** serve as the baseline, because it
  defines sediment as post-erosion lowland. "Weak rock is lowland" is then
  true by construction. `MISTAKES.md`'s rule applies: never select by the
  value under test.
- **Treatment.** The processes read the column.

Both arms use the **same pre-erosion rock map**, so every difference is the
processes' doing.

**The harness's own validity checks.** A harness that cannot fail proves
nothing, so these must pass before any bar is read:
- **A positive control.** A synthetic fixture: a strong block in weak
  surroundings, uniform rain. The treatment must give B1's ρ > 0.5.
- **A negative control.** The rock map randomly permuted. B1's |ρ| must be
  below 0.05.
- **Non-emptiness.** Every metric's population is printed, and a population
  under 100 cells marks that metric "not measurable on this seed". It is never
  reported as a pass.

### 5.2 Acceptance bars

Unless a bar says otherwise, it must hold at 800 km on **all five seeds**. **All
thresholds are judgements set before measurement.** GF-0 records the control
values. If the control already meets a bar, that bar is not evidence: it is
raised, and the change is disclosed.

**B1 — relief tracks strength.**
- **Metric:** Spearman ρ between **s** (exposed rock) and local relief (max − min
  elevation in metres over a 9 × 9 window). Land cells at least 5 cells from
  the coast.
- **Bar:** treatment ρ ≥ 0.25, and ρ_treatment − ρ_control ≥ 0.15.
- ***Revised 2026-09-27 for Ruling BM*** (the evidence is §5.9). The
  thresholds are unchanged; the population and the control are not:
  - **Stratified by uplift.** ρ is computed within each of ten equal-count
    bands of §4.15's `U` (input, pre-erosion), and the reading is the median
    of the per-band ρ over bands holding ≥ 100 cells of each of the strongest
    and weakest thirds of `s`. Relief tracks uplift first and strength second
    (steady-state relief ∝ `(U/K)^(1/n)`), so only at matched uplift is the
    strength signal the thing measured.
  - **Constructional edifices excluded**: cells with `volcanic_field > V_TH`
    are left out of both groups and reported on their own line.
  - **`s` is read on the rock-blind arm's constructed surface** (§4.14 at
    `c = 0`, before its erosion stage): the rock the landscape would expose if
    rock did not matter. It is the same input map for every arm, it depends
    on no rock-dependent process, and unlike §5.6's pre-erosion map it
    contains exposed substrate (shale) wherever a uniform budget breaches a
    cap.
  - **The control for the relative half is the rock-blind BM arm** (the
    switch on, `c = 0`), not today's world. Gneiss and schist sit in the
    collision belts, where `U` is highest, so a comparison with today's world
    would credit uplift with rock's doing.
  - The legacy form (all interior land, today's world as control) is still
    printed, labelled as such, so §5.4–§5.8 stay comparable.

**B2 — slope tracks strength.**
- **Metric:** median physical slope in degrees (the Sample panel's `grade`
  formula) on strong rock (s ≥ 0.7), divided by the median on weak rock
  (s ≤ 0.4). Selected by the **input** s.
- **Bar:** the ratio ≥ 1.5, and ≥ 1.25 × the control's ratio.
- ***Revised 2026-09-27 for Ruling BM*** (evidence §5.9): the same
  thresholds, with B1's four changes (uplift bands, reading the median of
  per-band ratios; edifices excluded; `s` on the rock-blind constructed
  surface; the rock-blind arm as control).
  - **Why 1.5 is principled.** At steady state under the stage, at matched
    `U` and `A`, `S_strong/S_weak = (κ_weak/κ_strong)^c` (§4.15). The
    least-contrasting pair across B2's thresholds is limestone (s 0.70,
    κ 0.6) against tuff (s 0.35, κ 2.0): `(2.0/0.6)^0.5` = 1.83 at the
    default `c = 0.5`; the most contrasting, granite against unconsolidated,
    is `(4.0/0.3)^0.5` = 3.65 (arithmetic). So 1.5 is below every steady-state
    pair ratio and asks the landscape to be about two-thirds of the way there
    in log terms (`ln 1.5 / ln 1.83` = 0.67, arithmetic). It was not set to
    be met; it was set below what the physics predicts.

**B3 — weak rock becomes lowland.**
- **Metric:** mean erosion depth (pre-erosion minus final surface, in metres)
  on weak rock, divided by the same on strong rock. The same pre-erosion
  surface is used in both arms.
- **Bar:** ≥ 2.0 in the treatment, and ≥ 1.6 × the control's ratio.

**B4 — scarps at caprock edges.**
- **Metric:** median slope at cap-edge cells (a two-layer cell whose exposed
  rock differs from a 4-neighbour's) ÷ median slope of substrate cells within
  5 cells.
- **Bar:** ≥ 2.0 in the treatment, and ≥ 40 % of cap-edge cells in the land
  slope's top decile.
- The selection depends on the output, so the metric is paired with an
  input-selected twin: all two-layer cells against single-layer cells of the
  same top rock. That twin must move the same way.
- Reported at 80 km as well.
- ***Revised 2026-09-27 for Ruling BM*** (evidence §5.9):
  - **A cap edge is a breach line**: a land two-layer cell exposing its
    **cap**, with a 4-neighbour that is two-layer and exposes its
    **substrate**. The legacy definition (a two-layer cell whose exposed rock
    differs from *any* neighbour's) counts the lateral margin of a
    sedimentary cover against the granite around it, which is not a caprock
    scarp.
  - **The ratio bar stays ≥ 2.0.** Its basis: a breach-line cell carries the
    step `B·(k_s − k_t)` (§4.14) across one cell, against a substrate slope of
    `U/(K_sub·A^m)`. At 800 km a 69 m step is 10° (§4.14's arithmetic), while
    the control's median strong-rock slope is about 0.4° (§5.7). The bar asks
    for a small fraction of that contrast.
  - **The top-decile share stays ≥ 40 %**, read over breach-line cells whose
    input cap thickness `h` is at least the height one top-decile slope of
    the rock-blind arm needs across one cell (`tan(p90)·cell_m`); the
    population is printed. A cap thinner than that cannot, by itself, hold a
    top-decile face (for example the thinnest cover cap, 10 m, is 1.5° over a
    390.6 m cell, against a land p90 of 2.75–6.56° at 800 km, §5.4;
    arithmetic).
  - **The twin, input-selected: thin caps against thick caps.** Two-layer
    land cells in the lowest quartile of input `h` against those in the
    highest quartile, ratio of median slopes. Thin caps are where breaches
    and scarps form; thick caps stay plateaus. Bar: ≥ 1.25, and ≥ 1.2 × the
    rock-blind arm's (where a uniform budget makes no step, so it should read
    near 1). The legacy twin is unmeasurable by design (§5.5) and is dropped.
  - **Extents.** The bar applies at 800 km. It is reported at 80 km, where
    θc binds (§5.4: 14–18 % of land is above 40°) and caps the face, and at
    8 000 km, where a cap edge is sub-grid and **no pass is expected**
    (§4.14).

**B5 — karst only on soluble rock.**
- 100 % of cells lowered by the dissolution pass have σ > 0. This is exact, and
  a mutation that drops the σ factor must turn the test red.
- Of the closed depressions the pass creates deeper than the lake classifier's
  0.004 threshold, at least 95 % lie on soluble rock.

**B6 — glacial reads jointing.**
- **Metric:** at matched ice discharge (Q decile bands), the median glacial
  lowering on γ ≥ 1.5 rock divided by the median on γ ≤ 0.6 rock.
- **Bar:** ≥ 1.5 in the treatment, and ≥ 1.5 × the control's ratio.
  - *Amended 2026-09-27 from GF-0's measurement:* the bar read "against about
    1 in the control". That expectation is withdrawn. A kernel that reads no
    rock measured 1.32 to 6.58 at 800 km against the stand-in strength map
    (§5.4), because rock and ice discharge are both tied to geography.
    Only a comparison with the measured control arm can separate the
    kernel's doing from the map's.

**B7 — coastal retreat reads rock.**
- **Metric:** land cells lost to the sea per coastline cell, weak rock (ρ ≥ 1.5)
  ÷ strong rock (ρ ≤ 0.3), over the default passes.
- **Bar:** ≥ 3, and ≥ 2 × the control's ratio. *(The relative half was added
  2026-09-27: a coastal pass that reads no rock measured 0.13 to 2.10 on the
  stand-in map, §5.4, so an absolute bar alone could be met, or missed, by
  geography.)*
- ***Revised 2026-10-12 by Ruling CH, AFTER the result was seen; not a
  pre-registered bar.*** B7 is read with the tidal marsh off in both arms
  (`marsh_band` 0 in the metric's replay; the pass itself is unchanged).
  The marsh's value-noise bump reads no rock under §4.5 and sinks cells on
  its own. Disclosure: with the marsh the bar's relative half read
  1.27-1.49 × control on the 4 measurable seeds; without it 1.62-2.17 ×,
  and the revised bar passes on **2 of 4** measurable seeds (483920,
  12345), not all (§7 "GF-4 measured").
- Ruling BJ turns the pass on in the app at GF-4 (§4.5), so the bar is
  measured from GF-4 on. GF-0 measures its baseline on an extra arm with the
  pass forced on (§5.4).

**B8 — no hydrology regression**, against RV-1's own metrics
(`_riverzoom_probe` (since deleted)):
- ocean cells on channels = **0** (hard);
- river cells that are lake ≤ control + 2 percentage points;
- 1–3-cell lakes ≤ 1.25 × control.
- ***Extended 2026-09-27 for Ruling BM:*** with the relief switch on, all
  three hold at **every** τ in {0.5, 1, 2, 4}, against today's app world as
  control. The thresholds are unchanged. §5.8 found B8 failing at every
  τ > 1 under GF-7; under BM, τ is a first-class knob, so a pass at τ = 1
  alone is not a pass.

**B9 — cost.**
- **Metric:** median generation time of at least 5 runs at 2048 × 1311, run
  alone, reported with min..max.
- **Bar:** ≤ 1.20 × the control's median.
- If the brackets overlap parity, "no difference established" is reported.

**B10 — the model is alive.**
- The same seed twice gives byte-identical output.
- At least 4 rock types present per world at 800 km.
- Two-layer cells are at least 5 % of land. Below that, the caprock design is
  inert on real worlds, and GF-1 re-tunes before GF-2 starts.
- Each rock type's share is printed.

**B11 — painting is exact where nothing changed, and local where it did**
(GF-8, §4.13).
- Painting a region with the rock already there, then committing, moves the
  field by **0 bytes**, and it moves the column by 0 bytes apart from
  `rock_painted`. This is exact. A mutation that makes the two re-erosion runs
  differ, such as dropping the κ slice from one of them, must turn it red.
- Painting shale into a granite interior on a fixed seed at 800 km:
  - the painted cells' mean lowering exceeds that of the unpainted cells in
    the same window;
  - no cell outside the padded window `W` moves;
  - the step at `W`'s ring is under 2 % of `W`'s relief, which is
    `tile_erode`'s own lip bar.
- Undo restores the field and the column byte-identically, and redo
  re-applies them byte-identically.
- The painted column survives a save and a reopen byte-identically.

**B12 — the clock scales what it says it scales** (GF-7, §4.12).
- At τ = 1, every world is byte-identical to one generated without the clock
  parameter, on all five seeds. This is identity by control flow.
- At τ ∈ {0.5, 2, 4}, on all five seeds at 800 km:
  - mean incision depth (the pre-erosion surface minus the final surface, over
    channel cells) rises strictly with τ;
  - coastal land lost and mean glacial lowering each rise with τ, and each
    rises by less than τ's own ratio between τ = 2 and τ = 4. That is the
    saturation, measured rather than assumed;
  - the weathered mantle equals `h(τ)` to within 1e-6 m on bare-rock cells.
    This is asserted against the literal values 1.333 m at τ = 0.25 and
    2.686 m at τ = 4, never against the constants.
- The cost at 0.5, 2 and 4 is reported as a median with min..max. It is
  disclosed and not gated.
- ***Extended 2026-09-27 for Ruling BM*** (the switch on):
  - The channel-incision half is **not used** for BM worlds. §5.8 showed it
    fails for a reason that is not a defect: channels are re-traced on the
    new surface, and at τ = 4 only 53–58 % of the control's channel cells are
    still channels. Under uplift it also mixes uplift with incision.
  - In its place: in the top uplift band (B1's banding), median 9 × 9 relief
    rises with τ from 0.5 to 4, and B1's and B2's readings do not fall from
    τ = 1 to τ = 4. The theory predicts both: the stage approaches a steady
    state whose relief is `U/K`-set, so relief grows and its rock contrast
    sharpens with model time.
  - The cost at τ ∈ {0.5, 2, 4} must equal τ = 1's within the brackets of
    two independent runs, because τ scales `dt`, not `N_BM` (§4.15).

**B13 — the stage reaches the steady state the theory predicts** (GF-12;
the positive control through the BM stage, which §5.6 could not assert for
the zero-uplift kernel).
- A synthetic fixture: a tilted plane, uniform `U`, two rock blocks, no rain.
- After the stage at `T ≥ 10/C` for the fixture's smallest channel `C`
  (arithmetic: `e^(−10)` of the initial deviation left), at channel cells of
  matched `A`, the slope ratio equals `(κ_weak/κ_strong)^c` within 5 %, and
  equals 1 within 5 % at `c = 0`.
- Asserted against literals: at `c = 0.5`, granite against shale is
  `(2.5/0.3)^0.5` = 2.887 (arithmetic), never against the table read back.
- A mutation that drops `κ` from the stage, or `U`, turns it red.

**B14 — construction is consistent with the column and makes no pits**
(GF-11).
- The `contact` array is **bit-identical** before and after construction.
- No land cell of the structural surface ends below sea unless it is joined
  to the ocean. *Reworded for Ruling BN (§9 Q14): the coast may move, so
  the check is that every new below-sea cell is ocean by `build_water_bodies`
  (a bay), never a stranded inland depression. It read "No land cell of the
  structural surface becomes sea".*
- Construction creates **zero** new closed depressions deeper than the lake
  classifier's 0.004 (exact: §4.14's fill rule makes it so by construction).
- Every cell the fill raised has its `regolith` raised by the same amount,
  exactly.
- At `c = 0` the constructed surface equals `z₀ − m_to_norm(B)` (before the
  sea floor and the fill) on every cell, bit for bit.

**B15 — uplift headroom and balance** (GF-12).
- Cells clamped at 1.0 by the stage: **0** on all fifteen worlds (hard).
- The land-mean surface change over the stage on the rock-blind arm at τ = 1
  is within the brackets of the `U₀` calibration (§4.15), printed with its
  population. This is the calibration's own check, not a landform bar.

### 5.3 What the numbers are for

- B1–B3 are the owner's question: *"how strong they are carved"*.
- B4 is the precondition BG needs.
- B5–B7 are the per-process claims of Ruling BH item 3.
- B8–B10 are the guards.
- B11 and B12 are Ruling BJ's painting and clock.
- B13–B15 are Ruling BM's mechanism checks: the stage does what the theory
  says, construction stays consistent with the column, and uplift neither
  clips summits nor drifts the hypsometry.

### 5.4 GF-0 findings: the arm-1 baseline (measured 2026-09-27)

Arm 1 only (today's pipeline at `params::defaults()`, 2048 x 1311, five seeds x three extents, release, `resistance_field` quartiles as the stand-in strength map) gave the baseline every later table is compared with. Commands: `cargo test --release -p cartalith-godot --test params_it -- --ignored --nocapture --test-threads=1 --exact gf0_geology_harness::gf0_bars` (and `gf0_b9_cost`). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 5.5 GF-1 findings: the column's first values (measured 2026-09-27)

GF-1 left every pre-existing array byte-identical on all 15 worlds (tests: `cartalith-engine/tests/engine_it/geology_gf1.rs`), so the harness's control arm from then on is §5.1's (`c = 0`, no new stages). The column's first values: granite 0.57-0.75 of land. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 5.6 GF-2 findings: control against treatment (measured 2026-09-27)

GF-2 (`stream_power_kernel_rock`, `lift_column`, `account_regolith`, one `RockContext` gate, on only with both `geology_model` and `geology_processes`) was measured control against treatment; it moves land and is **off in the app** pending the bars (GF-9). B1/B2/B4 failed on every world (see §5.9, §5.10). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 5.7 GF-3 findings: the threshold hillslope, control against treatment (measured 2026-09-27)

GF-3 (`threshold_hillslope`: `erode_thermal`'s move rule with a per-cell `critical_talus` from `ROCK_PROPS`, sharing `thermal_core` so the legacy parity test is bit-identical by control flow) was measured control against treatment behind the same gate. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 5.8 GF-7 findings: the geological clock, swept (measured 2026-09-27)

GF-7 (`cartalith_engine::geo_clock`: `geo_age` tau, the laws `f_linear`, `f_saturating` with `k = 0.5`, `mantle_thickness_m`, floors recorded; `PARAMS` row `geo.age`) was swept; at tau = 1 every call site runs today's expression by control flow. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 5.9 Why B1, B2 and B4 were revised for Ruling BM (2026-09-27)

No threshold was lowered. Each change is to *what is measured*, and each is
for a reason found in the code or in §5.4–§5.8, not in a wish to pass.

**B1 and B2 measured tectonic setting, not rock.**
- Evidence: the control arm reads B1 −0.32 to −0.46 at 800 km on every seed
  (§5.5, §5.6), with no rock-reading process at all. Granite is 0.57–0.75 of
  land (§5.5) and, by §2.4, the old interior; `compute_height` damps the old
  interior's roughness to 0.258 of a margin's (§4.14, arithmetic). So the
  global ρ is dominated by margin distance.
- That is not a defect of the world. In nature relief is set by uplift first:
  steady-state relief scales as `(U/K)^(1/n)` (Whipple & Tucker 1999), and
  erosion rate tracks relief in active ranges (Montgomery & Brandon 2002). A
  strong, slowly uplifting shield is low; a bar that demanded a positive
  global ρ would demand rugged cratons, which is wrong. The strength signal
  lives at matched uplift, which is what the band stratification reads.
  §5.4's B6 fix was the same move (at matched ice discharge).
- The weak class was almost all volcano flank. §5.5: "Weak rock here is
  mostly tuff on volcano flanks", and §5.6: pre-erosion exposed shale is 0.
  So B2's control ratio, 0.039–0.050 (§5.6), compared granite interiors with
  stamped cones, whose steepness is the stamper's. Excluding edifices, and
  reading `s` where the rock-blind budget has exposed the substrate, puts
  shale and breached caps into the weak group, which is what B2 is about.
- The control changes because uplift is now a process. Rock and uplift are
  correlated by construction in §2.4 (gneiss and schist are collision-belt
  rocks, `U` peaks at convergence), so only a rock-blind arm under the same
  `U` isolates the rock term.

**B4 measured the wrong edge.**
- Evidence, from the harness (`b4` in `gf0_geology_harness.rs`): an edge is a
  two-layer cell whose exposed rock differs from **any** 4-neighbour's. With
  GF-1's derivation the covers lie in structural lows
  (`build_geology`, step 3), so such a cell is, by the derivation, mostly a
  sandstone or limestone cover cell beside the granite around its basin, not
  a cap beside its own exposed substrate. (Read from the code, not measured;
  GF-10 prints the split.) The substrate population near edges is the
  0.12–0.21 % of land where a cap is breached (§5.6).
- A breach line is the scarp the scope meant (§2.5: "once the cap is
  breached, the substrate is exposed ... the cap edge keeps a steep face").
  The revised definition reads exactly that.
- The share half is restricted by an input quantity (cap thickness) and a
  control-arm quantity (the rock-blind p90), never by the treatment's own
  slope.
- The legacy twin could not be measured on any of 15 worlds, by design
  (§5.5); its replacement is measurable wherever there is any cover.

**What is not revised.** B3 (it passes, and §5.5 already recorded that its
absolute half is not evidence), B5–B7, B9's 1.20 at τ = 1, B10 and B11.

### 5.10 GF-10 findings: the BM prototype, measured (2026-09-27) — **NO-GO**

**Verdict: NO-GO for GF-11 and GF-12 as scoped.** The pre-registered rule needed arm C (construction plus uplift) to beat arm B by half of each relative margin on B1, B2 and B4's twin on at least 3 of 5 seeds with B8 holding; at 800 km 0 of 5 seeds met it (B1 0 of 5, B4 twin 0, B2 5 of 5, B8 failed on 4). No grid setting rescued B1. The scope went back to the owner; Ruling BY dropped GF-12 and kept construction (§4.14, GF-11). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### 5.11 Refreshing the stream-power routing: measured on today's app worlds (2026-09-28) — **not adopted; owner call**

**Not adopted; owner call.** Refreshing the drainage routing inside the stream-power call (`stream_power_kernel_refreshed`, `stream_power_kernel_rock_refreshed`; no production caller) removes most of tau = 4's excess small lakes but changes today's app worlds on every seed and every interval below 9, so it is a re-baseline. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

## 6. Re-baseline plan

**Precedent.** RV-1 (commit `dd836f6`, Ruling BD) re-recorded port-versus-port
hashes with the old and new values disclosed. It pinned the JS-parity suites to
a captured pre-change world,
`crates/cartalith-engine/tests/fixtures/pre_rv1_world.rs` and
`pre_rv1_worlds.bin`. That kept those suites from becoming snapshots of
themselves.

**Why RV-1's pin is not enough here.**
- RV-1's pin restores six arrays: `field`, `temperature`, `rainfall`,
  `flow_discharge`, `river_floor` and `river_mask`. That works because the
  carve runs **last**.
- It keys each world on the hash of `stream_order`, which is computed before
  the carve.
- BH changes stream power, which is **upstream** of the channels. So
  `stream_order`, `channels` and the river-intensity stamp move too, and
  RV-1's identity check fails for a reason that is not a defect.

### 6.1 During the build (GF-1 to GF-8)

- The model ships behind a switch. It is **false** in
  `WorldParams::defaults` and **true** in `cartalith_engine::params::defaults`.
  That is `MISTAKES.md`'s standing convention for a change to generated output.
- No JS-parity golden moves mid-build, and GF-0's two arms run on one binary.
- The switch gets **no GUI control**. There is no user-facing legacy mode
  (§7p).
- **The clock (GF-7) needs no switch.** At τ = 1.0, its default at both
  boundaries, every process takes today's expressions by control flow, so no
  golden can move. B12 asserts it.
- **Painting (GF-8) cannot move a generated world**: it acts only on a user's
  commit.
- **The coastal default (GF-4)** is an app-boundary divergence of the Ruling
  AU kind (`p.passes.coastal = true` in `params::defaults()` only).
  `params_mapping.rs`'s
  `exactly_the_ruled_divergences_ship_at_the_app_boundary` gains it as the
  seventh divergence in the same change.

### 6.2 The final disposition (GF-9); recommended route A (§9 Q6)

**Untouched by construction.** Each must be asserted bit-identical in the
milestone that could move it:
- **All kernel goldens:** `cartalith-erosion/tests/golden_parity_{streampower,
  thermal, passes, rebound, droplet}.rs`. The new coefficients are `Option`
  slices.
- **All `cartalith-terrain` goldens**, including
  `golden_parity_flex_hetero_resist.rs` (`compute_resistance`) and
  `golden_parity_age.rs`. The geology stage is new code after them, and the
  labelled transform is a separate function.
- **`cartalith-engine/tests/engine_it/golden_parity_pipeline.rs`.** It uses
  `carve_rivers: false` and no passes, so no erosion runs. GF-1's done-means
  requires that the geology stage leaves `field`, `age_field`,
  `resistance_field`, `volcanic_field` and `impact_field` bit-identical.
- **Tile, amplify and zoom-detail goldens.** Rock inputs are `Option`.

**Pinned to a captured pre-BH world.** These are JS-parity suites that
generate a world and then test a civ port against a reference capture:
- The **16 `cartalith-civ/tests/golden_parity_*` suites** that use
  `pre_rv1_world` today: affordance, biome, carrying_capacity, civ_tools,
  faction_aggregates, hierarchical_network, resource_potentials,
  road_consolidation, road_network, sea_routes, settlement_naming,
  settlement_placement, settlement_prereqs, settlement_suitability,
  smelting_salt and waterbodies.
- The pin becomes `pre_bh_world`. It captures **every** `WorldState` array a
  civ suite reads, from the last pre-BH commit.
- It keys each world on a hash of `plate_id` and `age_field`, which BH never
  moves.
- It sets the stored column to absent, so `compute_affordance_fields` takes
  the reference path (`build_lithology`).
- `golden_parity_carve.rs`'s check of the capture against the reference arrays
  carries over to the new capture.

**Re-recorded with old → new disclosed in the commit:**
- `cartalith-engine/tests/engine_it/golden_parity_carve.rs`'s port-versus-port field
  hashes (RV-1 already records its old and new pairs in the file).
- `cartalith-engine/tests/engine_it/world_structure_orogeny.rs`'s generated-world hashes.
- Any test that runs `cartalith_engine::params::defaults` with a value
  assertion. GF-9 opens each candidate and classifies it:
  - `lod_d4_ice_and_snow.rs`
  - `pass_relief_measure.rs`
  - `appearance_ab_dump.rs`
  - `params_mapping.rs`
  - the save and project round trips, which check round-trip identity, not
    values, and so are expected not to move.
- The measured figures other documents quote from generated worlds. Each is
  re-measured, and old → new is disclosed where the figure lives:
  - RV-1's `_riverzoom_probe` (since deleted) numbers;
  - the LOD-D4 bars;
  - `PERFORMANCE_BENCHMARKS.md`'s generation times;
  - `GENERATION_PARAMETERS.md`'s cost of the deliberate divergences.

**New golden files** for the model itself, such as the column on fixed seeds.
There is no reference for them, so they are **regression pins, labelled as
such**, like landmarks under §7q. Each is mutation-tested: every table value,
the exposure rule and the contact switch.

**Scrubbed, route A.** The switch is deleted, and `generate_terrain` has one
path. `build_lithology` stays as the ported, golden-verified reference function.
It is the civ parity path, and the fallback for worlds with no column: saves
from before GF-1. `dynamic_lithology` and its GUI row go, pending Q9.

**Route B** is the alternative. It keeps §6.1's split permanently, as the six
existing divergences do. See §9 Q6 for the trade-off.

### 6.3 Ruling BM's re-baseline (GF-10 to GF-13, then GF-9)

Ruling BM: *"They re-baseline app worlds when switched on, with disclosure."*

- **During GF-10 to GF-12 nothing moves.** `relief_model` is off at both
  boundaries; GF-10 adds only harness code; GF-11 and GF-12 are control-flow
  gated. Each asserts, by hash, that `WorldParams::defaults()` and the
  app-default world are bit-identical to the HEAD it started from (the
  §5.6–§5.8 practice: `field`, climate, flow, rivers, stream order,
  resistance, volcanic field and every column array, two seeds, in a
  worktree built from HEAD).
- **The kernel goldens stay bit-identical by construction.** The stage's
  new inputs (an uplift slice, `dt`, a pinned mask on the rock entry point,
  per-step routing) are `Option`s or new entry points; `stream_power_kernel`
  and `stream_power_kernel_bounded` are untouched, as GF-2 left them.
- **GF-13 is the switch-on**, and it is where app worlds move. It turns
  `geology_processes` and `relief_model` on in
  `cartalith_engine::params::defaults()` only if every bar of §7's GF-13 entry
  passes. It records old → new for every figure other documents quote from an
  app world, the same list §6.2 gives (RV-1's `_riverzoom_probe` (since deleted) numbers, the
  LOD-D4 bars, `PERFORMANCE_BENCHMARKS.md`'s generation times,
  `GENERATION_PARAMETERS.md`'s divergence costs), and it names the change
  in `GENERATION_PARAMETERS.md`'s deliberate-divergence list.
  `params_mapping.rs`'s `exactly_the_ruled_divergences_ship_at_the_app_boundary`
  gains the two flags in the same change.
- **A regenerate warns.** An existing saved world does not change on open
  (its parameters are saved), but regenerating it with the new defaults
  does. The shell already confirms before a regenerate that discards
  authored work (`_authored_inventory()`); GF-13 checks that a save without
  `relief_model` reloads **off**, so an old world regenerates as it was
  generated unless the user asks otherwise.
- **The JS-parity suites are untouched** at GF-13 (they run
  `WorldParams::defaults`, where the switch stays off). GF-9 then does what
  §6.2 says, with BM's stages inside the one pipeline under route A, or
  behind the split under route B.

---

## 7. Milestones

### GF-0 — the measurement harness

- The harness of §5.1. Metric functions take any rock map, so the harness
  exists before the model does.
- The positive and negative controls.
- A first run on today's tree, using `resistance_field` quartiles as a
  stand-in strength. It is labelled as such: it is not the control arm.
- The land-slope distribution at 80, 800 and 8 000 km, measured, to settle
  §4.3's expectation.

**Done means:**
- The harness runs on all five seeds and three extents, and prints every
  metric with its population.
- The positive control passes and the negative control reads |ρ| < 0.05.
- The first run's numbers are recorded in §5.4 with the commands that
  produced them. `STATUS.md` records the milestone.

### GF-1 — the lithology model and column, read by no process

- §2.4's derivation.
- `volcanic_setting` stored.
- The column of §2.5 on `WorldState`, behind §6.1's switch.
- Save format: §2.6's `geology` set, its manifest member and its reader and
  writer obligations, with `SAVEFILE_COMPAT.md` gaining it as §8.4. An old
  save has no column. Every reader dashes it with the reason "saved before
  geology", and civ falls back to `build_lithology`. The backward-compatibility
  test is built from a real prior-format archive (§2.6).
- The import path (`cartalith_engine::import`) and Ruling M's substrate rebuild
  build a single-layer column from the inferred plates. A layered import is
  not in scope.
- The Sample panel and the lithology map view (§9 Q3).
- The table's literature values verified at their sources (§2.3).

**Done means:**
- With the switch on, `field` and every pre-existing array are
  **bit-identical** to the switch off. That is identity by control flow,
  asserted by hash.
- `golden_parity_pipeline.rs` is untouched.
- B10 passes. The column round-trips through a save.
- No reader shows a bare `0`, `1.0`, `"none"` or empty for an absent contact.
- `cargo test --workspace`, and `--check-only` on every touched `.gd` plus
  `shell/app.gd`.

### GF-2 — stream power and rebound read rock; deposition becomes regolith

§4.1, §4.2, §4.9.

**Done means:**
- B1, B2, B3, B8 and B9 pass.
- The kernel goldens are bit-identical.
- Mutation-killed: κ lookup, contact switch, rebound-moves-column,
  regolith-first stripping.
- The DLL and `.rs` mtimes are stated at the end of the run.

### GF-3 — the threshold hillslope stage

§4.3.

**Done means:**
- B4 passes at 800 km and is reported at 80 km. B8 and B9 still pass.
- `golden_parity_thermal.rs` is bit-identical.
- The critical-angle scaling is tested at two extents with a literal expected
  talus. It is never asserted against its own constant.

### GF-4 — glacial and coastal read rock; the passes move ahead of the trace

§4.4, §4.5, §3.2 item 2.

**Done means:**
- B6 passes. B7 passes: Ruling BJ turned the coastal pass on in the app
  (§4.5), in this milestone.
- `params::defaults()` sets `p.passes.coastal = true`. `params_mapping.rs`
  gains it as the seventh ruled divergence, and `GENERATION_PARAMETERS.md`
  discloses its measured cost as a median with min..max.
- B8 still passes, now with the coastal pass on.
- `golden_parity_passes.rs` is bit-identical.

### GF-5 — karst and permeability

§4.6.

**Done means:**
- B5 passes, including its mutation.
- B8 passes, since permeability changes drainage density on purpose. The
  change in river-cell count per rock class is reported.
- Spring-line cells are non-empty on at least one seed that has a permeable
  cap.

### GF-6 — carve, LOD detail and landmarks read rock

§4.7, §4.10, §4.11.

**Done means:**
- RV-1's `carve_network_*` tests are still green, and B8 still passes.
- Deep-zoom tiles are unchanged with the rock inputs absent (the amplify and
  zoom goldens).
- A windowed probe shows terraced cap edges and ridged granite at deep zoom.
  Its positive control must move pixels.
- *Cave* is buildable on karst, and its `not_built` reason is removed.

### GF-7 — the geological clock (Ruling BJ)

§4.12.

- `WorldParams::geo_age` (τ), default 1.0 at both boundaries, with its
  `PARAMS` and `JS_PATHS` rows.
- The per-process responses: linear for stream power, the threshold
  hillslope and karst; saturating for coastal and glacial; logarithmic for
  the new weathered mantle.
- The floors, and §2.5's `R_EXPOSE`.
- The stage-06 row, `geological age ×1.00`, with its effective-count readout
  and tooltip. The `archive/DCC_CONTROL_INDEX.md` row. The phone and tablet sheets.
- `h₀` verified at its source (Heimsath et al. 1997) before it is pinned.

**Done means:**
- B12 passes.
- At τ = 1, every golden is bit-identical and every app-default world is
  byte-identical to one generated without the parameter.
- The mantle's tests assert the literal values of §5.2's B12, never
  `h(τ)` against itself. Mutating `k`, `h₀` or `h₁` turns them red.
- The cost at τ ∈ {0.5, 2, 4} is disclosed in `GENERATION_PARAMETERS.md`.
- `--check-only` on every touched `.gd`, plus `shell/app.gd`.

### GF-8 — lithology painting (Ruling BJ)

§4.13, §2.6's `rock_painted.u8` row.

- The Rock target and its three layers in `PaintEditor`, and the tool-options
  row and right dock of §4.13.
- The commit: undo first, then bake, then the differential re-erosion over
  `W` through `tile_erode` (its first production caller), then the refresh.
- `HeightUndo`'s optional column snapshot, and the redo tail's.
- Persistence: the column rasters (GF-1), `rock_painted.u8`,
  `geology.painted`, and the three draft layers in `drafts/paint.json`.
- `DCC_SHELL_SPEC.md` §4.5.2's "soil and lithology have no override array"
  sentence, and the target list below it, are updated in the same change
  (`MISTAKES.md`: *"Change behaviour"*).
- `_authored_inventory()` lists painted rock.

**Done means:**
- B11 passes, including its mutation.
- A windowed probe paints shale into granite, commits, and shows the painted
  patch lower than its surroundings in the rendered relief. Its positive
  control must move pixels.
- Undo and redo are exact for the field and the column. The existing undo
  tests are unchanged.
- The save round trip is byte-identical for the column and the mask. The
  prior-format archive test of §2.6 still passes.
- `cargo test --workspace`, and `--check-only` on every touched `.gd` plus
  `shell/app.gd`.
- The DLL and `.rs` mtimes are stated at the end of the run.

### GF-9 — re-baseline, projection and scrub

- §6.2 per Q6's ruling.
- The civ projection to the 7 legacy classes, used by soil, resources, render
  and export.
- `DECISIONS.md` gains an entry recording the new stage order and the
  superseded heuristic.
- `GENERATION_PARAMETERS.md`, `SAVEFILE_COMPAT.md` and the tooltips are
  updated, and the prose describing the old behaviour is hunted down
  (`MISTAKES.md`: *"Change behaviour"*).

**Done means:**
- Every golden is classified as untouched, pinned or re-recorded, with each
  old → new pair in the commit.
- The switch is deleted (route A), or documented (route B).
- `cargo test --workspace` is green, with the result-line count checked
  against the previous floor.
- `STATUS.md` is updated.

#### GF-9 opened at its symbols (2026-10-18): what it waits on

Checked on origin tip `a8681328`, before any build. Nothing of GF-9 exists:
no `pre_bh_world` fixture (the 16 civ suites still pin `pre_rv1_world`); no
projection from the column to the 7 legacy classes (`cartalith_civ::
compute_affordance_fields` always calls `build_lithology`); `DECISIONS.md`
has no stage-order entry; `tect.dynamic_lithology` still has its `PARAMS` and
`JS_PATHS` (`tect.dynamicLithology`) rows and its readers in
`generate_terrain`; and every switch is still there. In
`cartalith_engine::params::defaults()`, `geology_model` is on, while
`geology_processes`, `relief_model`, `geology_karst` and `geology_carve` are
all off.

**Why it cannot be built now.** GF-9 is the *final* disposition: it assumes the
geology pipeline is what the app ships. §6.2's route A deletes the switch so
`generate_terrain` has one path, the one with the processes. In today's tree
the processes are off in the app by owner ruling (Ruling CG: GF-13 stays off;
revised B4 holds on 2 of 5 seeds), and GF-4's coastal flip waits on them. That
leaves two ways to delete the switches, and neither is an agent's call:
- turn the processes on everywhere, which re-baselines every app world and
  is exactly the switch-on the owner withheld;
- delete the mechanisms GF-2 to GF-8 built, which the scope never proposes.

Route B, keeping the split for good, is not the default (§9 Q6), so taking it
is also the owner's choice. The other GF-9 items depend on the same thing:
- **Re-recording goldens:** there is nothing to re-record while no shipped
  world moves.
- **The projection:** wiring it moves app-world soil, resources, render and
  export, because the app already builds the column.
- **Removing `dynamic_lithology` (Q9):** this would remove a reference feature
  with nothing replacing it in the app while the processes are off.

Two predecessor items are also still open:
- GF-6's RV-3 valley shade does not read `ω`: `valley_shade.rs` has no
  `carve_width` reader.
- GF-8's Rock draft layers are not in `drafts/paint.json`.

**Owner questions** (defaults):
- **G9-1:** does GF-9 wait for a switch-on of the processes? **Default: yes,
  wait.** Route A stays the plan (§9 Q6) and runs after the switch-on. The
  alternative is route B now: document the permanent split, with no code
  change.
- **G9-2:** build the civ projection early, behind its own switch that is off
  at both boundaries, with a measurement of how often it agrees with
  `build_lithology` per class on app worlds? **Default: no**, because the
  scope ties it to the re-baseline.
- **G9-3:** remove `tect.dynamic_lithology` before the switch-on? **Default:
  no.** Q9's "yes, at GF-9" stands, but only once the column replaces it in
  the app.

**Answered.** Ruling CP (2026-10-18) took the defaults: G9-1, wait, with
route A after the switch-on; G9-2 and G9-3, no. **When to switch on was
answered by Ruling EA item 5 (2026-11-01), "Re-measure, switch on what
passes":**
- Every switch-on bar is re-measured, with frames, on today's app worlds.
  That is twice: for the processes alone, and for the processes plus
  rock-aware construction.
- The readings on file are from 2026-10-12/13 worlds, which have been
  re-baselined six times since (Rulings CM, CO, CU/CV, CX, DB and DJ). That is
  why they are taken again.
- Whatever passes is switched on, under Ruling BO, and the rest is reported.
- Ruling CP's route A applies to what is switched on.

The second predecessor item above, GF-8's Rock draft layers, is tied to the
same switch-on by Ruling EA item 6 (§4.13, the *As built* paragraph).

*Ruling BJ moved lithology painting into this build as GF-8, above; §9 Q2
records the answer.*

**Build order after Ruling BM** (§9 Q18). The numbers are names, not an
order. The recommended order is **GF-10 → GF-11 → GF-12 → GF-13**, then
GF-4, GF-5, GF-6 and GF-8, then **GF-9 last**. BM comes first because every
later milestone's bars are measured on the relief model it settles; GF-8
comes after GF-12 because its re-erosion chain includes BM's stages (§4.13's
BM note).

### GF-10 — the BM prototype measurement (Ruling BM; measurement only)

The question it answers: **can the proposed terms move B1, B2 and B4 at
all**, before anything is built into the pipeline? It adds harness code only
(`gf0_geology_harness.rs`, `#[ignore]`d tests run `--release`, alone), and no
production code.

- **The prototype.** Test-side functions, over a generated app world with the
  processes off:
  - §4.15's uplift field from the stored `stress_field`, `boundary_mask` and
    `crust_field` (flexure by `compute_flexure`), with Ruling BN's rift term
    from `boundary_type`, and the stage's subsidence and basin fill;
  - §4.14's construction, **both** breach rules (§4.14's "judgement" note),
    with the fill-to-regolith step seeded from the ocean, so the coast may
    move (Ruling BN);
  - the uplift-driven stage approximated with the **existing**
    `stream_power_kernel_rock`: its uplift enters through the `stress` slice
    and `stream.uplift`, one call per step so the routing is refreshed each
    step, and `dt` emulated by the step count where the kernel's `dt = 1` is
    fixed. Pinning is emulated by restoring lake cells after each call. The
    prototype says which of these emulations differs from §4.15 and how.
- **Arms, on the same seeds and pre-erosion world:** A (today's app world),
  B (BM on, `c = 0`: rock-blind), C (BM on, `c = 0.5`). Construction alone,
  the stage alone, and both.
- **Settings:** `D₁` at 0.5, 1 and 2 × §4.14's pre-registered rule (the
  median cap thickness), and two model times (`T₁` by §4.15's rule, and
  4·`T₁`). Every setting is reported. GF-11 and GF-12 build the
  pre-registered rules; if GF-10 shows those cannot move the bars and another
  setting can, changing the rule is a coordinator or owner decision made on
  the printed numbers, and disclosed as such.
- **Readings:** revised B1, B2, B4 (with the twin), B3, B8 and B15's clamp
  count, on five seeds at 800 km, and B4 and B8 at 80 km; plus the
  cap-thickness distribution, the legacy-B4 edge split (cover-margin cells
  against breach-line cells), the `U₀` mean-balance solve per seed, and the
  share of land floored at sea.
- **The τ > 1 diagnosis** (§4.15, B8 item 1): §5.8's new small lakes at τ = 4,
  classified as frozen-tree pits, unconsolidated feedback or carve products.
- **Cost:** the prototype stage's time at 2048 × 1311 against the light pass,
  as a median with min..max over two independent runs, to size `N_BM`
  against B9.

**Done means:**
- A table of every reading above, per seed and arm, in a new §5.10, with the
  commands.
- **A go/no-go stated against a rule written before the run:** GF-11 and
  GF-12 proceed only if arm C beats arm B on the revised B1, B2 and B4 by at
  least half of each bar's relative margin (Δρ ≥ 0.075 for B1; ≥ 1.125 × for
  B2; ≥ 1.1 × on B4's twin) on at least three of five seeds at the
  pre-registered setting, with B8 holding there. If only another setting
  meets it, that is the decision the settings item above describes. If none
  does, the scope goes back to the owner with the numbers, and nothing is
  built.
- The τ > 1 small-lake cause is stated from measurement, or stated as not
  found.
- The positive and negative controls (§5.1) still pass. `STATUS.md` records
  the milestone.

### GF-11 — rock-aware construction (Ruling BM, part 1)

§4.14, behind `relief_model` (§4.16), off at both boundaries.

- The construction stage between the geology stage and the priming flow; the
  budget from §4.15's smoothed uplift; the breach rule GF-10 chose, and why.
- The fill-to-regolith step, seeded from the ocean so the coast may move
  and no inland pit forms (§9 Q14, Ruling BN); arc edifices exempt (§9 Q17).
- `WorldParams::relief_model` with its `PARAMS` and `JS_PATHS` rows; a save
  without the key reloads off.
- The storage decision §4.13's BM note leaves to it (the structural surface or
  the construction depth), with its memory measured by `_memlane_peak`.

*Design choices made while building it (2026-10-12), recorded here because
they are design, not status:*
- Under Ruling BY (construction alone, no GF-12) the light pass's stream
  power and rebound **do not run when construction has lowered the world**:
  that is the arm GF-11's rule measured, and the built stage reproduces it
  bit for bit. A construction that **skips** leaves them running, so a skip
  yields the processes-on world rather than one with no denudation at all.
- It **skips with a recorded reason** (`ConstructionSkip`) rather than
  inventing an input: no land; no two-layer land (`D₁` has no sample); or
  world-structure on (§4.15's orogeny term is not kept past the substrate,
  and GF-11 was measured without world-structure).
- The step breach rule only. The structural ocean the fill is seeded from is
  a copy of `build_water_bodies`' ocean rule inside `cartalith-erosion`
  (`structural_ocean`), because `cartalith-civ` depends on the engine; a
  harness test holds the two equal.

**Done means:**
- B14 passes, including the `c = 0` bit-identity and its mutation (drop the
  fill, drop the regolith write, drop the breach branch: each turns a test
  red).
- The switch-off identity of §6.3, by hash.
- Construction's share of the B1, B2 and B4 movement GF-10 measured is
  re-measured on the built stage and matches GF-10 within its spread.
- `cargo test --workspace`, with the result-line count checked against the
  previous floor. Annotated per Ruling BK.

### GF-12 — the uplift field and the uplift-driven stage (Ruling BM, part 2)

§4.15, behind the same switch.

- The uplift field, with Ruling BN's rift term (shoulders and basin
  subsidence, and the basin fill); `U₀` by the mean-balance rule GF-10 fixed;
  `U_bg`.
- The stage: `N_BM` implicit steps with per-step routing, `dt = T(τ)/N_BM`,
  lakes and ocean pinned, no deposition, contact lifted by uplift; replacing
  the light pass's stream power and rebound when the switch is on.
- The rock entry point gains the uplift slice, `dt` and the pinned mask as
  `Option`s; the legacy entry points are untouched.
- The clock scales `T` and the construction budget (§4.16); GF-7's readout
  line says so when the switch is on.

**Done means:**
- B13 and B15 pass, with their mutations.
- With GF-11: **revised B1, B2 and B4 pass at 800 km on all five seeds**;
  B3 and B8 pass at every τ in {0.5, 1, 2, 4}; B8 and B4 are reported at 80
  and 8 000 km; B9 ≤ 1.20 × control at τ = 1, and the cost at other τ equals
  τ = 1's within brackets (B12's BM extension).
- The kernel goldens and every legacy entry point are bit-identical; the
  switch-off identity of §6.3 holds by hash.
- The DLL and `.rs` mtimes are stated at the end of the run.

### GF-13 — combine, look, and decide the app switch (Ruling BM)

- Windowed screenshots (`_gf2relief_shot.tscn`, which gains a `--relief`
  flag that aborts if the key is rejected), seeds 483920 and 314159 at
  800 km, arm A against arm C at τ = 1 and 4, **opened and looked at** at fit
  and at deep zoom (`MISTAKES.md`, "Verify a visual change"). The question they
  answer: do caps stand as plateaus behind scarps, do weak-rock lowlands open,
  and do active belts read steeper on strong rock?
- If every GF-12 bar holds, `geology_processes` and `relief_model` go on in
  `cartalith_engine::params::defaults()`, with §6.3's disclosure; if any bar
  fails, they stay off and the finding goes to the owner.
- The weathered mantle (§5.8's open contradiction) is wired under the switch
  if §9 Q19 is answered that way.
- The stage-06 age row is seen rendered in a running shell (§5.8 still owes
  it), now reading the model-time wording under BM.

**Done means:**
- The screenshots are in the commit's evidence and described in §5.
- The app-boundary divergence list, `GENERATION_PARAMETERS.md` and
  `params_mapping.rs` agree.
- `cargo test --workspace` green with the line count checked, and
  `--check-only` on every touched `.gd` plus `shell/app.gd`.
- `STATUS.md` is updated.

### GF-13 under Ruling BY: the bars re-read for construction alone, the evidence, and the switch-on for the owner (2026-10-12)

GF-13 re-read for a construction-only build after Ruling BY dropped GF-12: nothing lowers a threshold; the bars are re-measured on today's worlds by GF-9 (Ruling EA item 5). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### The deep-zoom staircase under Ruling CG item 2: cause, fix, re-measurement (2026-10-12)

Cause measured: construction's lowering jumps across top-rock edges, not breach lines; fixed and re-measured under Ruling CG item 2, with `relief_model` kept off in the app. Harness: `gf0_geology_harness.rs` `gf11_staircase_diag`. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### Follow-up: what the remaining artefacts are (2026-10-12)

The deep-zoom artefacts that remained after the staircase fix (the lithology colour sampled at the nearest cell, and others), traced by windowed renders with one appearance group zeroed at a time; evidence in `cartalith-native/docs/evidence/cg2-followup-2026-10-12/`. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-4 measured, and what of it is built (2026-10-12)

GF-4 (glacial and coastal read rock) measured without construction on `params::defaults()` with `geology_processes` on, `relief_model` off, at 800 km and 2048 x 1311, `c = tect.resist` = 0.5; harness `cartalith-godot/tests/params_it/gf4_glacial_coastal.rs` (`gf4_bars`, ignored). Built; the coastal flip stays off. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-4 under Ruling CH: B7 revised, glacial wired, the small lakes traced (2026-10-12)

Ruling CH answered questions 8-11: B7 revised (marsh off in the metric, written after the result was seen; passes on 2 of 4 measurable seeds), glacial wired, the small lakes traced, no coastal flip while B8 fails. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-4: accretion-only marsh and the second lake cause (2026-10-13, Ruling CH addendum)

Accretion-only marsh built in both kernels (`coastal_process`, `coastal_process_rock`: the bump applies only when positive); the reference golden `golden_parity_passes.rs` `coastal_process_case_0/1/2` was re-recorded; the coastal flip stays off. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-4: the estuary cut capped (2026-10-13, Ruling CH addendum 2)

The estuary cut is capped in both kernels at the cell's drop to its lowest of eight neighbours on the pass-start surface (never below it); measured with and without the cap. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-5 measured and built (2026-10-17)

GF-5 built (`cartalith_erosion::karst`, behind `geology_karst`, off in the app): a dissolution pass and permeability term reading `ROCK_PROPS` `soluble` and `permeability`; measured without construction (Ruling CG). Karst landmarks read it (`landmark/karst_view.rs`). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-6 measured, and what of it is built (2026-10-17): the landmark half

GF-6's landmark half built: cave `buildable` on soluble rock and spring reading GF-5's spring line (`landmark/karst_view.rs`), rock formation and waterfall reading rock (`landmark/rock_view.rs`); landmarks are exempt from parity (`DECISIONS.md` §7q). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-6 measured: the carve and rock half (2026-10-18)

GF-6's carve half built behind `geology_carve` (off in the app): the river carve reads the rock (`omega`, a knickpoint) and `pool_rock_formation` / `pool_waterfall` read the column; harness `cartalith-civ/tests/civ_it/gf6_carve.rs`, identity hashes `gf6_identity_hashes.rs`. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-6 measured: rock-styled LOD detail, §4.10 (2026-10-18)

GF-6 §4.10 built in `cartalith-render/src/render.rs` (the "GF-6 section 4.10" block): the deep-zoom tile path reads the rock column for tone and detail; the lithology corner blend (`RenderCtx::litho_at_f`) acts under magnification only. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-8 measured: the engine half (2026-10-18)

GF-8's engine half: `rock_paint` (`paint_bridge::PaintTarget` Rock targets, `rock_painted` mask, `tile_erode`, `commit`) built; the geology save set did not yet exist when it was opened. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-8 measured: the shell half (2026-10-18)

GF-8's shell half: three Rock layers in `PaintEditor` (`rock_top`, `rock_sub`, `rock_cap`), drafts only, committed into whole-world byte grids by `WorldGen::paint_commit_rock`; Rock drafts are saved with GF-9's switch-on. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-8 measured: the save slice (2026-10-18)

GF-8's save slice: `cartalith-io` registers the geology rasters and a `geology` manifest member; the normative layout is `SAVEFILE_COMPAT.md` §8.4. Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.

### GF-9 re-measured on today's app worlds (2026-11-30, Ruling EA item 5): nothing switches on

*Design and evidence, not status.* Ruling EA item 5 asked for every switch-on bar re-measured on today's app worlds,
twice (the processes alone; the processes plus rock-aware construction), and for what passes to be switched on under
Ruling BO. **Nothing passes the gate every other switch sits behind, so nothing was switched on**; `params::defaults()`
is unchanged and no app world moves.

**Today's world.** Every GF table before this one was measured with `tect.orogen_relief` and `hypsometry_earth` forced
off (`gf0_geology_harness.rs` `app_params`). `GF0_TODAY=1` now keeps both as `params::defaults()` ships them (with
`peak_earth`, `hypsometry_ii` and `hypsometry_il`). The harness's replay of the pipeline gained what that world needs:
the world-top clamp and the `_to` glacial kernels (Ruling DB's higher ceiling), the late belt breach, the remap's coast
guard, and a structural surface read from the engine's own `Construction::Built` record (the breach and the guard
write `field` at the end of generation, so the pre-erosion run's final field is not that surface).
`replica_reproduces_generate_terrain_today` and `gf11_built_stage_reproduces_the_measured_arm_today` hold it bit for
bit at 192 x 123. **At 2048 x 1311 it is not exact:** on 483920 the replay differs from `generate_terrain` on 66
(app), 61 (processes on) and 50 (arm C) of 2 684 928 cells, all at the coast, because the land the remap kept is read
from the structural surface, and the old-volcano kinds move a few coastal cells between the remap and the geology
stage. Every verdict below is far from its threshold, but `gf4_b6_moved` (which asserts that identity) does not run on
this world, so B6 is read on the kernels alone (`gf4_bars`).

Setting: 2048 x 1311, the five seeds, 800 km unless stated, τ = 1, release, run alone (other agents' processes were on
the machine; B9's brackets carry that).

**1. The processes alone** (`geology_processes`; `gf2_arms`, control = today's app world). The bars of §5.6, which
says no one switches it on until B1, B2 and B8 pass.

| Seed | B1 ρ c → t | B2 c → t | B3 full c → t | B4 t (ratio; top-decile share) | B8 small lakes c → t | Verdict |
|---|---|---|---|---|---|---|
| 483920 | −0.326 → −0.326 | 0.039 → 0.039 | 0.47 → 1.20 | 1.39; 0.33 | 17 → 15 | B1 B2 B3 B4 fail |
| 24601 | −0.252 → −0.252 | 0.033 → 0.033 | 1.22 → 2.12 | 0.80; 0.38 | 30 → 29 | B1 B2 B4 fail |
| 71077345 | −0.382 → −0.381 | 0.045 → 0.045 | 0.58 → 1.01 | 2.09; 0.30 | 37 → 40 | B1 B2 B3 B4 fail |
| 12345 | −0.268 → −0.266 | 0.060 → 0.060 | 0.90 → 1.37 | 2.26; 0.25 | 28 → 21 | B1 B2 B3 B4 fail |
| 314159 | −0.281 → −0.274 | 0.040 → 0.040 | 1.02 → 2.07 | 1.14; 0.31 | 25 → 22 | B1 B2 B4 fail |

B8 passes on all five (ocean on paths 0; lake share within +0.07 pp), B3 on the stream-power call alone passes on all
five (8.2 to 19.4, each about 2 × its control), and B10 passes (deterministic; 10-11 rock types; two-layer share
0.17-0.33). At 80 km and 8 000 km B1, B2 and B4 fail on every seed and B8 passes on every seed. This is §5.6's finding
again on today's world: the rock contrast moves channels by metres and no relief or slope statistic sees it. **B9**
(483920, 7 alternating runs each, two processes): control 5.669 s (5.610..6.844), processes on 6.299 s (6.122..7.096),
ratio 1.111; again 5.958 s (5.764..6.306) against 6.758 s (5.768..7.194), ratio 1.134: passes the 1.20 bar.

**2. The processes plus construction** (`relief_model`; `gf11_construction_alone` under `GF11_RULE` v3 with the
built stage's sub-cell breach rule, `GF11_BREACH=subcell`; G1 needs 3 of 5 under the rule, 5 of 5 for GF-13's
switch-on).

| Seed | G1: B4 ratio; share (≥ 2.0; ≥ 0.40) | G2: C/B (≥ 1.2) | G3 at τ 0.5/1/2/4 | G4 |
|---|---|---|---|---|
| 483920 | 2.18; 0.35 FAIL | 1.23 pass | pass | pass |
| 24601 | 1.96; 0.52 FAIL | 1.63 pass | pass | pass |
| 71077345 | 1.40; 0.32 FAIL | 0.87 FAIL | pass | pass |
| 12345 | 1.77; 0.18 FAIL | 1.06 FAIL | pass | pass |
| 314159 | 1.65; 0.26 FAIL | 0.97 FAIL | pass | pass |

Verdict: G1 on 0 of 5, G2 on 2 of 5, **NO-GO** (it was 2 of 5 and 5 of 5 on the 2026-10-12 worlds). G5 (B9) is
timed directly, production against production (`gf2_b9_cost` with `GF0_B9_RELIEF=1`): app 6.950 s (6.642..7.312) against 8.354 s (8.040..8.659), ratio 1.202; again 5.972 s (5.705..7.478) against 7.847 s (6.506..10.547), ratio 1.314. Over 1.20 in both runs, and over Ruling CA item 1's relaxed 1.25 in the second: fails. (`gf11_b9_cost`'s
projection read 2.43 and 2.45, invalid on this world: its pre-erosion stage now pays a second generation.)

**3. The other switches, each on the processes-on world.** Each passes or fails its own bars, but each acts only
inside the rock gate (`RockContext::on` = `geology_processes` with a column), so none can be switched on while the
processes stay off.
- **Karst** (`geology_karst`, `gf5_bars`): B5's exact half on 5 of 5 (0 lowered cells on insoluble rock); B5's
  depressions 100 % soluble on the 4 measurable seeds (314159 has 47 new pits, under 100); B8 passes on 5 of 5.
  **Passes.**
- **Carve** (`geology_carve`, `gf6_carve_bars`): B8 passes on 5 of 5 (small lakes 15 → 18, 29 → 27, 40 → 39, 21 → 25,
  22 → 22). **Passes.**
- **Glacial rock** (wired with the processes, Ruling CH; `gf4_bars`, kernels alone): B6 passes on 4 of 5 (treatment
  over control 3.07 / 1.78, 2.13 / 1.31, 1.95 / 1.20, 1.96 / 1.24); 314159 fails the relative half (1 136.6 / 849.6 =
  1.34 x against 1.5 x; a near-zero strong median makes both readings huge).
- **The coastal flip** (`passes.coastal`, Ruling BJ, `gf4_bars`): B7 passes on 1 of 3 measurable seeds (483920: 3.71
  against a control of 1.00; 71077345 2.92 and 12345 1.47 are under 3); B8 fails on 2 of 5 with the processes off and
  on (1-3-cell lakes 37 → 60 and 40 → 54 on 71077345; 28 → 45 and 21 → 46 on 12345). Stays off.

**What was not done, and why.**
- **GF-8's Rock drafts** are not saved: Ruling EA item 6 ties them to this switch-on, and `WorldGen::rock_paint_gate`
  still refuses Rock while `geology_processes` is off, so no user can make one.
- **Route A** (Ruling CP) applies to what is switched on: nothing, so no switch is deleted and no golden moves.

**Frames** (`_gf2relief_shot.tscn`, windowed, seed 483920, fit and a deep-zoom crop; today's app world against the
processes-on and the processes-plus-construction arms; measured arms, not shipped):
`cartalith-native/docs/evidence/gf9-2026-11-30/`. Built from the worktree's own DLL (debug, `C:/cw` scratch copy, scratch APPDATA), opened and
looked at. `gf9_483920_fit.jpg` (A, P, C at 0.4 x), `gf9_483920_zoom_384_64.jpg` (65 cells across 512 px at the
northern upland GF-13 cropped) and `gf9_483920_zoom_1024_400.jpg` (open sea: 0 pixels moved in either arm, the
control). Pixels moved against A (summed RGB difference over 8): fit, P 104 478 and C 692 985 of 2 684 928; the upland
crop, P 7 030 and C 101 903 of 262 144. **Seen:** P is today's map with a small new lake on the west coast and faint
channel changes; nothing reads as relief tracking rock, which is B1/B2's finding. C cuts new stream lines across the
orange lowland and reshapes the southern lakes; at the crop the lowered ground stands beside a paler block with a
crisp edge, the intended cap-and-scarp form, but as a flat tone step rather than a face, as GF-13 found.

**Owner questions, each with a default.**
1. **Karst and carve pass their own bars but sit behind the processes gate.** Decouple them (each on with the
   processes off, behind its own switch)? Default: **no** — both were designed and measured on processes-on worlds
   (§4.6, §4.7), and decoupling them is a new design with its own measurement.
2. **B1 and B2 under the processes alone.** They have failed on every measurement since GF-2 (§5.6), on old and today's
   worlds, for the reason §5.6 gives (metres of channel change against hundreds of metres of relief, with no uplift).
   Keep them as the processes' switch-on bar? Default: **yes**; the alternative (re-reading them as not applicable
   without uplift, as GF-13 did for construction alone) would lower a bar after seeing the result.

### GF-9 after Ruling IR (2026-12-01): karst and carve decoupled, B1 and B2 restated

*Design and evidence, not status.* Ruling IR answered the two owner questions above against their defaults: item 3
decouples karst and carve from the processes gate, item 4 restates B1 and B2 against today's worlds before the rock
processes are judged again.

**Item 3, built.** `RockContext::karst`, `RockContext::runoff` and `RockContext::carve_widths` (`cartalith-engine`) now
act on `geology_karst` / `geology_carve` whenever the world has a rock column (`geology_model`), no longer also on
`RockContext::on` (= `geology_processes` with a column). Both still run only where §3.1 places them (the light pass on
the `carve_rivers` path). With the processes off GF-7's clock is off too, so τ does not scale the karst depth (factor
exactly 1); `KarstView::for_world` (`cartalith-civ`) follows the same gate and clock, and its `ProcessesOff` refusal is
gone. Rock paint's re-erode (`rock_paint::ReerodeSkip::ProcessesOff`) still needs the processes: it re-runs them.
**Both stay off** in `params::defaults()` and `WorldParams::defaults`, so every world generated with today's defaults
is byte-identical (the workspace's pins and goldens). Tests: `geology_gf5.rs` and `geology_gf6.rs`
`with_the_processes_off_the_*_switch_still_acts_and_without_a_column_changes_nothing` (processes off, switch on moves
the world; model off stays bit-identical); a mutant restoring `self.on &&` in either method turns its test red
(run 2026-12-01). `gf6_karst_landmarks.rs` now asserts a karst-on, processes-off world yields a view with dissolution.
The harnesses take `GF5_PROCESSES=0` / `GF6_PROCESSES=0` to measure the switches processes-off.

**Item 3, measured processes-off (2026-12-01).** Same five seeds, 2048 x 1311, 800 km, `params::defaults()` with
`geology_processes` **off** (the app's world; the controls' B8 readings equal the app world's, 17/30/37/28/25 small
lakes, not 2026-11-30's processes-on controls, which confirms the arm), release, `GF5_PROCESSES=0` (`gf5_bars`, whose
header line still prints "processes on") and `GF6_PROCESSES=0` (`gf6_carve_bars`). Another agent's build ran on the
machine; no timings are read.

| Seed | Karst B5 exact (lowered on insoluble) | Karst B5 depressions (new; % soluble) | Karst B8: ocean; lake % c → t; 1-3-cell lakes c → t | Carve B8: ocean; lake % c → t; 1-3-cell lakes c → t | Carve carved cells, weak / strong rock |
|---|---|---|---|---|---|
| 483920 | 0 of 33 381 | 1 371; 100 % | 0; 1.134 → 1.245; 17 → 20 | 0; 1.134 → 1.134; 17 → 18 | −10.1 % / −31.2 % |
| 24601 | 0 of 88 177 | 203; 100 % | 0; 4.844 → 5.179; 30 → 31 | 0; 4.844 → 4.871; 30 → 30 | −10.7 % / −23.7 % |
| 71077345 | 0 of 58 105 | 3 604; 100 % | 0; 3.180 → 3.867; 37 → 39 | 0; 3.180 → 3.204; 37 → 39 | −6.7 % / −25.9 % |
| 12345 | 0 of 105 923 | 1 552; 100 % | 0; 4.307 → 4.189; 28 → 30 | 0; 4.307 → 4.211; 28 → 33 | +7.2 % / −25.7 % |
| 314159 | 0 of 104 104 | 187; 100 % | 0; 8.052 → 6.954; 25 → 27 | 0; 8.052 → 8.052; 25 → 26 | −5.5 % / −21.9 % |

- **Karst passes its bars processes-off on 5 of 5**: B5's exact half (0 lowered cells on insoluble rock), B5's
  depressions (100 % soluble, ≥ 95 %; all five measurable, ≥ 100 new cells), B8 (ocean on paths 0; lake share at most
  +0.69 pp against + 2 pp; small lakes at most 1.18 × against 1.25 ×). The spring line is non-empty on every seed
  (6 947-8 697 cells).
- **Carve passes B8 processes-off on 5 of 5** (ocean 0; lake share at most +0.03 pp; small lakes at most 1.18 ×, on
  12345). Its direction check (§4.7: valleys wider in weak rock, narrower in strong) holds in the relative sense on
  every seed (strong rock loses 22-31 % of carved cells, weak rock 5-11 % or gains 7 %), but weak-rock carved cells
  **grow on only 1 of 5** (12345); on the other four they shrink less than strong rock does. `geology_gf6.rs`'s
  processes-on test asserts weak grows; that half is not a §5.2 bar, and is left for the owner to read.
- **Neither is switched on tonight** (brief and Ruling IR: on once the owner has seen the bars hold).

**Item 4: B1 and B2 restated.** Why the written bars cannot judge the processes alone on today's worlds, from the
2026-11-30 table above (§5.2's legacy form, which is the only form the processes-alone arm can be read in: the
BM-revised form of 2026-09-27 needs the rock-blind constructed surface, which exists only with `relief_model` on):

- The control already sits far from both absolute halves, for a reason that is not rock: B1's control ρ is −0.25 to
  −0.38 and B2's control ratio 0.033 to 0.060 on all five seeds. §5.9 found the cause (relief and slope track uplift
  and margin distance first; the "weak" class is mostly stamped volcano flank), and today's world adds the orogen belt
  relief and the hypsometric remap, both of which set relief before any rock process runs.
- The processes move what they can move by metres: B1's ρ changes by 0.000 to 0.007, B2's ratio by 0.000. An absolute
  half (ρ ≥ 0.25; ratio ≥ 1.5) asks the processes to overturn the tectonic signal with no uplift term, which §5.6
  already showed they are not built to do.

So each bar is restated as the processes' own effect, read as a difference between the two arms on the same world, so
the shared tectonic and remap terms cancel by construction:

| Bar | What it measures (restated) | Old figure | Proposed figure | Source of the figure |
|---|---|---|---|---|
| **B1′ relief tracks strength** | Spearman ρ between the input `s` (exposed rock on the control world) and Δrelief = treatment − control local relief (max − min, metres, 9 × 9), interior land ≥ 5 cells from the coast, edifices (`volcanic_field > V_TH`) excluded; plus the negative control (rock map permuted), whose \|ρ\| must stay < 0.05 | treatment ρ ≥ 0.25 **and** ρ_t − ρ_c ≥ 0.15 (§5.2) | ρ(s, Δrelief) ≥ **0.15** on 5 of 5 seeds at 800 km | labelled judgement: keeps §5.2's own relative margin (0.15) as the threshold and drops the absolute half, which measured tectonic setting (§5.9; control −0.25 to −0.38 on 2026-11-30). Not yet measured: the harness does not compute Δrelief |
| **B2′ slope tracks strength** | (median slope on strong rock s ≥ 0.7 ÷ median on weak s ≤ 0.4) in the treatment, divided by the same ratio in the control, edifices excluded, selected by the input `s` | ratio ≥ 1.5 **and** ≥ 1.25 × control (§5.2) | treatment ratio ÷ control ratio ≥ **1.25** on 5 of 5 seeds at 800 km | §5.2's own pre-registered relative half (1.25), kept unchanged; the absolute 1.5 is dropped because §5.2's derivation of it (`(κ_weak/κ_strong)^c` at matched `U` and `A`) assumes steady state under uplift, which the processes-alone arm does not have. Measured on 2026-11-30's legacy readings: 1.00 on all five (0.039 → 0.039, 0.033 → 0.033, 0.045 → 0.045, 0.060 → 0.060, 0.040 → 0.040), so it **fails 5 of 5** as written there (with edifices still included) |

Disclosure, as §5.2 requires: this restatement was written after the results. It does not make the processes pass:
B2′ fails on the readings already in hand, and B1′ is unmeasured. It changes the question from "does the world's
relief track rock" (which uplift answers) to "does switching the processes on move relief and slope toward rock",
which is the only thing that switch controls. B3, B4 and B8 are unchanged. The owner decides whether to adopt B1′ and
B2′; nothing is switched on.

**Ruling IY item 5 (owner, 2026-12-06): the processes are judged by B1′ alone.** B2′ stays in the table above as the
record of what was proposed and is printed by `gf2_arms` as **informational, not a bar**, until a weak rock class exists
off the edifices (9 to 76 interior cells on today's worlds, against the 100-cell floor). The processes stay off until B1′
passes. B3, B4 and B8 are unchanged. No behaviour changed.

### GF-9 after Ruling IU (2026-12-05): karst and carve on for new worlds; B1′ and B2′ measured

*Design and evidence, not status.* Ruling IU item 1 switched `geology_karst` and `geology_carve` on in
`params::defaults()` with `geology_processes` off (still off in `WorldParams::defaults` and for a save without the
key; hidden, `params::NOT_OFFERED`). Item 2 adopted B1′ and B2′ (the table above) as the processes' bar (**superseded by Ruling IY item 5: B1′ alone**); the
processes stay off until they pass.

**Attribution and re-baseline.** On `565b83b4` (both off in `params::defaults()`) every pin held: the 12 ignored tests
of `fh_r2_baseline` and `g1_baseline` and the knowledge fixture provenance test. With both on: `fh_r2_baseline::AT_CURRENT`
moved on 20 of 20 rows (relations, belief and urban; the roster on none), `G1_0` manpower on 20 of 20 (governments on
none), and EA-0's pins: the standing triple 135/15/140 → 142/12/136, E > 1 115 → 114, the six sweep hashes, the
industrial standing triple 246/1/43 → 252/0/38, the industrial mobilization triple 289/1/0 → 290/0/0, `capped` 15 → 12;
the three knowledge fixtures were regenerated. Each re-recorded row names its old value. No manpower formula moved.
JS goldens untouched. Logs: `cartalith-native/docs/evidence/gf9-karst-carve-on-2026-12-05/logs/`.

**What the switch-on moves** (`tests/render_it/gf9_karst_carve.rs`, two app worlds, `params::defaults()` against both off;
B8 as §5.2 defines it):

| World | Arm | Ocean on river paths | Lake % of path cells | 1-3-cell lakes | Lake bodies (cells) | Cells lowered > 1 m | River path cells moved |
|---|---|---|---|---|---|---|---|
| 40 075 km, seed 810621, 2048 x 1024 | off | 0 | 1.015 | 52 | 81 (542 494) | -- | -- |
| | karst + carve | 0 | 0.984 | 53 | 82 (542 567) | 68 934 | 7 586 |
| | carve alone | 0 | 1.015 | 52 | 81 (542 494) | 0 | 0 |
| 800 km, seed 71077345, 2048 x 1311 | off | 0 | 4.076 | 14 | 51 (16 578) | -- | -- |
| | karst + carve | 0 | 4.502 | 15 | 55 (19 475) | 76 324 | 2 998 |
| | karst alone | 0 | 4.462 | 14 | 53 (19 552) | 86 007 | 2 998 |
| | carve alone | 0 | 4.072 | 14 | 52 (16 438) | 737 | 0 |

- **B8 holds on both worlds**: no ocean on a river path, lake share +0.43 pp at most (bar + 2 pp), 1-3-cell lakes at
  most 1.07 x (bar 1.25 x).
- **The carve changes nothing at 40 075 km**: every cell and every river path is bit-identical with it on (a 19.6 km
  cell is wider than any rock-scaled half-width change). At 800 km it lowers 737 cells and moves no river path.
- **Karst moves the rivers**: about 3 000 (800 km) and 7 600 (40 075 km) river path cells move, from the runoff the
  permeable rock takes (`RockContext::runoff`), and the 800 km world gains four lake bodies and 17 % more lake cells.
- **Frames** (shipped tile path, Quality under Satellite, off | on at x1, x4 and x16 of fit about the 64-cell block
  the switch alone changed most; `frames/`): what reads is the water: on the 800 km world two lakes merge into one
  larger lake and two river courses shift (x1, x4); on the 40 075 km world a lake's west shore moves (x4, x16). **The
  karst depressions are not legible as pits in the rendered frames at x16**, and the carved valleys show no visible
  change at x16 (the depressions are at most `KARST_DEPTH_M` deep, under the render's amplified relief). Opened and
  looked at 2026-12-05.

**B1′ and B2′ measured** (`gf2_arms`, `GF0_TODAY=1`, `GF0_EXTENTS=800`, the five seeds at 2048 x 1311; control = today's
app world with karst and carve on, treatment = the same with `geology_processes` on; edifices `volcanic_field > V_TH`
out of the population; release; `logs/gf2_arms_today_800km.txt`):

| Seed | B1′ ρ(s, Δrelief) | Negative control (permuted) | B2′ (edifices out) | B2 with edifices, t ÷ c | B8 small lakes c → t |
|---|---|---|---|---|---|
| 483920 | 0.041 | 0.0007 | not measurable: 32 weak cells | 0.0380 / 0.0382 = 0.995 | 21 → 17 |
| 24601 | 0.023 | −0.0008 | not measurable: 9 weak cells | 0.0325 / 0.0322 = 1.009 | 31 → 30 |
| 71077345 | 0.063 | 0.0007 | not measurable: 76 weak cells | 0.0442 / 0.0443 = 0.998 | 43 → 40 |
| 12345 | 0.114 | −0.0007 | not measurable: 52 weak cells | 0.0578 / 0.0582 = 0.993 | 32 → 27 |
| 314159 | 0.099 | 0.0007 | not measurable: 59 weak cells | 0.0397 / 0.0394 = 1.008 | 26 → 21 |

- **B1′ fails on 5 of 5** (ρ 0.023 to 0.114 against ≥ 0.15). The metric is sound on these worlds: the permuted rock
  map reads |ρ| ≤ 0.0008 on every seed, and `b1_prime_reads_only_what_the_treatment_moved` holds its positive and
  identity arms (a mutant reading the treatment's relief alone turns it red, run 2026-12-05). The sign is right on
  every seed: the processes do raise relief where rock is strong, by too little.
- **B2′ is not measurable on 5 of 5**: with the edifices out, weak rock (`s ≤ 0.4`) holds 9 to 76 interior cells
  against the 100-cell floor (§5.9's finding: the weak class is mostly stamped volcano flank). With the edifices in,
  the ratio's t ÷ c is 0.993 to 1.009 (bar 1.25). **B2′ as adopted cannot judge the processes on today's worlds**; Ruling IY item 5
  (2026-12-06) answered the owner question: B1′ alone is the bar and B2′ is informational.
- B8 passes on 5 of 5 with the processes on. **The processes stay off** (Ruling IU item 2).

## 8. Constraints any lane on this scope must carry

These are from `MISTAKES.md`'s preflight table, matched to this work:

- Re-open each cited symbol before acting on it. This document is dated
  2026-09-27.
- Never encode "no value" as a plausible value. That covers the contact,
  pre-geology saves and imports.
  - An existing instance: `sample_bridge`'s `CellSample` fills `stress`,
    `resistance` and `drainage` with `unwrap_or(0.0)`.
  - The `build_lithology` call just above it indexes `f.resistance_field[i]`
    directly, so a short resistance field panics before that fallback is
    reached.
  - GF-1 replaces the fallback with a dash and a reason.
- Never assert a constant against itself. Mutation-test with Python exact
  replace, restore in `finally`, and hash-check afterwards.
- Timings: medians with min..max, run alone.
- `cargo test --workspace` cannot see a broken shell. Parse-check every
  touched `.gd`.
- A Godot probe after a `.rs` edit needs `cargo build` first. State both
  mtimes.
- No `git stash` and no `git checkout --` while lanes run. Compare against
  HEAD in a worktree.
- If the permission system denies an action, stop and report it.
- Searches stay inside `C:\Users\Vincent\Cartalith_GDT`.

---

## 9. Owner questions, each with a recommended default

`LARGE_ITEM_RULINGS.md` was searched on 2026-09-27 for each of these. None
was ruled when this scope was written. **Ruling BJ (2026-09-27) answered Q1,
Q2, Q4 and Q7**, marked below. The others keep their defaults, as the ruling
says. Q11 is new with the clock.

1. **How many rock types?** **Answered by Ruling BJ: 11**, the table in §2.2.
   (The recommended default was the same.) They project to the 7
   legacy classes for civ, soil and resources until those tables are extended.
   - The alternatives are 7, reusing the legacy classes, which cannot express
     a strong cap over weak rock inside the sedimentary group, or about 16:
     adding quartzite, dolomite, chalk, evaporite, conglomerate and impactite.
2. **Can the user paint lithology?** **Answered by Ruling BJ: yes, in this
   build**, reversing the recommended default ("not in this build"). §4.13
   specifies it and GF-8 builds it: the surface rock, the rock beneath, and
   cap thickness; a baked commit with an undo step; persistence in §2.6's
   set; and a differential re-erosion over the painted window, so erosion
   responds to the painted rock.
   - The interactions the old default deferred are settled there. Sculpting
     down still exposes the substrate through the exposure rule, and sculpting
     up extends the top rock. Regeneration replaces paint as it replaces
     sculpting, and the regenerate confirmation names it.
   - Ruling M's drawn plates still inform resources only, and do not feed
     this.
3. **How does the Sample panel show lithology?** **Default:**
   - **Rock (surface)**: the exposed rock.
   - **Beneath**: the substrate, and the contact depth in metres. Dashed
     "single-layer column" where there is none.
   - **Strength**: the Selby class name.
   - **Soluble** and **Permeable** flags.
   - **Regolith**: thickness in metres.
   - The legacy *Lithology* row becomes the surface rock name.
   - The lithology map view gets an 11-colour palette.
4. **The clock.** Ruling BH names the geological-time scope's clock, and that
   scope has none (§1.4). **Answered by Ruling BJ: add a simple clock**,
   reversing the default ("BH builds no clock"). §4.12 specifies one
   dimensionless parameter, geological age τ, that scales pass and iteration
   counts. It is linear where the kernel or the column already limits the
   process, saturating where the real process slows for a reason the kernel
   does not model, and logarithmic for the weathered mantle. GF-7 builds it.
   Formation age stays relative. The geological-time scope's larger design
   stays declined, and its §8 prerequisites are not needed.
5. **Contrast control.** **Default:** repurpose the existing "Rock resistance"
   slider (`tect.resist`) as the contrast exponent `c`. Its default is set by
   GF-2's measurement. There are no per-rock sliders; the table is editable in
   code only.
6. **Final re-baseline route.** **Default: route A** (§6.2): one pipeline;
   the civ parity suites pinned to `pre_bh_world`; engine full-pipeline hashes
   re-recorded with disclosure; the switch deleted. It matches Ruling BH's
   *"re-baselines with every old → new disclosed"*, the RV-1 precedent, and
   §7p's *"scrub, don't dual-path"*.
   - Route B keeps the `WorldParams::defaults` / app split permanently, like
     the six existing divergences. It is cheaper to maintain, and it keeps a
     parity-baseline generation path in the engine.
7. **Turn the coastal pass on in the app?** It is off at both boundaries
   today. Rock-aware cliff retreat and BG's sea stacks need it. **Answered by
   Ruling BJ: yes, at GF-4**, confirming the default, with its measured cost
   disclosed as Ruling AU did for glacial (§4.5, GF-4).
8. **Layer dip?** **Default: horizontal with a gentle low-frequency warp.**
   Per-province dip, which gives cuestas and hogbacks, can come later.
9. **Remove `tect.dynamic_lithology`?** The explicit column supersedes the
   exhumation heuristic. **Default: yes, at GF-9** (§7p). Its GUI row goes and
   the parameter is dropped.
10. **Impact breccia as a rock type?** **Default: no.** `impact_field` stays a
    marker. It can join Q1's extended set later.
11. **Should the clock age craters too?** `crater_degradation_tau` already
    degrades craters by the hillslope diffusivity (`DECISIONS.md` §7l-ii
    ruling 2). The clock could also scale it, so an old world's craters are
    more degraded. **Default: no, not in GF-7.** The crater model has its own
    ruling and its own calibration, and coupling it to τ changes crater
    output, which B12's identity-at-τ = 1 would not catch at other values of
    τ. It can be ruled on separately.

*Questions 12–19 are new with Ruling BM (2026-09-27). **Ruling BN
(2026-09-27) answered Q12, Q14 and Q18**, marked below, and kept the
defaults of Q13, Q15, Q16, Q17 and Q19. Each default is what GF-10 to GF-13
build.*

12. **Which tectonic settings uplift?** **Answered by Ruling BN: all of
    them**, which reverses the default below. Convergence, flexure and the
    continental background, **plus rift shoulders (uplift) and basin
    subsidence**: §4.15's signed rift term `R`, with the stage's basin fill.
    GF-10 measured it (§5.10). The default was: convergence (`stress`),
    the flexural bulge behind it (`compute_flexure`), orogeny where
    world-structure is on, and a small continental background (§4.15). **No
    subsidence and no rift-shoulder uplift** in the first build: subsidence
    would lower land under the sea, and it is deposition's business.
    - The alternative adds rift shoulders from `min(σ, 0)` near `RIFT`
      boundaries, which gives the flanking highlands of a rift valley.
13. **The existing "Uplift" slider (`stream.uplift`, reference control
    `sUp`).** **Default: leave it the legacy kernel's**, in its normalised
    per-iteration units, and give BM's field its own parameters, with no GUI
    control until GF-13. Its magnitude is calibrated (§4.15), so a slider
    would mostly let a user break the mean balance.
    - The alternative repurposes the slider as a multiplier on BM's `U₀`.
      That gives the user a "more active tectonics" control, at the cost of a
      slider whose meaning depends on a switch.
14. **May construction move the coastline?** **Answered by Ruling BN: yes**,
    which reverses the default below. Weak coastal rock may go below sea into
    bays and inlets, hard headlands stay, and there is still no inland pit:
    §4.14's coast bullet (an ocean-seeded 4-connected fill in place of the
    floor) and B14's reworded check. GF-10 measured it (§5.10). The default
    was: **no.** Land stays land
    (§4.14), so the land share and every coastal consumer keep their
    meaning, and B8's ocean-on-paths guarantee is not tested by a moving
    sea.
    - The alternative lets weak coastal rock go under, which makes drowned
      valleys and embayments in soft rock. It would move the land share and
      is better scoped with GF-4's coastal pass.
15. **Rebound after the uplift-driven stage?** **Default: none** (§4.15):
    `U` is net rock uplift, and rebound returned 78–93 % of the light pass's
    lowering over an 18-cell radius that does not scale with the map.
    Rebound stays after the glacial pass and in `evolve_cycles`.
    - The alternative keeps rebound and raises `U₀` to compensate. It would
      keep the extent-blind radius and re-open the metres-scale result of
      §5.8.
16. **The clock under BM: model time, not counts.** **Default: yes.** Under
    the switch, τ scales the stage's model time `T` and the construction
    budget, at a fixed step count, so the cost does not grow with τ
    (§4.15). This amends §4.12's "never on rate constants" for this one
    stage, because its kernel is implicit and unconditionally stable (Braun &
    Willett 2013), and §4.12's reason was the explicit kernels' stability
    wall. Every other process keeps §4.12's count laws.
17. **Arc volcanoes exempt from construction?** **Default: yes.** Their relief
    is the stamper's and young; plateau basalt is not exempt.
18. **Build BM before GF-4, GF-5, GF-6 and GF-8?** **Answered by Ruling BN:
    relief first**, GF-10 → GF-13, then GF-4, GF-5, GF-6 and GF-8, with GF-9
    last. That confirms the default. **Default: yes** (§7's
    build order). Their bars are measured on whatever relief model exists; if
    BM lands after them, each would need re-measuring.
19. **Wire the weathered mantle under BM?** §5.8 left it unwired because
    §4.12 anchors it at 2 m at τ = 1, which contradicts τ = 1 identity.
    Under the BM switch τ = 1 is not identity (§4.16), so that objection does
    not apply there. **Default: yes, under `relief_model` only, in GF-13.**
    Its maximum (2.69 m) stays below `R_EXPOSE`, so it cannot change the
    exposed rock on its own.

*Not a question, recorded so it is not mistaken for one:* B9 stays at
≤ 1.20 × control at τ = 1 under BM. If GF-10 shows that the step count B8
needs costs more, the trade comes back to the owner as a new question; the
bar is not moved to fit it.

---

## 10. How Ruling BG slots in

BG's scope should take these from the GF-1 column. **Ruling BG's statement that
today's generator already makes "stepped basalt escarpments" is not verified
here.** BG's scope should check it with B4's metric on a seed that has a basalt
cap.

**Landslip susceptibility inputs** (per cell, all available after GF-3):
- **Strength contrast:** `s(cap) − s(sub)`. It is large for basalt or
  sandstone over shale.
- **Cap thickness:** `surface − contact`, in metres.
- **Cap-edge exposure and slope:** the outcrop cell, and slope relative to
  `θc(sub)`. A face steeper than the substrate can hold is undercut.
- **Permeability contrast:** a permeable cap over an impermeable substrate.
  Pore pressure at the contact, the spring line, is the classic trigger.
- **Jointing of the cap:** columnar or blocky caps shed blocks, which BG's
  pinnacles can survive on.
- **Glacial debuttressing:** the depth the glacial pass removed next to the
  scarp. This is the paraglacial rock-slope-failure setting; BG's scope owns
  its literature (e.g. Ballantyne 2002).
- **Coastal exposure:** the coastal pass's wave cut on strong rock, for sea
  stacks.

**Pinnacle survival:** s ≥ 0.7, with J columnar or massive, on slipped blocks
or cliff remnants.

**Rock names for landmark text:** the new rock names replace `LITH_NAMES` in
the causal fact.

**Mass-wasting stage:** BG's slump pass slots in after GF-3's threshold
hillslope and before the final trace (§3.1). It writes its debris to
`regolith`.

---

## 11. Bibliography

Cited as known. GF-1's lane verifies the page, table or figure for every value
before it is pinned, and replaces any reference it cannot verify. The five
added for the clock (Baldwin et al., Harbor, Heimsath et al., MacGregor et
al., Trenhaile) are verified the same way by GF-7's lane. The three added for
Ruling BM (England & Molnar, Kirby & Whipple, Montgomery & Brandon) are
verified by GF-10's lane; §4.15 relies on Whipple & Tucker (1999) and Braun &
Willett (2013), already listed, for the steady-state balance and the implicit
scheme, and GF-10's lane checks both at the source for the equations quoted.

- Ballantyne, C.K. (2002). Paraglacial geomorphology. *Quaternary Science
  Reviews* 21, 1935–2017.
- Baldwin, J.A., Whipple, K.X. & Tucker, G.E. (2003). Implications of the
  shear stress river incision model for the timescale of postorogenic decay
  of topography. *Journal of Geophysical Research* 108(B3), 2158.
- Braun, J. & Willett, S.D. (2013). A very efficient O(n), implicit and
  parallel method to solve the stream power equation governing fluvial
  incision and landscape evolution. *Geomorphology* 180–181, 170–179.
- Carlston, C.W. (1963). Drainage density and streamflow. *USGS Professional
  Paper* 422-C.
- Carson, M.A. & Kirkby, M.J. (1972). *Hillslope Form and Process.* Cambridge
  University Press.
- Dühnforth, M., Anderson, R.S., Ward, D. & Stock, G.M. (2010). Bedrock
  fracture control of glacial erosion processes and rates. *Geology* 38(5),
  423–426.
- England, P. & Molnar, P. (1990). Surface uplift, uplift of rocks, and
  exhumation of rocks. *Geology* 18, 1173–1177. The rock-uplift versus
  surface-uplift distinction §4.15 uses for rebound. (Added for Ruling BM;
  already cited by `isostatic_rebound`'s doc comment.)
- Ford, D.C. & Williams, P.W. (2007). *Karst Hydrogeology and Geomorphology.*
  Wiley.
- Forte, A.M., Yanites, B.J. & Whipple, K.X. (2016). Complexities of landscape
  evolution during incision through layered stratigraphy with contrasts in
  rock strength. *Earth Surface Processes and Landforms* 41, 1736–1757.
- Freeze, R.A. & Cherry, J.A. (1979). *Groundwater.* Prentice-Hall (Table 2.2,
  hydraulic conductivity by material).
- Hallet, B. (1979). A theoretical model of glacial abrasion. *Journal of
  Glaciology* 23(89), 39–50.
- Hallet, B. (1996). Glacial quarrying: a simple theoretical model. *Annals of
  Glaciology* 22, 1–8.
- Harbor, J.M. (1992). Numerical modeling of the development of U-shaped
  valleys by glacial erosion. *Geological Society of America Bulletin* 104,
  1364–1375.
- Harel, M.-A., Mudd, S.M. & Attal, M. (2016). Global analysis of the stream
  power law parameters based on worldwide ¹⁰Be denudation rates.
  *Geomorphology* 268, 184–196.
- Heimsath, A.M., Dietrich, W.E., Nishiizumi, K. & Finkel, R.C. (1997). The
  soil production function and landscape equilibrium. *Nature* 388, 358–361.
  The source of §4.12's exponential soil-production law and `h₀`.
- Hoek, E. & Brown, E.T. (1980). Empirical strength criterion for rock masses.
  *Journal of the Geotechnical Engineering Division, ASCE* 106(GT9),
  1013–1035.
- Kirby, E. & Whipple, K.X. (2012). Expression of active tectonics in
  erosional landscapes. *Journal of Structural Geology* 44, 54–75. The
  channel-steepness form of the steady-state balance, `k_s = (U/K)^(1/n)`.
  (Added for Ruling BM.)
- Krabbendam, M. & Glasser, N.F. (2011). Glacial erosion and bedrock
  properties in NW Scotland: abrasion and plucking, hardness and joint
  spacing. *Geomorphology* 130, 374–383.
- MacGregor, K.R., Anderson, R.S., Anderson, S.P. & Waddington, E.D. (2000).
  Numerical simulations of glacial-valley longitudinal profile evolution.
  *Geology* 28(11), 1031–1034.
- Marinos, P. & Hoek, E. (2000). GSI: a geologically friendly tool for rock
  mass strength estimation. *Proc. GeoEng2000*, Melbourne (the `mi` table).
- Montgomery, D.R. & Brandon, M.T. (2002). Topographic controls on erosion
  rates in tectonically active mountain ranges. *Earth and Planetary Science
  Letters* 201, 481–489. Erosion rate tracks relief, and saturates where
  hillslopes reach their threshold angle. (Added for Ruling BM.)
- Montgomery, D.R. & Gran, K.B. (2001). Downstream variations in the width of
  bedrock channels. *Water Resources Research* 37(6), 1841–1846.
- Perne, M., Covington, M.D., Thaler, E.A. & Myre, J.M. (2017). Steady state,
  erosional continuity, and the topography of landscapes developed in layered
  rocks. *Earth Surface Dynamics* 5, 85–100.
- Roering, J.J., Kirchner, J.W. & Dietrich, W.E. (1999). Evidence for
  nonlinear, diffusive sediment transport on hillslopes and implications for
  landscape morphology. *Water Resources Research* 35(3), 853–870.
- Schmidt, K.M. & Montgomery, D.R. (1995). Limits to relief. *Science* 270,
  617–620. It links rock-mass strength to the relief a range can hold, which
  is B1's premise.
- Selby, M.J. (1980). A rock mass strength classification for geomorphic
  purposes: with tests from Antarctica and New Zealand. *Zeitschrift für
  Geomorphologie* 24(1), 31–51.
- Selby, M.J. (1993). *Hillslope Materials and Processes*, 2nd ed. Oxford
  University Press.
- Sklar, L.S. & Dietrich, W.E. (2001). Sediment and rock strength controls on
  river incision into bedrock. *Geology* 29(12), 1087–1090.
- Stock, J.D. & Montgomery, D.R. (1999). Geologic constraints on bedrock river
  incision using the stream power law. *Journal of Geophysical Research*
  104(B3), 4983–4993.
- Sunamura, T. (1977). A relationship between wave-induced cliff erosion and
  erosive force of waves. *Journal of Geology* 85, 613–618.
- Sunamura, T. (1992). *Geomorphology of Rocky Coasts.* Wiley.
- Trenhaile, A.S. (2000). Modeling the development of wave-cut shore
  platforms. *Marine Geology* 166, 163–178.
- Whipple, K.X. & Tucker, G.E. (1999). Dynamics of the stream-power river
  incision model. *Journal of Geophysical Research* 104(B8), 17661–17674.

### The lithology corner blend (2026-10-12, Ruling CG addendum 2)

Built under magnification only: `RenderCtx::litho_at_f` returns the four jittered corner rocks with bilinear weights and `land_color` blends each rock's colour terms by them (export bake, snapshot and deep-zoom tiles when a pixel is smaller than a cell on both axes). Archived original: `archive/GEOLOGY_FIRST_SCOPE_2026-11-29.md`, same heading.
