# Landmark pins on one cell, the phone's causal chain, the card's landmark name (2026-12-06)

The three rows Ruling IW's drive left (`../raised-landmarks-2026-12-06/README.md`, "Found, not fixed" 1-3).

Drive: `godot-project/tools/raised_landmarks_drive.gd` (R1-R6), the real shell, dll built from `f501566b` (no Rust change),
worlds 234476 and 483920 (512 x 328 at 800 km, the app's `params::defaults`). The battle is now drawn on the claimed land
cell farthest from any settlement or landmark, so its Monument tests the shared cell and nothing else.

| Form | How | 234476 | 483920 |
|---|---|---|---|
| desktop 1600 x 900 | `fennara_drive.py --shell desktop` | 33 ok, 0 FAIL | 33 ok, 0 FAIL |
| tablet 1700 x 1000, touch, density 1.0 | `--shell tablet` | 25 ok, 0 FAIL | 25 ok, 0 FAIL |
| 1280 x 800, touch, density 1.0 | a private launcher copy | 45 ok, 0 FAIL | 45 ok, 0 FAIL |
| phone 393 x 852, touch, density 1.0 | a private launcher copy | 45 ok, 0 FAIL | 45 ok, 0 FAIL |
| phone 1080 x 2340, density 2.8125 | `vp_drive.py` (SubViewport host) | 45 ok, 0 FAIL | 45 ok, 0 FAIL |

1280 x 800 at density 1.0 is 800 dp on its short side, under the 900 dp line (Ruling EG), so the shell boots it as a
PHONE; it ran the phone legs. The tablet form proper is fennara's 1700 x 1000.

Logs `drive_<form>_<seed>.log` (the 1080 runs: `drive_vp1080_<seed>_stdout.txt`).

## What each check measures

- **R4** a Monument and a Pilgrimage site, each on the cell of the landmark it reads, are drawn and picked at their own
  drawn head (the tilted heart, `PinMarker.geometry`) and EVERY other landmark on that cell is drawn too: the Monument at
  x4 and x16, the Pilgrimage site at x16. At x4 a Pilgrimage site is thinned by the town pins round it on every form
  and both worlds (logged with the thinning pins: a capital 6 canvas units off, hamlets 4 units off), the declutter's
  ordinary rule (settlements outrank a cultural landmark, Ruling FF). Frames `desktop_234476_x16_monument.png`,
  `desktop_483920_x16_pilgrimage_site.png`, `phone_234476_x16_pilgrimage_site.png` (opened: two pins tilted into a heart).
- **R5** the card heads the landmark `<link name> · landmark` (desktop click, tablet hold), the phone hold sheet's title is
  the link name, and no `(unnamed) · landmark` is on screen. Frames `desktop_234476_card_monument.png`,
  `tablet_234476_card_pilgrimage_site.png`, `phone_234476_card_monument.png`.
- **R6** phone: the hold sheet offers "Why it is here" (44 dp on both axes: 487 x 115 px at unit 2.62 on the 1080 host),
  and a real tap on it opens the right sheet holding every line of the chain, the cause on screen, the kind and class.
  Frames `phone_234476_sheet_monument.png`, `phone_483920_sheet_tomb.png`.

## Mutants (exact literal, restored in `finally`; `mutant_*.log`)

| Mutant | Run | Result |
|---|---|---|
| rule 3's `continue` disabled (`map_overlay.gd::_declutter_set`) | desktop 234476 | KILLED: R4 monument, R4 pilgrimage_site |
| `name_landmark_hits` not applied (`ContextBroker.build_request`) | desktop 234476 | KILLED: R5 temple, tomb (`(unnamed) · landmark`) |
| the phone row's `DccTheme.is_phone()` gate false (`GlobalTools._landmark_rows`) | phone 393 234476 | KILLED: R6 for every kind |
| line picks not sorted after markers (`hits_at`) | phone 393 234476 | KILLED: R5 temple, monument, pilgrimage_site (title "River (order 1, ...)") |
| the same-anchor axis tie-break off (`hits_at`) | 1280 x 800 234476 | KILLED: R5 pilgrimage_site (title "Temple near ..."), R6 |

The first version of R4 let the rule-3 mutant SURVIVE: with the rule off the walk kept the Monument and hid its
battlefield, so "the Monument is drawn" held. R4 now requires every landmark on the cell drawn.

## Existing probes, run before and after (desktop unless named)

Each red set below is the same on `HEAD`'s three files (`LMPIN_BASE`) and on this change: `_fanring` (M), `_townpins`
(P1, P4), `_ctxpicks` (WY, RV), `_ctxbroker`, `_ctxcard`, `_ctxphone` (phone), `_cl11`, `_edfc` desktop and phone (fixture
packs and row lists). Green on both: `_cl1nudge`, `_lmsize`, `_pinicons`, `_ctxtablet` (tablet), `_cl23` (desktop and
phone), `_ms5b` (phone). `_declutter_probe` is red on `HEAD` (B7, C1, C6, X1, X2; `declutter_probe_desktop_HEAD.txt`); it now
restates rule 3 (B1 counts places, B2, B7, C2, X2 and `_brute` leave same-cell pairs out) and shows the same red set and
no other (`declutter_probe_desktop_after.txt`). Row in `OUTSTANDING_WORK.md`.
