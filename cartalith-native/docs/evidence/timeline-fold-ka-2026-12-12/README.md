# Ruling KA: the timeline strip folded into one slim row, and the read-only document's toolbar hidden (2026-12-12)

Built from `LARGE_ITEM_RULINGS.md` "Ruling KA" and findings R1 and R5 of
`../timeline-mockup-compare-2026-12-12/README.md`. The mockup is
`design/timeline-designs-2026-11-22/timeline_designs.html`, option C (the ladder). Frames are the root viewport at its
full size (`DriveCtx.shot`, `DRIVE_SHOTS`), taken through the real shell by real input (`fennara_drive.py --shell`,
`--fresh`, scratch APPDATA) on desktop 1600 x 900, tablet 1700 x 1000 (density 1.0), phone 450 x 975 (density 1.094) and
phone 393 x 852 (density 1.0). The world is seed 483920 (256 x 192); the vault is the mockup's own names and years
(3000 to 4769), imported through the prompt by clicks. "Before" is `main` at `f86a8895`, "after" is this change. No Rust
changed; the dll the drives load is a debug build of `main`'s crates (`cargo test --workspace` was not needed).

## What changed

**R1.** The strip above the ladder is one slim row on every form.

- **Desktop and tablet** (`app.gd::_build_timeline_expanded`): play, step back, step forward, the three speeds, the state
  word, the cursor's year and where it stands (`recorded`, `between`, `no years recorded`), the scrub track (the old
  second track; it takes the row's slack) and a `More` button, then the collapse chevron. The ladder is the strip's body.
  `More` opens a popup (`TimelineMore`, `_build_timeline_more`) that holds what the older rows held, each built by the
  function that always built it: the six layer pills and their footnote, the recorded years with `+ Record year` and the
  three filters, DATE and the day slider, the conflicts list, and the year range with the full readout. A press inside it
  that rebuilds the strip (Record year, a filter) reopens it (`_fill_timeline_strip`).
- **Phone** (`dcc_shell.gd::_build_phone_sim_strip`): play, the year, the scrub slider (it takes the slack), a `...` button
  and the close, in one row. The three speeds and the one-year `-` / `+` (Ruling IC item 5) are in the popup behind `...`.
- Two things the fold broke and the pass fixed: the drag bubble (it stood above the track, which is now the strip's top
  row, so it was clipped away; it rides beside the playhead, `_repaint_timeline_readout`) and the layer pills (a toggle
  wrote the choice and the pill kept its old look until the strip was rebuilt; `_repaint_timeline` now lights them).

**R5.** `MdEditor.set_read_only` hides the formatting chips and their separators; `Find` stays (it reads, it is live on a
read-only note, and a touch tablet has no Ctrl+F). The chips stay in `buttons`, disabled. An editable note keeps every chip.

## Side-by-side sheets (mockup left, before middle, after right; every panel at its own pixels)

In `side-by-side/`. `L1_*`: the expanded strip at L1, cursor on 4410 (the mockup's). `L3_*`: the read-only document.
`More_*`: before, and the after with the popup open (the mockup draws none). The mockup panel is the left column of the
earlier comparison's sheet (`../timeline-mockup-compare-2026-12-12/side-by-side/`), cropped.

| Surface | Desktop | Tablet | Phone 450 | Phone 393 |
|---|---|---|---|---|
| L1 | `L1_desktop.png` | `L1_tablet.png` | `L1_phone450.png` | `L1_phone393.png` |
| L3 | `L3_desktop.png` | `L3_tablet.png` | `L3_phone450.png` | `L3_phone393.png` |
| More popup | `More_desktop.png` | `More_tablet.png` | `More_phone450.png` | `More_phone393.png` |

Raw frames are in `frames/` (`before_*`, `after_*`; `after_drag_*` is the bubble during a held drag, `after_note_*` an
editable note's toolbar). On the phone the L3 toolbar was never on screen (the phone's chips ride the keyboard row), so its
L3 sheets differ only by the editor's own state; the check that the chips are folded there is the chip flag, not a frame.

## The ladder's share of the expanded strip

`DriveCtx.rect_of` of the ladder (`ChronosItems`) over the strip's own box (the bottom bar on the desktop and tablet, the
floating panel on the phone), L1, same world and vault. Logged by the drive as `METRIC`.

