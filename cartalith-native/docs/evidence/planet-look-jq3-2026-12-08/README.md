# Planet look, Ruling JQ item 3: before/after frames for the cap and the spectrum exponent (2026-12-08)

Frames and measurements for the owner. **No shipped behaviour changed**: the arms were built in a scratch worktree
(`C:/cw/jq3_wt`, detached at `05ca5afe`, removed afterwards) from a two-line environment override of the two constants
(`tools/scratch_env_override.patch`: `JQ3_CAP` and `JQ3_H` read in `render::zoom_detail_km_law`), never committed.
This file claims no status: `cartalith-native/docs/STATUS.md` holds progress, `OUTSTANDING_WORK.md` ("Planet look" (a))
what is left.

The question (`OUTSTANDING_WORK.md`, "Planet look" (a); `planet-look-2026-12-01/README.md`): planet lowland at 0.70 km/px
reads 4.8x short on texture and 8x on colour levels against an 800 km region's fit, and the row's reading was that the km
law's soft cap (`amplify::ZOOM_DETAIL_KM_CAP_FRAC` = 0.1 of the land range) saturates the finer octaves into plateaus, so
the levers are the cap or a spectrum with `H` below 1 (`KmZoomDetail::octave_gain` = `2^-H`, shipped `H = 1`).

## Short answer

1. **The old gap was partly the harness.** The 2026-11-30 / 12-01 driver (`_view_on`) jumps from the reset view straight to
   the target zoom. The shell then enters a pyramid level with **no parent set loaded** (`viewport_host.gd`
   `_update_lod`: `_lod_parents_due` is set only when the level *changes* while `_lod_child_level >= 0`, and both are reset
   when LOD goes inactive), and the new level's tiles are drawn at `lod_morph` over the base map. At a level's entry
   (a power-of-two zoom factor: x16, x32, x64) the planet lowland frame is the smooth base map, **identical with the km law
   off** (flat 94-96 %). With the same camera reached by gradual zoom (steps of x1.3, `_update_lod()` and 0.4 s between, as a
   wheel does) the same frames are fully textured. At 0.70 km/px (zoom x39.2) the base arm reads **tex 5.41 jumped, 9.60
   gradual**; at x64 **0.93 jumped, 9.47 gradual**; at x16 **1.89 jumped, 14.03 gradual**. All numbers below that say
   "gradual" are the method a user's wheel takes; the "jump" numbers are kept in `logs/` for the record.
   The cause (morph over a missing parent) is an inference from the code read and the phase ramp (section 4), not a
   measured trace of the shader; whether any product path jumps (locate, go-to, a double-click zoom) was not exercised.
2. **On the gradual path the planet lowland at 0.70 km/px is 2.05x short on texture (9.60 against the 800 km fit's 19.66,
   seed 810621) and 3.7x short on colour levels (2.97 against 10.93)**, not 4.8x and 8x. Neither lever moves the colour
   levels at all (2.9-3.2 in every arm): the km law is a relief law, and the colour variety is the land grain and the
   palette, not this.
3. **The cap is real at the peak, not at the lowland.** Raising it 2.5x (arm B, 0.25) removes the flat plateaus the row
   describes at a glacier x64 (flat 1.25 % to 0.07 %, texture 27.3 to 33.0) and adds 3-21 % texture to planet frames. At the
   lowland x39.2 it adds 13 % (9.60 to 10.81). Arm C (0.5, 5x, practically no cap) is within 1 % of B everywhere: B is enough.
4. **`H` below 1 is the stronger lever on texture but it moves the 800 km anchor, and the cap barely does.** `H = 0.5`
   (arm E) takes the 800 km world's x64 texture from 7.77 to 16.42 and x16 from 27.96 to 34.88; arm B moves the same frames
   +9 % and +4 %. The 800 km / 2 048 anchor is pinned to Ruling CI's look (bar B6, `ZOOM_DETAIL_KM_RELIEF_GAIN`).
