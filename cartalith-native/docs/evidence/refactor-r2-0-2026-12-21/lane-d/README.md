# R2-0 lane D: frame gate (G0-f1) and masks (G0-f2)

Base `c61993f7`, branch `r2-0-lane-d`. Tooling only: nothing under `cartalith-native/crates`, no `Cargo.toml`, `STATUS.md` or
`OUTSTANDING_WORK.md` touched (the coordinator records the step). No devices.

## What was built

| file | what it is |
|---|---|
| `cartalith-native/tools/frame_gate.py` | the GT-frame comparator: byte, masked, excluded and check-line modes (review 5a items 1 to 4), plus `mkmask` |
| `cartalith-native/tools/run_probe.py` | R0's `baseline_gui/run_probe.py`, copied; only the project, output and scratch locations became arguments, and **`--out-root` is now required** (the R0 default would have overwritten the reference) |
| `cartalith-native/tools/frame_gate_selftest.py` | the mutants of the comparator (below), run on temp copies of R0 runs |
| `masks/` (24 files) | one 1-bit PNG per probe, form and frame size, plus `INDEX.json` |
| `masks_tool.py`, `gates.py` | building the masks from every run; the leave-one-out measure; the gate runs |
| `gates_output.txt`, `selftest_output.txt`, `holdout_output.txt` | the recorded outputs |
| `runs/logs/` | logs and result JSON of this lane's 35 new runs. Their frames (168 MB) are **untracked** in the main checkout at `.../lane-d/runs/frames/`, as R0's are |

Dependencies: Pillow and numpy, already installed (nothing was installed). The R0 runner is stdlib-only, but decoding 1080 x 2340 PNGs
in pure Python for a masked compare is too slow.

**Masks are PNG, not run-length text:** 1-bit PNG is 72 KB for all 24 files, opens in any viewer (a mask you can look at is one you
can distrust), loads with the decoder the comparator already needs, and needs no parser of our own. Run-length text would diff
better in git, but the masks are regenerated wholesale, never edited.

## The four modes (where the code is: `frame_mode`, `classify`, `normalise`)

1. **byte**: `viewerframe` (5 frames), `declutter` `*_export_*` (2 per form). Any non-image file (`census.tsv`) and any `.png` that does
   not decode (exportdialog's 5-byte `dlg_<form>.png` placeholder) is also compared by bytes.
2. **masked**: every other frame, RGBA, zero tolerance outside the mask for that probe, form **and size** (a probe saves crops of other
   sizes: exportdialog 512x320, lmglyph 768x96 and 900x400). A frame with no mask for its size fails (`NO MASK`).
3. **excluded**: names containing `x4`, every `townpins` phone frame, every `newproj` frame. Counted, not compared.
4. **check lines**, for every cell including red ones and excluded ones: the set of FAIL-class lines equals the reference's (a new one
   and a vanished one both fail); every reference OK-class line appears at least as often in the run. Normalised: `NN ms`, `N.N s`,
   scratch, frames and user-data paths, the ephemeral loopback port and `godot.log (N bytes)` of `llmpanel`, `"ms": N` of the export
   reply, the clock-dependent `time_left got= want=` of `ctxphone`, whitespace, and the digits of summary lines
   (`RESULT FAIL checks=575 fails=6`). **Measured product numbers are kept** (`got=3 want=4`, `bytes: 3627478`, `2154 x 1642`): they
   are the identity. Each normaliser is there because two real runs differed by exactly it. `newworld_sync` is skipped by name
   (`GATES_NOTHING`): it hangs at its second case.

Refuses (non-zero): no cells, a cell with no log, a reference log with no check line, nothing compared at all, a missing frame, a size
mismatch, a frame with no mask, an empty file, an undecodable run frame, reference and run being the same folder.
Not failed: a frame the run has and the reference lacks (listed as `extra frame`).

## Commands

    # a run (windowed; takes C:/cw/.win_lock; scratch APPDATA); --out-root is required
    python -I tools/run_probe.py declutter desktop --out-root <RUN> --proj <project copy> --scratch C:/cw/<scratch>
    # the gate (cells = every cell of the reference; use --probe/--form to narrow)
    python -I tools/frame_gate.py --ref <R0 baseline_gui> --run <RUN> --masks <lane-d/masks>
    # R0's own pairs
    python -I tools/frame_gate.py --ref <R0 baseline_gui> --run <R0 baseline_gui> --masks <lane-d/masks> --self-pairs
    # masks, selftest
    python -I masks_tool.py build   --r0 <R0>/frames --runs <lane-d/runs/frames> --out masks
    python -I masks_tool.py holdout --r0 <R0>/frames --runs <lane-d/runs/frames>
    python -I tools/frame_gate_selftest.py --ref <R0 baseline_gui> --masks <lane-d/masks>

