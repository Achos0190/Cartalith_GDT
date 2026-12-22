# C-1: rock resistance (S7) ahead of the orogen relief (S6), CO-9 (2026-12-22)

`REFACTOR_PLAN.md` C-1, `CAUSAL_ORDER_DESIGN.md` §3.1. Branch `r1.5-c1` from `4905670c` (T8-c), code commit `e804693d2`, not
pushed. One call moved in `generate_terrain_inner`: S5, S7, S6, S8. No generated value moved. S6 does not read the field yet;
that is C-4, and a line at the call says so.

## Why it is an identity (read at the code)

- `relief::resistance` takes shared references to `base_raw`, `age_field`, `plate_id` and `plates`, reads `gw`, `gh` and
  `window`, and returns a new grid (`resistance_from_crust` in a planet window, else `compute_resistance`).
- `relief::orogen_relief` is handed none of those four, nor `resistance_field`. The one thing it can write that outlives it is
  `field`, which S7 is not handed. `orogen_dissect` gives the stream-power kernel a grid of zeros as resistance, with `resist: 0.0`.
- There is no side channel: the terrain and erosion crates hold no global state but a trace sink and a test counter.
- Belts on or off, World Structure and window or planet are branches inside those two functions, over the same arguments. Neither
  receives the GPU set.

## The graph and the traces

`stage_graph.txt`: S7's entry and its row move above S6's. No stale value changes. `order_only.txt`: for each of the 17
recorded worlds (1 316 lines) the sorted lines are equal, and S7's row moving up one place is the only difference.

## Peak memory (`peak.txt`, `peak.py`), MiB, median [min..max]

| World | n | Working set before | after | Commit before | after |
|---|---|---|---|---|---|
| bench, 2 048 wide | 3 | 647.6 [647.0..647.7] | 647.7 [647.2..648.0] | 858.1 [857.9..858.3] | 857.0 [857.0..858.8] |
| the same world, 4 096 wide | 3 | 2050.7 [2050.7..2050.9] | 2050.9 [2050.5..2051.5] | 2321.4 [2321.2..2321.9] | 2321.4 [2320.8..2322.3] |
| region 3 200 km, belts, terrain only | 6 | 621.1 [620.3..622.7] | 621.0 [620.6..621.4] | 630.6 [629.9..632.3] | 630.7 [630.2..631.0] |
| planet, belts, terrain only | 3 | 486.3 [486.1..486.9] | 487.1 [485.8..487.2] | 492.1 [491.8..492.9] | 493.5 [491.4..493.6] |

**The peak does not rise.** The grid held through S6 is 10.2 MiB at 2 048 x 1 311 and about four times that at 4 096; the medians
differ by under 2 MiB and the ranges overlap. An earlier set of three on the 3 200 km region read 1.6 MiB higher after; the six
above did not repeat it. The relief stage itself does hold one more grid, so its own high mark is presumably higher, but it is not the
run's. No drop was moved. If C-4 makes S6 the peak, `oro` can be freed as soon as `t` is built from it, which returns one grid.
Measured on this PC only, not on a phone.

## Gates (`gates.txt`, `gates.sh`), all on the committed tree `a7ff64de`

| Gate | Result | |
|---|---|---|
| GT-par (JS goldens inside) | `passed 7630 failed 0 ignored 239`, doctests 1/0/2; names against R0: 0 removed | HIT |
| GT-coast, six arms | 90 of 90 identical | HIT |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | HIT |
| GT-bench GPU | `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852` | HIT |
| GT-world | 420 lines, `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` | HIT |
| GT-trace | `stage_graph` 6 passed; `stage_reference` by name with the feature on: 17 of 17 traces, 17 of 17 worlds | HIT |
| GT-switch | four hashes equal lane A's | HIT |
| GT-save, io route | 4 passed | HIT |
| GT-layer | 13 passed | HIT |
| Clippy | as configured exit 0; capped 988, the same 5 extra and 8 gone against R0 as T8-c | HIT |

The first two lines of `gates.txt` are not gates: the graph test going red on the moved call before its file was regenerated,
and the re-recording.

**Mutants** (`mutants.py`, `mutants.txt`), control green before and after: the call put back with the graph file unchanged, red
(2 tests); put back with the graph file regenerated unread, red (the recorded worlds).

**Not run:** GT-save's app route (needs Godot); GT-trace on the bench and coast worlds at full size (two more traced release builds;
their final digests hold); GT-lod; timing.

## For the documents lane

`REFACTOR_PLAN.md` §2's GT-trace command runs `stage_graph` only. The reference worlds need
`cargo test --release -p cartalith-engine --features stage-trace --test stage_reference -- --ignored`.
