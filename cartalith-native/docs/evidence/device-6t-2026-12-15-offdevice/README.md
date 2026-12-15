# The 6T's 2026-12-15 faults (1), (2), (3), (5), worked with no phone

Row: `OUTSTANDING_WORK.md` "Found on the 6T 2026-12-15" items (1), (2), (3), (5) and "Found on the 6T 2026-12-14" item (5).
Device evidence this answers: `../device-6t-2026-12-15/README.md`. Nothing here was run on a phone. **Nothing here says the
2 s tab stall is fixed**: it says what work was removed and what the lag log will now name. Counts below are node entries
(`SceneTree.node_added`), not seconds; no timing is quoted.

Engine: Godot **4.7.1** (`Godot_v4.7.1-stable_win64_console.exe`), because the 4.7.2 console exe was gone from this PC when the
lane started. The device APK was built with 4.7.2. Debug `cartalith_godot.dll` built from this tree; no Rust changed.

## (1) Bottom-nav tab and sheet switches

**Cause found by counting, not timing.** Every STORY, MAP and domain tab press re-entered the whole left dock. `_refresh_phone_sheet_body`
called `_mount_dock_in_sheet(dom)` on every body refresh, which reparented the dock's mode switch and category scroller out of
`_phone_dom_host` into `_left_dock_col` on every non-domain refresh and back when STORY closed. Each reparent fires
`node_added`/`node_removed` for every descendant, and the phone's `_on_phone_node_added`, `_on_dock_node_added` and the deferred
`phone_fit` walks run per node. First and second switch cost the same, so it is recurring work, not first-time work.

Nodes added per switch, phone 393 x 852, real taps on the bottom nav (`tools/tabswitch_drive.gd`):

| switch | before | after |
|---|---|---|
| STORY #1 (open) | 8 477 | 29 |
| STORY #2 (close) | 8 453 | 5 |
| MAP #1 | 9 245 | 281 |
| domain tab #1 | 9 155 | 191 |
| STORY #3 | 8 477 | 29 |
| STORY #4 (close) | 8 456 | 8 |
| MAP #2 / #3 | 9 239 / 9 239 | 275 / 275 |
| domain tab #2 | 9 155 | 191 |

1080 x 2340 at density 2.8125 counts are identical to the 393 ones. In the "before" runs 8 448 of each switch's adds were the
`mount_dock` step.

**Changed.** `_refresh_phone_sheet_body` mounts the dock only for a domain sheet (`_phone_dom_on`); the dock stays in its hidden host
otherwise (`_sync_dom_host_visible` now also needs `_phone_dom_on`); `_set_sheet_open("left", true)` still hands it back to its own
column. Also, `_select_domain` ran four full right-dock rebuilds per pick (leave sculpt, leave paint, stops, and the right dock's own
`workspace_changed` handler, 172 nodes each); `RightDock.hold_rebuilds()` / `release_rebuilds()` (via `_hold_dock_rebuilds`, overridden
in `app.gd`) collapse them to one.

