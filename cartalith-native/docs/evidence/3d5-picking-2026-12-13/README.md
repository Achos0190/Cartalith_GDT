# 3D-5 picking: evidence (2026-12-13)

STATUS.md "3D-5: picking and the read-only tools". Drive `godot-project/tools/view3d_pick_drive.gd` through
`tools/fennara_drive.py --fresh`, the real shell, real mouse events (desktop) or `InputEventScreenTouch` (tablet,
phone), scratch APPDATA / LOCALAPPDATA / CARTALITH_CONFIG_PATH. Forms: desktop 1600x900, tablet 1700x1000
(`--force-touch --density=1.0`), phone 393x852 (`--force-touch --density 1.0`). Final runs on the tree that was
committed: `P3D5|DONE|PASS` on all three (`logs/drive_*.txt`). Run twice: before the rebase, and after it onto
`origin/main` `a41cbad9` with the DLL rebuilt from that tree (`cargo build -p cartalith-godot`); every B8, height-law,
feature-offset and 2D-diff number was identical, and the logs here are the rebased run's.

- `logs/drive_<form>.txt`: every check line of the final run (B8 per pose, the height-law check, feature clicks, cards,
  tool locks).
- `logs/mutants.txt`: the seven mutants of `tools/view3d_pick_mutants.py`, all RED. `other_diagonal` and `no_card_lock`
  were killed only after the height-law check (p95 bar 8 m) and the `locked >= 1` card check were added (the `mut3`
  lines); `no_marks` was re-run after the marks-check change below (`mut4`).
- `logs/phone_orbit80_x16_before_fix.txt` and `phone_393/orbit80_x16_chain_under_tabbar_strip_x3.png`: the phone
  failure this run closed. "The Measure chain is drawn over the 3D view (0 of 2 uncovered points)" at orbit80_x16 was
  the drive, not the picker: both dots ARE drawn (the crop, 3x), at view y 828 and 838, under the strip below the
  phone's tab bar (`ColorRect`, mouse filter IGNORE), which dims them. The drive asked only which control takes a
  click there (`_clear_at`), so the strip looked clear. It now also asks which control paints the pixel
  (`_drawn_over`) and skips a point under one with a NOTE; peak_steep still counts 2 of 2 on the phone, desktop and
  tablet 3 of 3 at two poses each, and the `no_marks` mutant still turns it red.
- `<form>/before_*_{fit,x4,x16}.png`, `after_*`: the 2D map before entering 3D and after leaving it. Desktop and tablet:
  0 differing pixels at every zoom, against `origin/main` and before vs after. Phone: 0 against `origin/main` at every
  zoom and 0 before vs after at x16; at fit 12 441 and at x4 16 906 differing pixels, ALL inside rows 439-491 (fit) and
  220-291 (x4), which are exactly the hint toasts in the BEFORE frames ("Drag this handle to expand tool options.",
  "A one-finger drag only moves the map while the Pan button is armed."); 0 differing pixels outside those rows, and
  the after frames show the map and the tool bar where the toast was. The toast is the 2D shell's own and shows in
  `origin/main`'s before frame too, so this is not 3D leaking into 2D.
- `<form>/r1_p3d5_*`: the shell at each pose, the Measure chain over the 3D view, and the context card (plain, river).
  On the phone five pose captures were taken with MENU's Window sheet still open over the view and were dropped; B8
  is measured from the GPU debug frames, not from these captures.
