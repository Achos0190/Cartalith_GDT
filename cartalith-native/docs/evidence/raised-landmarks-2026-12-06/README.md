# Raised cultural landmarks in the shell (Ruling IW CL-5, 2026-12-06)

Drive: `godot-project/tools/raised_landmarks_drive.gd`, run through `tools/fennara_drive.py --shell desktop|phone`
(desktop 1600 x 900; phone 450 x 975 at density 1.094, touch), dll built from the CL-5 tree, two app worlds
(seed 234476 and 483920, 512 x 328 at 800 km, the app's `params::defaults`). Each run: year 0 recorded, the cursor
moved to year 30, a battle drawn 10-20 on the first Tomb's cell between every faction, the landmark pass, frames at
x1 and x4, then a real click (desktop) or tap and hold (phone) on one of each kind. Logs: `drive_*.log`.

## What held

- R1: Temple, Tomb, Monument and Pilgrimage site listed buildable on both forms (the hidden switch is on in the app).
- R2, placed per world (desktop and phone agree): 234476 Temple 3, Tomb 9, Monument 1, Pilgrimage site 2;
  483920 Temple 1, Tomb 4, Monument 1, Pilgrimage site 1.
- R3 desktop: a click selects the Temple and the Tomb and the landmark card shows the kind (`Temple`, `Tomb`) and the
  causal chain, first line the cause (`raised by Veldmark (Sky Pantheon) for ...`; `Ashghalrest founded Abedomarmarch
  (a generated name, drawn from Korrath's names; the world records no persons)`, founding year -602). Frames
  `desktop_*_card_*.png` (opened and read). Pilgrimage site on 483920 likewise.
- R3 phone: a tap selects the Temple, the Tomb (and on 234476 the Pilgrimage site), and the hold card names it by its
  link name (`Rename Temple near Sahmirashrest...`, `Rename Tomb of Ashghalrest...`). Frames `phone_*`.

## Found on the way (fixed in CL-5)

- A Precinct temple stood 239 m *below* its surroundings on 234476: patron demand alone outweighed the rise. A Precinct
  now requires ground above its surroundings (`pool_temple`, test `no_temple_without_its_cause`, mutant killed).
- On 483920 no temple placed: every one of the 8 best cells kept per patron lay in one 6 km ring already taken.
  `KEEP_PER_GROUP` is 256 (one placed).

## Found, not fixed (rows in `OUTSTANDING_WORK.md`)

1. **A Monument is never drawn as its own pin.** It shares its battle's cell with the Historic battlefield (an overlay,
   by design), and the map's declutter (`map_overlay.gd::_declutter_set`) hides one of two pins on one cell at every
   zoom (x4, x16, x64 measured). It is reached through the context card's Select list. The same holds for a Pilgrimage
   site whose base outranks it (desktop 234476, phone 483920 failed R3 for that reason) and, before this work, for a
   Shrine on its Spring.
2. **The phone has no landmark inspector card**: the hold card lists rows (Select, Note, Rename, Change kind) but no
   causal chain, so the chain is desktop-only today.
3. The context card heads a landmark `(unnamed) · landmark` instead of its link name (frame
   `desktop_234476_card_tomb.png`; pre-existing).
4. On desktop, a synthetic click right after a zoom sometimes reached no handler (no `landmark_selected` at all); the
   drive clicks again, as a user would. Not reproduced by hand.