5. **Recommendation: arm B (cap 0.25, `H` stays 1), gated to maps whose cells are coarser than the anchor's 0.39 km**
   (the gate the five planet-look fields already use, which is why the anchor is unmoved), as a new appearance field; do not touch `H`. It is the only arm that
   removes the plateau without a visible change to an 800 km world (ungated 0-9 % texture, gated none), and it showed no new
   artefact; the uniformity noted in section 5 is its one cost. Colour levels are a different
   lever and nothing here moves them. Details and costs in sections 3 and 5.

## 1. What was run

- Real shell, desktop 1600 x 900, scratch APPDATA/LOCALAPPDATA/`CARTALITH_CONFIG_PATH`, `C:/cw/.win_lock` held per run,
  `use_gpu` on, worlds by the New World path (`bridge.generate(request, true)`, Classic plate counts), 2 048 cells wide,
  every frame after the LOD queue drained (pending 0, backlog 0 in every log line). Seed **810621** (the owner's, as the
  earlier evidence): a 40 075 km world (`peak_m` 8 327, 19.6 km per cell) and an 800 km world (`peak_m` 5 912, 0.39 km per
  cell). The picked peak and lowland cells are byte-identical across every arm (`logs/`, the `peak cell` and `low  cell`
  lines).
- One DLL for every arm (the base is the same DLL with no override); the arm is `JQ3_CAP` and `JQ3_H` in the process
  environment. Arms with a floor change used the appearance field `zoom_detail_floor_km` through the driver's `a:` arm.
- The driver is `tools/planet_look_drive_diag.gd.txt` (the 2026-11-30 driver plus the gradual zoom behind `PL_STEP` and a
  `LODDIAG` line per frame); `tools/jq3_run_diag.py` runs it; `tools/chain*.sh` are the exact command lists; the figures
  are the findings' `richness.py` (`tools/richness.py`, map area x 372..1318, y 118..848, water and a 2 px rim removed).
