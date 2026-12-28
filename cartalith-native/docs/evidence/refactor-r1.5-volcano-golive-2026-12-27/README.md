# The volcanoes, the sea floor and the lava go live (C-11, C-12, C-13, the lava course, the lava style), 2026-12-27

Branch `r1.5-volcano-groups`, worktree `C:/cw/pile`. The owner approved all five on 2026-12-27 (Ruling LC items 70 to 75) on condition that the last check
(`../refactor-r1.5-volcano-groups-verify-2026-12-27/`) passed. It passed but for one test. Section 1 mends what that test found; the rest is the switch-on.

## 1. The mend: a lake at the foot of a volcano is no lake in its crater

**Cause, found again from the ground up** (`tools/dry.rs`, on the ground the step gets). `edifice_pits::dry_active_craters` dries the pools of a living volcano's
**summit zone**: 0.40 of its radius, or 1.25 times the crater's rim, whichever is wider. On a stratocone or a shield the crater is much smaller (volcano 20 of the failing
world: rim 1.5 cells, zone 10.9), so most of the zone is slope. With the height limit that cone is lower, and a lake laps on its foot: a pool of 694 cells at 600 m, its
bed at -62 m, none of it in the crater and 21 cells in the zone. The step lifted 20 of them, up to 512 m, into a flat terrace, and left the one under the sea level as the lake cell
the test saw. Both signs have one cause: **the zone is not the crater.** Skipping cells under the sea level was not the fault.

**The mend.** `volcano_attr::crater_t` is the crater: the rim with the same quarter of margin, and at least the vent's own cell. With `volc.height_limit` the step keeps to it;
without, to the summit zone as before.

**Why the switch and not always.** An ungated zone would move **3 of 51 of today's worlds** (45 cells: 5507, 5519, 9110). The brief says to stop there. Tied to the height limit, today's worlds keep
every bit, and from the switch-on every world has the right rule. The old arm goes when the switches go (RR-5).

**Proof, on 51 worlds** (147 living volcanoes; `measure/hash_before.txt`, `hash_after.txt`, `sweep_before_summary.txt`, `sweep_mended_summary.txt`):

| | Before the mend | Mended |
|---|---|---|
| Switches off: worlds whose land, rain, warmth, rivers, volcano marks or rock differ | | **0 of 51** |
| Switches on: worlds that differ | | 4 (the failing one, 5507, 5519, 9110) |
| Switches on: lake cells in a living volcano's crater | 0 | **0** |
| Switches on: terraces (a raised cell over 100 m above a lake cell beside it) | 8, on 2 worlds | **0** |
| Switches on: cells the step raises, outside a crater | 26 | **0** |

Every gate with the switches off has its known value (`measure/gates_off_mended.txt`).

**The tests.** `an_active_crater_holds_no_lake_and_glows_on_an_app_world` now says what it protects, no lake in a living **crater**, and has a second world. The old control needed `peak_earth` off, a setting
the app does not ship, to show a pool at all; seed 5505 holds a lake in a living crater without the step under the app's own settings, the only one of 51 (`measure/without_the_step.txt`), and none with it.
New: `a_lake_at_the_foot_of_a_living_volcano_is_left_alone` (`cartalith-civ`) and `the_height_limit_keeps_the_dry_step_to_the_crater` (`cartalith-engine`, the wire). Five mutants, all red (`measure/mutants_mend.txt`).

**Left, a new row:** `volcano_look::crater_lake` colours a lake acid by the same summit zone, so a lake on the slope or at the foot of a living or dormant volcano is turquoise in Satellite relief. Mending it changes today's pictures.