The default reference cell is R0's untagged run, or `_a` where that is all there is (`viewerframe`). The runs of this lane were made
with R0's own project copy `C:/cw/r0gui/godot-project` and DLL (frozen `926d06b9`), one process at a time under the window lock.

## G0-f1 gate results (all HIT)

| gate | result |
|---|---|
| on R0's two runs, `--self-pairs` | PASS: 9 cells with two R0 runs, 49 frames, 1 017 reference check lines (`gates_output.txt`) |
| R0 first run against each of this lane's 35 later runs (b, c, d) | PASS in all (`gates_output.txt`, 35 comparisons with frames plus the self-pairs; in-sample, see the leave-one-out table) |
| a one-pixel change outside the mask fails | HIT: `declutter` fit frame and `exportdialog`; "1 px differ OUTSIDE the mask" |
| the same change inside the mask passes (control) | HIT |
| a dropped OK line fails | HIT: `declutter`, and `townpins` phone whose frames are excluded |
| an added FAIL line fails | HIT: `declutter` (new) and `fgui2_walk` (a second one on a red probe) |
| a reference FAIL line vanishing fails | HIT: `exportdialog` |

### Mutants (`selftest_output.txt`, 27 checks, 0 bad). Each runs on a temp copy of an R0 run; nothing in R0 is touched (the restore is deleting the copy)

| mutant | outcome |
|---|---|
| 1 px of a `viewerframe` frame; 1 px of a `declutter` `*_export_*` frame | BYTE MISMATCH |
| 1 px outside the mask (`declutter` fit, `exportdialog` look frame) | OUTSIDE the mask |
| 1 px inside the mask (control) | PASS |
| frame 1 px narrower / missing / zero bytes / truncated PNG | SIZE MISMATCH / MISSING FRAME / empty file / does not decode |
| no `--masks`, or an empty mask folder | NO MASK |
| `x4` frame altered; every `townpins` phone frame altered (excluded) | PASS |
| an OK line dropped (`declutter`; `townpins` phone) | OK LINE MISSING |
| a number inside an OK line changed (`155 pins` to `156 pins`) | OK LINE MISSING |
| only a wall-clock number changed (control) | PASS |
| a FAIL line added (`declutter`; `fgui2_walk`) | NEW FAIL LINE |
| a reference FAIL line removed (`exportdialog`) | FAIL LINE GONE |
| an empty run root; reference == run | refused (rc 2) |

Controls: R0's two runs of five probes pass unmodified.

## G0-f2: masks

R0 had two runs for only 9 cells. A second run of each remaining cell was made on R0's tree (tag `b`). **A mask built from two runs did
not hold** (see below), so every cell was then run a third time (`c`), and the four with two R0 runs a fourth (`d`): 35 new runs, all
windowed, all under the lock (released only by its owner file). The probes' verdicts and failing lines were the same as R0's in every run.

### What went wrong first

The first masks were the union of the pixels that differ between two runs, as the plan says. Tested on a third run of the same cell, they
left 3 140 px of `exportdialog` and 122 042 px of `factionhub` tablet outside: a status line prints other digits, a clock digit changes
with the hour, a text line was wider than the span two runs happened to cover. The mask is therefore built from **every run**, and each
cluster of differing pixels that is at most 24 rows high and at least 12 px wide (a line of text) is masked across the frame's whole
width. Taller clusters (map tiles that landed at capture time) are masked by their own pixels only, because their bounding boxes
swallowed 59 to 89 % of the frame; a 5 px caret column gets its own box, because full-width rows for it took `llmpanel` from 0.3 % to 13 %.
This is a judgement, labelled as one in `_bands`; the thresholds are arguments of `mkmask`.

### Mask sizes (`masks/INDEX.json`)

`diff px` is the raw union over all pairs of runs; `masked px` is what the mask covers. **Weakness flag: over 5 % of the frame.**

