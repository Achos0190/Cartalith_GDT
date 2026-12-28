# RR-2: the GUI reference of the clean-up (2026-12-28)

The record a shell step of `REFACTOR_PLAN.md` is compared against (GT-frame, GT-func, GT-has).

## What was recorded, on what

| | |
|---|---|
| commit | `f057cf090` (worktrees `C:/cw/emb` and, for the second recording, `C:/cw/emb-rec`) |
| library | first recording: `cartalith_godot.dll` sha256 `afcfef22511a38f0fbdb919ea597c675e7ac60f5a30c10ade1b1b47af8b9252f`. Second (the 16 cells below): built again from the same source, **not the same bytes**, sha256 `427898d99de8d9321c18979497a65e7d917af121bcf835740eead1a5954c0160`; the untouched `declutter` and `townpins` cells of the first recording pass on it. rustc 1.99.1 |
| machine | the owner's Windows PC, in the background, one cell a window lock |
| reference | **`C:/cw/rr_ref/gui2`**: frames, logs, run JSON. Outside git; `manifest.sha256` pins every file |
| the first reference | `C:/cw/rr_ref/gui`, unchanged: its manifest is this folder's at `99e0cd04f`. Do not write into either |
| runs counted | `runs` in the table below; all scratch under `C:/cw/rr2`, not pinned |

Never record into a reference folder that exists: another lane may be gating against it. A new record is a new folder, and the
documents and the manifest move to it in one commit.

## The second recording: the probes wait for the picture

The first record gated the pixels of 8 of 23 cells. Read frame by frame, the differences between runs were: stage and repaint
times, clocks, the memory readout, the mock server's port; a coach tip fading; a text caret; map tiles, town plans and markers
still being built; the 3D card being rewritten as tiles landed. `_probe_kit.gd::Kit.steady`, called before a saved frame, now
dismisses the coach tips, waits for the app's own signals (busy overlay, tiles, overlay builds, markers' job, town plans, the
phone's toast), and writes a fixed text over the times, the clock, the port and the memory readout.

**What the gate no longer sees:** the value of those four kinds of readout. Their surrounding words, place and layout are still
compared. Check lines are read before the rewrite and are unchanged.

Re-recorded with it: `ctxphone`, `exportdialog`, `factionhub`, `llmpanel`, `lmglyph`, `packclip`, `plateframe`,
`view3d_quadtree`, `regenflow_shots` (16 cells). The other 24 are the first recording's files.

Frames a probe takes while the picture is meant to move are reported, not failed, and kept out of the masks
(`frame_gate.py::MOVING_FRAMES`): `view3d_quadtree`'s camera path, `llmpanel`'s reply mid-stream and stopped mid-stream.

## Running it

```
export TREE=<checkout> COPY=<folder of yours> CARGO_TARGET_DIR=<its target> SCRATCH=<folder of yours>
sh make_copy.sh "$TREE" "$COPY" "$CARGO_TARGET_DIR"      # the project copy, named "Cartalith gate" as the reference's was
sh record.sh <out root> ["<probe> <form>" ...]           # no cell named = all 40
cd "$TREE/cartalith-native"
python -I tools/frame_gate.py --ref C:/cw/rr_ref/gui2 --run <out root> --masks docs/evidence/refactor-rr-2026-12-28/gui/masks
```

A run of some cells only is compared with `--probe <p> --form <f>`. `python -I gui_ref.py verify C:/cw/rr_ref/gui2` says whether
the reference is still the recorded one. The masks, the report-only list, the check-line sets and the manifest are made by
`python -I gui_ref.py build <ref> <pass>... --dry <rehearsal>...`.

## The files here

- `masks/`: one mask a cell and frame size (white is masked), `INDEX.json` with the share each hides, `info_cells.json` the report-only cells with reasons.
- `logs/`: each cell's check and error lines only, the set the gate reads.
- `manifest.sha256`: the reference's files.
- `gui_ref.py`, `make_copy.sh`, `record.sh`: how they were made.

## What the gate reaches

