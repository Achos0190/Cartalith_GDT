# Phone Sculpt strip at half, and the town title fitted to the phone (Ruling JY items 2 and 3), 2026-12-12

`STATUS.md` "Phone Sculpt strip at the sheet's half, and the town title fitted to the phone". Built on origin/main `05a6ae42`
(worktree `C:/cw/wt_ph`, DLL from the same tree, `CARGO_TARGET_DIR=C:/cw/t_ph`; no Rust changed). Every run:
`tools/ph_run.sh` -> `fennara_drive.py --shell FORM ... --fresh`, windowed, real input, scratch APPDATA / LOCALAPPDATA /
`CARTALITH_CONFIG_PATH` under `C:/cw/ph_root` (before-runs: an untouched `git archive` of origin/main in `C:/cw/ph_base`,
root `C:/cw/ph_root_base`). `tools/ph_mut.py NAME`: one named literal mutant applied to the scratch copy only, restored in a `finally`.

## Item 2: the tool strip at the sheet's half (`tools/navpad_anchor_drive.gd`)

| | map band at half (app bar to strip) | strip | navpad row above the strip |
|---|---|---|---|
| 393 x 852 before | 157 px (84..241) | 148 px, three rows | 18 px |
| 393 x 852 after | **253 px** (84..337) | 52 px, the chip row | 18 px |
| 450 x 975 before | 199 px (92..291) | 160 px | 19 px |
| 450 x 975 after | **303 px** (92..395) | 56 px | 19 px |

- Logs: `logs/base393.txt`, `after393.txt`, `base450.txt`, `after450.txt` (the drive: 17 checks before, 23 after, 0 failures each).
  New S1 (half: the chip row's hint is there, no Commit, Discard or brush chips), S2 (band >= 230 px), S3 (peek: Brush size,
  Commit and Discard are back), S4 (a real tap on the plus at peek: 32 -> 42 px), S5 / S5b (half hides, peek shows again).
- Frames: `frames/strip_393_half_before.png` / `_after.png`, `strip_450_half_*`, `strip_*_peek_after.png`.
- Mutants (393, all red): `m_strip_never_half` (half read as full: S1, S2, S5), `m_strip_hides_peek` (half read as peek: S1-S5b),
  `m_strip_empty_list` (`SHEET_HOLDS_OPTIONS` emptied: S1, S2, S5).
- Other drawing tools: only Sculpt is listed; Paint, the CIVIL tools and the CARTO tools keep their option row at every detent
  (their sheet pages were not measured to draw the same options at half). Tablet, desktop and landscape have no half-body strip.

## Item 3: the town title (`tools/town_title_drive.gd`)

- Before (`logs/basett393.txt`, `base_tt_phone.txt`): phone 393 edit leg 22 checks, 7 FAIL (T0b, T1, T2, T2c, T2d, T3a, T4a), the
  title 512 x 50 px from x = -231; phone 450 the same 7, 599 x 58 px from x = -266.
- After: `fin4_tt_393.txt` edit 29 / 0 and `fin4_ttr_393.txt` reopen 13 / 0; 450 `fin3_tt_450.txt`, `fin3_ttr_450.txt` (and the final-tree
  `fin5_*` if present) the same. New T0c: the whole title inside the screen's width less the 12 px margin.
- 1:1 crops (native pixels, no scaling): `frames/crop1to1_title_393_before.png` / `_after.png`, `crop1to1_title_450_*`. The lettering is
  the same Cinzel face drawn by `draw_string` at an integer size under the overlay's `1 / k` transform (the map's camera scale
  cancels it), so it is rasterised at the drawn size, not a scaled texture: 393 two lines at 22 px, 450 one line.
- Mutants (393): `m_title_no_view` (view key dropped: T0b, T0c, T1, T2, T2c, T2d, T3a, T4a), `m_title_no_slide` (T0, T0b, T0c and the rest),
  `m_title_no_wrap` (the wrap dropped: T0c only, the title slides in but breaks its margins). The first run of the three survived
  T0b alone; T0c (and its margins) were added for that.
- Tablet T0b (item (e)): the drive, not the title; `base_tt_tablet.txt` 1 FAIL, `after_tt_tablet2.txt` 27 / 0 with the drive's
  `_bring_title_into_reach`, `after_ttr_tablet2.txt` reopen 12 / 0.
- Desktop and tablet pixel identity: `logs/pixel_identity_tablet_desktop.txt` (the frames before and after the change, the drive
  unchanged between them: no differing pixel above the bottom readout, which prints a duration). The desktop drive fails T2, T2c
  and T2d the same way before and after (`base_tt_desktop.txt`, `after_tt_desktop.txt`): a separate, pre-existing finding.
