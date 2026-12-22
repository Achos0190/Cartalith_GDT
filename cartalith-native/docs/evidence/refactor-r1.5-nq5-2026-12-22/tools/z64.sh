# 32 cases on a save and 20 of them read by the pack reader would repeat shapes: the pack runs the same list's size cases only (0..11).
O=C:/cw/nq5-target/old/release/nq5-probe.exe; N=C:/cw/nq5-target/new/release/nq5-probe.exe; X=C:/cw/nq5/cartalith-native/crates
S=$X/cartalith-io/tests/fixtures/project_v2_7x5.ctl; P=$X/cartalith-assets/tests/fixtures/reference_pack.zip
for t in before:$O after:$N; do e=${t#*:}; echo "== ${t%%:*}"
for k in $(seq 0 34); do o=$($e z64 save $S $k 2>&1); rc=$?; [ $rc = 0 ] && [ -z "$o" ] && continue; [ $rc = 0 ] || o="$k ABORT $(echo "$o" | grep -o 'memory allocation.*' | head -1)"; echo "save $o"; done
for k in $(seq 0 15); do o=$($e z64 pack $P $k 2>&1); rc=$?; [ $rc = 0 ] || o="$k ABORT $(echo "$o" | grep -o 'memory allocation.*' | head -1)"; echo "pack $o"; done; done
