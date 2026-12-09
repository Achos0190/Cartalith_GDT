# Label drives on the phone: triage of (a) and (b), 2026-12-09

`STATUS.md` "Label drives on the phone: triage of the pre-existing failures (a) and (b)". DLL built once from `e906f321`
(`CARGO_TARGET_DIR=C:/cw/t_lbl2`); every run `fennara_drive.py --shell` with a scratch root `C:/cw/lbl2_root`
(scratch APPDATA, LOCALAPPDATA and `CARTALITH_CONFIG_PATH`), windowed, real input.

- `lbl2_run.sh FORM SCRIPT TAG [ENV=...]` (`--fresh` first to empty the scratch APPDATA): one run, log in `logs/<TAG>.log`.
- `lbl2_mut.py M1_no_scratch_dir M2_undrawn_rows_back`: the two exact-literal mutants, restored in `finally`.
- `logs/lt_tab_diag.log`: the UNMODIFIED `labels_touch` candidate source on the tablet (red, with the DIAG lines naming the
  settlement row it picked and the region row drawn over its anchor).
- `logs/lt_*.log`: the fixed drive, tablet, phone 393, desktop. `logs/f_*`: phone 393, five drives, fresh first phase then
  reopen. `logs/t_*`: the same on the tablet. `logs/gl_p450*`: `generated_labels` on the 450 x 975 phone (G4 under the chip,
  then green). `logs/d2_sc*`: phone `stale_cue` with T1's detail. `logs/z_*`: the final tree. `logs/m1.log`, `logs/m2.log`: mutants.
- `frames/`: the phone's selected generated label; the tablet's moved one (the region name drawn over the pins); the phone
  landmark card that a label placed on a Peak's pin opened (`hand_labels` H1-H3 red); a name under the phone's tool chip.
