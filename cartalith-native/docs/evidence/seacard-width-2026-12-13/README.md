# Hold cards no wider than the phone (2026-12-13)

Defect, found off-device on 2026-12-13 (`OUTSTANDING_WORK.md` row "Found on the 6T 2026-12-13"): a sea lane's hold card at
half height was 1 323 px wide on a 1 080 px phone (`_ctxphone_probe` leg R, when its unseeded empty-ground point landed on a
sea lane).

## Cause

`shell/phone_menu.gd`. The half-height list's rows (`_build_peek_row`) were Buttons with unwrapped text. A Button's minimum width is its whole label. `_peek_full_scroll` is a `ScrollContainer` with horizontal
scrolling off, so it passes its child's minimum width up to the panel. The sea lane's row "Delete sea lane "A → B" —
generated; Generate roads brings it back" therefore widened the whole card. The header title (`_peek_title`) had the same
fault at both heights: a long pin name widened the peek card too. That case was found by the new leg W.

## Fix

Two lines, each reusing a rule already in the file:

- The list rows wrap (`AUTOWRAP_WORD_SMART`), as the disabled reason line under them already does. They wrap rather than
  elide because this list is where the chips' cut labels are read in full.
- The header title elides (`OVERRUN_TRIM_ELLIPSIS`), as `_screen_head_title` already does.

`PhoneMenu` is built only by `DccShell._build_phone_shell()`, so the desktop and tablet cards (`context_card.gd`) are
untouched.

## Probe

- `_ctxphone_probe.gd` now has leg **W** (`_leg_width`). It runs last, on SEED's world generated again, with landmarks run,
  plus one user pin and one label, each with a long name. It holds each kind and raises the card to half: settlement,
  label, generated road, sea lane, landmark, pin, and empty ground. For each kind it asserts the peek and half widths
  are at most the viewport width. A kind with no fixture point is a FAIL, not a skip.
- The empty-ground point now comes from a seeded `RandomNumberGenerator` (`EMPTY_POINT_SEED`) and is checked empty for a
  touch pick (`_find_empty`). Before, the unseeded `randf()` sometimes landed on a sea lane and turned D and E red.
- `--density` is now accepted, so the 6T form (1080 x 2340 at 2.8125) can be run.
- `_cardbtn_probe.gd` leg P now samples the chip interior 4 px in from the left edge instead of 20 px. At 393 x 852 the
  wrapped "Info here (settlement & ecology)" put the old sample on a glyph. That leg was red before the fix as well
  (`logs/cardbtn_393_before.log`).

## Results (windowed, scratch APPDATA, the worktree's own debug dll)

| Run | Before (origin/main `phone_menu.gd`) | After |
|---|---|---|
| `_ctxphone_probe` 1080 x 2340, density 2.8125 | RED 124/129: sea lane half 1 481 px, pin peek and half 1 256 px | GREEN 129/129 |
| `_ctxphone_probe` 393 x 852 | RED: label 422, road 400, sea lane 439 / 591, landmark 400, pin 551 px | GREEN 129/129 |
| `_cardbtn_probe` 1080 x 2340, density 2.8125 | — | GREEN 41/41 |
| `_cardbtn_probe` 393 x 852 | RED 39/41 (leg P sample on a glyph, see above) | GREEN 41/41 (leg P moved) |
| `_ctxcard_probe` desktop 1600 x 900 | — | GREEN 157/157 |
| `_ctxtablet_probe` 2560 x 1600 touch | — | GREEN 67/67 |

Mutants (literal, one occurrence each, run on the after tree at 1080 x 2340):

- `mut_row`: removes the `autowrap_mode` line from `_build_peek_row`. RED 127/129: the sea lane half card is 1 481 px.
- `mut_title`: removes `_peek_title.text_overrun_behavior = ...`. RED 126/129: the pin's peek and half cards are
  1 256 px.

## Frames (opened and looked at)

- `frames/sbs_w_way_sea_lane_half_1080.png`: before on the left, after on the right. Before, the Delete row runs off the
  right edge. After, it wraps to two lines.
- `frames/sbs_w_poi_peek_1080.png`: before, the pin's title and the right chip column are cut off at the edge. After, the
  title ends in an ellipsis and both chip columns fit.
- `frames/sbs_w_landmark_half_1080.png`: a card that already fit, unchanged.
- `frames/sbs_393_three_kinds.png`: at 393 x 852, the sea lane half card, the pin peek card and the label half card,
  each shown before and after.
- `frames/cb393_chips_crop.png`: the 393 chip grid. All four chip borders are drawn. Leg P's failure there was its own
  sample point.

`logs/` holds the PASS/FAIL lines of each run.
