# Verify: Generate asks which newer rules an older project takes (R1.5 province lines, head 3b080f966), 2026-12-24

Verdict: **MERGE AFTER** the first two faults below (and the GT-func list row) are mended. Nothing was changed in the
builder's code; this folder holds only my scripts and logs. Branch `r1.5-province-lines-verify`.

## What held (all by real input on the real shell unless marked "engine")
- The owner's case, seed 51203 / 12 000 km / whole world / Classic, key absent and an explicit 0 (`logs/drive_own_*`, `drive_unt_*`):
  Ctrl+R asks one box (borders), ticked. Ticked: friction 0.6, 6 curved lines. Unticked: friction 0, 0 curved lines (raster
  line), saved file holds `civ.border_friction` 0 and `rules_left_old`, reopened the question comes back unticked, then ticked
  gives curved lines and no further question. Painted cells and the renamed town are kept (same counts as a plain save).
- A 2026-12-21 project with every kind of user data (`populated_2026-12-21.ctl`, rules stripped to make it old, `logs/keep_*`):
  the inventory (frozen town, icon, label, journey, pins, colour paint, vault, timeline, sculpt draft, forced lakes) is the
  same after "none ticked" and after "all ticked"; waiting list as with a plain Generate.
- Each box alone, 09-24 and 09-28 fixtures (`logs/matrix_a.txt`, engine through `app.take_rules`): exactly the rules the box names
  change, no other; one undo restores every setting. Every rule of today is in one box (Rust test); the 12-21 file asks nothing.
- New World with an old project open: no question, today's rules (0.6, rough routing, city-states), project made today carries
  neither list and asks nothing (`drive_nw_28`). Menu, Ctrl+R, dock button, a dock toggle that generates again: all ask; Cancel
  and Escape change nothing (desktop, tablet, phone). The builder's own drive passes on tablet and phone (`drive_rq_*`).
- Tests: `cargo test -p cartalith-godot` all green (76+1635+... see log lines), `-p cartalith-engine --test layering` 13/13,
  GT-save io and app route green, GT-has OK, the word check (`gui_text_words`) green, clippy has nothing on the changed lines,
  parse-check 0 errors on all 9 touched `.gd`.
- Mutants, all killed: M1 by-hand rule asked again, M2 answer forgotten, M3 box loses a rule, M4 save drops the lists (Rust tests);
  S1 `take_rules` ignores the unticked boxes (headless matrix: 94 settings change); S2 `_regenerate_live` never asks (drive red).
  (A first S2 run was void: the drive reuses its scratch root, so the mutant was never copied. Re-run after deleting the root.)

## Faults (steps in the report; logs and pictures here)
1. **Dark theme: an unticked box is invisible** (desktop `pics/unticked_light_dark.jpg`, phone measured on `phone_q_after_reopen`).
   After "leave it" and reopen, the owner's dark card shows a bare label, no tick box. Light shows a grey square.
2. **Owner's one-box card cuts the sentence** on desktop (`pics/desktop_light_card.jpg`): list viewport about 150 px, content taller,
   so the line under "Borders follow the land" is clipped and a scrollbar appears.
3. **One undo does not restore `peak_m` after the land box** (`logs/peak_a.txt`, 09-28 fixture: 4000 -> 4898.1, undo leaves 4898.1,
   `peak_auto` back to false). The run derives it; the undo group only holds the written rules.
4. **A refused run leaves the ticked rules written** (`drive_fail_28`: VRAM refusal, 93 settings changed, friction 0.6, map old,
   no question again). Not "a run that fails puts them back". Only this refusal was tried; a failed worker run was not.
5. **GT-func red**: `_func_shape_list.txt` lacks `WorldGen.rules_question` and `rules_answer` (this lane) and `drawing_key`
   (older, commit ef5f20291) (`logs/gt_func_desktop.log`).
6. Low window: the 8-box card is 546 px high and is not shrunk; at 1280x500 the answers are cut, at 420 unreachable (`drive_low_*`).
   720 px and up is fine. Older design (same list cap), made taller by the new list.
7. Minor, not told: on the 09-24 fixture a ticked "land" leaves `passes.glacial` (doubted) alone while the sentence says glaciers.
   The card never says when a rule was left out as unsure.

## Not run
Item 6 (opening with the build before): no second build made; by reading, an older build ignores the two list keys and drops
them on re-save, so unticked boxes come back ticked, nothing else is lost. Item 5 with the real assistant. A worker run that
fails (only the VRAM refusal). The tablet/phone owner case with unticking (tablet and phone ran the 09-28 fixture). Full suite.

Contrast: my pixel metric reads thin small text low (token check: `text_dim` on panel 5.92 dark, 4.90 light; box names in accent
4.52 light); the looked-at frames read well except for faults 1 and 2.
