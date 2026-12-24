# The fourth go-live's first part (2026-12-24)

`r1.5-merge12` = the working branch + `r1.5-small-a` (no needless redraws, the waiting list for lake edits) + `r1.5-small-b` (tests and probes
only) + `r1.5-newworld-look` (palette flip, number fields, the New world window). The tick boxes at Generate, the religion layer and C-4 are not in it.

- **Full suite** on `3b72e3ce5` (`suite.txt`): 7 890 passed, 1 failed, 258 ignored, 92 binaries. The one: `layering`'s
  `path_includes_are_the_known_26`, because the new guard `no_platform_maths.rs` includes the app's `params.rs`. It is a gate harness like
  `switch_dump.rs`, so it is listed as one, with the reason, until T1 moves `params.rs`. After that `layering` was run again: green. No other
  file changed, so the suite was not repeated.
