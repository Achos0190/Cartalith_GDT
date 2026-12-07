#!/bin/sh
# Micro-benchmarks, run alone. Two independent processes per case (pass A and pass B).
cd /c/cw/perf-tech-scratch
B=/c/cw/perf-tech-target-micro/release/zz-perf-bench.exe
for pass in A B; do
  $B flood 9 2048 1024 1 > micro_flood_world_$pass.log 2>&1
  $B flood 9 2048 1311 0 > micro_flood_region_$pass.log 2>&1
  $B routing 9 2048 1024 1 > micro_routing_world_$pass.log 2>&1
  $B routing 9 2048 1311 0 > micro_routing_region_$pass.log 2>&1
  $B jfa 5 2048 1311 0 > micro_jfa_region_$pass.log 2>&1
  $B dijkstra 9 2048 1024 1 > micro_dijkstra_world_$pass.log 2>&1
  $B dijkstra 9 2048 1311 0 > micro_dijkstra_region_$pass.log 2>&1
  $B blur 9 2048 1024 1 12 > micro_blur_world_$pass.log 2>&1
  $B blur 9 2048 1311 0 12 > micro_blur_region_$pass.log 2>&1
done
echo micro-done
