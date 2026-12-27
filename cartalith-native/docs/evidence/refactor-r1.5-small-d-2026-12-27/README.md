# R1.5 small shell rows, batch d (2026-12-27)

Branch `r1.5-small-d` off `claude/codebase-refactor` (`391a68b49`). GDScript only. The first round built nothing and ran a
`cartalith_godot.dll` of 00:15, older than commits already in the base; the second round (below) built the branch's own
(`cargo build -p cartalith-godot -j 3`, 11:21) and ran on that. Windowed runs under a
fresh `APPDATA`, one at a time under `C:/cw/.win_lock`, on the scratch copy `C:/cw/fx08c_s`. Runner: `tools/run_d.py`;
mutants: `tools/mut_d.py` (one literal edit each, file restored after).

## The rows

| Row | Verdict | Fix | Probe that was red without it |
|---|---|---|---|
| 1. A shrunk window leaves New World partly off screen | app | `app.gd::_fit_open_dialogs` refits every open embedded dialog on a window size change; what is being typed stays only since the second round (the first round's restack dropped it). `new_world_dialog.gd` keeps four tick boxes across a form change and a phone's re-present | `_nwlook_probe` legs `shrink` (desktop, tablet, phone) and `shrinkall` (41 of 69 dialogs off screen) |
| 2. Create lost on a 340-wide phone | app | under 380 dp the card drops its side padding and "Seed" sits above its box; derived values wrap | `fit` at 340x780 (content 392 in 340) |
| 3. Tablet at 150 %, 1230 to 1260 px | app | `PHONE_LAND_MIN_DP` 700 to 724 (the landscape card needs 724) | `fit --ui 1.5` at 1230x720 and 1260x720 |
| 4. `phoneclose`, Window > Layers | app | Close sat at the end of the scrolled list, 2 700 px down; it is now under the scroller | `_phoneclose_probe` |

## Row 5: the older red probes

| Probe | Verdict | What changed |
|---|---|---|
| `vfy_nw32` | probe, `0362e9464` | the villages toggle is on the first screen of every form |
| `nwsize` phone | probe, three ways | same commit; a category header is its `button` entry (`5600c60ca`); a drag waits for the live regenerate, which the busy overlay blocks (`cc8085538`) |
| `pc6ask` desktop | probe, `4e273cb24` (Ruling HG) | a river town's marker is drawn on the bank: the click goes to the drawn marker |
| `pc6ask` tablet | probe, CL-3 | the click opens the marker's card, which covered the year chip: Escape closes it, as `_pc4context_probe` does |
| `newworld_rules`, karst and carve | probe, `7b091d22d` (Ruling IU item 1) | both are on in new worlds |
| `newworld_rules`, the hint's names | probe, `c046e401b` | a new second rule pushed "Lake water balance" into "and N more" |
| `newworld_rules`, the hang | probe, `1e9e72ca6` | Create over an unsaved world asks first; the probe answers "Discard and create" and asserts the card comes exactly then |
| `newworld_rules`, the hint after Create | **app**, fixed | since `56347c7f2` every Create ran the auto-populate line over Ruling EV's "made with the current generation rules"; the line now carries it |
| `newworld_rules`, lake balance (5 checks) | **app, NOT fixed (Rust)** | see "Left" |
| `phonescroll` map right sheet and search | probe | the MAP sheet's own scroller (`fe94da0c7`) lay wholly under both; MAP drops to its peek first |
| `phonescroll` Generation info | probe | the safe-start search moved the stroke off the `TextEdit` under test into the margin beside it |
| `phonescroll` Journey planner | probe | a stroke start moved off the 393 screen counted as safe |
| `phonescroll` MENU > Window | **app**, fixed | the 18 dp gap in the toggle pill (`phone_menu.gd::_switch`) stopped a drag |
| `phonescroll` "hang" | neither | the whole run takes about 530 s; a 300 s bound cut it |

Found while rerunning the New World probes, not in the task's list:

| Probe | Verdict | What changed |
|---|---|---|
| `newworld_items`, hang | probe, `1e9e72ca6` | it never answered the unsaved-world card; it now does, and asserts when the card comes |
| `newworld_items`, Names off: 36 labels | **app**, fixed | the `generation_finished` label pass still waiting for the markers' table (`5ba227bc8`) ran after Names off had cleared; `clear_generated_labels` now ends that wait |

## Second round: what the independent check found

The check is `../refactor-r1.5-small-d-verify-2026-12-27/`. Probes of this round are in `tools/` (`_d2_*.gd`, copied next
to the project as `res://_d2_*.gd`; two extend the verifier's probes).

| Item | Fix | Without it | With it |
|---|---|---|---|
| 1. A shrink that restacks New World drops a half-typed seed | `new_world_dialog.gd::_moved_keeping_focus` gives the focused field its focus, text, selection and caret back after the move (the preview column; the phone's landscape move too) | `_vsd_resize_probe --wleg seed` (desktop 1600x900 to 700x600, tablet 150 % to 900x700): Create would use the old seed | 123456789 kept, focus kept; `--wleg focus` 31 fields, 0 lost (desktop), tablet green |
| 2. A temporary shrink saved as the remembered size | `DccWidgets.note_fit` / `user_size`: an axis still at what a fit cut it to is given back on close; an axis dragged since is kept | `--wleg saved`: New World 1020x780 reopened 1020x604 | `_d2_saved_probe` 11/0: New World, Data manager, Travel library |
| 3. Lake water balance unticked over an older project is lost | Create's request carries the box when the user moved it; `engine_bridge.gd::generate` writes it after `_restore_new_world_rules()`. The notice and the status hint no longer claim the balance. The other New World controls write no generation rule, so they did not have the fault | `_newworld_rules_probe` 5 red | 193 checks, 0 failed, unedited; `_d2_newworld_probe` 12/0 |
| 4. A swipe starting on the elevation ramp deletes a stop | `ramp_bar.gd::_finger`: under a finger inside a scroller, the first movement past the dead zone decides; mostly vertical scrolls the sheet, mostly sideways is the old drag. A real mouse is unchanged | `_vsd_ramp_probe`: 7 to 6 stops | stops unchanged, sheet scrolls; `_d2_ramp_probe` 24/0 phone, 13/0 tablet |

**Deleting a stop by touch:** start sideways, then drag well clear of the bar (kept on every ramp, because the Adjust
stack's gradient map has no other delete). The elevation ramp also has its `x` (CARTO rows) and `Delete` (right dock) buttons.

## Second round, proof

Each fix undone by one literal edit (`tools/mut_r2.py`), all 11 red: no focus keeping; the text restored before the
`SpinBox`'s deferred redraw; no focus mode (tablet); no give-back on close; no note of the cut; the box not sent; the
notice; the status hint; the choice not captured; no finger path; no vertical verdict.

Regression on the second round's files and the branch's own library, all green but `menuwire` tablet and phone (the old
`PenLinkChoice` line): `newworld_sync` desktop and tablet (124 each), `newworld_items` 70/0, `newworld_rules` 193/0,
`nwcard` phone and desktop, `nwclip`, `nwsize`, `nwtablet` portrait and landscape, `vfy_nw32` two forms, `window_least`
54 and 6, `guitext` 35/0 on three forms, `ms1swap --leg quiet` 25/0, `popout_settings` 183, 70, 40 and 40 (desktop,
setting on, tablet, phone), `popdlg` 98/0, `phoneclose` 114/0, `phonescroll` 181/0, `menuwire` desktop, `backnav` and
`credits` on three forms, `_nwlook_probe` `shrink` on three forms, `shrinkall`, `fit` phone and tablet.

## Left

1. A dialog that was shrunk does not grow back while it is open (it does on closing).
2. By reading: Cancel on the phone's large-world question still re-reads the four boxes from the engine.
3. From the check: the derived-value wrap has no check of its own, and `PHONE_LAND_MIN_DP` is red-proved at 1230 px only.

## Proof

Mutants (`tools/mut_d.py`), each undoing one fix, all red:

| Mutant | Red check |
|---|---|
| no resize hook | 41 of 69 dialogs off a shrunk window |
| re-read the boxes while the window is open | the ticked box loses its tick (phone) |
| the villages tick not captured | the ticked box loses its tick (tablet) |
| `PHONE_NARROW_DP` 0 | `fit` at 340x780 |
| `PHONE_LAND_MIN_DP` 700 | `fit` at 1230x720, 150 % |
| Close back inside the scroll | `phoneclose`, 2 of 114 |
| the hint without the rules note | `newworld_rules` L4 |

No scripted mutant for three fixes; the runs before each were red: the toggle gap (`phonescroll` MENU > Window), the
derived-value wrap (`fit` at 320x720), the label wait (`newworld_items`, and `autopopulate` on the base shell files).

`_nwlook_probe` on the final files: `shrink` 12/0 on desktop, tablet and phone; `shrinkall` 4/0; `fit` 3/0 on desktop, tablet,
320x720, 340x780, 393x852, and 1230 and 1260 x 720 at 150 %.

Regression on the first round's shell files, green unless named below: `nwcard` phone and desktop, `nwclip`, `nwsize`, `nwtablet`
portrait and landscape, `newworld_sync` desktop (124 checks) and tablet, `newworld_items` 70/0, `vfy_nw32` desktop and
tablet, `window_least` (54 and 6), `credits` on three forms (10/0 each), `menuwire` desktop, `backnav` on three forms,
`guitext` on three forms, `phoneclose` 114/0, `pc6ask` 77, 73 and 7, `ms1swap --leg quiet` 25/0, `popdlg` 98/0,
`popout_settings` desktop 183/0, `phonescroll` 181/0 (about 530 s). `newworld_sync` takes about 11 minutes a form here:
give it more than 300 s. All but `newworld_items` ran before the one-function label change.

Red and left:

- `autopopulate` desktop: 4 of 82, "equals Generate plus the passes by hand: differs in settlements, ways, landmarks". Not
  diagnosed. On the base shell files it is 6 red: the same 4 and two "names off: generated labels (216)", green now.
- `menuwire` tablet and phone: 1 each, "disabled with no reason: PenLinkChoice" (the row's text is the reason; `menus.gd` is
  not touched here; not run on the base).

## Lines for `STATUS.md`

> **R1.5 small shell rows, batch d (2026-12-27).** A shrunk main window refits open dialogs, keeping what is being typed
> and not remembering the cut size; New World keeps its tick boxes across a form change, fits a 340 and a 320 dp phone and
> a 1230 to 1260 px tablet at 150 %, and its Lake water balance untick holds over an older project; Layers' Close is on
> screen on a phone; the rules note survives Create's auto-populate line; Names off no longer gets its labels back; a
> vertical swipe on the elevation ramp scrolls the sheet; a drag on a phone menu toggle's gap scrolls. Older red probes
> `pc6ask`, `vfy_nw32`, `nwsize`, `phoneclose`, `phonescroll`, `newworld_rules` green.
> Evidence: `cartalith-native/docs/evidence/refactor-r1.5-small-d-2026-12-27/README.md`.

## Lines for `OUTSTANDING_WORK.md`

- **Shrunk dialogs do not grow back while open** (S, low): `app.gd::_fit_open_dialogs`.
- **`_autopopulate_probe` 4 red** (S to M, undiagnosed, red on the base too): Create with auto-populate differs from Generate
  plus the passes by hand in settlements, ways and landmarks.
- **`_menuwire_probe` tablet and phone, 1 red each** (S): "disabled with no reason: PenLinkChoice".
