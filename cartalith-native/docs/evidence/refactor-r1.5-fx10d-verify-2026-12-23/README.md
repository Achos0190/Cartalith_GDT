# Check of FX-10d with FX-10e: our own maths in the second half

2026-12-23, branch `r1.5-fx10d-verify` = `r1.5-fx10d` (`6d81d4383`) with `claude/codebase-refactor` (`1230d360c`) merged in, no conflict. I built none of it; no source file is changed here. "Today" below is `claude/codebase-refactor`.

**Right in what it does, and nearly ready: FIX ONE LINE FIRST, then MERGE.** The full suite is red on one test: `cartalith-gpu` now uses `cartalith-jsmath`, and the workspace's own list of crate edges does not know it
(`cartalith-rng/tests/rng_it/crate_layering.rs`). The builder ran 14 crates and not that one. The mend, tried and green, is that line: `("cartalith-gpu", &["cartalith-jsmath", "cartalith-noise"])`, and `jsmath` in the row of `CRATE_GRAPH_TARGET.md`.

**It does what it was made for.** While a world is made, no call reaches the platform's maths any more; on another platform the same seed gives the same world to the bit, and today it does not.

## 1. Another platform, on this PC

`tools/plat.rs`: the test program itself carries the C library's functions, `sin` to `cbrt`, 38 of them. The linker takes a name of the program before one of a library, so **every** call of the platform's maths lands there, whatever wrote it: a macro, an alias, std,
another crate. One arm answers as this PC does, the other one unit in the last place beside it. Every call is counted. Control: 20 kinds of call, all 20 differ between the arms.

| | Today | FX-10d |
|---|---|---|
| Calls of the platform's maths while a world, its places, roads, lanes and town plans are made | about 88 million on a planet (`pow` 73, `sin` and `cos` 4 each) | **none, on 30 worlds of 30, and the two bench worlds** |
| GT-bench, region: this platform, and the one beside it | `terrain=0ea1661af214cc3c`, `fb061eebda815662` | `497ed02ddc9fcb5f`, **the same** |
| GT-bench, planet | `68d03a925841ffea`/`e6e8aba29fe95e0a`, `c1a3e206ecd87e0e`/`bf81b19bf29904da` | `17b3cd2ee56a27e3`/`ee0ceb94b94db41b`, **the same** |

This also answers "did every call that shapes a world really change": yes, by counting and not by reading.

**The app's own 1 625 library tests on the other platform:** with FX-10d 14 fail, every one about a picture (tiles, exports, river strokes, the scale bar, a colour stack). Today 19 fail; the five more are a road's end at a town, the mirror and the leg measure of the road tool,
and `committed_fixture_worlds_equal_what_the_engine_produces_today`: the worlds. So "only draws" holds for the whole of what those tests touch. I also read these kept functions at their callers: `slope_at` in `render`, `pack` and `sample_bridge`, `material_weights`,
`tile_river_thresh`, `edifice_furrow_at`, `recut_run`, `delta_fans`, `visible_share_at`, `levels_channel`, `clipped_length`, `entry_gain`, `boost_level`, `boundary_dist_cells`, `aspect_of_gradient`, `flow_log_max`, `section_profile`, `sample_along`,
`vertical_measure`, `chain_relief`, `compass_bearing`, `changed_share`, `bank_frontage`, `footprint_over_parts`, `steepest`, `synthesize_info_tile`, `line_label_layouts`, `distance_to_line`, `covers_bucket`, `ciede2000`: each reason is true.

**Not covered:** worlds made on the graphics card; the running app's bank sites and drawn rivers beyond what the library tests touch (I read that path: a town's bank is measured on the ground width, never on what the zoom shows, `BankQuery::ground`).

## 2. How often a tie falls the other way

