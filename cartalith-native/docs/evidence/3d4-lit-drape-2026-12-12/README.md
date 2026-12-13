# 3D-4: the lit drape, evidence (2026-12-12)

What these files show. `STATUS.md` "3D-4: the lit drape" carries the numbers. `3D_VIEWPORT_SCOPE.md` 3D-4 says how
the build read the milestone. `DECISIONS.md` §4a, in its 2026-12-12 paragraph, gives the departure from §3.4.

## The frames

Frames are JPEG at quality 90, converted from the probes' PNGs. Every number below was measured on the PNGs.

- `desktop/`, `tablet/` and `phone/` come from `_view3d_light_probe.gd`, leg C.
  - Forms: desktop 1600 x 900; tablet 1700 x 1000 with `--force-touch --density=1.0`; phone 432 x 936 with
    `--force-touch --density 1.125`.
  - Distances: oblique (pitch 40°, yaw 30°) at x4, x16 and x64 over the highest cell, plus top-down at x16.
  - Each distance has two frames: `*_map` is the map's own sun at 315°, `*_az135` is the LIGHT control turned to 135°.
- `desktop/r_*` is leg R. `rebaked` means the 2D tiles were re-shaded with the sun at 135°; this is the truth.
  `relit` means the drape was baked at 315° and relit to 135°.
- `desktop/*factor*` and `d_peak_*` show the relight factor, grey at f / 2. Water is pure blue. In `borders`, node
  borders are drawn magenta.
- `desktop/m_*` is leg M. `m_baked` is the baked drape. `m_albedo_lit` is the drape with the hillshade layer hidden,
  times the 3D light, at the map's own sun. That is the alternative §3.4 proposed. It differs from the baked drape by
  15.9 mean |ΔL*|.
- `desktop_before/` holds the same map-sun frames on origin/main (`aaa6bcbe`, built from its own tree).
  - x64 and top-down x16 are byte-identical to `desktop/`.
  - x4 differs in 8 pixels and x16 in 58, by at most 4 levels, all on a draped dashed line.

## The logs

`logs/` holds the probes' result lines.

- **Probe runs:**
  - `desk_f`, `tab_f` and `ph_f` are the final runs on the three forms: 47, 48 and 40 checks, none failed.
  - `ph_height` is `_p3dheight_probe.gd` on the phone MAP sheet, with a real swipe on the Light slider.
  - `qt_base` and `qt_new` are `_view3d_quadtree_probe.gd` legs B, F and H, on origin/main and on this change.
  - `desk_base2` is the light probe's `--base` run on origin/main.
  - `d_ok` is the B7 re-check at the coast and at the summit.
  - `cr` is the run that recorded the relight-strength sweep at x4, x16 and x64, from before the shading-heights
    change. The final runs repeat the sweep.
- **Mutant runs:**
  - Killed: `m_nodiv` (the ratio's division), `m_mapsun` (Map sun's handler), `m_water` (water never recognised) and
    `m_water2` (water relit).
  - Survived: `m_edge2`, which removes the one-sided stencil's rescale at tile edges. It moves the factor by up to 20
    grey levels on 11 818 pixels of the summit frame. Both tiles at a seam move alike, so B7's continuity test cannot
    see it.
- **Scripts:**
  - `chain2.sh`, `chain3.sh` and `mut.py` are the run and mutation scripts. A mutation replaces an exact literal in the
    scratch copy only, and restores the file afterwards.
  - `rust_mutant_*.py` are the two Rust mutants, both killed: the water classes zeroed, and `shade` replaced by the
    unstyled tile.
