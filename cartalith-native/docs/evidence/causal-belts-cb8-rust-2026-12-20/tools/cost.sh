#!/bin/bash
# CB-T: generation time, 5 runs each, on 3 200 km 12345 and the planet 12345: my build's switch-off arm (f1) and c0
# (CB-8), and the base build's c0 (no CB-8). Interleaved, so a load change hits every arm alike.
M=$(ls -t /c/cw/cb8r_t/release/deps/mrb_belts-*.exe | head -1)
B=/c/cw/cb8b_t/release/deps/mrb_belts-57d81d18d65fe737.exe
cd /c/cw/cb8r_scratch
: > cost.log
for rep in 1 2 3 4 5; do
  for w in region3200 world40k; do
    for spec in "M f1" "M c0" "B c0"; do
      set -- $spec
      bin=$M; [ "$1" = B ] && bin=$B
      echo "rep $rep $w $1 $2 load $(powershell -NoProfile -Command "(Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average")" >> cost.log
      MRB_ARMS=$2 MRB_WORLDS=$w MRB_SEEDS=12345 $bin measure_multi_ridge_belts --ignored --nocapture 2>&1 | grep "generate" | sed "s/^/$1 /" >> cost.log
    done
  done
done
echo done > cost_done.txt