All 40 cells gate their check lines. 23 cells have pixel frames; **18 gate their pixels**, 5 report only. Byte-compared frames
(`viewerframe`, `declutter`'s exports) and saved projects (`.ctl`, by members) gate whatever their cell says.

Pixels gated: `declutter` x3, `townpins desktop`, `exportdialog` x3, `factionhub` x3, `llmpanel` x3, `lmglyph desktop`,
`packclip desktop`, `plateframe` x2, `view3d_quadtree desktop`. Their masks hide at most 1.44 % of a frame (the status-bar band
of `declutter` and `townpins`); the re-recorded ones hide nothing outside the moving frames.

Report only, and why:

| cell | cause |
|---|---|
| `ctxphone phone` | the phone's half-height card sheet comes to rest at 1 062 or 1 063 px from run to run (read from its scroll bar), so the 8 px scroll bar ends a pixel differently. The app, not the probe. 1 of 6 runs left out leaks 26 px |
| `regenflow_shots phone` | `phone_9_in_3d`: the 3D render is not the same to the pixel between runs (274 scattered pixels, 2 of them by more than 1 level). 1 of 5 runs leaks 94 px; the mask hides 16 % |
| `regenflow desktop`, `tablet` | 2 runs only: not recorded again (8 and 9 minutes a run) |
| `regenflow phone` | 1 of 4 runs leaks 15 px; not recorded again, cause not looked at |

The three `regenflow` cells' frames are the first recording's, made before `Kit.steady`: a run made now differs from them in the
readouts, which is reported and not failed. The new probe was run once on `regenflow desktop` (check lines pass); **not on the
tablet or phone form.**

A cell gates its pixels only with four or more runs of one picture and no run over the mask made from the others. A later run can
still show something no recorded run did: read where the difference lies before calling it a shell change.

**A red that is not the shell:** `view3d_quadtree`'s leg F (frame bar, p95 <= 16.7 ms) is a timing. It failed in 2 of 4 runs
made while other lanes compiled (22.7 and 24.5 ms); run the cell again on a quiet machine.

## The pinned function table

`frames/func_shape/desktop/func_shape.tsv` in `gui2`, and `../records/func_shape.tsv`, are **the table as merged with step X1**
(on `claude/codebase-refactor`): the first record less eight lines, four `#[func]`s X1 removed (`knowledge_world_input_json`,
`asset_pack_colour`, `route_join_ways`, `rock_lod_detail`, each with and without a world). It was copied from that record, not
made by a run of this one; a run from a tree without X1 is red on this cell alone.

## The one red of the first record, and what it was

`plateframe desktop` read `at x4 the overlay draws ink inside the plate (7315 px)` in some runs and `(39547 px)` in others: in the
former no pin was drawn. The probe now waits (`Kit.steady`), eight runs read 39547 (desktop) and 49622 (phone), and the line's
number gates again. The user sees it too, after a large zoom: filed in `OUTSTANDING_WORK.md`, "Small finds of the refactor's
lanes".

## Proof

| run | against `gui2` | result |
|---|---|---|
| a full pass (`C:/cw/rr2/E/B`), 40 cells | frame gate | 39 pass, 367 frames and saves, 5888 check lines; `func_shape` red by the eight lines (that pass is from before X1) |
| the new `regenflow desktop` probe's run | frame gate | pass |
| mutant: the dark theme's `panel` colour `#121314` to `#141516` in the copy's `shell/dcc_theme.gd`, `declutter desktop` and `factionhub tablet` | frame gate; both probes themselves passed | **red**, both cells: 559698 px outside the mask in each shell frame of `declutter`, over 450 000 px in `factionhub`'s |

GT-has (`sh tools/has_func_join.sh`, first recording): 731 guards, 975 functions, the 8 known unmatched.

## Cells

`runs` names the runs counted, `refused` a rehearsal that was not the same picture (`worst -1 px`: another set of frames or another size), `masked` the share per frame size.

```
ctxphone phone            INFO  runs=ref,B,C,D,E,F refused=runA (21 frame(s), worst 394 px);runB (21 frame(s), worst 496 px) masked=0.12%@1080x2340 leaks=1
declutter desktop         GATES runs=ref,B,C,runA,runB masked=1.44%@1600x900
declutter phone           GATES runs=ref,B,C,runA,runB masked=1.07%@1080x2340
declutter tablet          GATES runs=ref,B,C,runA,runB masked=1.40%@1700x1000
exportdialog desktop      GATES runs=ref,B,C,D refused=runA (4 frame(s), worst 4318 px);runB (4 frame(s), worst 4362 px) masked=0.00%@1600x900 0.00%@512x320
exportdialog phone        GATES runs=ref,B,C,D,runA,runB masked=0.00%@393x852 0.00%@512x320
exportdialog tablet       GATES runs=ref,B,C,D refused=runA (4 frame(s), worst 2958 px);runB (4 frame(s), worst 2946 px) masked=0.00%@1280x800 0.00%@512x320
factionhub desktop        GATES runs=ref,B,C,D refused=runA (28 frame(s), worst 6029 px);runB (28 frame(s), worst 6027 px) masked=0.00%@1600x900
factionhub phone          GATES runs=ref,B,C,D refused=runA (2 frame(s), worst 165510 px);runB (2 frame(s), worst 83355 px) masked=0.00%@1080x2340
factionhub tablet         GATES runs=ref,B,C,D refused=runA (28 frame(s), worst 6508 px);runB (28 frame(s), worst 6499 px) masked=0.00%@1280x800
llmpanel desktop          GATES runs=ref,B,C,D refused=runA (10 frame(s), worst 8095 px);runB (10 frame(s), worst 8095 px) masked=0.00%@1600x900
llmpanel phone            GATES runs=ref,B,C,D refused=runA (10 frame(s), worst 3099 px);runB (10 frame(s), worst 3126 px) masked=0.00%@393x852
llmpanel tablet           GATES runs=ref,B,C,D refused=runA (10 frame(s), worst 7186 px);runB (10 frame(s), worst 7070 px) masked=0.00%@1280x800
lmglyph desktop           GATES runs=ref,B,C,D refused=runA (2 frame(s), worst 4256 px);runB (2 frame(s), worst 4272 px) masked=0.00%@1600x900 0.00%@768x96 0.00%@900x400
packclip desktop          GATES runs=ref,B,C,D refused=new1 (11 frame(s), worst 4285 px);new2 (11 frame(s), worst 4319 px) masked=0.00%@1600x900 0.00%@2154x1471
plateframe desktop        GATES runs=ref,B,C,D refused=new1 (8 frame(s), worst 141464 px);new2 (8 frame(s), worst 223534 px) masked=0.00%@1600x900 0.00%@2048x1536 0.00%@2154x1642 0.00%@600x400
plateframe phone          GATES runs=ref,B,C,D refused=new1 (8 frame(s), worst 792110 px);new2 (8 frame(s), worst 723503 px) masked=0.00%@1080x2340 0.00%@2048x1536 0.00%@2154x1642 0.00%@600x400
regenflow desktop         INFO  runs=ref,B refused=runA (1 frame(s), worst 31 px);runB (3 frame(s), worst 172 px) masked=2.75%@1600x900
regenflow phone           INFO  runs=ref,B,runA,runB masked=8.82%@393x852 leaks=1
regenflow_shots phone     INFO  runs=ref,B,C,D,E refused=runA (1 frame(s), worst -1 px);runB (1 frame(s), worst -1 px);new1 (1 frame(s), worst -1 px) masked=16.02%@1080x2340 leaks=1
regenflow tablet          INFO  runs=ref,B refused=runA (1 frame(s), worst 24452 px);runB (2 frame(s), worst 24452 px) masked=3.77%@1280x800
townpins desktop          GATES runs=ref,B,C,runA,runB masked=1.44%@1600x900
view3d_quadtree desktop   GATES runs=ref,B,C,D refused=new1 (15 frame(s), worst 40649 px);new2 (15 frame(s), worst 40653 px) masked=0.00%@1560x733 0.00%@1600x900 0.00%@944x344 0.00%@950x733
23 cells with pixel frames, 5 report only; 533 files in the manifest
```
