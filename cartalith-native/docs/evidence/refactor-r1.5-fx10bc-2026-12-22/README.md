# FX-10b and FX-10c, first half: climate, hydrology, civ, assets

**Purpose (Ruling LE):** one seed gives one world on every device. 176 calls of the platform's maths in these four crates
now use `cartalith-jsmath`, our own code. Branch `r1.5-fx10bc`, from `58bdcea56`. Evidence of 2026-12-22, Windows PC, CPU.

## Result

- **No JS golden moved.**
- **Two changes a user could see, both small. The branch waits for the owner (OG-10); pictures in `pics/`.**
  1. **One sea lane** in the app's 800 km world on the 2 048 grid (seed 12345) takes another course for about 20 km, at most
     0.5 km aside. Its length goes from 232.49 to 232.64 km. In six other worlds no lane moved.
  2. **One hamlet on an imported heightmap**, only with `urban_snap_inputs` off (old saves): the houses on two plots change.
- **Nothing else visible moved** in those seven worlds: land, climate, rivers, factions, roads, towns and their people.
- `URBAN_RULES_VERSION` goes to 31, so every frozen town is listed once as "drawn by older rules".
- **`pow` is its own commit** (`eaf17c10f`), so it can be dropped. Read "The three new helpers" first. Dropping it also means
  allow-listing `powf` in the guard test, which a later commit adds.

## Commits

| Commit | What | Calls |
|---|---|---|
| `657259442` | `js_pow`, `js_tan`, `js_log2` | helpers only |
| `69d5c7a5c` | civ, town generator (`urban_adapter`, `setback`, `town_freeze`) | 14 |
| `a8fafcdd1` | climate | 22 |
| `c6c6e54c6` | hydrology, the two D8 tables included (same nine values) | 8 |
| `ceacdf37d` | the rest of civ | 90 |
| `d56110d5c` | civ's `sqrt` spellings | 7 |
| `ac0dcd8e9` | assets | 6 |
| `eaf17c10f` | every `pow`: civ 26, climate 2, hydrology 1 | 29 |
| `cc540beb0` | the guard test `cartalith-jsmath/tests/std_maths_ban.rs` | |
| `5c780d013` | five more rows for `js_pow`'s table (its first mutant survived) | |
| `64db2f4aa` | town rules version 31 and its fixture | |
| `1a95b7846` | a lint attribute in `pow.rs` | |

Every site is in `sites.tsv`, with its commit. `to_degrees` became `* 180.0 / PI` at the two sail-angle sites, to match the
reference; elsewhere `to_radians` and `to_degrees` stay (one multiplication, the same everywhere).

**Left on std, 17 calls in 11 functions,** each with its reason in the guard test's `ALLOWED`:

- `labels.rs`: `arc_label_layout`, `line_label_layouts`, `distance_to_line`, `cumulative`, `place_along`. They place glyphs
  for one frame and nothing is stored. FX-10c had listed `arc_label_layout` for a switch; it is display only.
- `way_audit.rs`, six functions: measurements for tests and censuses.
- `powi` everywhere: rustc turns it into multiplications of its own, not a platform call. Tests keep std.

## The three new helpers

Source: FreeBSD msun `e_pow.c`, `k_tan.c`, `e_log2.c`, by way of the Rust `libm` crate 0.2.16 (MIT; the Sun notice is kept in
`cartalith-jsmath/src/libm/pow.rs`). For `PROVENANCE.md`: *"`js_pow`, `js_tan`, `js_log2`: hand-ported from `libm` 0.2.16's
translation of FreeBSD msun; permissive Sun notice retained in the file; `js_pow` carries V8's own bracket."*

`bulk.js` and `bulk_cmp.rs`, `node` v26.15.1:

| Helper | Arguments | Differs from V8 | std differs |
|---|---|---|---|
| `js_tan` | 300 022 | 0 | 8 103 |
| `js_log2` | 267 656 | 0 | 82 |
| `js_pow` against V8's own `pow` (`--no-use-std-math-pow`) | 500 484 | 0 | 35 935 |
| `js_pow` against `node` as it normally runs | 500 484 | 36 008 | 132 |

