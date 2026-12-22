# Combined check of FX-06 and FX-15 on the merged tree `ca00bbc5` (2026-12-22)

Run in a detached worktree. Later commits up to the push are documents only.

| Gate | Result |
|---|---|
| GT-par | passed 7630, failed 0, ignored 240, binaries 84; doctests 1/0/2. HIT |
| GT-coast, six arms, three worlds | 90 of 90 digests equal `3_coast_run1.log` (R0). HIT |
| GT-world | the 420 `WDIG\|` lines equal `lane-a/gt_world_fix_run1.txt` (sha256 `a24bdcc1...`). HIT. Filter with `^WDIG\|`: `^WDIG` also takes seven `WDIG_COUNT` lines and gives another hash |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60`. HIT |

Not re-run here: GT-frame, and the save gate's app route.
