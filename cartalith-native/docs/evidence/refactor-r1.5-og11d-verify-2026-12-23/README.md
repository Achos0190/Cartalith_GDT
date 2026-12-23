# Check of OG-11d, second form (`1b65f576b`): ready to merge

2026-12-23. The first form was turned down; that check is below, unchanged. Older build: the release library of `826e3a8b0`. Nothing repaired.

**No edit was lost and none came to stand on another lake.**

- The failing runs again (`there_and_back2.txt`): 48 with every lake named, 16 with every second one, 16 of the leg `there`: all as they were.
- `chain`, 8 planets: eight random sea levels in a row, three turns between, saved and reopened half way, then the first sea level. Every
  edit is on its lake. On 4 planets some anchors moved by up to a few cells, or a lake over the line has its labels elsewhere; that is
  the water a turn changes (known, older). Without turns and without the save 0 edits differ, on all 8. A rename, undo, redo and undo on each changed world: right every time.
- Lakes that ran together (`attacks2.txt`): a rename, a move or a hide changes **the edit the label shows**. When only the small lake was named,
  the new name goes back with the small lake and the large one has its generated name. A choice, not a loss (A1 to A3).
- Empty text: an empty label on both sides, also after a save; Reset brings the name back. Hide and lock mixed: each lake has its own again.
- `quiet`: dropped by the older build. The name the user had taken off is on the label again here ("Sea of Glass"); nothing is lost.
- Older projects (3) and ten regions: every row as in the older build, also saved and reopened. First regenerate: 8 generated names changed, no edit.
- The window, desktop (`window2.txt`): six lake edits are in the list with their name and a full sentence after a regenerate, a turn and an opening;
  no text is cut. Judged by the texts and their rectangles, not by eye.

**Small, for the list of open work**
1. After a regenerate the waiting list does not open by itself for lake edits, and the status line says nothing: the label pass runs later than
   `app.gd::_after_run` looks. The older code has the same order (read).
2. With the list open, "restore all generated labels" empties it in the engine, but the list goes on showing the rows.
3. One mutant of four is green (`mutants2.txt`): `if same_spot {` in `reset_lake`. That branch deletes a stored edit and no test covers it.

Not run: the full suite, the crates' whole tests on this form, GT-save, clippy, tablet and phone.

Tools: `tools/run2.sh` (legs of `og11dv_probe.gd`), `win.sh`, `attacks2.rs` (goes in the test module of `lake.rs`), `mutants2.py`.

---

# Check of the first form (`92b415a8e`): not ready to merge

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
