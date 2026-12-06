# Ruling IY item 6: the popup accelerator column (2026-12-06)

`drive_desktop_1600x900.txt` and `drive_tablet_1280x800.txt` are the `MV|` lines of `tools/menu_visual_drive.gd` in the real
shell (`ACCEL|` rows are the framebuffer measurements: ink right edge against the engine's edge, ink width against the key
name's width, vertical centre against the label's; `FIX|accelerator fires` rows are real Ctrl+= / Ctrl+- / Ctrl+[ key
events). `mut_accel.py` / `mut_accel.log`: a green control and five literal mutants of `dcc_widgets.gd` (all killed).
`mut_fk1.py` / `mut_fk1.log`: the two mutants of Ruling IY item 1's B-FK1 bar. The PNGs are frames of the desktop's Edit menu and
the tablet's Window menu, opened and looked at. Run from a scratch project copy under `C:/cw/iy_root`
(own `config/name`, scratch `APPDATA`), with `tools/fennara_drive.py` copied with the tablet at 1280 x 800.
