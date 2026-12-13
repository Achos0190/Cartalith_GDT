# The 6T 2026-12-13 defects, fixed off-device (2026-12-13)

Source: the row "Found on the 6T 2026-12-13" in `OUTSTANDING_WORK.md` and `../device-6t-2026-12-13/README.md`.
Drive: `cartalith-native/godot-project/tools/sixt_fix_drive.gd`, one phase per run (`SIX_PHASE` spin, planner, timeline,
label, exit), through the real shell by real clicks, touches and keys. Forms: the phone at 1080 x 2340, density 2.8125
(`drive_vp_host.tscn`, `vprun.sh`, "vp"), the phone at 393 x 852 (`fennara_drive.py --shell phone_393`), desktop and
tablet (`runs.sh`). Before = `849d5f4b` (the build the 6T ran) with its own dll; after = this change rebased on
`4976983d`. Vaults are scratch folders under `C:/cw`; no owner file was read or written. No device was used.

## Results (checks, fails)

| Phase | before, vp | after, vp | after, 393 | after, desktop | after, tablet |
|---|---|---|---|---|---|
| spin | 7, 2 | 7, 0 | 6, 0 | 3, 0 | 3, 0 |
| planner | 16, 7 | 16, 0 | - | 1, 0 | 6, 0 |
| timeline | 10, 3 (stops: no badge) | 21, 0 | - | 14, 0 | 14, 0 |
| label | 8, 2 | 8, 0 | 8, 0 (before: 8, 2) | 3, 0 | 3, 0 |
| exit | 1, 1 (393; no static callback) | 5, 0 | 5, 0 | 5, 0 | 5, 0 |

Logs: `logs/before/`, `logs/after/`. Side-by-sides (before left, after right, half size): `frames/sbs_*.png`, opened and
looked at; nothing got worse, and the after frames show the bar, popup, prompt and sheets in the phone's unit.

## Mutants (each a literal in `mutant.py`, applied once to the scratch copy, restored in `finally`)

All 18 shell mutants were killed (`logs/mut/`): exit_lambda, exit_browse (exit, desktop); spin_walk (spin); xh_close,
xh_unit, mx_refit, cp_foot, popup_unit, tl_insets (planner); pr_scale, pr_to, when_w, ro_hdr, sheet_wrap, prompt_max,
tap_floor (timeline); chip_lm, hdr_grab (label). The two Rust mutants of `LinkStore::add_vault` (`rmut.py`: `push` for a
new vault, `insert(i, e)` for a re-connect) turn `links::tests::the_vault_connected_last_is_first` red.

`xh_close` first survived: the drive never raised the CIVIL sheet before pressing the crosshair, and the WIP fix
(`_close_all_phone_overlays()`) closed the dock sheets, which arming Inspect already closed. The 6T's `f06_crosshair`
shows the *domain* sheet at a raised detent. The fix is now `journey_crosshair.gd::begin` lowering that sheet to its peek
strip, and the drive raises it to half first; before fails that check, after passes it, and the mutant is killed.

## Planner open time (phone, 1080 x 2340, desktop PC)

`view.open` 426 ms median (422..761, 7 runs); `select_domain_mode` 12..26 ms; first frame after 127..238 ms. Desktop
90 ms, tablet 119 ms (one run each). The same steps called again on the open planner sum to about 31 ms
(`_rebuild_party_form` 21 ms), so the phone's extra cost is in the first open, not in those steps. The cause is not
attributed and the 6T's 6 s is not reproduced on the PC; the device time stays owed.

## Probes and drives re-run on the after tree (`probes.sh`, `logs/probes_after/`)

Green: `_cardbtn_probe` 41/41; `raised_landmarks_drive` desktop and phone; `longship_party_drive` desktop and phone;
`timeline_rfix_drive` desktop 40/0, tablet 39/0, phone_393 35/0; `ladder_drive` desktop, tablet, phone; the Pad lane's
`pad_lag_drive` tablet, desktop, phone. Unchanged from before and from origin/main's shell: `_storymenus_probe` (the
Records and File ▸ Export row lists), `_backnav_probe` (3 phone, 1 desktop), `_ctxphone_probe` 84/87 (SEL and PC need
`reference_pack.zip` beside the scratch copy). One `_ctxphone_probe` run read 81/87: its empty-ground point is an
unseeded `randf()` and landed on a sea lane (legs D, E); on re-run it read 84/87. That run also showed a **sea lane's
half card 1 323 px wide on a 1 080 px screen** (leg R), which is not this change's and is filed in `OUTSTANDING_WORK.md`.

## Owed on the devices

The exit crash (no tombstone on Discard and exit, 6T); the Pad's "1. World Manifest" vault header (likely the same
cause as defect 6); the planner's open time on the 6T.
