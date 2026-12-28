# RR-2: the GUI reference of the clean-up (2026-12-28)

The record a shell step of `REFACTOR_PLAN.md` is compared against (GT-frame, GT-func, GT-has).

## What was recorded, on what

| | |
|---|---|
| commit | `f057cf090` (worktree `C:/cw/emb`, branch `rr2-records`) |
| library | `cartalith_godot.dll`, sha256 `afcfef22511a38f0fbdb919ea597c675e7ac60f5a30c10ade1b1b47af8b9252f`, built once (`-j 2`), rustc 1.99.1 |
| machine | the owner's Windows PC, in the background, one cell a window lock |
| reference (pass A) | `C:/cw/rr_ref/gui`: frames, logs, run JSON. Outside git; `manifest.sha256` pins every file |
| second passes | `C:/cw/rr2/rec/B` (all 40 cells) and `rec/C` (the 15 short cells with leaks in rehearsals). Scratch, not pinned |
| rehearsals | `runA`, `runB`, `new1`, `new2` under `C:/cw/rr2`, counted for a cell only where they pass under the masks of A, B and C. Scratch, not pinned |

Pass A's `plateframe desktop` was recorded a second time (see "The one red"); the first run of it gave the same count.

## Running it

```
export TREE=<checkout> COPY=<folder of yours> CARGO_TARGET_DIR=<its target> SCRATCH=<folder of yours>
sh make_copy.sh "$TREE" "$COPY" "$CARGO_TARGET_DIR"      # the project copy, named "Cartalith gate" as the reference's was
sh record.sh <out root> ["<probe> <form>" ...]           # no cell named = all 40
cd "$TREE/cartalith-native"
python -I tools/frame_gate.py --ref C:/cw/rr_ref/gui --run <out root> --masks docs/evidence/refactor-rr-2026-12-28/gui/masks
```

A run of some cells only is compared with `--probe <p> --form <f>`. `python -I gui_ref.py verify C:/cw/rr_ref/gui` says whether the
reference is still the recorded one. The masks, the report-only list, the check-line sets and the manifest are made by
`python -I gui_ref.py build <ref> <pass>... --dry <rehearsal>...`.

## The files here

- `masks/`: one mask a cell and frame size (white is masked), `INDEX.json` with the share each hides, `info_cells.json` the report-only cells with reasons.
- `logs/`: each cell's check and error lines only, the set the gate reads.
- `manifest.sha256`: the reference's files.
- `gui_ref.py`, `make_copy.sh`, `record.sh`: how they were made.

## What the gate reaches

