# Label manager LM-3 to LM-6 (Rulings JK and JL), 2026-12-08

Built against `LABEL_MANAGER_SCOPE.md` at its approved defaults (Ruling JK: Q1-Q13 as drafted; LM-7 later), with
Ruling JL (mountain ranges in their own category: larger, spaced capitals, a halo) and two LM-2 leftovers (the sort
choice, Q12/D9; keyboard navigation, D10).

## What each milestone delivers

- **LM-3 style.** `label_bridge/style.rs` (`LabelStyleStore`, `StyleDoc`, `resolve_row`, `apply_case`, `range_default`)
  and `label_bridge/style_api.rs` (`label_style_state`, `label_style_set`, `label_style_reset`, plus the row keys the
  renderer reads). Global and per-category font (Default, IBM Plex Mono, Fira Code, Fira Sans, Cinzel), size, colour,
  halo, case, spacing and italic. Precedence: the label's own edit, then the category, then global, then the range
  default (JL), then the class slot. A class category's size, halo and spacing are written into the shared typography
  slots, so the CARTO dock's dials and the window are one source (Q4). Slider drags are one undo step
  (`annotation_stream_begin`/`_end`), and every write is an `anno_scope` step whose snapshot carries the style and the
  typography. Saved per world as the `style` member of `annotations/labels.json`, written only when something is set.
  In the shell: `map_overlay.gd::_label_font_for` resolves the two new faces; river and settlement names draw the style;
  the dock's dead Font and Case rows became "Font, colour and case: Label manager", which opens the Style column.
- **LM-4 tablet and phone.** On the tablet, the phone and a desktop too narrow for three columns (DEFAULT_SIZE.x + 40
  in UI units; UI scale 1.5 on 1600 px), Labels and Style are two 44 dp tabs. The tablet window is not modal. On the
  phone a tapped row's verbs sit in one action line under the list, the rows carry none, and the list head and the bulk
  bar wrap (`HFlowContainer`): before that, the head (477 px) widened the whole window off a 393 or 450 px screen.
  The window is in `REPRESENTED_WINDOWS` and `LAZY_WINDOWS` (`represent_capture`/`represent_restore`: scope and tab).
- **LM-5 placement grid and Lock.** Landmark and settlement names: a 3 x 3 grid of places plus Automatic. The chosen
  place is tried first and Automatic's order is the fallback (`PLACE_SIGNS`, the settlement plan, the live cull's
  candidates). Lock records where each label of the category is drawn (`label_draw_state` box centres). The render rows
  put a locked label there, the live pass treats it as placed by hand, and `labels_generate` prunes records whose key
  has gone.
