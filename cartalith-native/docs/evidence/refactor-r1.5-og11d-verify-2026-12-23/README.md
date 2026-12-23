# Check of OG-11d (lake over the date line): not ready to merge

2026-12-23, branch `r1.5-og11d-verify`, on `92b415a8e`. Older build: the release library of `826e3a8b0`. Nothing repaired.

## Faults

1. **New: a user's lake name is lost, or lands on another lake, when a change of the world is taken back.** `follow_lakes` files an edit
   again under the lake its anchor stands on and forgets where it was filed. When two lakes run together for one labelling run and
   part again, the edit stays with the wrong lake, or waits on no label. It holds for planets, regions and older projects alike.
   Steps: name every second lake, move the sea level by 0.05, "generate again", make labels, move it back, "generate again", make labels.
   - Seed 2 (1 024 x 512): the name of the lake at 210,220 is on the lake at 315,110, 150 cells away. It is not in the list of waiting edits.
   - Every lake named, sea level +-0.02 and +-0.05, 12 planets: in 12 of 48 runs one or two names were on no label afterwards.
   - The older build: 0 of 16 with every second lake named (`there_and_back.txt`; its other leg was stopped early, no loss until then).
   - Smallest case: `tools/attacks.rs`, V1 (a pond of 4 cells named, joined with a lake of 20, parted: the lake has the pond's name).
2. **New, small: Reset does not always hold.** Two halves named apart lie whole after a turn; Reset of the one label brings the other
   half's name at the next run (V3). A side reset while the other side's label is culled gets the name back later (V4).
3. **New, small: after "Center landmasses" a waiting edit is listed nowhere.** `regenerate_unfitted` leaves early unless the world was
   generated again; the README of the step says such an edit is listed.
4. **Two of my four mutants stay green** (`mutants.txt`): the "same spot first" order, and a waiting lock written over another lock.

## What holds

- An older project (3 planets, 24 lakes, each renamed, moved, hidden or sized): every label row and drawn row the same as in the older
  build, also after a save by this build and a second opening (`run.txt`).
- Ten regions, 7 with lakes: no row differs, plain, edited, reopened and generated again.
- A project of this build opened and saved by the build before, then opened here: every edit on its lake; the lakes are counted the old
  way from then on. The older build itself shows such edits on no label where a name differs, but keeps them.
- "Center landmasses" a second time does nothing (offset 0). The older build lost 7 and 6 edited labels at the first turn, this one none but
  a hidden half, whose lake is shown whole. The turn and a generate empty the undo list, so no undo crosses them.
- World's name style (read, not run): older. Names, moves and hiding are stored and come back with the old style; locks are dropped for good.
- Read: no other store (vault, landmarks, search, exports, assistant) is keyed by a generated lake's name.
- Tests: civ and engine 2 055, godot 2 571, 0 failed. GT-save, both routes, 5 of 5. Clippy: nothing on a changed line.

Not run: the full suite, the windowed app, locks in the app, a label undo across a sculpted lake.

Tools: `tools/run.sh <out> <older dll> <this dll>`; the leg `wide` (add a fourth argument for every second lake); `attacks.rs` goes in the test module of `lake.rs`.
