# Jump-entry pyramid level: cause, routes, fix (2026-12-08)

Evidence for `ViewportHost.LOD_JUMP_ENTRY_RATIO` (`shell/viewport_host.gd`, `_update_lod`). This file claims no status:
`cartalith-native/docs/STATUS.md` holds it.

## Cause, read at the code

- `_update_lod` wants the parent level `z - 1` only while `_lod_parents_due`, which was raised only on a level change
  with a level already live. `_clear_lod_tiles` (reached from `_set_lod_active(false)` and `invalidate_lod_tiles()`)
  resets it, so the next call is an "entry" whatever the zoom.
- An entry tile with no parent is drawn by `lod_tile.gdshader` with `under_parent = false`:
  `COLOR = mix(base.rgb, tile.rgb, morph)` against the base map (`base_tex`), and `morph` is
  `lod_bridge::morph_for_zoom` = `smoothstep(continuous_level - z + 0.5)`, 0 at the level's own entry and 1 at its exit.
  So a deep view entered in one call shows the base map at `1 - morph`: all of it at a power-of-two entry, about half at
  x39.2. That is the earlier agent's inference, now confirmed at the shader and by the probe's state lines (`pz -1`,
  `under_parent false`) next to the washed frames.

## Routes (desktop 1600x900, seed 810621, 40 075 km, 2 048 wide, windowed, `tools/jump_entry_drive.gd`)

`_zoom` is written only by `_zoom_at` and `_reset_view_2d`, so every route goes through `zoom_step`/`_zoom_at`,
`move_view_to` or `reset_view`. Texture is the planet-look `richness.py` (`logs/richness.txt`).

| Route | How driven | Before (ratio 1e9 = old code) | After |
|---|---|---|---|
| Wheel to x39 then pan | real wheel events | parents live, tex 10.17 | same |
| Ctrl+= x13 | real key events | parents live, tex 11.00 | same |
| Assistant `zoom_to` (`llm_view.gd`) | its own call, one `zoom_step` | **wash**: pz -1, tex 5.41, colours 1.45 | pz 7, tex 9.60, colours 2.97 |
| Any appearance / layer / sculpt control at deep zoom (`invalidate_lod_tiles()`) | the call those controls make | **wash**: pz -1, tex 8.20 | pz 7, tex 10.17 (= wheel) |
| Pan after that (search, go-to, Locate, vault, roster: `move_view_to`) | its own call | **wash persists** (pz -1); peak frame barely differs | pz 7 |
| Fit (Ctrl+0, navpad) | `reset_view()` | layer off, no wash possible | same |

Not separate routes: the Label manager's Locate steps the zoom by `ZOOM_BUTTON_STEP` (1.35) and pans; pinch is per-event
magnify factors; double-tap is a 1.7 tween over frames; bookmarks are of subjects and pan; there is no minimap and no
saved view (an open fits through `reset_view()`). None reaches a whole level past the threshold in one call.

Frames: `frames/before_after_{assistant,invalidate,pan}.jpg` (left old, right fixed; map area, half size).

## Checks and mutants

- `logs/route_probe_fix.txt`: every route ok, and the wheel's entry call keeps the fade (parents not due at notch 2, z 3).
- `logs/route_probe_before_mutant_ratio_1e9.txt`: assistant, invalidate and pan FAIL (the old behaviour).
- `logs/route_probe_mutant_ratio_0.txt`: the wheel-entry check FAILs (parents due at a gradual entry: the LOD-D3 pop).

## Zoom cost (`_zoomcost_probe`, 24 notches, same machine state; three cargo/rustc processes of other lanes running in both)

| | frames over 16.7 ms | notch worst-frame median | pan at x16 median |
|---|---|---|---|
| before (ratio 1e9) | 61 | 54.0 ms | 2.61 ms |
| after | 62 | 54.8 ms | 2.60 ms |

Within run noise. The pan leg enters x16 in one `zoom_step`, so it now also loads the parent level (a quarter of a view).
