# Independent check of R1.5 small shell rows, batch c (2026-12-27)

Branch `r1.5-small-c`, `0025ffd60..384915437`. Verdict: **pass with notes**. No product code was changed.

Runs were on copies of the project (branch, base, mutants) with a fresh `APPDATA`, each windowed run holding
`C:/cw/.win_lock`. The library was the one in `C:/cw/r0-target` (no crate differs from `0025ffd60`); nothing was built.
Scripts in `tools/` are kept as run; their paths point at the scratch copies, which were removed.

## 1. Scope

No `.rs`, `project.godot`, `.import`, `.uid` or Cargo change. Every touched script and `shell/app.gd` parse-check clean.
Nothing reaches generation.

## 2. New World window (`tools/_fx08cv_nw.gd`, `matrix.sh`; base beside branch)

- 11 forms: typing seed, width, grid width and grid rows with real clicks and keys shows the value and commits it; the
  fields are inside the window; a typed, uncommitted seed survives each resize and `request()` returns it.
- Base fails at tablet 200 % (both sizes) and 393-wide phone; the branch is green there.
- Still red on branch **and** base: the main window shrinking under the open dialog leaves it partly off screen until it
  is reopened (desktop 100/150/200 %, tablet 150/200 %); a phone narrowed to 340 puts Create outside (content is 392).
- Width sweep at tablet 150 %, 720 high: 1230-1260 px is classed phone and the content (724) is 3 to 19 px wider than
  the window. Not from this branch: at 1250x720 base lays 732 in a 715 window, the branch 724 (the base sweep itself
  crashed twice with signal 11, so this was measured as a single opening).
- Readability (ink against background in the frame): typed fields 7.2 to 15.6:1, labels 6 to 10:1, faint captions
  ("Cell size", "Aspect", section heads) 2.3 to 3.8:1 from the unchanged `text_faint` token. Same counts on base.

## 3. Palette

`tools/pal.py`: no two tokens of either palette share a colour with alpha any more. The remaining same-RGB pairs
(`bg`/`hud_scrim`, the line/border trio, the accent washes) are same-RGB in the other palette too, so the reverse
lookup is unaffected. There is no custom-palette path. No theme code keys on the old hex values.

## 4. "Undo and regenerate" offer (`tools/_fx08cv_offer.gd`)

Real clicks: desktop 21/21, tablet 21/21, phone 12/12. The offer is drawn and pressable, the waiting rows are reached by
the WAITING tab (phone: by closing the assistant), and with no offer the list comes to the front again. A manual Generate
while the offer stands also leaves the list behind it; the status line says so.

## 5. Credits (`tools/_fx08cv_cred.gd`)

- Recounted from `Cargo.lock` with `cargo metadata --offline --locked`: 262 packages, 20 own, 242 other, 222 non-dev,
  214 permissive, 8 MPL-2.0 (the gdext crates), no GPL-only. Matches. The gdext address matches the crates' metadata.
- Opening: call 128 to 132 ms, first frame at 280 ms, longest frame 147 to 151 ms (debug library, this computer).
  Finger swipes scroll it on tablet and phone, the wheel on desktop.
- **Note:** the new sentence "The ones whose licence asks to be named are listed below" overclaims. MIT, BSD and ISC
  also ask for their notice, and those crates' notices are not reproduced (the builder's README says so).

## 6. Bookmarks

`menuwire` green on the branch, red with the old `menus.gd`.

## 7. Probe strictness

Old fault or an equivalent put back in a copy (`tools/mut.py`; sources restored and compared):

| Mutant | Probe | Result |
|---|---|---|
| old `dcc_theme.gd` | themeflip collide, flip | red |
| old `menus.gd` | menuwire | red |
| old `credits.gd` | credits | red |
| old `new_world_dialog.gd` | nwlook fit, tablet 200 % and phone | red |
| old `right_dock.gd` + `app.gd` | llmundoregen desktop, tablet | red |
| every popup made native | popout_settings, popdlg | red |
| Create no longer asks | projpath | red |
| context tabs not saved | pc10modules | red |
| metropolis toggle hidden | nwcard phone | red |
| **exit card's answers hidden** | backnav desktop, phone | **survived** (30/0, 29/0) |

**The survivor is a weakening.** `_backnav_probe.gd` now measures only visible buttons for the 44 dp floor, but still
reads the answers' texts from all buttons, hidden ones included; with every answer hidden only the header's cross is
measured. Filtering the text list by `is_visible_in_tree()` in the phone pass turns the mutant red (24/5) and stays
29/0 on the real card. The desktop pass never checked visibility, before or after.

`_nwlook` tab leg on touch forms now returns after checking that the number fields take no focus: no Tab order is
checked there, which there is none of. The other changed probes are as strict or stricter.

## 8. Regression

Green on the branch: nwcard, nwclip, nwtablet, nwsync desktop (124), window_least, menuwire, guitext x3, widthfloor,
themeflip x3, llmapply x3, pc6 phone, tabrefit, llmundoregen x3, credits x3, regenflow x3, ms1swap quiet, backnav x2,
asstfix x2, popdlg, popout_settings x4, legacyimport, projpath, pc10modules, claimsabsent.

Red, and the same on base (not from this branch):

| Probe | What |
|---|---|
| nwsize phone | "Village seeding stays hidden on the phone", then a script error |
| vfy_nw32 desktop, tablet | "villages toggle hidden by default" |
| newworld_rules | 10 failing lines (`geology_karst`, `geology_carve` and others), then hangs |
| pc6ask desktop, tablet | 7 and 4 failing checks |
| phoneclose | Window > Layers, a tap on Close does not close it |
| phonescroll | 5 failing lines in the map right sheet, then hangs |

`popout_settings` desktop needs `docs/evidence/quick-bar-2026-10-26/prior_cartalith_settings.cfg` beside the copy
(183/0 with it).

## Not run

`newworld_sync` tablet and `newworld_items` to completion (no failing check in the first 300 s of each). No device, no
app build, no Rust test, no light-theme frame review by eye (contrast by script only).
