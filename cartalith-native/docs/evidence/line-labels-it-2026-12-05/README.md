# Line labels and point-label candidates (Ruling IT item 2), 2026-12-05

World: seed 4242, 1024 x 640 cells, 1 200 km, made by the engine call Create makes (`EngineBridge.generate`), then the
landmark pass (`landmark_run`, 506 placed) and the labelling pass (`CartographyWorkspace._regenerate_labels`).
Drive: `cartalith-native/godot-project/tools/line_labels_drive.gd` in the real shell through
`tools/fennara_drive.py --shell desktop|phone` (desktop 1600 x 900; phone 450 x 975, touch, density 1.094), zooming
with real `InputEventMagnifyGesture`s and panning with a real `InputEventPanGesture`.

## Switch off = the tree before the change

Digest of every label row (text, class, hidden flag, drawn box to 0.01 px) plus the river names placed:

| form | zoom | before (`6c58e9ec`, arm BASE) | after, switch off (arm OFF) |
|---|---|---|---|
| desktop | x1 | `be51f808e76e52f9` | `be51f808e76e52f9` |
| desktop | x4 | `521c4f665919def7` | `521c4f665919def7` |
| desktop | x16 | `e380c8135e70e4d6` | `e380c8135e70e4d6` |
| phone | x1 | `6cf6ffadda348109` | `6cf6ffadda348109` |
| phone | x4 | `c9686a85f55c6ca0` | `c9686a85f55c6ca0` |
| phone | x16 | `c2b47832d15b30b1` | `c2b47832d15b30b1` |

Frames of the same runs (`drive_*_run3.log` against `drive_*_base_6c58e9ec.log`): 0 pixels differ inside the map on
the desktop at every zoom; the 563 that differ are the left panel's stage timings and the status bar's, and on the
phone the 42 that differ are the status clock.

## Switch on (`drive_desktop_on_off.log`, `drive_phone_on_off.log`)

Desktop, generated landmark (point) labels: drawn ones covering a pin or icon, off 29 of 30 (x1), 107 of 107 (x4,
x16); on 0 at every zoom, with 25 / 106 / 107 moved to a candidate place and 9 / 1 / 0 hidden (off: 4 / 0 / 0). River
names placed near the view: 0 / 0 / 3 (phone 0 / 0 / 2). Every placed river name turned at most 20.40 degrees between
neighbouring glyphs and landed on no drawn label, pin or icon. Live label pass, median of five forced passes (min..max),
desktop: on 6.8 (6.5..6.9), 6.9 (6.6..10.7), 9.8 (8.8..10.3) ms; off 0.9 (0.8..1.0), 1.7 (1.3..1.8), 1.7 (1.6..1.7) ms;
other lanes were running. An earlier cut that laid every named river at every pass measured a median of 219 ms
(200.5..223.6) at x16; it now lays only rivers that meet the drawn region.

## Mutants

- Drive (b): `if point:` -> `if false and point:` in `_place_with_candidates` (no candidates tried):
  `FAIL ON moved at least one point label to a candidate place -- 0`, KILLED (`mutant_no_candidates_desktop.log`).
- Unit tests in `cartalith-civ/src/labels.rs` (`cargo test -p cartalith-civ --lib -- <test>`), each KILLED:
  `LINE_LABEL_MAX_TURN` 0.436 -> 0.65 (`a_bend_sharper_than_the_turn_limit_is_refused`), `LINE_LABEL_SMOOTH_ADV`
  2.0 -> 0.0 (`a_wiggle_finer_than_a_glyph_is_smoothed_away`), the upright flip forced off
  (`a_run_traced_backwards_reads_upright`), `LINE_LABEL_MIN_SPREAD` 0.8 -> 0.6
  (`glyphs_set_inside_a_bend_may_not_close_below_the_spacing_floor`), straightness sorted ascending
  (`the_straightest_stretch_carries_the_name`).

## Frames

`frames_desktop/` and `frames_phone/`: `<form>_ON_x<z>` / `<form>_OFF_x<z>` about the largest river, and
`<form>_view_ON_x<z>` / `_view_OFF_x<z>` about a river name the pass placed at that zoom. The phone's `view_*_x4`
pan overshot to the map's edge and shows no name; its x16 pair shows one.
