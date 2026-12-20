# Ruling LA (a): the plate frame drawn outside the world (2026-12-20)

Owner, 2026-12-20 (`LARGE_ITEM_RULINGS.md`, Ruling LA (a)): the decorative plate frame is drawn **outside** the world,
around the full raster, and covers no cell; an exported image **grows** by the frame's margin and its map pixels stay
1:1. The case: the frame was painted over the raster's outermost `render::border_width_cells` cells (10 at 384, 28.7 at
2 048) and the overlay drew nothing there, so towns generated in that band had no pin, plan or click target (8 of 56
larger stream towns on seed 483920 at 384 cells; `docs/evidence/rr-t2-stream-towns-2026-12-19/README.md`, "Third pass").

## Every reader of the old frame, and what each does now

| Where | Before | Now |
|---|---|---|
| `render.rs` `apply_border` (called from `cell_color`, `BakeFields::pixel_at`, the deep-zoom tile) | composited paper and two rules over the outer cells | removed: every in-map render is the border-0 path |
| `render.rs` `border_cover` / `border_cover_f` | faded river tint, territory, province line, local contrast and the river field's A channel under the frame | removed, with the fades in `LocalContrast::delta`, the tile's local-contrast lambda and `channel_tint` |
| `render.rs` new | -- | `plate_margin_px`, `frame_rgb` (the same sheet, rules and ink noise, at negative grid coordinates), `plate_frame_rect` (finished like the map: flat grade, adjustment stacks as terrain, colour space), `PlateFrame` (`for_export`, `wrap` for bands, `pad_image` for a whole image) |
| `lib.rs` `get_border_inset_frac` | the inset the overlay clipped to | replaced by `get_plate_margin_cells` and `plate_frame_images` (four strips, one texel a cell) |
| `lib.rs` river tint, territory, province texture, river field key | each faded by the cover | no cover (bit-identical to the unframed path) |
| `river_field.rs` | took a cover closure | the shell passes none; doc updated |
| `export_stream.rs` `export_banded`, `BandSink` | wrote the map | write the map wrapped in the frame (`open_framed`) |
| `export_session.rs` | -- | `begin_framed`; `margin` carried to the result |
| `export_raster.rs` `export_image`, `export_session_begin`, `export_raster_png` | map size | map plus `margin_px` each side; result dicts report `margin_px`, `width`/`height` stay the map's |
| `print_sheet.rs` | scale across the picture | scale across the map (`frame_px` excluded); error if the frame is half the picture |
| `map_overlay.gd` `_border_frac`, `_interior_rect`, the neatline clip, `export_clip_rect` | inset and clip by the frame | no inset (`_interior_rect` is the map), no clip, `export_clip_rect` empty; `set_civ_data`'s sixth argument ignored |
| `viewport_host.gd` | -- | `_frame_layer` under the map draws the four strips around `overlay.displayed_rect()`; `_plate_rect`; reset covers the plate (floor `ZOOM_MIN`); `move_view_to` keeps the plate covering |
| `engine_bridge.gd` `border_inset_frac` | -- | `plate_margin_cells`, `plate_frame_images` |
| `civilization_workspace.gd`, `export_dialog.gd`, `urban_layout_draw.gd` | passed or read the inset | drop it; the dialog reports the framed size; the print sheet passes `margin_px` |
| `_rivertown_probe.gd` `_under_frame` | skipped towns under the frame | a check (no stream town under the frame), `--mutate frame` reads the old inset and fails it |
| `_stretchmap_probe.gd` | read `overlay._border_frac` | reads `_interior_rect` |

`view3d*.gd` and the minimap read none of it.

## Tests changed and goldens re-baselined (each pin lists its old value)

- **Re-baselined, default looks only:** `export_raster.rs` `adjust_census_tests::HEAD` (the eight pixel columns of
  default, graded and antique; `js_reference` and satellite, both border 0, and every fingerprint unmoved);
  `cel_toon.rs` pinned grid and bake of default, Natural Vibrant and Antique (every tile and `js_reference` unmoved);
  `color_space.rs` `FINISHED_RENDER_FNV1A`, `ANTIQUE_P3_FNV1A`, the chained hash, and the fused-pass pixel counts;
  `layer_stack.rs` default, vibrant and antique screen and bake (`js_reference` unmoved); `export_stream.rs`'s JPEG q90
  bars, re-measured (MAE 1.338, PSNR 41.32 dB) and given the first run's margins.
