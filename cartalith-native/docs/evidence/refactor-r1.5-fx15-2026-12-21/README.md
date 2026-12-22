# R1.5 block B: FX-15a to FX-15d, shell GDScript against Rust

`REFACTOR_PLAN.md` §3.3, rows FX-15a to FX-15d. Measured 2026-12-21 on Windows x86-64, Godot 4.8 stable, base commit
`de0c4642`. **Measurement only: no caller is switched and no shipped behaviour changes.**

The GDScript side is always the shell's own script, run in Godot by `godot-project/_fx15_probe.gd`, or the same source
with one literal replaced (leg C's merged threshold, and the planted defects). It is never re-implemented. Values cross
to Rust as raw float bits or lossless run lengths.

| Row | Inputs | Result | Who sees it |
|---|---|---|---|
| **a** `plates_for_km` | all 100 000 widths the dialog can hold (`SpinBox` 1..100 000 km, step 1) | **EQUAL** at every width | nobody |
| **b** `overlay_adjust.gd` | 51 cases x 7 417 inks, plus 300 random HSL stacks x 7 417 inks; 35 documents | Levels, Curves, Gradient map **EQUAL**; **HSL differs on greys**: 0 of 378 267 pixels in the fixed cases, 5 of 2 225 100 in the random ones, one 8-bit level each | in practice nobody |
| **c** threshold 0.03928 / 0.04045 | 256 8-bit values; all 314 070 floats between the two; every decision that reads the result | 8-bit values **EQUAL**; every float between moves by at most 7.6e-7; **one decision changes: the pin glyph's ink on 34 of 16 777 216 fill colours** | a user whose faction colour is one of those 34 |
| **d** `_simplify_keep` | 290 strokes (20 599 points) committed; 20 050 strokes (1 307 472 points) in the full run; 200 000 distances | **EQUAL**: same kept indices, distances equal to the bit | nobody (on x86-64) |

Raw logs: `probe_abd.log`, `probe_c.log`, `rust_b_fixed.log`, `rust_b_random.log`, `rust_ad.log`, `mutants.log`.

## a. Plate count

- Candidate: `cartalith_engine::plates::plates_for_km`. It needed no change to equal the GDScript.
- The field was checked through the shell's own `DccWidgets.number`: typed or restored fractions, negatives and values
  over the maximum all become whole kilometres in 1..100 000, so the sweep is complete.
- The nearest any width comes to a rounding boundary is 3.05e-6 plates (2 172 km). A different platform's `log`, a last
  bit off (about 1e-15), cannot change a count.
- Standing test: `plates::tests::equals_the_gdscript_at_every_dialog_width`, from the lossless fixture (37 runs).

## b. Overlay adjustments

Inks: 256 greys, a 17-step RGB lattice, near-greys, 2 000 random float colours, floats in leg C's band, four colours
outside 0..1. Alpha runs through 0, 0.5 and 1. "Pixel" is the 8-bit level the ink's `Color` rounds to.

| Kind | Cases | Ink results | `Color` differs | Pixels differ | Largest channel difference |
|---|---|---|---|---|---|
| Levels | 12 | 89 004 | 0 | 0 | 0 (6e-14 before the clamp) |
| Curves | 9 | 66 753 | 0 | 0 | 0 (bit-equal) |
| Gradient map | 7 | 51 919 | 0 | 0 | 0 (bit-equal) |
| HSL | 17 | 126 089 | 25 765 | 0 | 0 levels (8.0e-5 before rounding) |
| mixed stacks | 3 | 22 251 | 9 358 | 0 | 0 levels (4.0e-5) |
| Display P3 stage | 3 | 22 251 | 1 255 | 0 | 0 levels (1.7e-5) |
| random HSL | 300 | 2 225 100 | 365 241 | **5** | **1 level** (1.0e-4) |

- **Cause.** Rust's `hsl_oklch` has two exact-grey branches (Ruling CF item 1) that the GDScript port never received. A
  grey ink, or any ink at saturation -1, comes back from the GDScript with channels up to 1e-4 of a level apart, and
  from Rust exactly neutral. All five differing pixels are grey inks whose result lies within 5e-5 of a half level.
- Alpha is carried untouched by `color()` in every case; the Rust stack has no alpha, so its caller must carry it.
- **Documents:** 34 of 35 answered alike, refusals in the same words. The exception is `[]`: Rust reads it as an empty
  stack, the GDScript refuses it. The shell never writes it.
- **Saving:** `get_stack_json()` writes about 15 digits, so 299 of the 300 random stacks are saved rounded in the last
  digits. The fixed cases, with round numbers as the panel gives, are saved exactly. Rust would write every digit.
- `srgb_to_oklab` and `oklab_to_srgb`, which `render_workspace.gd` calls directly, agree within 3.7e-13 of a level.

## c. Luminance threshold

`markdown_highlighter.gd::_luminance` and `map_overlay.gd::_lin`, each against its own source with `0.04045`.

- No 8-bit channel value changes in either script. All 314 070 32-bit floats in (0.03928, 0.04045] do, by -2.3e-9 to
  +7.6e-7 linear; at most 2.8e-4 in a contrast ratio against white and 6.8e-4 in CIE76. Outside the band nothing moves.
- **Markup colours:** both themes' palettes, 13 inks each, are identical, and `palette()` is `legible()`'s only caller.
- **Faction and label guards:** 1 830 `restyle_factions`, 2 700 `guard_ink_pair_report` and 900
  `guard_adjusted_factions` runs over all 15 style treatments: no other mode, no colour moved.
- **Pin glyph ink: 34 fills change**, all from the near-black glyph to white. `PIN_GLYPH_DARK` is
  `Color(0.05, 0.04, 0.03)`: its green is a float in the band, so the review's "no 8-bit colour lies between them" does
  not cover it. On those fills the two inks contrast equally to about 3e-5 (4.4418:1 against 4.4419:1), so legibility
  is the same; the glyph flips colour. None of the 34 is a shipped faction colour or one `civ_faction_color` can
  produce (those hold a 57 and a 198). The list is in `probe_c.log`. The settlement pin (`_draw_settlement_pin_marker`)
  applies the rule always, `pin_glyph_ink` only with a pin treatment or a live overlay stack.
- With invented float colours a flip is possible elsewhere too: 1 of 200 000 text colours with a channel in the band
  took one more 5 % step in `legible()`.

## d. Stroke simplification

- Candidate: `cartalith_spatial::stroke_simplify::simplify_keep`. The points are 32-bit (`Vector2`), and so are Godot's
  closest-point and distance calls; only the comparisons with the tolerance are 64-bit. The candidate does the same.
- **No recorded human strokes exist in the repository.** The "captured" strokes are simulated pointer tracks (curve,
  scribble, zigzag, loop, retrace, axis-aligned, straight) fed through the tool's own `_on_press` and `_on_drag`, over
  four map widths, the slider's radius range and several zooms, so the spacing filter and unit conversion are real.
- Edge cases: 0, 1 and 2 points, duplicates, all points equal, collinear (exact and with 32-bit noise), closed loops,
  there and back, distances exactly at the tolerance, equal farthest points, ends nearer than Godot's own same-point
  bound, NaN and infinity, and a 5 000-point lattice walk full of ties.
- Standing tests: `stroke_simplify::tests`, from two fixtures. `FX15_STROKES` and `FX15_DISTANCES` name a larger dump.

## Mutants

Controls green first; each defect is one literal, planted alone (the four Rust ones of row b together, graded per
kind). GDScript defects are planted by the probe's `--mutant`, Rust ones by an exact-once replacement restored after.

| Row | GDScript defect | Caught by | Rust defect | Caught by |
|---|---|---|---|---|
| a | 30.0 to 30.001 | 3 690 km: 22 against 23 | 30.0 to 30.001 | 3 690 km |
| b Levels | exponent 1.0 to 1.001 | 50 602 `Color`s | the same | 50 602 |
| b Curves | tangent limit 3.0 to 2.99 | 20 857 `Color`s | the same | 20 857 |
| b HSL | chroma factor 1.0 to 1.001 | 4 075 pixels, 1.5 levels | the same | 4 075 pixels |
| b Gradient map | green weight 0.7152 to 0.7142 | 28 497 `Color`s | the same | 28 497 |
| c | threshold 0.05 | 2 8-bit values in each script | (both sides are GDScript) | |
| d | `best > tol` to `>=` | 10 strokes | the same | 10 strokes |
| d | `d > best` to `>=` | 15 strokes | the same | 15 strokes |
| d | | | same-point bound 1e-20 to 0 | 151 of 2 400 distances |

## Not covered

- **Android (arm64).** Everything ran on Windows x86-64. Compilers for arm64 may fuse a multiply and an add into one
  rounding; whether Godot's Android build does was not checked. As a gauge, the Rust candidate rebuilt with fused
  arithmetic kept different points on 39 of the 20 050 strokes and gave another last bit on 23 568 of 200 000
  distances. So FX-15d's equality is proved for x86-64 only. Running leg D on a device would settle it.
- Real pen or mouse recordings (see d).
- The province-border shader and other drawing that consumes `overlay_adjust.gd`: only the colours it is given were
  compared, not frames.

## Reproduce

```text
godot --headless --path <project copy> -s res://_fx15_probe.gd -- --out DIR --legs ABCD
FX15_DIR=DIR cargo test -p cartalith-godot --test render_it fx15_overlay_adjust:: -- --ignored --nocapture
cargo test -p cartalith-engine --lib plates::
cargo test -p cartalith-spatial --lib stroke_simplify
```

`--stacks 300` gives the random HSL cases, `--strokes 20000` the full stroke run, `--mutant NAME` a planted defect.
