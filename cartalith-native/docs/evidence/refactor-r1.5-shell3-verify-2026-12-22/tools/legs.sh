# legs.sh <suffix> <formargs> -- <legs...>: headless, one after another, prints only what matters
cd C:/cw/s3v_scr; T=$1; shift; A=(); while [ "$1" != "--" ]; do A+=("$1"); shift; done; shift
for l in "$@"; do bash hl.sh $l$T _s3v_probe.tscn "${A[@]}" --out @S/out --fixtures C:/cw/fx08/cartalith-native/crates --legs $l; echo "##### $l$T"; grep -E "FLOW FAIL|FLOW RESULT|SCRIPT ERROR|build step failed|WATCHDOG|^NOTE" -A1 hl_$l$T/run.log | grep -vE "^--|FLOW ok|INFO|kinds held|WARNING" | cut -c1-1300 | head -40; done
