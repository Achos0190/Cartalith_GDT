# `stale_cue_drive.gd` reopen on the phone 393 x 852: T1/T2/S2, 2026-12-09

`STATUS.md` "Sculpt on the phone: the stale-cue drive's drag landed on the Pan-mode latch". Verdict: **the drive, not the
shell.** DLL built once from `9485cec5` (`CARGO_TARGET_DIR=C:/cw/t_sculpt`); every run `fennara_drive.py --shell` with the
scratch root `C:/cw/sculpt_root` (scratch APPDATA, LOCALAPPDATA and `CARTALITH_CONFIG_PATH`), windowed, real input.

- `sculpt_run.sh [--fresh] FORM SCRIPT TAG [ENV=...]`: one run. Phase two is `STALE_PHASE=reopen`.
- `sculpt_diag.py`: the DIAG prints, applied to the SCRATCH copy of the shell only (never the tree):
  `ViewportHost._touch_press` / `_touch_motion` and `MapOverlay._gui_input`. `p_re2` added one more line in
  `_touch_press` naming the topmost control's path, tooltip and global rect.
- `logs/p_re1*`: unmodified drive, phone 393, reopen: T1/T2/S2 red; the drag's press reports `on_map=false` with
  `tk=2` (Sculpt armed) and **no `DIAG ov` line at all**: the overlay never saw the finger.
- `logs/p_re2*`: the same, naming the control: `@Button@344 tip='Pan mode' rect=[P: (184, 179), S: (44, 44)]` under
  `ViewportHost`'s navpad row. The band's centre the drive dragged at is (196.5, 200): on the latch, which
  `_sync_pan_btn` shows only while a drawing tool is armed.
- `logs/p_re3.log`: the fixed drive (`_open_map_point`, the first point from the centre out where both ends pass the
  host's own `_on_map`): starts at (172.5, 224), 22 checks, 0 failures.
- `logs/m1_centre.log` (after `m_edit`): the mutant, `_open_map_point(a, ...)` back to `a.get_center()`: T1/T2/S2 red.
- `logs/z_*`: the final tree on the phone 393, fresh then reopen: 0 failures.
- `logs/tablet_*`, `logs/desktop_*`: 0 failures (the band's centre is open there, so the drag point is unchanged).
- `logs/phone_*` (450 x 975): the latch sat on that band's centre too (225, 231.5); T1/T2/T3/S2 green. That run's
  return to CARTO after the commit failed once (the domain-tab swipe stayed on GENERATE); `logs/p4_*`, the same run
  again, is 0 failures. Recorded as a one-off, not reproduced.
- `frames/phone393_after_sculpt_cue.png`: the reopened world on the phone after the real sculpt commit, back in CARTO.