All 40 cells gate their check lines. 23 cells have pixel frames; **8 gate their pixels**, 15 report only. Byte-compared frames
(`viewerframe`, `declutter`'s exports) and saved projects (`.ctl`, by members) gate whatever their cell says.

The reason beside a report-only cell in `info_cells.json` also records causes seen by hand (`gui_ref.py`, `NOTES`).

A cell gates its pixels only with four or more runs of one picture and no run over the mask made from the others. No gated cell's
mask hides more than 7.04 % (`llmpanel phone`, three bands of the panel); the other gated masks are one status-bar band, under 2 %.
A later run can still show a digit no recorded run changed (a stage time, a clock): read where the difference lies before calling
it a shell change.

**Masks over 20 %:** one, `regenflow_shots phone` (25.7 %), a report-only cell. Cause: its frames are taken while deep-zoom tiles
are still streaming, so whole tile blocks are sharp in one run and coarse in the next. A wait for the tiles in the probe, then that
cell recorded again, would narrow it.

## The one red, and what it was

The first gate of B against A failed on one line of `plateframe desktop`: `control: at x4 the overlay draws ink inside the plate
(7315 px)` against `(39547 px)`. In the frames with 7315 no pin is drawn. One build gives both: 7315 in pass A, its repeat and four
more runs; 39547 in B, C, two rehearsals and one more run; with 2 s added before the capture (in the project copy only), 39547 in
3 of 3. So the probe can take its frame before the markers are drawn again after the pan. `frame_gate.py` now ignores that one number
(`_VOLATILE["plateframe"]`; two self-test cases, two mutants); the check itself (more than 100 px) still judges it, and the x1.6 and
zoomed-out counts still gate. The probe is not changed. Whether a user sees the pins missing for a moment after a pan was not looked at.

## Proof

| run | against the reference | result |
|---|---|---|
| pass B, 40 cells | frame gate | **pass**: 40 cells, 367 frames and saves, 5888 check lines, 0 failed |
| pass C, 15 cells | frame gate | **pass**: 15 cells, each gated alone, 0 failed |
| mutant: the dark theme's `panel` colour `#121314` to `#141516` in the copy's `shell/dcc_theme.gd`, `declutter desktop` and `factionhub tablet` | frame gate; both probes themselves passed | **red**, both cells: 559698 px outside the mask in each of the 2 shell frames of `declutter` (its exports are unmoved), and all 28 frames of `factionhub` |

GT-func: the list is RR-1's `../records/func_shape.tsv`. Against `merge13`'s record, 542 lines both, 4 differ: `get_param_info` returns `fix` too (`e8619066b`) and
`feature_icon_draw_list` takes `wrap_x` too (`6d489dfce`), each with and without a world. No function removed.
GT-has (`sh tools/has_func_join.sh`): 731 guards, 975 functions, the 8 known unmatched.

## Cells

`runs` names the runs counted, `refused` a rehearsal that was not the same picture (`worst -1 px`: another set of frames or another size), `masked` the share per frame size.

```
ctxphone phone            INFO  runs=ref,B,C,runA refused=runB (1 frame(s), worst 18 px) masked=1.18%@1080x2340 leaks=2
declutter desktop         GATES runs=ref,B,C,runA,runB masked=1.44%@1600x900
declutter phone           GATES runs=ref,B,C,runA,runB masked=1.07%@1080x2340
declutter tablet          GATES runs=ref,B,C,runA,runB masked=1.40%@1700x1000
exportdialog desktop      INFO  runs=ref,B,C,runB refused=runA (4 frame(s), worst 79 px) masked=7.31%@1600x900 0.00%@512x320 leaks=2
exportdialog phone        GATES runs=ref,B,C,runA,runB masked=0.00%@393x852 0.00%@512x320
exportdialog tablet       GATES runs=ref,B,C,runA,runB masked=1.75%@1280x800 0.00%@512x320
factionhub desktop        INFO  runs=ref,B,runA,runB masked=7.21%@1600x900 leaks=2
factionhub phone          INFO  runs=ref,B,runB refused=runA (1 frame(s), worst 70619 px) masked=5.08%@1080x2340
factionhub tablet         GATES runs=ref,B,runA,runB masked=1.75%@1280x800
llmpanel desktop          INFO  runs=ref,B,C,runB refused=runA (12 frame(s), worst 83 px) masked=7.49%@1600x900 leaks=2
llmpanel phone            GATES runs=ref,B,C,runA,runB masked=7.04%@393x852
llmpanel tablet           INFO  runs=ref,B,C,runA,runB masked=7.06%@1280x800 leaks=1
lmglyph desktop           INFO  runs=ref,B,C,runA,runB masked=10.26%@1600x900 0.00%@768x96 0.00%@900x400 leaks=1
packclip desktop          INFO  runs=ref,B,C,new1,new2 masked=7.47%@1600x900 0.00%@2154x1471 leaks=1
plateframe desktop        INFO  runs=ref,B,C refused=new1 (8 frame(s), worst 30798 px);new2 (1 frame(s), worst 65461 px) masked=17.35%@1600x900 0.00%@2048x1536 0.00%@2154x1642 0.00%@600x400
plateframe phone          INFO  runs=ref,B,C refused=new1 (1 frame(s), worst 41320 px);new2 (1 frame(s), worst 62453 px) masked=16.33%@1080x2340 0.00%@2048x1536 0.00%@2154x1642 0.00%@600x400
regenflow desktop         INFO  runs=ref,B refused=runA (1 frame(s), worst 31 px);runB (3 frame(s), worst 172 px) masked=2.75%@1600x900
regenflow phone           INFO  runs=ref,B,runA,runB masked=8.82%@393x852 leaks=1
regenflow_shots phone     INFO  runs=ref,B refused=runA (1 frame(s), worst -1 px);runB (1 frame(s), worst -1 px);new1 (1 frame(s), worst -1 px) masked=25.73%@1080x2340
regenflow tablet          INFO  runs=ref,B refused=runA (1 frame(s), worst 24452 px);runB (2 frame(s), worst 24452 px) masked=3.77%@1280x800
townpins desktop          GATES runs=ref,B,C,runA,runB masked=1.44%@1600x900
view3d_quadtree desktop   INFO  runs=ref,B refused=new1 (16 frame(s), worst 94336 px);new2 (15 frame(s), worst 94336 px) masked=0.00%@1560x733 4.32%@1600x900 0.00%@944x344 11.24%@950x733
23 cells with pixel frames, 15 report only; 533 files in the manifest
```
