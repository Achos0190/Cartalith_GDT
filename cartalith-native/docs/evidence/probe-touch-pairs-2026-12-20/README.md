# Probes under Godot 4.8: finger pairs (2026-12-20)

What this is: before and after check counts for every `_*_probe.gd` the finger-pair sweep ran, edited or not (`OUTSTANDING_WORK.md`,
"Probes under Godot 4.8"; `STATUS.md`, "Probes under Godot 4.8: finger pairs"). A finger on Godot 4.8 is the mouse twin
stamped `device = InputEvent.DEVICE_ID_EMULATION`, pushed FIRST, then the `InputEventScreenTouch` (`MISTAKES.md`, "Send a
finger from a probe through `push_input`"). A stamped twin pushed alone does not reach a plain `Button`'s `button_down`.

## Method

- DLL from this tree (`cargo build -p cartalith-godot`); Godot 4.8 console on the PC; windowed, scratch `APPDATA` per run,
  `C:/cw/.win_lock` held only while Godot ran. "Before" runs use a byte copy of the project taken before the edits (same DLL).
- Phone form: `--vp 1080x2340 --density 2.8125 --force-touch` (the probe's own header form where it differs: `_ms2`..`_ms6`
  density 2.625, `_ms7` tablet 3392x2400 with `--expect-left docked --expect-right docked --expect-bar whole`,
  `_ve0`/`_ve2`/`_pc5note` `--touch` because they do not read `--force-touch`, `_cmp`/`_ve4`/`_ve6`/`_ve10`/`_lmfilter`/`_poiclick`
  without `--density` because they abort on it). Desktop form: `--vp 1600x1000` (header form where it differs).
- Counts are `checks / failed` from each probe's own last summary line. The desktop "before" column is filled only where the
  desktop run was red (the desktop branch of every edit is untouched, so the counts must match, and they do).
- Not run: `_icontouchresize_probe.gd` (edited and parse-checked; it needs a reference asset pack zip), `_ph15_probe.gd`
  (unchanged: native touch alone on purpose), the 18 `tools/*_drive.gd`.

## Mutants (the old helper turning a check red)

- `_finger_helper.gd::push_twin` with its touch half removed (the old `_mouse`: the stamped twin alone), run on the phone form:
  `_ve4_probe.gd` 4 checks, 1 red ("the note opens in Write"; real helper 79 / 0), `_ve5_probe.gd` 3 checks, 1 red ("the note
  opens in Write with a side panel built"; real helper 90 / 0).
- The old order (touch first), which is the "before" column of `_edfc_probe.gd`: 154 checks, 5 red; after, 185 / 0.
- The old `_mouse` of `_ve8_probe.gd`, the "before" column: 52 checks, 3 red ("it wrote the bold markers", "pressing Open on
  [[Alpha]] opened Alpha", "holding H opens a card"); after, 87 / 0.

## Counts

| probe | phone before (checks / failed) | phone after | desktop before | desktop after |
|---|---|---|---|---|
| `_announdo_probe.gd` | 147 / 34 | 179 / 4 | - | 162 / 0 |
| `_cl11_probe.gd` | 85 / 0 | 85 / 0 | - | 116 / 0 |
| `_cl1nudge_probe.gd` | 44 / 2 | 44 / 2 | - | 70 / 0 |
| `_cl23_probe.gd` | 25 / 0 | 25 / 0 | - | 37 / 0 |
| `_cmp_probe.gd` | 4 / 1 | 32 / 1 | - | 28 / 1 |
| `_coachtip_probe.gd` | 2 / 2 | PASS (its own verdict) | - | - |
| `_cq6reorder_probe.gd` | 23 / 0 | 23 / 0 | - | 11 / 0 |
| `_ctthru_probe.gd` | 26 / 1 | 26 / 1 | - | - |
| `_edfc_probe.gd` | 154 / 5 | 185 / 0 | - | 153 / 0 |
| `_eh1_probe.gd` | 78 / 0 | 78 / 0 | - | - |
| `_fanring_probe.gd` | 86 / 0 | 86 / 0 | - | 86 / 0 |
| `_fgui2_probe.gd` | 20 / 3 | 20 / 3 | 29 / 11 | 29 / 11 |
| `_fgui2_walk_probe.gd` | 1 / 0 | 1 / 0 | 1 / 1 | 1 / 1 |
| `_fl1_probe.gd` | 15 / 0 | 15 / 0 | - | - |
| `_flingscroll_probe.gd` | 91 / 0 | 91 / 0 | - | 9 / 0 |
| `_gestclass_probe.gd` | 26 / 2 (its `RESULT fail=2`) | 26 / 0 (`fail=0`) | - | - |
| `_htriver_probe.gd` | PASS | PASS | - | PASS |
| `_imriver_probe.gd` | PASS | PASS | - | PASS |
| `_jdate_probe.gd` | 23 / 0 | 23 / 0 | - | - |
| `_jpwayriver_probe.gd` | PASS | PASS | - | PASS |
| `_llmtouchpaint_probe.gd` | 26 / 0 | 26 / 0 | - | - |
| `_lmfilter_probe.gd` | 16 / 1 | 16 / 1 | - | 15 / 0 |
| `_lmkind_probe.gd` | 23 / 8 | 27 / 0 | - | - |
| `_ms11_probe.gd` | 103 / 0 | 103 / 0 | - | - |
| `_ms2_probe.gd` | 52 / 0 | 52 / 0 | - | - |
| `_ms3_probe.gd` | 33 / 1 | 33 / 1 | - | - |
| `_ms3b_probe.gd` | 28 / 0 | 28 / 0 | - | - |
| `_ms4_probe.gd` | 2 / 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| `_ms5_probe.gd` | 93 / 26 | 93 / 26 | - | - |
| `_ms5b_probe.gd` | 120 / 0 | 120 / 0 | - | - |
| `_ms5c_probe.gd` | 15 / 4 | 15 / 4 | - | - |
| `_ms6_probe.gd` | 49 / 0 | 49 / 0 | - | - |
| `_ms7_probe.gd` | 30 / 0 | 30 / 0 | - | - |
| `_ms9_probe.gd` | 2485 / 61 | 2483 / 61 | 2340 / 32 | 2338 / 32 |
| `_notefolder_probe.gd` | 39 / 0 | 39 / 0 | - | 54 / 0 |
| `_p13fix_probe.gd` | 101 / 0 | 101 / 0 | - | - |
| `_p3dheight_probe.gd` | 25 / 0 | 25 / 0 | - | - |
| `_pc5note_probe.gd` | 10 / 0 | 116 / 2 | 116 / 2 | 116 / 2 |
| `_phonebake_probe.gd` | 29 / 0 | 29 / 0 | - | - |
| `_phoneclose_probe.gd` | 114 / 2 | 114 / 2 | - | - |
| `_phonescale_probe.gd` | PASS | PASS | - | - |
| `_phoneui_probe.gd` | 25 / 1 | 25 / 1 | - | - |
| `_pinpalette_touch_probe.gd` | 30 / 8 | 40 / 0 | - | - |
| `_poiclick_probe.gd` | 13 / 5 | 13 / 5 | - | 12 / 0 |
| `_prefheight_probe.gd` | 12 / 0 | 12 / 0 | - | - |
| `_quickbar_tablet_probe.gd` | 70 / 0 | 70 / 0 | - | - |
| `_rangeswipe_probe.gd` | RESULT fail=0 | RESULT fail=0 (unchanged file) | - | - |
| `_scrollfix_probe.gd` | 5 / 0 | 5 / 0 | - | - |
| `_sh_probe.gd` | 111 / 0 | 111 / 0 | - | - |
| `_shelldef_probe.gd` | 28 / 0 | 28 / 0 | - | 28 / 0 |
| `_touchscroll_probe.gd` | 42 / 1 | 42 / 1 | - | - |
| `_ve0_probe.gd` | 5 / 0 | 52 / 0 | - | 52 / 0 |
| `_ve0_measure_probe.gd` | 4 / 0 | 4 / 0 | - | - |
| `_ve10_probe.gd` | 49 / 15 | 52 / 0 | - | 61 / 0 |
| `_ve2_probe.gd` | 25 / 1 | 93 / 0 | - | 93 / 0 |
| `_ve3_probe.gd` | 145 / 0 | 145 / 0 | - | 204 / 0 |
| `_ve4_probe.gd` | 4 / 1 | 79 / 0 | - | 80 / 0 |
| `_ve5_probe.gd` | 3 / 1 | 90 / 0 | - | 83 / 0 |
| `_ve6_probe.gd` | 20 / 0 | 70 / 0 | - | 69 / 0 |
| `_ve7_probe.gd` | 44 / 37 | 44 / 0 | - | 44 / 0 |
| `_ve8_probe.gd` | 52 / 3 | 87 / 0 | - | 34 / 0 |
| `_ve9b_probe.gd` | 78 / 3 | 78 / 2 | 86 / 1 | 86 / 1 |
| `_vfolder_probe.gd` | 48 / 0 | 48 / 0 | - | 48 / 0 |
| `_view3d_light_probe.gd` | 72 / 0 | 72 / 0 | - | - |
| `_view3d_quadtree_probe.gd` | 51 / 1 | 51 / 1 | - | - |
| `_view3d_terrain_probe.gd` | 52 / 0 | 52 / 0 | - | - |

## Reds that the longer runs now show, and reds that did not move

Probe or app is not decided for any of them; they are listed in `OUTSTANDING_WORK.md`.

- Newly reachable: `_announdo` phone 4 red of 179 (Label tool prompt, label created, one undo step, row text), `_ve9b` phone 2
  (its first is red on the desktop too), `_cmp` 1 (also desktop), `_pc5note` 2 (also desktop).
- Unchanged by the sweep: `_cl1nudge` 2, `_fgui2` 3 (desktop 11), `_fgui2_walk` (desktop 1), `_ctthru` 1, `_ms3` 1, `_ms4` (its desktop leg wants the `--dump`/`--expect` pair),
  `_ms5` 26, `_ms5c` 4, `_ms9` 61 (desktop 32), `_phoneclose` 2, `_phoneui` 1, `_poiclick` 5, `_touchscroll` 1, `_lmfilter` 1,
  `_view3d_quadtree` 1.
