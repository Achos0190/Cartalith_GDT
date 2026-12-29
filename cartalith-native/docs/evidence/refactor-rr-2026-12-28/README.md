# RR: how to run every gate of the clean-up (RR-3)

For a builder of a step of `REFACTOR_PLAN.md`. §2 there says what each gate must equal and which gates a step needs; this
page is the lines to copy and what each gate cannot tell you. Git Bash on the owner's PC.

## Set up once

```
export TREE=C:/cw/<your worktree>              # your checkout, its work committed
export CARGO_TARGET_DIR=C:/cw/<yours>-target   # your own
export COPY=C:/cw/<yours>-copy                 # DELETED and written anew by make_copy.sh
export SCRATCH=C:/cw/<yours>-scratch
export RUN=$TREE/cartalith-native/docs/evidence/refactor-<step>-<date>; mkdir -p $RUN
export GUI=$TREE/cartalith-native/docs/evidence/refactor-rr-2026-12-28/gui
export SHOTS=C:/cw/<yours>-gui                 # frames; outside git
cd $TREE/cartalith-native
cargo build -p cartalith-godot -j 2
sh $GUI/make_copy.sh $TREE $COPY $CARGO_TARGET_DIR    # the project copy `--proj` and the screen gate use
```

Build again, and copy again, after any change to Rust or the shell. While another lane compiles or runs windows, set
`CARGO_BUILD_JOBS=2` and `RAYON_NUM_THREADS=5` (not for `time`).

## Run

```
# every step (the required set of the plan's §2)
python -I tools/rr_gates.py $RUN par gold coast bench switch world save lint names
python -I tools/rr_gates.py $RUN --proj $COPY/godot-project save-app func has
# as the step's files ask
python -I tools/rr_gates.py $RUN base export info lod layer trace deny android
python -I tools/rr_gates.py $RUN bench-gpu bench-planet
python -I tools/rr_gates.py $RUN time                 # printed, never compared
# a step that moves code: each commit that moves, then the public surface
(cd tools/move_check && cargo run -q -- commits <parent> <commit> --list $RUN/<commit>.list)
python -I tools/rr_gates.py $RUN surface --parent <parent> --surface-list $RUN/surface.list
# the screens (GT-frame): all 40 cells, then the comparison
sh $GUI/record.sh $SHOTS; grep -v ': PASS' $SHOTS.log        # only DONE should be left
python -I tools/frame_gate.py --ref C:/cw/rr_ref/gui2 --run $SHOTS --masks $GUI/masks --rust-step
```

- `--rust-step` for a step that changes Rust; leave it out for a GDScript-only step.
- Some cells only: `sh $GUI/record.sh $SHOTS "declutter desktop" "vault desktop"`, compared with `--probe <p> --form <f>`.
- `rr_gates.py --list` names the gates; exit 0 means every gate named passed. Logs land in `$RUN/<gate>.log`.
- A renamed or moved test: add it to `records/names.list` (a second move edits the standing line).
- A changed clippy finding: `cargo run -q -- lint <clippy json> --write ../clippy_list.tsv [--new "<lint>: <message>"]` in
  `tools/move_check`, after `--against` (the clippy line is in that tool's header); commit the list with the step.

## What each gate does not see, and how long it takes

Times: this PC, build done. The first release build of the tests takes about 10 minutes.

| Gate | Time | Does not see | Record (`records/` unless said) |
|---|---|---|---|
| `par`, `gold` | 3 to 5 min | a broken shell; `#[ignore]` tests; a test that returns early when its file is missing | `par.txt`, `gold.txt` |
| `names` | 1.5 min | two test programs of one name count as one | `names.txt`, `ignored.txt`, `names.list` |
| `coast` | about 20 min | generation settings none of its seven arms sets; C-4, C-7, the height limit, the lava's course and the sea depth are on in arm `app` only (17 of the 107 lines; the lava's course on the two `region200` ones alone) | `coast.txt` |
| `bench`, `bench-gpu`, `bench-planet` | 1 min each | anything outside one world's terrain and civilisation digest in each arm; the card arm holds on this PC only | `bench*.txt` |
| `base` | 3 min | what its own harness worlds and settings do not reach | `base.txt` |
| `switch` | 5 s | code that reads a setting: it dumps the table's values | `switch.txt` |
| `world` | 20 s | the screen; it makes no `WorldGen` | `world.txt` |
| `save` | 5 s | the app's own save documents (`project_bridge.rs`): that is `save-app` | `save.txt` |
| `save-app` | 10 s and a window | saves of other worlds than the three fixtures | `cartalith-godot/tests/fixtures/resave_gate/` |
| `func` | 7 s and a window | a class its probe does not name (`PopoutClose.hold`); values, and most functions are listed, not called | `func_shape.tsv` |
| `has` | 5 s | a call by name that is not behind `_has("x")` | `has.txt` |
| `export` | 15 s | a moved seam in the live export: the harness copies `export_render_with`'s composition. What `fans_under` answers reaches no file at all (`../refactor-r2-gaps-2026-12-29/`) | `export.txt` |
| `info`, `lod` | 3 s, 3.5 min | anything but those tiles | `info.txt`, `lod*.txt` |
| `lint` | 1.5 min | a finding that goes while another with the same text comes | `tools/clippy_list.tsv` |
| `layer` | 5 s | run it on the merged tree: it counts test lines too | `layer.txt` |
| `trace` | 1.5 min | values inside a stage beyond its reference worlds | `trace.txt` |
| `deny` | 5 s | can turn red with no change of ours (new advisories) | `deny.txt` |
| `android` | 10 s | behaviour: it compiles only | `android.txt` |
| `time` | 1 min | nothing is judged; compare with the parent on the same day | `time.txt` |
| `move_check commits` | seconds | what an `added`, `deleted`, `edited` or `rewritten` item says; a `use` widened below `pub`; `#[macro_use]` put on a `mod` line; a `//` comment moved to the wrong item. Full list: `../refactor-p1-2026-12-28/README.md`, "What it cannot see" | the step's `.list` |
| `surface` | 24 s, 78 s cold | `#[func]`s, code off this host's `cfg`, `pub(crate)`, docs, a type swapped for one of the same last name. **Read its list:** a line covers everything under its path, and `moved a => b` onto an item `b` that already looks the same hides a loss | the step's `surface.list` |
| GT-frame | about 55 min of windows, more while another lane holds the lock | 18 of the 23 cells with frames gate pixels (`gui/masks/info_cells.json` says why); the rest gate their check lines. A step that changes another screen runs that probe on parent and step and looks. Nothing a probe does not drive | `gui/`; frames in `C:/cw/rr_ref/gui` (`python -I $GUI/gui_ref.py verify C:/cw/rr_ref/gui`) |

The screen reference, its cells and its masks: [`gui/README.md`](gui/README.md). The GT-time numbers and what RR-1 found:
[`RR-1.md`](RR-1.md).
