# `_has("name")` guards against the Rust `#[func]` names (main loop, 2026-12-21, tree `C:/cw/r0` at `926d06b9`)

Lane D suggested this join: a shell `_has("x")` whose `x` is no `#[func]` silently does nothing.

Command (Git Bash, from `C:/cw/r0/cartalith-native`):
`grep -rhoE '_has\("[a-z_0-9]+"\)' godot-project --include=*.gd` (722 distinct names) against the `fn` names within 3
lines after each `#[func` in `crates/cartalith-godot/src` plus every `rename = x` (953 distinct names); `comm -23`.

Result: 12 names unmatched, all false positives: they are `_host_has("...")` guards on shell objects (`menus.gd` on
`app.gd`'s `select_back`, `current_faction`, ...) or a doc comment (`engine_bridge.gd` on `erode_defaults`). **No engine
`_has` guard names a missing `#[func]` at this tree.** The gate for R2: re-run this join after every rename; any
non-host unmatched name is a stop.
