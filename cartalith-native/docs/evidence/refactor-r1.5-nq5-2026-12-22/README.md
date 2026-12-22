# NQ-5 (Godot-free half): damaged saves

Branch `r1.5-nq5-io` on `r1.5-fx09-verify` (`0fca6405`). Only `cartalith-io` and `cartalith-assets` change; **the repair is built and tested
but not wired**: the app still opens a damaged height map as it did.

## 1. Today's behaviour (measured, `0fca6405`)

How: `tools/nq5_probe_main.rs.txt` damages two committed archives (`full`: 96x64 with substrate and geology; `old`: 96x72, September 2026) and
`tools/probe.gd.txt` opens each in the real DLL, headless, through `project_open`, then draws the map, one tile and one cell. 204 files, no
crash, no panic, and **no warning except for the two geology rasters**. All 204 saved again, damage included. Per file: `logs/today.txt`.

An ordinary damaged byte never gets this far: its checksum fails and the save is refused. A NaN with a right checksum was written by a program.

| Raster | One cell | 8x8 block | Whole row | Whole field |
|---|---|---|---|---|
| **Heights**, NaN | everything right of and below the cell is black (a running-sum blur carries it on); the lakes change; the cell reads `nan` m | the same | everything from the row down is black | map black but for some water |
| Heights, +Inf | as NaN | as NaN | most of the map black | as NaN |
| Heights, -Inf | black as NaN, lakes unchanged | the same | as NaN | all black |
| Temperature | not run | 91 to 189 pixels of about 6 500 change | 394 to 670 | most of the map; the lakes can change; the readout says `nan` or `inf` |
| Rainfall | not run | no pixel changes, the readout says `nan` or `inf` | 69 to 284 | about half to most of the map |
| Flow, resistance, crust, age | not run | none | 0 to 112 | 200 to 3 803; flow also changes the lakes |
| River floor | not run | none | none; +Inf 4 372 | 222; +Inf 4 372 |
| Volcanic field | not run | none | 0 to 23 | 0 to 1 348 |
| Impact field, farm density | not run | none | none | none drawn |
| Regolith, rock contact | not run | the geology reader refuses its column with a warning; the world opens without its rocks (rock contact: only if the cells have a second layer) | same | same |
| Structural surface | not run | not in either archive; by reading, refused like the regolith | | |

`rasters/rock_contact.f32` is NaN **by design** where there is no second rock layer (5 365 cells of the committed fixture), so it is never
"damaged" by itself. No other raster of the nine committed archives holds a value that is not finite.

Why the heights spread: `project_open` and `load_save` hand them on unchecked; `build_water_bodies` compares and stores them (`wb_visit`,
`MinHeap`), and the renderer's blurs sum them.

![today, then repaired: one cell, a block, a row](heights_today_then_repaired.png)

## 2. The repair (`cartalith-io/src/repair.rs`)

- `repair_heights(heights, gw, gh, world)`: every cell that is not finite is filled ring by ring from the rim of the hole inwards; a cell takes the
  mean of its neighbours (sides and corners) that already have a height. Left and right edges join on world maps only. Same input, same bits.
- **Infinities count as damage**, like NaN: neither is a height, and clamping would invent a peak or a trench.
- A sound field answers `None`: read once, not copied. No usable cell at all: refused (`LoadError::NoUsableHeights`).
- `read_project_repaired`: `read_project`, then the repair, then the report. Other damaged rasters are named with their count and left alone.
  Stored map tiles go with a repair, because their key matches the damaged heights.
- `read_project` itself still returns the archive's own bits: the format tests pin rasters of arbitrary bit patterns, NaN included.

Limits: a large hole comes back smooth; a finite but absurd height (`1e30`) is not detected, since the format states no range; the other
rasters are not recomputed for the repaired land; the gallery thumbnail (`read_height_samples`) still samples the unrepaired heights.

Cost at 8192 x 8192: sound 14 ms, one bad cell 36 ms, all but one cell bad 2.8 s (medians of 5, `logs/time.txt`).

## 3. Declared sizes