| Form | Strip before (px) | Ladder (px) | Share before | Strip after (px) | Share after |
|---|---|---|---|---|---|
| Desktop 1600 x 900 | 334 | 162 | 0.485 | 209 | 0.775 |
| Tablet 1700 x 1000 | 458 | 197 | 0.430 | 264 | 0.746 |
| Phone 450 x 975 | 322 | 193 | 0.599 | 266 | 0.726 |
| Phone 393 x 852 | 304 | 188 | 0.618 | 254 | 0.740 |

(The earlier comparison's "about a third" was an eyeball figure for the whole strip with the ladder's lanes alone; the
ladder's own box, with its count line, was 0.43 to 0.62.) The slim row is 24 px on the desktop and 44 px on the tablet, 48
and 44 px on the phones. The map above the strip gains the difference (the desktop's map band: 540 to 665 px of 900).

## Drives

All with `--fresh`, scratch APPDATA, on desktop, tablet and phone 393 x 852 (`timeline_fold_drive.gd` also on phone 450).
Logs in `logs/`.

| Drive | Desktop | Tablet | Phone 450 | Phone 393 |
|---|---|---|---|---|
| timeline_fold_drive (new) | 58 ok | 59 ok | 31 ok | 31 ok |
| world_timeline_drive | 38 ok | 38 ok | - | 40 ok |
| ladder_drive | 118 ok | 105 ok | - | 103 ok |
| ladder_fix_drive | 66 ok | 66 ok | - | 65 ok |
| vault_copy_import_drive | 30 ok | 30 ok | - | 30 ok |
| chronos_scan_race_drive | 4 ok | 4 ok | - | 4 ok |
| own_slider_step_drive | 3 ok | - | 16 ok | 14 ok, 2 FAIL |
| tlrange_drive | 31 ok | 31 ok | - | 42 ok, 3 FAIL |

`own_slider_step_drive` on phone 393 and `tlrange_drive` (phone 393: two "on screen" checks; desktop and tablet exit 1 with 0 failed) fail identically on unmodified `main` (`logs/before_*`): they are not caused by this change. `own_slider_step_drive` is green on phone 450, the density it assumes.

`timeline_fold_drive.gd` (new) protects, per form: the ladder's share of the strip (at least 0.70); the slim row holding its
controls in one row; play (the year moves) and pause (it holds); the three speeds; the year scrub by a real click at 25 % and
75 % of the track; on the desktop and tablet the held-drag bubble inside the strip, the More popup (opens by a click, inside
the window, holds every folded control), the six layer pills (the stored choice flips and the pill's look follows, three of
six each way and back), the day slider (a click sets a day, the date label follows), Record year (records, the strip
rebuilds, the popup is open again), a recorded-year pill (a click jumps there), a filter pill (flips the workspace flag
and back), and Escape / an outside click closing the popup; on the phone the popup, the speeds and the step buttons;
R5 on every form (no formatting chip on screen on the read-only document, Find kept, the chips still there disabled, an
ordinary note keeps its toolbar). Not on the phone, and never were: Record year, the layer pills, DATE and the conflicts
list (the phone's strip never had them; they are CIVIL > Timeline's).

Stale drives corrected for the new homes: `own_slider_step_drive.gd` (the phone's year step buttons are in the popup now).

## Mutants

`cartalith-native/tools/timeline_fold_mutants.py`, applied to the scratch copy of the shell only (hashes checked back to the
repository's in a `finally`): 10 of 10 KILLED (desktop 5: ladder share, pill relight, popup reopen, day row, R5 chips; tablet 2: popup rows not clipped, popup inside the window; phone 3: slider in its own row, step back reversed, the `...` press inert). Results in `logs/mutants.txt`.