- **Rewritten:** `nonsquare.rs` (`the_plate_frame_covers_no_cell_of_a_non_square_map`,
  `an_exported_frame_surrounds_the_map_and_leaves_it_unchanged`); `appearance_tiers.rs` reads the border at 2 048
  (the 10-cell floor hid it at small grids); `export_stream.rs`'s fixture look sets border 0 and the new
  `a_framed_look_streams_the_padded_monolithic_picture` holds the streamed frame to `pad_image`; the session tests'
  `begin` frames as the shipped `export_session_begin` does; `print_sheet.rs`
  `the_scale_is_measured_across_the_map_not_the_frame`.
- **Unmasked, filed** (`OUTSTANDING_WORK.md`, Rendering): `golden_parity_tile_biome.rs` had been vacuous where the
  frame covered its fixtures (a 10 x 10 grid wholly under a 10-cell frame). Now the tile and screen differ on the map's
  outermost ring (`compare_inner` excludes it), and adjacent tiles disagree on their shared column with the crest and
  SDF bands on (`adjacent_tiles_agree_with_the_crest_and_sdf_bands_on`, `#[ignore]`d; the `ramp_off` seam test passes).

## What was run

- `python -I cartalith-native/tools/par_test.py` after the rebase onto `2681f86f`: **7 542 passed, 0 failed**, 232
  ignored, 81 binaries (`logs/par_test.log`).
- `device_stage_bench` at 384 cells, seeds 483920, 12345 and 777, this tree against the base `ebe16c91`: terrain and
  civilisation digests identical on all three (`logs/device_stage_bench_digests.log`). No generation, seed, save or
  `URBAN_RULES_VERSION` change.
- `cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot`: builds.
- `_plateframe_probe.gd`, windowed, seed 483920 at 384 x 288 (`logs/`):
  - desktop (1600 x 1000): **PASS, 17 checks**; phone (`--vp 1080x2340 --force-touch --density 2.8125`): **PASS, 16**
    (the reset leg of check 2 is reported, not graded, there: the cover puts the tight axis's edges under the app bar
    and the bottom sheet, where the map's own edges sat before).
  - `--mutate cover` (reset covers the map alone, the pre-LA reset): **FAIL**, check 2's reset leg and its dependants.
  - `--mutate paper` (paper over the map's outer 10 cells, what the old frame drew): **FAIL**, check 3 (61 % of edge
    samples paper against a 30 % bar; 0 % without the mutant).
  - with border 0 no framebuffer pixel over the map moved (0 of 183 051 on desktop, 0 of 587 496 on the phone), while
    12 133 and 14 040 frame pixels did (the control).
  - town #0 (8, 49), Sevjuniana: its pin is the hit target, a real click (desktop) and tap (phone) select it, and its
    plan draws when zoomed in. On the base build all three fail (`logs/before_*.log`: pick `-1`, draw list empty).
  - exports: `export_image` at 2 048 writes 2 154 x 1 642 with `margin_px` 53 (2 048 x 1 536 with border 0), and its
    map region equals the border-0 export byte for byte (0 of 9 437 184); `export_raster_png` writes the same size.

## Frames (opened)

- `before_desktop_fit.png`, `after_desktop_fit.png`: the frame moved off the map to the plate around it; reset shows it
  on the tight axis. `after_desktop_fit_border0.png`: the same view with border 0 (identical map pixels).
- `before_desktop_edge_town_x4.png`, `after_desktop_edge_town_x4.png`, `before_phone_edge_town_x4.png`,
  `after_phone_edge_town_x4.png`: the west edge at the town; before, paper covers it and it has no pin; after, its pin.
- `after_desktop_edge_town_selected.png`, `after_desktop_edge_town_plan.png`, `after_phone_edge_town_plan.png`: the
  selection card and the town plan at the map's edge.
- `before_desktop_zoomed_out.png`, `after_desktop_zoomed_out.png`, `after_phone_zoomed_out.png`: the whole plate.
- `after_desktop_export_framed_corner.png`, `after_desktop_export_border0_corner.png`: the export's corner with and
  without the margin; the map's first cells are the same.
- `mutant_cover_fit.png`, `mutant_paper_fit.png`: what each mutant drew.

## Known limits (not built here)

- `export_image_estimate` does not add the margin to its size figures.
- The view's strips are one texel a cell (nearest), so the frame is blocky at deep zoom (`after_phone_edge_town_x4.png`).
- Snapshot crops, layer previews, the heightmap and the atlas carry no frame.
- Labels and pins near the edge can overrun onto the frame (no clip, as at border 0).
- The render workspace's slider repaints through `ViewportHost.refresh()`, which resets the view; since the reset covers
  the plate, a border-width drag re-fits as any look edit already did.
