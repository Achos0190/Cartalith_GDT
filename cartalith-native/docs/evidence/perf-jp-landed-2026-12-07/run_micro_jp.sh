#!/bin/sh
cd /c/cw/jp-run/micro
B=/c/cw/jp-bench-target/release/zz-perf-bench.exe
load() { n=$(tasklist 2>/dev/null | grep -ciE '^(cargo|rustc|link|Godot_v[^ ]*|cartalith_godot-[^ ]*)\.exe'); c=$(powershell -NoProfile -Command "(Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average" | tr -d '\r'); echo "LOAD procs=$n cpu_pct=$c"; }
for pass in A B; do
  for spec in "flood 2048 1024 1" "flood 2048 1311 0" "routing 2048 1024 1" "routing 2048 1311 0" "blur 2048 1024 1 12" "blur 2048 1311 0 12"; do
    set -- $spec; name=$1; shift
    f=micro_${name}_$2_$3_$pass.log
    load > $f
    $B $name 9 "$@" >> $f 2>&1
    load >> $f
  done
done
echo done > DONE