- **LM-6 line offset and other places.** River, lake and range names: an offset in em (positive above the line,
  negative below) and "Try other places along the line". `cartalith_civ::labels::line_label_layouts` returns the
  distinct places along a line in rank order (the first is `line_label_layout`'s answer), and the shell tries up to
  `LINE_OTHER_PLACES` (12) of them.
- **LM-2 leftovers folded in.** A-Z and Weight sorting in the list head (Weight puts the generator's heaviest first and
  falls back to the name). Up, Down, Home, End, Space, Enter, Ctrl+A and H in the list; a focused text field, picker or
  slider keeps its keys.

## Probe: `godot-project/tools/lm36_drive.gd`

Windowed, real input, scratch APPDATA (`fennara_drive.py`), every leg on every form. Final run on the rebased tree:

| form | launch | checks | fails |
|---|---|---|---|
| desktop 1600 x 900 | `--shell desktop`, LM36_MODE=desktop | 37 | 0 |
| desktop at UI scale 1.5, text size 150 % | `--shell desktop`, LM36_MODE=scale | 41 | 0 |
| tablet 1700 x 1000 | `--shell tablet`, LM36_MODE=tablet | 41 | 0 |
| phone 450 x 975, density 1.094 | `--shell phone`, LM36_MODE=phone | 46 | 0 |
| phone 393 x 852, density 1.0 | `--shell phone_393` (new form in `fennara_drive.py`) | 46 | 0 |

The 1080 x 2340 form at density 2.8125 was tried (`phone_6t`, since removed). This PC's screen is 900 px tall, so the
window did not open at that size and the menu rows fell off it. The two phone sizes above were run instead.

Frames were opened and read. The copies here are `desktop_region_cinzel.png` (region names in Cinzel),
`tablet_settlement_bl.png` (settlement names below-left, ranges in spaced capitals with a halo),
`scale_touch_style.png` (the narrow desktop's Style tab), `phone_touch_style.png` and `phone_phone_actions.png` (the
phone's action line with the wrapped head and bulk bar). Logs are in `logs/`.

Two defects were found by the probe and fixed. (1) At UI scale 1.5 the style column ran past the right edge of the
window, so its pickers could not be reached: the window now takes the tabs. (2) On the phone a selected row widened the
window to 561 px on a 450 px screen: the list head and the bulk bar now wrap.

## Digests and the old save

- With no style set, the line-label digests (`line_labels_drive.gd`, desktop, x1/x4/x16, ON/OFF and the view arm) and
  the cull dump (`labels_cull_dump.gd`, 16 lines) are identical to the base `4ee48650` **once Ruling JL's range default is
  switched off** (a scratch build with `range_default()` empty: all 8 digests equal). With it on, the range names change,
  as the owner ruled: a world with no style draws its ranges in spaced capitals. The cull dump is identical with JL on.
- The old save (a copy of 51203) re-saves `annotations/labels.json` byte-identical: 288 bytes, sha256 `3b154d4b...`, no
  `style` key (`lm_fix_drive.gd` oldsave, 9 checks).

## Mutants

Shell (`gd_mutants.py`): an exact literal replace that occurs once, made in the scratch copy, one launch on the form and
legs it aims at, restored in `finally`. **39 mutants: 37 KILLED, 2 SURVIVED** (`mutants.txt` has each verdict and the
superseded first attempts). The two survivors: **L4** (a locked row culled like a generated one), because a regenerate of
the same world leaves region names where they were, so the check cannot tell; and **F3** (the phone action verbs' 44 dp
minimum dropped), because the button theme alone already gives them 44 dp, so the explicit minimum is not load-bearing.
L5 was strengthened during the run to read the category's lock flag as well, and re-run alone on the desktop
(`logs/probe_lock_L5.log`, 5 checks, 0 failing).

Rust (`rust_mutants.py`, `rust_mutants2.py`): 12 mutants, all KILLED. They cover the range default (JL), an old
`labels.json` writing `style: null`, the class-size restamp, class ink counted as an own colour, a repeated place along
a line, the offset sign, the three precedence tiers, and three lock-record mutants. J1 (the range default in the shell) is
also turned red by the JL-off scratch build.

Checks with no mutant of their own: S0 and K2 are preconditions (the world has region rows; a row to start from). S2 is
the engine's font list (the S3 mutant removes the write). S4, S8 and S11 are the engine's undo label, restamp and
snapshot: covered by the Rust restamp mutant and the S9 mutant. V1 (style reopens) is covered by the Rust round-trip
test's `skip_serializing_if` mutant. The lock records are covered by `a_lock_records_points_and_an_unlock_or_prune_drops_them`
and its three mutants. The shell's use of a lock is not.

## Tests

`cargo test --workspace --no-fail-fast` after the last rebase: 10 444 passed, 0 failed.
New Rust tests: `other_places_along_the_line_follow_the_first_in_rank_order`, `a_middle_on_the_grid_is_one_place`,
`a_positive_offset_sets_the_name_above_its_line_and_a_negative_one_below` (cartalith-civ);
`a_generated_rows_class_ink_is_not_an_own_colour`, `a_class_size_write_restamps_the_generated_rows`,
`the_label_style_member_round_trips_and_an_old_document_is_unchanged`,
`a_lock_records_points_and_an_unlock_or_prune_drops_them`, and the style store's tests (cartalith-godot).
