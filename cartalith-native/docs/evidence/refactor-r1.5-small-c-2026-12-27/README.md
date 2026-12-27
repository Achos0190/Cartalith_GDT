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
- Two checks were already red, both probe faults, both fixed: see section 5.

## 2. Credits

`credits.gd` gives gdext's source addresses (MPL-2.0) and the recounted dependency licences; `PROVENANCE.md` agrees.
`_credits_probe` red on the old file (4 pass, 3 fail), 7/0 on desktop, tablet and phone. `cargo deny check licenses` ok.
Credits also carry the Godot engine's licence and the notices and licence texts of its third-party parts (104 parts, 19
texts), asked of the running engine; 10/0 on three forms, 4 red on the old file, opens in about 0.3 s on this computer. Seen,
not changed: the MIT/BSD notice texts of the Rust crates are not reproduced.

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

## 5. Second pass

**The offer behind the Waiting list (app).** A rebuild that leaves rows waiting turned the Context panel to Waiting and hid
the assistant's card. While the offer stands on the Ask tab in view, the list now opens behind it; the status line and the
WAITING tab say so. Not switching was chosen over a second copy of the offer on the Waiting list: less code, one offer.
`_llmundoregen_probe` now asks that the card is drawn and presses the offer with a real click: desktop 42/0, tablet 44/0,
phone 37/0; old shell 16 red. `_regenflow_probe` legs waiting, beside, form, rest, words: 133/0 (desktop), so the list still
opens by itself elsewhere.

**Two checks red before.** `_nwlook --wleg tab` on touch forms: probe fault (number fields take no focus until tapped, so
there is no Tab order; the leg now holds that). `_nwcard_probe` "imperial-seat toggle stays hidden": probe fault (the phone
card carries the Generation section since `1e9e72ca6`).

## Not run

No device, no app build, no Rust tests (no Rust edit), no other probes than those named. The mutant for `_legacyimport`'s
control and for the pop-out probes' window count were not written.

## Lines for STATUS.md and OUTSTANDING_WORK.md (not edited here)

- Done, to move: the New World tablet-200 % line and the 393-wide phone line; the palette-switch line; `_claimsabsent`;
  `_llmundoregen`; R6; R48; "Older red probes, not diagnosed"; the `credits.gd` half of the two-upkeep-rows line (wgpu
  stays open).
- To add: nothing further.
- STATUS.md: New World stacks its columns where two do not fit; Credits recounted (262 packages, 20 own).
