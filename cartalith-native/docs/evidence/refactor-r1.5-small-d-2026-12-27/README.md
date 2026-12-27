# R1.5 small shell rows, batch d (2026-12-27)

Branch `r1.5-small-d` off `claude/codebase-refactor` (`391a68b49`). GDScript only: no Rust, no build. Windowed runs under a
fresh `APPDATA`, one at a time under `C:/cw/.win_lock`, on the scratch copy `C:/cw/fx08c_s`. Runner: `tools/run_d.py`;
mutants: `tools/mut_d.py` (one literal edit each, file restored after).

## The rows

| Row | Verdict | Fix | Probe that was red without it |
|---|---|---|---|
| 1. A shrunk window leaves New World partly off screen | app | `app.gd::_fit_open_dialogs` refits every open embedded dialog on a window size change; typed text stays. `new_world_dialog.gd` keeps four tick boxes across a form change and a phone's re-present | `_nwlook_probe` legs `shrink` (desktop, tablet, phone) and `shrinkall` (41 of 69 dialogs off screen) |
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

## Left

1. **New World's untick of Lake water balance is lost over an older project** (`cartalith-godot`, `rules_question.rs::
   RulesAge::note`, `3b080f966`). Open a project saved before the rule, File > New world, untick Lake water balance (the box
   showed on), Create: the world is made with it on. `note` counts a write of the project's own loaded value as an undo, not
   a choice, so `restore_new_world_rules` puts the default back. `_newworld_rules_probe` stays red on 5 checks. A fix needs
   the New World box to say its write is a choice.
2. **By reading, not fixed, needs an owner choice:** `ramp_bar.gd` acts on the press, so a vertical swipe that starts on the
   elevation ramp in a touch sheet cannot scroll it, and one that starts on a handle drags it off the bar, which deletes the
   stop. A filtered `phonescroll` run (MAP, then the right sheet) saw the swipe move nothing; the full run does not show the
   ramp.
3. A dialog that was shrunk does not grow back when the window grows again.
4. By reading: Cancel on the phone's large-world question still re-reads the four boxes from the engine.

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

Regression on the final shell files, green unless named below: `nwcard` phone and desktop, `nwclip`, `nwsize`, `nwtablet`
portrait and landscape, `newworld_sync` desktop (124 checks) and tablet, `newworld_items` 70/0, `vfy_nw32` desktop and
tablet, `window_least` (54 and 6), `credits` on three forms (10/0 each), `menuwire` desktop, `backnav` on three forms,
`guitext` on three forms, `phoneclose` 114/0, `pc6ask` 77, 73 and 7, `ms1swap --leg quiet` 25/0, `popdlg` 98/0,
`popout_settings` desktop 183/0, `phonescroll` 181/0 (about 530 s). `newworld_sync` and `newworld_items` take about 11
minutes each here: give them more than 300 s. All but `newworld_items` ran before the one-function label change.

Red and left:

- `newworld_rules`: 5 checks, the Rust defect above.
- `autopopulate` desktop: 4 of 82, "equals Generate plus the passes by hand: differs in settlements, ways, landmarks". Not
  diagnosed. On the base shell files it is 6 red: the same 4 and two "names off: generated labels (216)", green now.
- `menuwire` tablet and phone: 1 each, "disabled with no reason: PenLinkChoice" (the row's text is the reason; `menus.gd` is
  not touched here; not run on the base).

## Lines for `STATUS.md`

> **R1.5 small shell rows, batch d (2026-12-27).** A shrunk main window refits open dialogs; New World keeps its tick boxes
> across a form change, fits a 340 and a 320 dp phone and a 1230 to 1260 px tablet at 150 %; Layers' Close is on screen on a
> phone; the rules note survives Create's auto-populate line; Names off no longer gets its labels back; a drag on a phone
> menu toggle's gap scrolls. Older red probes: `pc6ask`, `vfy_nw32`, `nwsize`, `phoneclose`, `phonescroll` green;
> `newworld_rules` 5 red on a Rust defect.
> Evidence: `cartalith-native/docs/evidence/refactor-r1.5-small-d-2026-12-27/README.md`.

## Lines for `OUTSTANDING_WORK.md`

- **Untick of Lake water balance in New World is lost over an older project** (S, Rust): `rules_question.rs::RulesAge::note`
  reads it as an undo. `_newworld_rules_probe` red on 5 checks until fixed.
- **Elevation ramp in a touch sheet takes a vertical swipe** (S, owner choice): `ramp_bar.gd::_gui_input` acts on the press;
  a swipe from a handle deletes the stop (by reading). Scroll, or drag-off-to-delete, on touch?
- **Shrunk dialogs do not grow back** (S, low): `app.gd::_fit_open_dialogs`.
- **`_autopopulate_probe` 4 red** (S to M, undiagnosed, red on the base too): Create with auto-populate differs from Generate
  plus the passes by hand in settlements, ways and landmarks.
- **`_menuwire_probe` tablet and phone, 1 red each** (S): "disabled with no reason: PenLinkChoice".
