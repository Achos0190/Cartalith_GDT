# The third go-live with OG-11d joined (2026-12-23)

`r1.5-merge11` = `r1.5-merge10` (`0225c17b1`, its README in `../refactor-r1.5-merge10-2026-12-23/`) + `r1.5-og11d-verify`
(`6e86f9d53`, one name for a lake across the date line, checked twice). One conflict, the line pin of `project_bridge.rs` in
`layering.rs`: both sides' lines added up, 10 613.

- **Full suite** (`suite.txt`): 7 888 passed, 0 failed, 258 ignored, 90 binaries; doctests 1 passed.
- **Timing** of `r1.5-merge10` against SW-1's live order (`timing.sh`, `timing_runs.txt`), five alternating runs of two repetitions each, on a
  PC that was also doing other work: 800 km 9 409 to 9 368 ms (ratio of medians 0.996, of minima 1.036), planet 8 765 to 8 654 ms (0.987,
  1.026). Within OG-7's 10 %. All parts together; the sediments were not timed alone.
- **Not run on this tree:** the bench, tile and world records (OG-11d changes labels only; its lane did not re-run them either), a window, a device.
