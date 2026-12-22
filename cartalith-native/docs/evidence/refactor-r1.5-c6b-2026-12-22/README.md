# R1.5 step C-6b: craters wear by their own age and by where they lie

2026-12-22, branch `r1.5-c6b` on `17abf8ab`. CO-4 and CO-10 of `CAUSAL_ORDER_DESIGN.md`; owner Ruling LC items 8, 11, 13 and 20; the
rule and its constants are those of `refactor-r1.5-c6a-2026-12-21/CRATER_CALIBRATION_SHEET.md`. Behind `crater.own_age`, **off in the
app until the owner has seen the frames** (OG-10).

STATUS_LINE

## 1. What was built

- `cartalith-terrain/src/crater_age.rs`: the rule (`kept`), the depth of a new crater (`fresh_depth_m`), the slider (`slider_speed`), the
  two crater shapes (`CraterForm`), and the levelling under craters (`level_under_craters`).
- `stamp_craters` is now `place_craters` (every random draw) followed by the stamp. `stamp_craters_on` takes the ground the craters strike.
  With the switch off both are the old arithmetic, bit for bit.
- Stage S9 (`relief::craters`) reads the belt weight S6 made, at each crater's centre, and an estimate of the sea level, from which it gets
  metres per height unit. Stage S12 (`relief::remap_land`) levels the ground under the craters and puts each back.
- "Mountain belt" is `orogen::belt_weight`, 0 to 1, the weight that already protects ranges in the levelling. Between the two speeds the
  blend is geometric: 4 m/Myr at 0, about 38 at a half, 367 at 1. `None` means the relief stage did not run; the craters then wear at the
  quiet speed.
- The slider: `4^(2s - 1)`, so 1 at the middle, a quarter at the left end, four times at the right. **The reach of 4 is my choice**: the
  owner set the middle, the direction and "never zero". Four puts the left end's quiet ground at 1 m/Myr, the lowest the sources allow.
- Two more judgements the sheet leaves open: the rim is a fifth of a new crater's rim-to-floor depth (the proportion the stamp always
  drew), and the central peak shrinks with the bowl as well as with the rim, so a filling floor buries it.

### CO-10 is not a protection mask, and why

The plan has the levelling spare craters "as it spares volcanoes", with a protection weight. That is wrong for a hole. A protected cell
keeps its height above the sea while the land round it sinks: right for a cone, but it lifts a crater's floor out of the ground. On a test
mountainside a 200 m deep bowl became a hill about 1 800 m high (`a_protection_weight_would_turn_a_crater_into_a_hill`). A closed bowl
escapes that only because Ruling II already keeps basins. So the craters are lifted off, the ground levelled, and each crater put back at
its own depth: 200 m stays 200 m, on flat ground and on a slope. Without either, the bowl on the slope kept 49 m of its 200.

RESULTS