Thirty worlds of my own (`tools/fxv.rs`; 14 planets, 16 regions of 150 to 3 200 km, the app's settings), `worlds.txt`.

| | **What the owner decides on:** the same seed before and after FX-10d, on this PC | For comparison: today's program on two platforms (*) |
|---|---|---|
| **A river steps aside** | **1 of 14 planets, 0 of 16 regions** (5 river cells of 158 463) | 8 of 14, 0 of 16 |
| **A road** | **0 of 2 082** on 30 worlds | 102, on 6 planets |
| **A town** (place, name, people) | **0 of 1 387** | 33, on 3 planets; on one, 26 of 50 |
| A sea lane | 2 of 157, on one region | 1 |
| **A town plan** | **33 of 1 387**, on 16 worlds (2.4 %; the builder: 27 of 877, 3.1 %) | 171 |
| Land over 1 m higher or lower | 2 worlds: 577 cells at most 203 m, 252 cells at most 523 m | 12 worlds |

(*) One unit in the last place on *every* call. Two real platforms differ on fewer, so read this column as the upper end.

**The cause is confirmed.** On my planet the river's cell 957, 898 sends its water to the cell south-west instead of south, and the bed goes with it: the builder's bench planet in small. The right-hand column is the proof: there nothing but the last digit
of the answers was changed, in one and the same program, and the same kind of thing happens, only more often. With the builder's bench planet (which my first world is not: other settings) that makes 2 planets of 15 with a river one cell aside, and one road in 2 158.

**So the choice is:** once, about one planet in seven has a river a cell aside for the same seed, against today, where a phone and a PC can give another planet each time. The README's "Land ...: nothing" at its top is a little too good; its last section has it right.

## 3. The helpers

450 350 arguments for `js_tanh`, 454 715 for `js_pow(2, x)`, mine: every branch border with six neighbours each side, zeros, infinities, NaN, the smallest and largest numbers, all whole and half powers from -1 080 to 1 030, and random ones.

- **`js_tanh`** equals `node` 26.15.1 on all of them (the PC's own on all but 58 498). Against 60 digits: off by at most 1.65 units in the last place.
- **`js_pow(2, x)`** differs from `node`'s default on 7 %, always by a last digit, as its comment says (that default is the platform's own). Against 60 digits: off by at most 0.84 units. Exact on whole powers.

## 4. Old projects and frozen towns

`populated_2026-12-21.ctl`, a real project of the older app with one frozen town (rules 30) and eight others, opened by this library: it opens, says "1 frozen town was drawn by older rules or other town switches", the town reads "drawn by rules v30 (current v32)", and after a save its stored plan
is the same to the byte. The eight others are laid out live, by today's rules.

## 5. The wall test's bar

**Justified.** The old bar was a note on six towns, not a property. On 160 walled towns of my own (`tools/wall.py`) the refit changes the people by more than 10 % on 43 before FX-10d and 43 after, by at most 73 % on both; a last digit alone, on today's program, moves the six cases by up to 5 points
(-9.3 to -3.9 %). What the test really protects holds on all 160: no street lot and no block is added or removed. *Found on the way, not FX-10d's:* its comment "stays within 12 %" is true of those six only; one walled town in four is outside it.

## 6. The guard

Every other way round it of the first check is closed. Ways I found, each compiles and is **not seen** (`guard.txt`):

| Way | How likely |
|---|---|
| `x.r#sin()`, the name written raw | only on purpose |
| the C function declared and called, `extern "C" { fn sin(x: f64) -> f64; }` | only on purpose |
| `br#"\\"#` earlier on the line: the scanner takes the raw byte string for a plain one and skips code up to the next quote | rare |
| **a new call inside a function that is on the list**, such as `render::delta` | **the likely one**; the list is by function, so it is by design |

None of the first three is in the tree today. Small mends: ban a `#` before the name and an `extern "C"` block outside the keystore, read `b` before `r"`. **Better than more words: the count of section 1 as a test of its own,** one small world, zero calls.

## 7. Gates

- **Full workspace suite, once: 7 852 passed, 1 failed** (above), 258 ignored, 90 binaries, doctests 1 / 0 / 2. With the one line mended, that crate's tests: all green. The rest was not run again.
- Clippy, workspace, all targets: exit 0, none on a line this branch changes.

**Not run:** the graphics card, a window, a device, timing, GT-save, GT-coast and the ignored baselines (the builder's runs stand).
