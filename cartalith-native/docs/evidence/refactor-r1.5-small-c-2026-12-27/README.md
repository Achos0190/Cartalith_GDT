# R1.5 small shell rows, batch c (2026-12-27)

Branch `r1.5-small-c` off `claude/codebase-refactor` (`0025ffd60`). GDScript and one paragraph of `PROVENANCE.md`; no Rust,
no generation change. The library was built from `0025ffd60` (`cargo build -p cartalith-godot -j 3`, target `C:/cw/r0-target`).
Windowed runs under a fresh `APPDATA`, each holding `C:/cw/.win_lock`. Runner and mutant scripts: `tools/`.

## 1. New World window

| Form | Before (old dialog, new probe) | After |
|---|---|---|
| Tablet 1180x720 and 1280x800 at UI 200 % | red: content 748 in a 590 to 640 window; the longest seed needs 78 of 40 | green |
| Phone 393x852 at 100 and 150 % | red: content laid 0..400 in a 393 window | green |
| Desktop 1600x900, tablet 100 and 150 % | green | green |

Frames for the owner: `before_after_tablet200.png`, `before_after_phone.png`, `after_tablet100_150.png`, `after_desktop.png`.

- When the preview column would get under 360 units it moves to the head of the settings' scroller, seed row first, and
  moves back when there is room.
- The phone window is narrowed again when its content's minimum falls after it is up (`_refit_width`).
- `_nwlook_probe` legs: `fit` on the 8 forms above 3/0 each, `restack` 11/0, `fold` at tablet 200 % and 800x1280 5/0.
- Mutants, all red: never stack; no refit; the narrow seed label on the phone only.
- Already red before this change: `_nwlook_probe --wleg tab` on the touch forms; `_nwcard_probe` "imperial-seat toggle
  stays hidden".

## 2. Credits

`credits.gd` gives gdext's source addresses (MPL-2.0) and the recounted dependency licences; `PROVENANCE.md` agrees.
`_credits_probe` red on the old file (4 pass, 3 fail), 7/0 on desktop, tablet and phone. `cargo deny check licenses` ok.
Seen, not changed: the Godot engine (MIT) is not credited, and MIT/BSD notice texts are not reproduced.

## 3. Palette switch

Two pairs in the light palette shared a hex, which the value-to-token reverse lookup cannot undo. `raised` and `stale`
moved by one unit (neither is from a canvas). `_themeflip_probe` now wants an exact round trip: red on the old palette,
flip 5/0, collide 54/0, boot 7/0 after.

## 4. Older red probes

| Probe | Verdict | Result |
|---|---|---|
| `_backnav` | probe: the exit question is the shell's card now | desktop 30/0, phone 29/0; two mutants red |
| `_menuwire` | **app**: "No bookmark in this world" was greyed with no reason; fixed | 0 of 608 |
| `_asstfix` (phone) | probe: phone buttons are capitals | 16/0 |
| `_popdlg` | probe: Godot lists window id -1 from boot, with no scene of ours | 98/0 |
| `_legacyimport` | probe: the far-from-marks control sat inside a long name | pass; the old script error did not appear |
| `_projpath` | probe: Create now asks about unsaved work | 35/0 |
| `_pc10modules` | probe: read `user://` where the run set `CARTALITH_CONFIG_PATH` | 233/0 |
| `_popout_settings` (R48) | probe: window id -1; since PC-6 the assistant's window is `open_window()` | desktop 183/0 (setting off), 70/0 (on), tablet 40/0, phone 40/0 |
| `_claimsabsent` | probe: every faction had one province, so no line was right (Ruling HR) | 54/0 |
| `_llmundoregen` | probe: bar 200; phone window taller than the monitor; offer hidden after a rebuild | desktop 40/0, tablet 42/0, phone 37/0 |

### One thing for the owner or the assistant lane (app behaviour, not changed)

"Apply and regenerate" that leaves rows waiting turns the Context panel to **Waiting** (`DccApp._look_at_waiting`), which
hides the assistant's card and its "Undo and regenerate" offer until the person returns to Ask. The probe's earlier
"offer is on screen" checks read rectangles only, so they pass on the hidden card.

## Not run

No device, no app build, no Rust tests (no Rust edit), no other probes than those named. The mutant for `_legacyimport`'s
control and for the pop-out probes' window count were not written.

## Lines for STATUS.md and OUTSTANDING_WORK.md (not edited here)

- Done, to move: the New World tablet-200 % line and the 393-wide phone line; the palette-switch line; `_claimsabsent`;
  `_llmundoregen`; R6; R48; "Older red probes, not diagnosed"; the `credits.gd` half of the two-upkeep-rows line (wgpu
  stays open).
- To add: the Waiting-tab behaviour above; `_nwlook --wleg tab` on touch forms; `_nwcard_probe`'s imperial-seat line;
  the engine's MIT credit in `credits.gd`.
- STATUS.md: New World stacks its columns where two do not fit; Credits recounted (262 packages, 20 own).