Three readers reserved the size a member declares: `project::read_entry_bytes`, the flat reader's `read_entry`, and
`cartalith-assets::read_pack_entries`. The first two now share `read_declared` (at most 256 MiB on the archive's word, fallibly, given back if
false); the pack reader starts empty. Two more allocations trusted a declared **grid**: a product that overflows to 0 in the tree layout, and the
flat layout's territory. Both are checked now. `read_pack_entries_limited`, the folder import, gzip and the atlas already followed the data;
PNG decoding goes through the `image` crate (by reading; not tested here).

- A member whose size is wrong but whose checksum is right is whole, so it still **opens** (as it did for small errors).
- **New refusal:** a flat save whose `GW` x `GH` disagrees with its height map. Before, it opened with no map drawn at all.
- 51 chosen damaged ZIP64 archives (`tools/z64.sh`, `logs/z64.txt`): before, 3 aborts and 6 panics; after, none, and every other outcome is
  unchanged. (An earlier random run of 185 000 cases, also clean, is replaced by this list on the owner's word about test counts.)
- Speed: equal to before at every size, 512x328 to 8192x8192, and equal peak memory. A 64 MiB cap was tried first and read 8192 x 8192
  about 40 % slower (`logs/time_cap64.txt`).

## 4. Mutants (`logs/mutants.txt`)

22 of 22 killed, in a separate copy of the crates, control green before and after; the three FX-09 survivors are among them.

## 5. Wiring note for the later step

1. **Two one-word changes**, `tools/wiring.patch`: `WorldGen::load_save` (`cartalith-godot/src/lib.rs`) and `WorldGen::project_open`
   (`project_bridge.rs`) call `cartalith_io::read_project_repaired` instead of `read_project`. Both are needed: `project_open` reads the archive
   twice, the world comes from `load_save`'s read and the warnings from its own; and when `project_open` refuses, `engine_bridge.gd::_open_decode`
   tries `load_save` alone, which unpatched would open an all-damaged world.
2. **Order:** both calls come before anything is computed. `build_water_bodies` first runs later, from the draw, the paint mask
   (`loaded_water_mask`) or the warm-up, on the source `load_save` installed. So this must land before or with OG-11a's assert.
3. **Message:** already carried. `ProjectData::warnings` reaches `project_open`'s `warnings`, and `app.gd::_load_project` shows the first one, in the
   status line and as a toast: "opened X.ctl — 64 damaged cells in the height map were filled in from the cells around them; your file is
   unchanged until you save". `_plain_open_warning` passes it through. For a map with no usable height the shell says only "could not open X —
   the engine refused the save"; the reason is in the log. Showing `open_err` there would be a small shell change.
4. **The file is left alone:** nothing writes on open. `_open_publish` clears the dirty flag, and `_autosave_tick` needs it set. After the first
   edit, autosave writes `<name>.autosave.ctl` beside the project, never the project. Leave the flag clear: a second open repairs to the same bits.
5. **Atlas chunks** baked earlier from the damaged world stay in the cache: their key (`world_key_signature`) holds the parameters, not the heights.
   If that matters, the step should clear the atlas for a repaired world.
6. `load_save` prints a flat archive's warnings with the prefix "legacy import:", so the repair line gets it too, in the log only.

**Checked in the app** with the patch applied to a DLL and then taken back (`logs/wired.txt`): one cell opens with 0 (`full`) and 9 (`old`)
map pixels different from the sound world, a block 118 and 162, a row 294 and 369; the all-damaged saves are refused; re-saves hold no bad
height. This was headless: the toast itself has not been seen on a screen.

## 6. Documents to change when it is wired

`SAVEFILE_COMPAT.md` §6.4 and §8 (heights that are not finite; the flat grid check), `STATUS.md`, `OUTSTANDING_WORK.md`, `REFACTOR_PLAN.md` row NQ-5.

## 7. Gates (`logs/gates.txt`)

| Gate | Result |
|---|---|
| GT-par | 7 642 passed, 0 failed, 238 ignored, 84 binaries (7 625 on the base, plus the 17 new tests); against R0 names 40 added, 0 gone |
| GT-save, io route | 4 passed. App route not run: the app's save and open code is unchanged |
| GT-layer | 13 passed |
| Clippy, `cartalith-io` and `cartalith-assets` | 45 unique diagnostics before, 45 after, none new |