| probe form size | runs | diff px | masked px | masked % |
|---|---|---|---|---|
| ctxphone phone 1080x2340 | 3 | 228 461 | 382 235 | **15.12 %** |
| declutter desktop 1600x900 | 4 | 228 | 20 800 | 1.44 % |
| declutter tablet 1700x1000 | 3 | 280 | 23 800 | 1.40 % |
| declutter phone 1080x2340 | 4 | 273 670 | 398 644 | **15.77 %** |
| exportdialog desktop 1600x900 | 4 | 1 461 | 60 880 | 4.23 % |
| exportdialog tablet 1280x800 | 3 | 281 | 17 920 | 1.75 % |
| exportdialog phone 393x852 | 3 | 52 | 602 | 0.18 % |
| exportdialog desktop, tablet, phone 512x320 (the `jpegcrop`) | 3 or 4 | 0 | 0 | 0 % |
| factionhub desktop 1600x900 | 3 | 87 210 | 200 551 | **13.93 %** |
| factionhub tablet 1280x800 | 4 | 35 338 | 88 931 | **8.69 %** |
| factionhub phone 1080x2340 | 3 | 561 | 27 000 | 1.07 % |
| fgui2_walk desktop 1600x900 | 3 | 304 | 27 200 | 1.89 % |
| fgui2_walk tablet 1280x800; phone 1024x767 | 3 | 0 | 0 | 0 % |
| llmpanel desktop 1600x900 | 3 | 4 201 | 89 774 | **6.23 %** |
| llmpanel tablet 1280x800 | 3 | 4 637 | 75 520 | **7.38 %** |
| llmpanel phone 393x852 | 3 | 962 | 17 685 | **5.28 %** |
| lmglyph desktop 1600x900 | 3 | 234 297 | 958 822 | **66.59 %** |
| lmglyph desktop 768x96 | 3 | 20 524 | 43 489 | **58.99 %** |
| lmglyph desktop 900x400 | 3 | 0 | 0 | 0 % |
| townpins desktop 1600x900 | 3 | 192 | 20 800 | 1.44 % |

Not masked because not needed: `viewerframe` and `declutter` export frames (byte), `townpins` phone and `newproj` (excluded), the cells
with no frames (`civilcensus`, `pc1roster`, `savereopen`, `vault`, `newworld_sync`). The brief's "per probe and form" holds; a second
size within a cell is a second file (`..__<W>x<H>.png`).

### How well a mask covers a run it was not built from (`holdout_output.txt`)

Leave-one-out: the mask is built from all runs but one; the number is the pixels of the left-out run that differ from each other run
outside it. Zero in every fold means the mask would have passed an unseen run.

| result | cells |
|---|---|
| **0 outside in every fold (9 cells)** | declutter desktop and tablet, exportdialog tablet, factionhub tablet and phone, fgui2_walk desktop, tablet and phone, townpins desktop |
| **leaks (9 cells), so a later run can fail on a green tree** | `ctxphone` phone (up to 65 778 px) and `declutter` phone (up to 265 839 px): blocks of map that differ run to run, which no two or three runs enumerate. `factionhub` desktop (up to 216 850): the bottom timeline bar sits at a different row in some runs. `lmglyph` (up to 91 922): about 16 % of the frame differs between any two runs, so the mask is nearly the frame. `llmpanel` desktop, tablet, phone (96 to 3 216 px): single rows and a caret. `exportdialog` desktop (900 px, 5 px wide column at x 269..273, a blinking caret) and phone (104) |

**Flags for the coordinator.** (1) Every mask over 5 % is a weak gate: its frames are mostly not gated, and the largest, `lmglyph`
(known red) and the two phone map cells, are effectively not gated for pixels. (2) The leaking cells will produce a false FAIL
sometimes. The comparator names the frame, the count and the bounding box of every outside pixel (`--diff-out` writes them), so a
failure is quickly told apart from a real change. (3) The cause of the map-block differences in `declutter` phone `fit`, the
`ctxphone` frames and `townpins` is unconfirmed (progressive tile fill is a reading, not a test); until it is found and the probes wait
for it, those cells are best treated as `declutter` treats `x4`. That is a change to `frame_mode`, one line, not made here.
(4) Where a fourth run existed, it was tested against a mask of the other three before being added (fold `_d`): `declutter` desktop 0
px, `factionhub` tablet 0 px, `exportdialog` desktop 900 px (the caret), `declutter` phone 21 432 px.

## Other findings

- R0's `exportdialog` second run and mine write the same `dlg_<form>.png` 5-byte placeholder; it is compared by bytes.
- `factionhub` frames are named `factionhub_desktop_*.png` on every form (the probe's naming); the folder carries the form.
- Wall-clock readings in the logs of `ctxphone` (`time_left`) and `exportdialog` (`"ms"`) were the only check-line differences beyond
  paths, ports and `ms`/`s` numbers; found by diffing the check lines of every pair of runs, not by guessing.
- After a step that adds a check to a probe, its `RESULT` summary digits are normalised, but the new OK line is "extra" (not a
  failure); a step that REMOVES or rewords a check line must re-baseline deliberately.
- Leftover: `C:/cw/g0d_batch2.sh`, `g0d_batch3.sh`, `g0d_scratch`, `g0d_masks_raw` (scratch, outside the repo; removed with the worktree).
