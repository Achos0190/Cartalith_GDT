#!/bin/sh
# GT-has (REFACTOR_PLAN.md section 2, G0-e1): the `_has("name")` / `#[func]` join.
#
# What it checks: the shell guards engine calls with `_has("x")` (a `has_method` test on the WorldGen node). A guard
# whose `x` is no `#[func]` silently does nothing: the feature it guards looks absent and no test fails. A rename
# or a deletion of a `#[func]` in the refactor is exactly that mistake. This joins every guarded name in the shell
# against the Rust side's `#[func]` names and prints the names that match no `#[func]`.
#
# Method (EV refactor-r0-2026-12-21/has_guard_join.md): the guarded names are
#   grep -rhoE '_has\("[a-z_0-9]+"\)' godot-project --include=*.gd
# the Rust names are the `fn` names within 3 lines after each `#[func` in crates/cartalith-godot/src (attribute
# arguments, a doc comment or a second attribute may sit between the two), plus every `rename = x`; the output
# is the set difference (`comm -23`).
#
# Expected output: exactly the 8 names in EXPECTED below, none of which is an engine guard. Seven are
# `_host_has("...")` guards on shell objects (menus.gd asking app.gd: the regex also matches the tail of
# `_host_has(`), and one (`erode_defaults`) is a doc comment in engine_bridge.gd; each was opened by hand at
# a3405de2, see the README of EV refactor-r2-0-2026-12-21/lane-b. Four left on 2026-12-23 with menus.gd's branches
# "Not built yet" that could never show (Ruling LC item 42). Another name, or one of the eight gone, is a STOP: either a `#[func]`
# was renamed or deleted under a live guard, or a shell guard was added/removed (then update EXPECTED with the
# reason).
#
# Must never: change a file, or print a name it did not compute. Exit status: 0 when the output equals EXPECTED,
# 1 otherwise (the differing names are printed). Run from cartalith-native/ (a repository path is not assumed:
# the script moves to its own parent).
#
# Only POSIX sh, grep, sed, awk, sort and comm (Git Bash on Windows, any Linux): `LC_ALL=C` fixes sort order and
# `tr -d '\r'` removes the carriage returns a CRLF checkout adds.
LC_ALL=C
export LC_ALL
cd "$(dirname "$0")/.." || exit 2

# The 8 known false positives (see the header). Sorted.
EXPECTED='context_module_registry
context_panel_modules
context_tabs
context_window_back
current_faction
erode_defaults
planner_in_window
select_back'

tmp="${TMPDIR:-/tmp}/has_func_join.$$"
mkdir -p "$tmp" || exit 2
trap 'rm -rf "$tmp"' EXIT INT TERM

grep -rhoE '_has\("[a-z_0-9]+"\)' godot-project --include=*.gd | tr -d '\r' | sed -E 's/^_has\("(.*)"\)$/\1/' | sort -u >"$tmp/guards"

# `fn` names within 3 lines after each `#[func`: awk keeps a countdown set by the attribute line.
find crates/cartalith-godot/src -name '*.rs' -print0 2>/dev/null | xargs -0 cat | tr -d '\r' |
  awk '
    /#\[func/ { left = 4 }
    left > 0 {
      if (match($0, /fn [a-z_0-9]+/)) { print substr($0, RSTART + 3, RLENGTH - 3); left = 0 } else left--
    }' >"$tmp/funcs"
# `#[func(rename = x)]` and friends: the name the shell sees is the renamed one.
find crates/cartalith-godot/src -name '*.rs' -print0 2>/dev/null | xargs -0 cat | tr -d '\r' |
  grep -oE 'rename *= *[a-z_0-9]+' | sed -E 's/rename *= *//' >>"$tmp/funcs"
sort -u -o "$tmp/funcs" "$tmp/funcs"

# An empty side would make the join print everything or nothing and look plausible: refuse it.
[ -s "$tmp/guards" ] || { echo "has_func_join: no _has(...) guard found under godot-project" >&2; exit 2; }
[ -s "$tmp/funcs" ] || { echo "has_func_join: no #[func] found under crates/cartalith-godot/src" >&2; exit 2; }

comm -23 "$tmp/guards" "$tmp/funcs" >"$tmp/unmatched"
printf '%s\n' "$EXPECTED" | sed '/^$/d' | sort -u >"$tmp/expected"

echo "guards $(wc -l <"$tmp/guards" | tr -d ' ')  funcs $(wc -l <"$tmp/funcs" | tr -d ' ')  unmatched $(wc -l <"$tmp/unmatched" | tr -d ' ')"
cat "$tmp/unmatched"
if cmp -s "$tmp/unmatched" "$tmp/expected"; then
  echo "has_func_join: OK (the unmatched set is exactly the expected one)"
  exit 0
fi
echo "has_func_join: STOP, the unmatched set differs from the expected one:" >&2
diff "$tmp/expected" "$tmp/unmatched" >&2
exit 1