**Left, by design or unproven.** One 172-node right-dock rebuild per domain pick, the MAP body's 100-node rebuild on show, and
`_set_phone_detent`'s 106 nodes. The planner's first open adds 9 208 nodes inside `journey_planner_view.open()` before `_show`, plus 516 in
`planner_show` (9 827 added, 9 552 freed); leaving it by the MAP tab adds 206. The 2D/3D switch adds 38 to 58 nodes on the PC (the 3D view's
internals are another lane's: `view3d*.gd` were not touched). None of this proves what the 2 s on the 6T was made of.

**Lag log names the step.** `LagLog.step_begin(what)` / `step_end()` (a static bool read when no log is running) wrap the tab press
(`_pick_phone_tab`, `_pick_bar_domain`, `_select_domain` and its sub-steps, `_refresh_phone_sheet_body`'s `mount_dock`, `tool_palette`,
`map_row`), `_on_workspace_changed`, `ViewportHost.set_3d`, `open_journey_planner`, `planner_show` / `planner_hide`. A stall line now
ends `, steps: tab map/pick_bar_domain/select_domain/workspace_changed 1810 ms, ...` (steps of 30 ms or more, at most 6, a path with its
duration, children included).

## (2) The undo chip over INSPECT after a label is deleted from a raised card

Reproduced on the PC with `tools/after_delete_drive.gd` (label, real long press, swipe the card to `half`, tap Delete label, wait 2 s).
Before: undo chip (16, 609, 48 x 48) and zoom row (238, 587, 143 x 44) both met the strip (12, 611, 369 x 52); frame
`after_delete_BEFORE_393.png` shows the same picture the 6T drew. **Cause:** `ToolFan._process` hides the strip while the card or menu is open
and shows it when that closes, with no announcement; `phone_insets_changed` had fired with the strip hidden (reserve 0), so the chip and
the zoom row were placed for 0 and the strip came back 23 ms later without a re-inset. **Changed:** `ToolStrip` re-emits
`phone_insets_changed` on `visibility_changed`. After: chip (16, 547), zoom row (238, 549), strip (12, 611), reserve 62 at 393; the
same at 1080 x 2340 (chip y 1617, strip y 1785); frame `after_delete_AFTER_393.png`.

## (3) The lag log's second long gap after one input

`LagLog._process` now also blames a gap that begins where a printed stall ended, when that start is still inside `INPUT_WINDOW_MS` of the
input. It cannot flood: a gap the plain rule does not print must end past the window while beginning inside it, so only one gap can
straddle the edge. `tools/lag_chain_drive.gd` (real input, stalls by `OS.delay_msec`): A one stall one line, B a second 6.5 s stall begun
where the first ended prints, C thirty 300 ms stalls print at most 21 lines, D an idle gap prints nothing, E a 90 ms step is named and a
5 ms one is not; the per-frame cost is measured as a METRIC (not a pass).

## (5) Cosmetics

- **Vault linked-note pill.** On the phone the entry is `<status glyph> <Kind> <label>` over `<path>` (status words in the tooltip); the
  sentence form stays on the desktop and tablet. Shaped with `TextParagraph`: 2 lines at 315 px (was 3). `vault_pill_393.png`.
- **MAP sheet's bare "3D HEIGHT" heading in 2D.** The section's two wrapper controls hide with its box (`_set_phone_height_visible`).
  Visible "3d height" labels: 0 in 2D, 1 in 3D, 0 back in 2D. `map_sheet_2d_foot_1080.png`, `map_sheet_3d_foot_393.png`.
- **Raised hold card's row margin.** `PhoneMenu._inset_peek_row` gives the rows `_ps(16)`, the margin the title has. First lit pixel of
  the row text, 393: 17 against the title's 16; 1080: 45 against 42. `card_row_margin_393.png`.

## Per form (drive results, this tree)

| drive | phone 393 | phone 1080 x 2340 | tablet | desktop |
|---|---|---|---|---|
| `tabswitch_drive` (26 checks) | green | green | green | green |
| `after_delete_drive` (13) | green | green | green | green |
| `lag_chain_drive` (10) | green | green | green | green |
| `cosmetics_1215_drive` pill | green | green | green | not run |
| `cosmetics_1215_drive` height | green | green | green | not run |
| `cosmetics_1215_drive` margin | green | green | green | not run |

Desktop has no phone chrome for height and margin; its pill uses the unchanged sentence form.

## Root-level probes that read the dock's host (windowed, 1080 x 2340 at density 2.625, scratch APPDATA)

`_ms3_probe` and `_ms3b_probe` each had one assertion that the dock "is back in its own column" after STORY or a CIVIL Journeys door; it now
stays in the hidden host, so both assert "the dock is not shown" instead.

| probe | result |
|---|---|
| `_ms3b_probe` | PASS (28 checks) |
| `_eh1_probe` | PASS (78 checks) |
| `_fl1_probe` | PASS (15 checks) |
| `_ms3_probe` | 33 checks, 1 FAIL: "civilization: the scroller is at least 120 dp tall" (303 px, 115 dp) |

The `_ms3` failure is **not from this change**: the same probe against `origin/main`'s shell (a scratch root with `git show` copies of every
`shell/` file) fails the same check with the same rectangle, (0, 1684, 1080 x 303). It is on `OUTSTANDING_WORK.md` as a stale or
failing probe, not fixed here. `_ms9`, `_detent`, `_nwsize`, `_sheetgrab` and the other probes that name `_phone_dom_host` were not re-run
(window-lock contention with the 3D lanes); every one that asserts the dock's parent or visibility reads the host, which is unchanged.

## Mutants (`cartalith-native/tools/tabs_mutants.py`, phone 393, exact-literal edits to the scratch root, restored after)

Baselines were the green drive runs above. Killed (the named drive turned red): `dock_reparent_back` (tabswitch: 8 477 nodes added on STORY #1),
`strip_visibility_silent` (after_delete: chip and zoom row meet the strip), `lag_chain_off` (lag_chain leg B), `lag_chain_unbounded` (leg C: 30 lines),
`card_row_margin_zero` (margin 15 px worse than allowed), `height_wrappers_left_visible` (2D shows the heading), `vault_pill_sentence` (3 lines).
Not finished when this landed: `right_dock_unheld`, `lag_idle_blamed`, `lag_steps_unfiltered`, `dock_host_not_synced` (the queue was still running behind the
3D lanes' use of the window); their guards are unproven by a mutant. `dock_host_not_synced` guards the blank domain sheet this lane's own drive found
and fixed once (the domain tab drew no dock until `_sync_dom_host_visible()` was called after a no-op mount).

`par_test.py` on the rebased tree: 7 464 passed, 0 failed (no Rust changed).
