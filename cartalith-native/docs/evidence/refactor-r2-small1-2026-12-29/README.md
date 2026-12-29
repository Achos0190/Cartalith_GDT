# R2 small left-overs (2026-12-29, branch `r2-small1`, on `9cee3fd61`)

No plan step. GDScript, one probe and Rust doc comments. No behaviour change.

## What changed

- **Removed:** `busy_overlay.gd::_tier` and `::_engine_kind`, `pen_link.gd::_name` (each written, never read; the
  signal handler's name parameter is now `_nm`, because the signal carries three), and `DccWidgets.stage_category`
  (no caller; its comment had kept it in case the World panel wanted a row with a changing marker). Each name was
  searched in the whole Godot project, also as a string (`call`, `get`, `set`, `has_method`, scenes). Two comments that
  named `stage_category` are mended (`dcc_shell.gd`, `_phonescroll_probe.gd`). `LoadingMessages.stage_category` stays.
- **Kept:** `markdown_editor.gd::note_link`. Only `_mdedit_probe.gd` calls it, and that probe tests much more.
- **`_exportoptions_probe.gd`:** two checks expected the file without the plate frame. The expectation is now the
  map plus the margin that `render.rs::plate_margin_px` gives, hand-worked: `border_width_frac` 0.014 x 2048 cells is
  28.672 cells; at 2048 px a pixel is 1 cell, margin 29 px; at 16384 px a pixel is 2047/16383 cells, margin 229 px.
- **Doc sentences** (H1's two): `cartalith-civ/src/water.rs::water_bodies_floored` and
  `cartalith-engine/tests/engine_it/ef3_tile_erosion.rs::network`.
- **Not edited** (`pipeline.rs` was another lane's): the first lines of `CivData::belief_key`'s doc. In place of
  "The roster's religion column, the thing [`Self::belief_seed_key`] remembers." and "Every input ... reads, in one
  value." it should read: "Every input [`crate::belief::belief_seed`] reads, in one value: the key
  [`Self::belief_seed_key`] remembers."

## Proof

One debug library, built from `9cee3fd61` (sha256 `299d08ff7223`), a project copy, windowed runs under a scratch
APPDATA and the window lock. The four cells `tools/run_probe.py` does not list were added by a wrapper outside the
tree; the shared runner is unchanged.

| Probe | Forms | Before | After |
|---|---|---|---|
| `_exportoptions_probe` | headless | 2 red (the two size checks) | 0 red |
| `_exportoptions_probe`, margins set to 28 and 230 px (mutant) | headless | | both size checks red |
| `_penlink_probe` | desktop, tablet, phone | pass | pass, the same check lines |
| `_mdedit_probe` | headless | pass | pass |
| `_busysync_probe` | desktop, tablet, phone | **red** | red, the same check lines and byte-identical saved pictures |

Parse check: the six changed scripts and `shell/app.gd`, no error (control: a script that calls
`DccWidgets.stage_category` is a parse error). GT-has: passed (8 unmatched, the expected 8).

**Not run:** any Rust test, GT-names (it builds every test program), GT-frame.

**Found, not fixed:** `_busysync_probe` is red on the unchanged tree, 9 of 93 checks. It calls
`world_workspace.gd::_on_bake_all` where `_bake_button` is null (script error at that line); why, and whether the
other red checks follow from it, was not looked into.