- **`Math.pow` in V8 is not one function.** Its flag `--use-std-math-pow` is on by default, so `node` calls the platform's
  `pow`: V8's own answer differs per device. An exact copy of the default is therefore impossible, and would not serve Ruling
  LE. `js_pow` equals the port V8 ships itself. It differs from the default in the last bit of about 7 to 10 % of ordinary
  arguments, and in none of 4 million after rounding to `f32`.
- V8's port divides by a wider bracket than FDLIBM does. FDLIBM's own form differs from it on 4 % of arguments.
- `js_tan` and `js_log2` have no caller in these four crates; the later half needs them.
- `js_sin`, `js_cos` and `js_tan` still hand angles of 823 549 radians and more to the platform. Every caller here passes an
  angle, so none gets there.
- The two `ln_1p` calls (landmark flow terms, stored as `f32`) became `js_log(1.0 + q)`.

## What moved

Digests before and after each commit. Coast: 30 digests, `b1;c9`.

| After | GT-world, 420 lines | GT-bench CPU | GT-coast |
|---|---|---|---|
| before, and commits 1 to 3 | `fdec0720…` | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | same 30 |
| rest of civ, and all later ones | `dc993c27…` | unchanged | same 30 |

- **The seven GT-world lines** are one field, `civ.sea_routes`, on its seven routes, moved by "the rest of civ". One of that
  world's three lanes takes another course (picture `pics/sea_lane_before_left_after_right.png`, `lanepic.py`): its search
  compares near-equal costs, and the sail angle's last bits decide. The other two are bit-identical.
- **Six more worlds** (`worlds.rs`, `worldcmp.py`: 800 and 3 200 km; 1 600 km with tilt 35 and with manual wind; river density
  2; the whole world), 60 fields each: none moved, except one road's length in the whole world, by 7e-15 km.
- **Trade:** `PRE_PRICING_DIGEST` (our own recorded digest, not a JS golden) was re-recorded in the `pow` commit. The 567 flows
  and 45 unmet needs stand; sizes move in the last bit through `deliverable`. No world digest reads them.
- The `pow` commit changed nothing else in any of these worlds.
- **Climate's golden drift is not `hypot`.** `golden_parity_weather` blamed std `hypot` for its 1-ulp drift. With every call
  switched, the same 26 of 303 cells still differ, by at most 1.2e-7. The tolerance stays; the comment is corrected.

### Towns (`town_layout_lines.rs`, `laycmp.py`)

Seed 483920, 800 km, and the same land read back as an imported heightmap (no river network, so towns can be rotated).

| World | `urban_snap_inputs` | Towns | Rotated | Angle, last bit | Streets or buildings | `site_hash` |
|---|---|---|---|---|---|---|
| generated | on and off | 32 | 0 | 0 | 0 | 0 |
| imported | on | 31 | 26 | 4 | 0 | 4 |
| imported | off | 31 | 26 | 4 | 1 | 4 |

- A frozen, rotated town on an imported world can report that its ground changed. FX-10c accepted this.
- Frozen towns are drawn from their stored plan, so none moves. All are listed once as "drawn by older rules".

### The town that moved

Hamlet 8 at (6, 58), 164 people, on the imported world with `urban_snap_inputs` off. Two neighbouring plots swapped places in
the plan's list, so each got the other's houses: four buildings on those two plots end up to 7 m differently. The plots
themselves, the other 168 buildings and all 44 street pieces are the same.

- Picture: `pics/hamlet8_before_left_after_right.png` (whole hamlet above, close-up below, changed houses red).
- **Who can see it:** only someone who opens a project that was saved before `urban_snap_inputs`, made from an imported
  heightmap, with that town not frozen. New worlds have the switch on.
- `URBAN_RULES_VERSION` is 31. The nineteenth fixture is a rotated town with a road on a world without a river network; none of
  the eighteen moved. Its hash is another one with std `atan2`.

## Time

GT-bench, release, 15 repetitions each, before and after interleaved, **on a PC that other builds kept busy**. Medians there
are noise (whole run 19.5 s [14.8 to 88.4] against 21.0 s [14.8 to 41.0]), so compare the fastest runs:

