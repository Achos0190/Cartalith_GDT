# Independent check of `e971410d4` (R1.5 small shell rows, batch d), 2026-12-27

**Verdict: PASS with notes.** Rows 1 to 4 and 6 hold, no probe assertion was weakened, no generation code changed (the diff
against `391a68b49` is GDScript and evidence only). No new probe red. **One new fault from the row 1 fix** (below), narrow,
worth a follow-up.

## Setup
Own scratch copies `C:/cw/vsd_s` (final), `vsd_b` (base shell), `vsd_m` (mutants). Extension built fresh from the branch
(`cargo build -p cartalith-godot -j 3`; the Rust is identical at base and head). **The builder's runs used a dll built at 00:15,
older than the date-line naming commits already in its base**; the reruns below on a fresh dll agree with them.
`tools/run.py` (fresh `APPDATA`, window lock per run), `tools/batch.sh` (forms), `tools/mut.py` (mutants).

## New fault: a half-typed seed is thrown away when a shrink restacks New World
`app.gd::_fit_open_dialogs` resizes the dialog, `new_world_dialog.gd::_fit_columns` then moves the left column
(`_set_stacked`), which holds the seed box. The box loses the keys and shows the old seed; Create would use the old one.
`tools/_vsd_resize_probe.gd --wleg seed`, typed `123456789`, not committed:

| Window | Final | Base |
|---|---|---|
| desktop 1600x900 to 700x600 | **lost** | kept |
| tablet 1280x800 at UI 150 % to 900x700 | **lost** (also with the builder's `_nwlook_probe --wleg shrink --ui 1.5`) | kept |
| desktop to 1000x700, 960x540, 960x1040, 800x900; 800x600 at 150 % | kept | - |

With only the resize hook removed, the tablet 150 % case keeps the text, so the hook causes it. The README's and the doc
comment's "typed text stays" is false in this case.

## Other notes
- A temporary shrink is now written into the user's remembered dialog size (`--wleg saved`, to 900x640 and back): New World
  reopens 1020x604 (was 1020x780), Travel library 900x604 (was 1180x780); base keeps both. More than "does not grow back".
  Whether a restart uses the saved value depends on the dialog's minimum (`dcc_widgets.gd::_window_size_ok`); not run.
- The derived-value wrap (`_build_derived_panel`) has no check: with it reverted, `fit` at 320x720 still passes, same width.
- `PHONE_LAND_MIN_DP` is red-proved at 1230 px only; at 1260 the thumbnail change alone already fits.
- `_autopopulate_probe`: with one seed (4242), separate processes give 40 to 45 settlements on **both** base and final. Old,
  not investigated.

## App behaviour changes in the diff
All asked for or disclosed by the builder: the refit (every open embedded dialog, not only New World, and it pulls a
dragged dialog back on screen); no re-read of New World while open; four boxes carried over a form change; narrow card;
history thumbnail minimum 68 to 44 wide; landscape threshold 700 to 724; Layers Close outside the scroller (phone); toggle
gap ignores the pointer; Names off ends the label wait; the auto-populate line carries the rules note.

## Claimed probes, final commit

| Run | Result |
|---|---|
| `nwlook` shrink desktop / tablet / phone | 12/0 each |
| `nwlook` shrinkall | 4/0 |
| `nwlook` fit desktop, tablet, 320, 340, 393, 1230 and 1260 at 150 % | 3/0 each |
| `phoneclose` | 114/0 |
| `pc6ask` desktop / tablet / phone | 77/0, 73/0, 7/0 |
| `vfy_nw32` desktop / tablet | 0 failures |
| `nwsize` phone | fail=0 |
| `phonescroll` phone | 181/0 (535 s) |
| `newworld_items` | 70/0 |
| `popdlg` | 98/0 |
| `credits` three forms | 10/0 each (first try 8/2: my scratch copy had no `Cargo.lock`) |
| `backnav` desktop / phone / tablet | 30/0, 29/0, 30/0 |
| `newworld_rules` | 193 checks, **5 red, old** |

## Reds, base against final

| Probe | Base | Final | Old or new |
|---|---|---|---|
| `menuwire` desktop | 0 | 0 | - |
| `menuwire` tablet, phone | 1 each (`PenLinkChoice`) | the same | old |
| `autopopulate` desktop (run headless) | 6 of 82 | 4 of 82, the same four "equals Generate plus the passes by hand" | old; two Names-off reds fixed |
| `newworld_rules` (new probe on both) | 6 | 5 | old (the sixth was the hint, fixed) |

## Fixes reverted alone (`tools/mut.py`)
Red: resize hook (shrink, and shrinkall 41 of 69), re-read while visible (phone), villages not carried (tablet), narrow
layout off (340), thumbnail 68 (340), threshold 700 (1230), Close back in the scroll (2 of 114), toggle gap
(`phonescroll --only "MENU Window"`). Green: derived wrap (320), threshold 700 at 1260 (see notes). Not mutated: the
Names-off and hint-note fixes; base against final shows each.

## Probe edits
No assertion weakened or dropped to get green. `pc6ask`, `vfy_nw32`, `nwsize` as edited also pass on the base shell
(`pc6ask` desktop and tablet; its phone leg was not run on base), so those were probe faults. `newworld_rules`: karst and
carve moved to "on" matches `params::defaults` and `7b091d22d`; the hint check now pins order instead of one name, and the
put-back loop still asserts Lake water balance. `newworld_items`: now answers the unsaved card and asserts when it shows.
`phonescroll`: the start-point search is stricter; MAP at peek before the right sheet only removes a sheet lying under it.

## The five `newworld_rules` reds: one app fault, not the probe
`rules_question.rs::RulesAge::note`: a write equal to the value the project was loaded with is read as an undo. All five
follow from the untick in leg L5 not being recorded (the box's next state, the carry to the next world, and after a reopen).
**What a user sees:** open an older project, File > New world, Lake water balance is ticked; untick it, Create: the world is
made with it on, and New World shows it ticked again. **Smallest fix (by reading, not tried):** have New World's request
carry the box when the user toggled it, and write it in `engine_bridge.gd::generate` right after
`_restore_new_world_rules()`, where the loaded list is empty so `note` counts it. GDScript only.

## Elevation ramp swipe (phone, real touch events; `tools/_vsd_ramp*_probe.gd`)
**Yes, a swipe from a handle deletes the stop** (7 to 6), up or down, in the CARTO sheet's Colours and in the right sheet;
the sheet does not scroll. A swipe from empty bar leaves the stops alone and does not scroll either; the same swipe from the
label above scrolls (control). **It can be undone:** one history step. The undo chip restores it once the right sheet is
closed; with that sheet open the chip reports visible but lies under it and a tap does nothing; in the full CARTO sheet it is
hidden. `ramp_bar.gd` is not touched by this commit, so old.

## Other resize checks
Desktop: 31 dialogs with a field keep focus, caret and half-typed text (to 900x640). Tablet to 900x700 changes form and
closes six, the same on base (old). Phone rotation: final keeps the tick and the typed seed, base lost the tick. Tablet UI
150 and 200 %: `fit` passes on both.

## Not run
`newworld_sync`, `nwcard`, `nwclip`, `nwtablet`, `window_least`, `guitext`, `ms1swap`, `popout_settings`; no device; no cargo
test (no Rust changed).