- **Ground scale** (screen km per pixel; fit is 1.545 / 1.207 on the planet / region by the shell's own zoom readout):

| View | Planet 40 075 km | Region 800 km |
|---|---|---|
| fit | 27 km/px | 0.70 km/px |
| x4 of fit | 6.8 | 0.18 |
| x16 | 1.7 | 0.044 |
| x64 | 0.43 | 0.011 |
| lowland x39.2 (the 800 km fit's ground scale) | 0.70 | |

  Views: `fit`, `k4`, `k16`, `k64` about the highest sampled land cell (the glacier on both worlds); `low_k4`, `low_k16`,
  `low_k64` about a flat inland lowland cell (planet: tundra, 920 m, -1.5 C; region: desert, 1 297 m, 20 C: the two lowlands
  are different biomes, which the numbers do not hide); `w_low_k39` (planet only) at x39.2.

## 2. The arms

| Arm | Cap (fraction of land range; metres at the planet's 8 327 m peak) | `H` | Why this value |
|---|---|---|---|
| **A** base | 0.1 (833 m) | 1 | as built |
| **B** cap 0.25 | 0.25 (2.1 km) | 1 | 2.5x the shipped cap. The summed excursion at the planet's lowland floor is `strength 2 x gain 11 x rho x floor` (`0.002 km^-1 x 19.6 km = 0.039` per cell, rho 0.35-0.8), about 0.3-0.7 against a cap of 0.058 normalised units (a hand estimate, not measured): the coarse octaves sit 5-12x over it, so `tanh` flattens them. 0.25 puts the common case in the near-linear part |
| **C** cap 0.5 | 0.5 (4.2 km) | 1 | the upper bracket, practically no cap; shows whether more than B buys anything (it does not) |
| **D** `H` 0.7 | 0.1 | 0.7 | inside the published 0.5-0.9 band that `amplify.rs` cites for topography (Turcotte 1997, cited from memory in the source, not re-verified here) |
| **E** `H` 0.5 | 0.1 | 0.5 | the band's lower edge; shows the lever's reach |
| **F** `H` 0.7 + cap 0.25 | 0.25 | 0.7 | the combination, since `H` below 1 raises the fine octaves but the cap still bounds the sum |

Extra probes (jump method, `logs/jq3_rich_capfl.txt`, `_h05.txt`, `_sink.txt`): cap 0.5 with floor 0.008, `H` 0.5 with
floor 0.004, and everything at once (cap 1, `H` 0.5, floor 0.02, the same ten times the shipped floor). At the lowland
x39.2 the kitchen-sink arm reads tex 7.20 against 5.41 jumped, i.e. the floor and cap together do not reach the region's
level on that path either; that run is on the jump path and is superseded by section 1's finding, kept as a bound only.

## 3. Figures per arm (gradual zoom; `logs/stepped_tables.md` has every view)

Seed 810621. "Region fit" is the 800 km world's fit frame (10.93 colours, 19.66 texture), the reference the row compares to.

| View | Measure | A base | B cap 0.25 | C cap 0.5 | D `H` 0.7 | E `H` 0.5 | F `H` 0.7 + cap 0.25 |
|---|---|---|---|---|---|---|---|
| **Planet lowland 0.70 km/px (x39.2)** | colours / 10k | 2.97 | 3.14 | 3.20 | 2.93 | 2.93 | 3.03 |
| | texture | 9.60 | 10.81 | 10.81 | 10.67 | 11.39 | 11.78 |
| | gap to region fit, texture / colours | 2.05x / 3.7x | 1.82x / 3.5x | 1.82x / 3.4x | 1.84x / 3.7x | 1.73x / 3.7x | 1.67x / 3.6x |
| Planet lowland x64 (0.43 km/px) | texture | 9.47 | 10.97 | 11.02 | 11.15 | 12.32 | 12.63 |
| Planet lowland x16 (1.7 km/px) | texture | 14.03 | 15.15 | 15.43 | 15.01 | 15.73 | 16.24 |
| Planet glacier x16 | texture | 32.65 | 35.44 | 36.05 | 35.94 | 38.12 | 38.49 |
| **Planet glacier x64** | texture / flat % | 27.29 / 1.25 | 33.03 / 0.07 | 33.91 / 0.05 | 34.04 / 0.87 | 38.54 / 0.70 | 40.92 / 0.00 |
| Planet fit | texture | 18.22 | 18.22 | 18.22 | 18.22 | 18.22 | 18.22 |
| **Region 800 km glacier x16** | texture | 27.96 | 29.19 | 29.43 | 32.22 | 34.88 | 33.72 |
| **Region 800 km glacier x64** | texture / flat % | 7.77 / 36.95 | 8.47 / 36.41 | 8.27 / 36.77 | 12.41 / 14.23 | 16.42 / 5.78 | 13.01 / 14.09 |
| Region lowland x16 | texture | 5.58 | 5.80 | 5.62 | 6.82 | 7.85 | 6.88 |
| Region lowland x64 | texture | 3.21 | 3.43 | 3.21 | 4.49 | 5.87 | 4.51 |
| Region 800 km fit | texture | 19.66 | 19.66 | 19.66 | 19.66 | 19.66 | 19.66 |
| Region glacier x4 | texture | 5.77 | 5.99 | 5.77 | 5.77 | 5.77 | 5.77 |

Reading it:
- Texture on the planet rises 3-50 % over A across the arms and views (arm B 3-21 %, most 8-16 %; the largest, 41-50 %, is
  E and F at the glacier x64); no arm closes the gap at 0.70 km/px to under 1.6x, and **none changes colour levels**.
- The cap (arm B) moves the 800 km region by 0-9 % (nothing at fit; 4 % at x4 and lowland x4 and x16; 7 % at lowland x64;
  4 % and 9 % at glacier x16 and x64). `H` moves it by 15-111 % wherever the law is deeper than x4.
- The planet's own fit frame is the same in every arm (the law is sub-pixel there): 18.22 texture, 12.34 colours.
- The earlier jumped-zoom frames for the same arms are in `logs/jq3_rich_{base,cap25,cap50,h07,h05,h07c25}.txt`; at
  x39.2 they read texture 5.41 / 5.99 / 6.05 / 6.18 / 6.69 / 6.79 (A to F) and the arms' ordering is the same.

## 4. The jump-versus-gradual artefact (what changes the reading of the earlier evidence)

`frames/artefact_jump_vs_step_base.jpg` (top row: one-jump zoom, bottom row: gradual; planet lowland at x16, x39.2, x64).

Planet lowland, arm A, texture / flat %: `logs/jq3_rich_ladder.txt` and `logs/jq3_rich_phase.txt` (jump method, with the law
off and on):

| Zoom factor of fit | 2 | 8 | 12 | 16 | 20 | 24 | 32 | 32.6 | 33.6 | 35.2 | 39.2 | 40 | 48 | 56 | 64 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Jumped, law on: texture | 7.4 | 6.1 | 14.6 | 1.9 | 7.4 | 12.6 | 1.21 | 1.36 | 1.74 | 2.57 | 5.41 | 5.98 | 9.98 | 10.79 | 0.93 |
| Jumped, law OFF: texture | 7.4 | 3.1 | 2.8 | | 2.2 | 2.8 | 1.20 | | | | 1.67 | | 1.86 | 1.84 | 0.92 |
| Gradual, law on: texture | | | | 14.03 | | | | | | | 9.60 | | | | 9.47 |

- Jumped, the texture collapses to the law-off value at every power-of-two factor (16, 32, 64: flat 89-96 %) and climbs
  back over the next 25 % of zoom (phase column, `logs/jq3_rich_phase.txt`), then collapses again at the next level.
  `LODDIAG` shows only the entered level's tiles loaded (`levels_present { "8": 54 }`), no parent; gradual zoom shows the
  parent set loaded alongside (`{ "7": 12, "8": 48 }`). The shell's morph at a level's entry is `smoothstep(0.5)` = 0.5 by
  `lod_bridge::morph_for_zoom`'s doc.
- Not verified: that a product route jumps like the driver does. The code says a LOD that went inactive and is re-entered
  at depth has no parent set due until the next level change; `viewport_host.gd` `_lod_parents_due` and
  `_lod_child_level` (reset to -1/false where LOD clears). A locate/go-to that lands deep without passing the levels would
  be the case to check. It is a candidate row for the owner, not a claim.
- The 2026-11-30 and 2026-12-01 evidence used the jump path for every deep view. Their views at x7.4, x13.1, x16.7 and
  x39.2 are away from exact entries (phase 1.04-1.5), so their figures are partly but not wholly an artefact; the x39.2
  figure (4.64, 4.8x) is the one this changes most.

## 5. Looking at the frames (every frame was opened)

Sheets, six arms per sheet (top row A, B, C; bottom row D, E, F), 640 x 494 each; individual full-size crops (946 x 730)
exist for A, B and D except the fit view (identical in all arms; see the sheet). Paths are relative to this folder.

| View | Sheet (all six arms) | A base | B cap 0.25 | D `H` 0.7 |
|---|---|---|---|---|
| Planet fit | `frames/sheet_40075_fit.jpg` | | | |
| Planet glacier x4 | `frames/sheet_40075_k4.jpg` | `frames/a_base/40075_k4.jpg` | `frames/b_cap25/40075_k4.jpg` | `frames/d_h07/40075_k4.jpg` |
| Planet glacier x16 | `frames/sheet_40075_k16.jpg` | `frames/a_base/40075_k16.jpg` | `frames/b_cap25/40075_k16.jpg` | `frames/d_h07/40075_k16.jpg` |
| Planet glacier x64 | `frames/sheet_40075_k64.jpg` | `frames/a_base/40075_k64.jpg` | `frames/b_cap25/40075_k64.jpg` | `frames/d_h07/40075_k64.jpg` |
| Planet lowland x4 | `frames/sheet_40075_low_k4.jpg` | `frames/a_base/40075_low_k4.jpg` | `frames/b_cap25/40075_low_k4.jpg` | `frames/d_h07/40075_low_k4.jpg` |
| Planet lowland x16 | `frames/sheet_40075_low_k16.jpg` | `frames/a_base/40075_low_k16.jpg` | `frames/b_cap25/40075_low_k16.jpg` | `frames/d_h07/40075_low_k16.jpg` |
| **Planet lowland x39.2 (0.70 km/px)** | `frames/sheet_40075_w_low_k39.jpg` | `frames/a_base/40075_w_low_k39.jpg` | `frames/b_cap25/40075_w_low_k39.jpg` | `frames/d_h07/40075_w_low_k39.jpg` |
| Planet lowland x64 | `frames/sheet_40075_low_k64.jpg` | `frames/a_base/40075_low_k64.jpg` | `frames/b_cap25/40075_low_k64.jpg` | `frames/d_h07/40075_low_k64.jpg` |
| Region fit | `frames/sheet_800_fit.jpg` | | | |
| Region glacier x4 | `frames/sheet_800_k4.jpg` | `frames/a_base/800_k4.jpg` | `frames/b_cap25/800_k4.jpg` | `frames/d_h07/800_k4.jpg` |
| Region glacier x16 | `frames/sheet_800_k16.jpg` | `frames/a_base/800_k16.jpg` | `frames/b_cap25/800_k16.jpg` | `frames/d_h07/800_k16.jpg` |
| Region glacier x64 | `frames/sheet_800_k64.jpg` | `frames/a_base/800_k64.jpg` | `frames/b_cap25/800_k64.jpg` | `frames/d_h07/800_k64.jpg` |
| Region lowland x4 | `frames/sheet_800_low_k4.jpg` | `frames/a_base/800_low_k4.jpg` | `frames/b_cap25/800_low_k4.jpg` | `frames/d_h07/800_low_k4.jpg` |
| Region lowland x16 | `frames/sheet_800_low_k16.jpg` | `frames/a_base/800_low_k16.jpg` | `frames/b_cap25/800_low_k16.jpg` | `frames/d_h07/800_low_k16.jpg` |
| Region lowland x64 | `frames/sheet_800_low_k64.jpg` | `frames/a_base/800_low_k64.jpg` | `frames/b_cap25/800_low_k64.jpg` | `frames/d_h07/800_low_k64.jpg` |

What the frames show, plainly:

- **Plateaus.** Arm A's planet glacier at x64 has bright smooth patches among the crumple (visible left of centre on
  `sheet_40075_k64.jpg`); B and C replace them with continuous texture, F is the most even, E and D keep some. This is the
  one place the cap is visibly the lever.
- **Same look in B and C.** At the glacier the whole surface becomes more uniform crumpled-paper grain than A's mix of
  patches and grain: an even texture, less variety. That is a cost, not only a gain.
- **H below 1 adds fine grain**, most on the 800 km world's snow at x16 and x64 (`sheet_800_k16.jpg`, `_k64.jpg`): a
  sandpaper finish over the snowfields that the shipped region does not have today, and that is what moves the anchor.
- **The planet lowland at x16 to x64 is dominated by the land grain, not by the law**: high-contrast green and cream
  blotches with lit relief. On this seed the lowland is tundra at -1.5 C on the snow ramp's middle, so the blotches are the
  existing biome jitter crossing the ramp (the `planet-look-2026-12-01/README.md` frames note says the same). They read as a
  camouflage pattern at x39.2 and x64 and are **the same in every arm**; the levers here do not touch them. At x16
  (1.7 km/px) the pattern is finer and calmer. This is the most visible planet-look artefact left, and nothing in this
  report changes it.
- **Stepped coastal and biome edges at planet x16, jumped path** (`artefact_jump_vs_step_base.jpg` top left): the base
  raster's biome classes stair-step at 19.6 km cells; this belongs to the jump artefact (the base map showing), and is gone
  on the gradual frames.
- **Not measured: popping and shimmer between levels.** Frames are static. Neither the cap nor `H` changes the per-level
  octave windows or fades (only the weight across them, `km_zoom_detail_sum`), so no new level-boundary source is expected,
  but no sequence capture was made. Say so before relying on it.

## 6. What each arm would cost

All arms are draw-only: the km law is off the parity path (`AmplifyOpts::default` has `km: None`; the engine's bake, export
and EF-0 point query never build one), so no JS golden moves. They are render-side but move drawn tiles of **every** world
(the cap: wherever the summed excursion exceeds the cap, including 800 km worlds' peaks; `H`: every octave of every world).

- **Switch.** Yes, one per lever, in the planet-look form: a `TerrainAppearance` field (`zoom_detail_cap_frac`, or
  `zoom_detail_h`), on in `TerrainAppearance::default`, equal to today's constant in `js_reference()` and in saves that lack it,
  and **gated to maps with cells coarser than `LAND_GRAIN_ANCHOR_KM_PER_CELL`** (0.39 km) so the 800 km / 2 048 anchor stays
  Ruling CI's look; `the_anchor_and_finer_maps_are_untouched` is the test to extend. The cap gate is cheap (arm B moves the
  800 km glacier by 4-9 %, all of it at saturating peaks). An `H` gate would leave 800 km worlds, the regions where the
  anchor was tuned, without the gain, which is where it is largest. A `NOT_OFFERED` generation switch is not needed: nothing
  generated moves.
- **Tile-cache key.** Automatic for a field: `lod_bridge::appearance_fingerprint` is FNV-1a of `serde_json` of the whole
  `TerrainAppearance`, folded into `tile_producer_id` and the snapshot's `fingerprint`, so a new serialised field enters
  both. A `const` change instead would leave `tile_producer_id`'s `"cartalith-lod/v2"` stale against an on-disk archive:
  bump it. The `export_raster::adjust_census_tests` fingerprint column's rows move (as in the 12-01 round).
- **Cost to compute.** None: one `tanh` argument and a `powf` per octave that already exist.
- **Tests that would need to move** (named, not run): the amplify constant pin `ZOOM_DETAIL_KM_CAP_FRAC == 0.1`
  (a literal, which is the right kind of pin), the anchor test, the B6 ladder (`tests/render_it/zoom_detail_ladder.rs`, `ZD_LAWS=2`)
  for any arm that touches the anchor.

## 7. Recommendation

1. **Arm B: raise the cap to 0.25 on coarse-celled maps; leave `H` at 1.** It removes the plateaus at the peak, adds 3-21 %
   texture to planet frames and, with the coarse-cell gate, leaves every 800 km pixel as it is (ungated it moves them 0-9 %).
   Arm C buys nothing over it.
2. **Do not lower `H`** unless the owner wants the regions to change: it is the best texture lever and the worst anchor
   break. If wanted, a separate field, with the anchor gate decided first.
3. **Colour levels need a different lever.** All six arms leave them at 2.9-3.2 per 10 000 px against the region fit's 10.9;
   the planet's lowland colour variety is the grain and the ramp (the planet-look fields), and the blotchy camouflage in the
   frames is there, not in the law.
4. **Before any change: check the jump-entry gap in the product.** If a locate or go-to can land at a level's entry with no
   parent loaded, the planet lowland shows the smooth base map for up to a quarter of a zoom range. That is a larger visible
   defect than anything the cap or `H` changes and it would also explain the owner's "flat, cel-shaded planet" at the first
   notch of a level. One probe with `move_view_to` (or the locate command) at x64 settles it.
5. Nothing was changed in the product; to build B the row is one field, one gate, the anchor test, and a before/after frame
   pair like these.

## 8. Not measured, said plainly

- One seed (810621), one grid width (2 048), one lowland pick per world, one frame per cell: no per-seed spread.
- The phone, and any Android GPU path: nothing here ran on a device. `use_gpu` was on as on the phone.
- Popping and shimmer across level boundaries (static frames only).
- The metre figures of the cap are `cap x (1 - sea) x peak_m / (1 - sea)`, i.e. the cap fraction of the peak, a worst-case
  bound; the law's real excursion was not sampled.
- The shell's morph as the cause of the jump artefact is inferred (section 4).

## Files

- `frames/`: 15 six-arm sheets, individual crops for A, B and D, `artefact_jump_vs_step_base.jpg`.
- `logs/`: `jq3_run_*.txt` (driver logs; `s_*` are the gradual runs, the rest the jump runs, `ladder`, `phase` and `diag` the
  artefact runs), `jq3_rich_*.txt` (figures per frame), `stepped_tables.md` (the full gradual tables).
- `tools/`: the driver, runners, command lists, `richness.py`, the contact-sheet builder, and the scratch patch.
