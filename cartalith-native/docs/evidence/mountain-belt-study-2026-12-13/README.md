# Mountain belt study, evidence (2026-12-13)

The evidence behind `MOUNTAIN_BELT_REALISM_STUDY.md` at the repository root (Ruling KB item 2). Real relief and the
port's own heightmaps are measured by one piece of code in km and metres, and drawn by one renderer. The study holds
the method (section 4), the tables, the diagnosis and the proposal; this file says what each file is and how it was
made. Nothing here is read by a test, and no generation default changed.

## Files

| File | What it is |
|---|---|
| `sheet_800km_real_vs_port.jpg` | 800 x 512 km, north up, one renderer: Zagros, then seed 12345 with MRB-1 (shipped) and MRB-2; the Himalaya, then seed 71077345 with MRB-1 and MRB-2 |
| `sheet_800km_more_belts.jpg` | the Bolivian Andes, Appalachian Valley and Ridge, Alps and Jura, Canadian Rockies; ablation A1 (MRB-2's profile on a real arc, no plate network) and the proposal's Zagros-type prototype (a study artefact, not the engine) |
| `sheet_200km_real_vs_port.jpg` | x4 crops (200 x 128 km) inside the same belts |
| `sheet_50km_real_vs_port.jpg` | x16 (50 km): real relief at z11 against the app's own x16 frames (the shipped tile path, Quality, Satellite) |
| `sheet_planet_real_vs_port.jpg` | Earth (z3) against the 40 075 km worlds (seeds 12345 and 71077345, MRB-1 and MRB-2), with masks of land above 1 km and 2 km; the largest bodies are coloured |
| `sheet_profiles_real_vs_port.png` | belt cross-sections (5 km-smoothed height, +-200 km from the belt line, foreland left) at one km and height scale |
| `real_metrics.json` | the six real windows measured (`tools/run_real.py`) |
| `port_metrics_region800_s12345.json`, `port_metrics_region800_s71077345.json` | the port's 800 km region worlds, arms `b1`, `b2`, `b2+nr`, `b2+nr+ns`, `b1+nr` (`tools/run_port.py`) |
| `synth_metrics.json` | ablation A1/A2 and the two prototypes (`tools/run_synth.py`) |
| `oro_metrics.json` | ablation B, the engine's smoothed orogeny field alone (`tools/oro_only.py`) |
| `planet_metrics.json`, `planet_metrics.txt` | hypsometry, bodies above 1 and 2 km, collision margins' length and turning, for Earth, the world arms and the region arms (`tools/planet.py`) |
| `x16_real.txt` | crest spacing of the 1.5 km residual on the two 50 km real crops (`tools/x16_real.py`) |
| `mrb_fields_harness.txt` | the Rust harness's printed lines for the field dumps (compiler warnings trimmed) |
| `tools/` | every script; each opens with what it does and its usage |

Key to the arms: `b1` is the v2.35 tracer, shipped and on. `b2` adds `tect.thrust_sheet_belt`, the v2.36 sheets
(built, off; deleted afterwards by owner Ruling KC D3, so the harness no longer has a `b2` arm). `+nr` turns `tect.orogen_relief` off (Ruling CU). `+ns` sets `stream.iters` to 0.

## Data and credit

The real relief comes from **Terrain Tiles** (terrarium PNG, elevation = R x 256 + G + B / 256 - 32768). It was
accessed on 2026-12-13 from https://registry.opendata.aws/terrain-tiles. The tiles total 37 MB at zooms 3, 8 and 11.
They are not committed. Every image here derived from them carries the credit below, taken from
https://github.com/tilezen/joerd/blob/master/docs/attribution.md:

> SRTM, GMTED2010 and 3DEP terrain data courtesy of the U.S. Geological Survey (public domain). ETOPO1 terrain data
> courtesy of the U.S. National Oceanic and Atmospheric Administration (public domain). Europe terrain data produced
> using Copernicus data and information funded by the European Union - EU-DEM layers. Austria terrain data (c)
> offene Daten Oesterreichs - Digitales Gelaendemodell (DGM) Oesterreich (CC BY 3.0 AT). Canada terrain data contains
> information licensed under the Open Government Licence - Canada.

The literature behind the quoted numbers is in the study's section 1.2.

## Reproduce

Run Python with `-I`. Keep the downloaded tiles in their own folder, apart from the scripts. `MBS_DL` names the tile
folder and `MBS_FIELDS` the Rust dumps; `dem.py` falls back to a scratch path when either is unset.

1. **The port's fields and frames.** Run in `cartalith-native` on a build of this commit:
   `MRB_FIELDS=<fields> MRB_OUT=<frames> MRB_ARMS="b1;b2;b2+nr;b2+nr+ns;b1+nr" MRB_SEEDS=12345,71077345
   MRB_FRAME_SEEDS=12345,71077345 cargo test --release -p cartalith-godot --test mrb_belts -- --ignored --nocapture`.
   It writes `<world>_s<seed>_<arm>.{height,oro,flow}.f32`, `.river.u8` and a `.json` sidecar per world and arm,
   and the frames `<world>_s<seed>_<arm>_{x1,x4,x16}.png`.
2. **The tiles.** `python -I tools/fetch.py <dl> <zoom> <lat_min> <lat_max> <lon_min> <lon_max>`:
   - zoom 8, for each window in `tools/belts.py` `REAL`: a box covering 800 x 512 km about its centre;
   - zoom 3, the whole world, for the planet;
   - zoom 11, two boxes: `28.55 28.95 53.05 53.55` (Zagros) and `28.13 28.53 84.65 85.16` (Himalaya).
3. **Measure.** In order:
   - `tools/make_windows.py <out>`;
   - `tools/render_port.py <out> <stems>`;
   - `tools/run_real.py <out>`;
   - `tools/run_port.py <out> "region800_s12345_*"`, then the same for `"region800_s71077345_*"`;
   - `tools/ablate_profile.py <out>`, `tools/prototype.py <out>`, `tools/run_synth.py <out>`;
   - `tools/oro_only.py <out>`, `tools/planet.py <out>`, `tools/x16_real.py`.
4. **Draw.** `tools/sheets.py <out> <sheets> <frames>`, then `tools/profiles.py <out> <sheets>`.

The ablation and prototype noise is numpy value noise, seeded. It stands in for the engine's `fbm` in role, not bit
for bit. The real belt lines in `tools/belts.py` were placed by hand on each window's hillshade. They affect only the
belt-scale profiles and the river crossings.