| Stage | Before | After | Change |
|---|---|---|---|
| terrain total | 10 136 ms | 10 199 ms | +0.6 % |
| of which hydrology | 290 | 299 | +3.0 % |
| of which climate | 2 179 | 2 043 | -6.2 % |
| civilisation | 4 389 | 4 484 | +2.2 % |
| **whole run** | **14 820** | **14 829** | **+0.1 %** |

Per call (`cost.rs`): `js_pow` 40 ns against 14 for std, `js_tan` 9.4 against 5.6, `js_log2` 6.6 against 6.4. No single loop was
timed apart. **Erosion's `powf(area, m)` loops in the later half are the ones to watch.** Repeat the timing on an idle PC.

## Gates on the final commit

| Gate | Result |
|---|---|
| The five crates' tests, doctests included | 2 135 passed, 0 failed |
| GT-gold: every workspace test named golden, parity, baseline, pinned or digest | 669 passed, 0 failed, 18 ignored |
| GT-bench CPU digest | unchanged |
| GT-world | 7 of 420 lines, explained above (`gt_world_before.txt`, `gt_world_after.txt`) |
| GT-coast `b1;c9` | 30 of 30 the same |
| GT-save, io route | 4 passed |
| GT-layer | 13 passed |
| clippy `--tests`, the five crates | exit 0; no warning in the new files |

GT-world, GT-coast and GT-bench ran at `eaf17c10f`. The commits after it add tests, table rows, a lint attribute and the rules
version number, no maths.

**Mutants** (`mut.py`), each against a green control:

```
0 js_pow: FDLIBM bracket for V8's	control green(1)	mutant red	KILLED
1 town rotation: std atan2	control green(1)	mutant red	KILLED
2 climate sat_cap: std exp	control green(3)	mutant red	KILLED
3 hydrology receiver score: std cos	control green(3)	mutant red	KILLED
4 sea lanes: to_degrees	control green(1)	mutant red	KILLED
5 road distance: sqrt spelling	control green(1)	mutant red	KILLED
6 assets blur: std exp	control green(3)	mutant red	KILLED
7 harbour scale: std powf	control green(3)	mutant red	KILLED
8 rules v31: std atan2 against the nineteenth fixture	control green(1)	mutant red	KILLED
```

The `js_pow` mutant first survived; five more table rows (`5c780d013`) kill it.

## Discarded numbers: the shared build folder

Cargo names a workspace crate's output by its path inside the workspace, so lanes sharing `C:/cw/merge-target` can link each
other's crates. My first base build failed on another lane's `civ`.

- **Discarded:** that build, and the digests first taken for commits 1 and 2 under a debug-setting override. Both were taken
  again.
- **From then on** `RUSTC_WORKSPACE_WRAPPER` points at a pass-through of my own. `marker.sh` proves it: a marker in climate
  showed up in my test program and in one of seven `libcartalith_climate` files, mine.
- The release base was compiled whole, 19 crates in one locked run from my tree, and gives the same digests as the isolated
  debug base.
- Digests per commit come from debug builds, the final one from release. Base debug and base release agree.

## What remains

| Where | Std calls | Note |
|---|---|---|
| terrain | 124 lines | later half |
| erosion | 16 | later half; nine are `pow` in hot loops |
| engine | 8 | later half |
| godot | 151 | later half; most are drawing |
| **urban** | **29** | **the town generator itself (`field`, `wallhug`, `plaza`, `stretch`, `setback`, `riverbank`, `water`, `generate`). It is in nobody's half**, and it shapes every town layout |
| spatial, gpu, llm, knowledge | 17, 4, 8, 1 | user tools and readouts, mostly |
| shaders | not scanned | a GPU's `sin`, `exp`, `pow` differ per device; no helper can fix that. GPU worlds stay device-dependent |

To extend the guard test, add the crate to `CRATES` in `std_maths_ban.rs` and switch or allow-list what it prints.

**Not run:** the full workspace suite, GT-save's app route, the GPU arm, any device. That a phone now gives the same world is
argued from the code, not measured.
