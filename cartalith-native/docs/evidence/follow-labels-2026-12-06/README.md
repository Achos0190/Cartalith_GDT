# Lake names along their long axis, ridge names along their crest (2026-12-06)

The rest of Ruling IT item 2 and Ruling IU item 9. `STATUS.md` ("Lake names along their long axis") has the summary;
this folder holds what it rests on.

## Real input, desktop and phone (`godot-project/tools/follow_labels_drive.gd`)

New World with its defaults (2048 x 1311, a random seed per run), CIVIL's landmark pass, the labelling pass, CARTO and
the Label tool. A CENSUS line per zoom (x1, x4, x16 about the largest lake laid along its line, then x4 and x16 about a
laid ridge name), then the Label tool over a laid lake name: click on its glyphs, rename, Edit > Undo, rename again,
Hide, Edit > Undo, File > Save project into a scratch home; a second launch reopens the save.

- `drive_desktop_edit.log`, `drive_desktop_reopen.log`: 49 + 9 checks, 0 failures (world 78735).
- `drive_phone_edit.log`, `drive_phone_reopen.log`: 49 + 10 checks, 0 failures (world 919962).
- Earlier desktop runs (worlds 927638, then one before it) found the lake-size rule (below) and a failed F3 once; the
  F3 failure did not reproduce on the next run, whose after-undo line shows the row laid along its line.
- CENSUS: at x1 no lake name fits its lake on any run (lakes keep their point labels); one large lake per world laid at
  x4 or x16; 1-4 ridge names laid at x4 and 0-1 at x16; worst glyph turn 21.73 degrees (phone x4), under the 25 degree
  limit; no laid glyph on a drawn label or a pin.
- Lines per world: 6-15 lakes and 11-17 ridges with a line, for 6-15 generated lake names and 137-172 landmark names.

Frames (opened and looked at): `frames_*/*_31_x1_lake.png` (point labels at the fit), `*_34_x4_lake.png` and
`*_316_x16_lake.png` (a lake's name bending along its lake), `*_44_x4_ridge.png`, `*_416_x16_ridge.png` ("Ridge" laid
along a crest), `*_51_renamed.png` ("Mirrowmere" on the line), `*_52_hidden.png`, `*_53_hide_undone.png`,
`*_60_reopened_x16.png`.

**Lake names are set `fixed` on their line.** The first desktop run measured the name at the row's own `zoom` size:
0 of 11 named lakes were laid at x1, x4 or x16, because a `zoom` name grows with the lake it names (the Water class's
15 px is about 7.5 cells tall at the base fit, `LAKE_LABEL_MIN_CELLS`' doc), so a name too tall for its lake at the fit
is too tall at every zoom. Set `fixed`, as the river names are, it fits a large lake from x4.

## Switch off: the labels unchanged; the live pass's cost (`godot-project/tools/line_labels_drive.gd`, seed 4242, 1024 x 640)

`line_labels_*_base.log` (`69b112cc`'s shell and engine) against `line_labels_*_change.log`: every `OFF` digest (each
label row's text, class, hidden flag and drawn box, plus the river names placed) is equal at x1, x4 and x16 on desktop
and phone (desktop 83ec86a3f42c7589 / ad9a9bc1f3058e94 / 62afa3a0d0ccec2c, phone 39d2911578f412ec / f03c98d173fbb2d7 /
e5ad5710ab74f097).

The live label pass (five forced re-runs, median and range, other lanes' Godot and cargo running), base -> change:

| form | arm | x1 | x4 | x16 |
|---|---|---|---|---|
| desktop | ON | 3.8 (3.8..3.9) -> 4.4 (4.3..5.0) | 6.5 (6.5..6.6) -> 7.2 (7.1..10.3) | 9.9 (6.7..10.0) -> 7.9 (7.3..8.3) |
| desktop | OFF | 0.5 -> 0.5 | 1.1 -> 1.1 | 1.4 -> 1.1 |
| phone | ON | 3.9 (3.9..4.7) -> 4.2 (4.2..4.4) | 10.3 (7.9..10.7) -> 7.0 (6.9..7.1) | 10.2 (10.1..10.6) -> 7.2 (7.1..7.3) |
| phone | OFF | 0.5 -> 0.5 | 1.1 -> 1.1 | 1.7 -> 1.0 |

With the switch on, x1 costs about half a millisecond more (the lines are tried at the fit and refused); at x4 and x16
the two runs' ranges do not separate the change from the noise (single runs each, a loaded machine). Off, nothing is
added. On the New World worlds the follow drive's CENSUS lines give the pass at 3.4-6.6 ms (x1), 5.9-12.0 ms (x4) and
5.5-10.4 ms (x16) on 2048 x 1311.

## Mutants

Rust (`cartalith-native/tools/follow_labels_mutants.py`, `mutants_rust.txt`): 7 of 7 killed.

Shell (same script, `--shell`, graded by the drive's edit phase on the desktop): `mutants_shell_first.txt` killed three
of five; the lake width rule and a ridge's own-mark exemption survived, because neither rule changed
an outcome in the views measured. The drive gained W1 (a lake's width
forced to a hundredth of a cell: the name falls back to its point, and is laid again when restored) and O1 (a mark box
over the whole crest at the ridge's own cell: the name is still laid); `drive_desktop_edit_control.log` is the
unmutated control (54 checks, 0 failures) and `mutants_shell_retest.txt` kills both. Five of five killed.
