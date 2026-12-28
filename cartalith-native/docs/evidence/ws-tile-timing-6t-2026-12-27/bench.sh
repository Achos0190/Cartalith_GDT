#!/system/bin/sh
# Runs on the 6T from /data/local/tmp/ws_tile_timing (ws-tile-timing, 2026-12-27). Writes out.log and temps.log there.
# Stops the running case if the battery reads 45.0 C or more, and starts no case above 42.0 C.
cd /data/local/tmp/ws_tile_timing || exit 1
echo $$ > script.pid
batt() { dumpsys battery | grep temperature | tr -dc 0-9; }
sample() {
  z=""
  for t in /sys/class/thermal/thermal_zone*; do
    n=$(cat $t/type 2>/dev/null)
    case $n in cpu*-gold-usr|cpu*-silver-usr) z="$z $n=$(cat $t/temp)";; esac
  done
  f=""
  for c in 0 4 5 6 7; do f="$f cpu$c=$(cat /sys/devices/system/cpu/cpu$c/cpufreq/scaling_cur_freq)"; done
  echo "T at=$(date +%s) batt=$(batt)$z$f"
}
mon() {
  while [ ! -f DONE ]; do
    sample >> temps.log
    if [ "$(batt)" -ge 450 ]; then
      echo "STOP at=$(date +%s) battery hot" >> temps.log
      [ -f bench.pid ] && kill "$(cat bench.pid)"
    fi
    sleep 5
  done
}
run() {
  while [ "$(batt)" -ge 420 ]; do echo "cooling at=$(date +%s)"; sleep 30; done
  echo "# $*"
  sample
  ./ws_tile_timing run "$@" &
  echo $! > bench.pid
  wait $!
  echo "exit=$?"
  rm -f bench.pid
  sample
  sleep 20
}
rm -f DONE
mon &
echo "cpuset=$(cat /proc/self/cpuset) online=$(cat /sys/devices/system/cpu/online) wake=$(dumpsys power | grep -m1 mWakefulness=)"
for r in 6 10; do
  for win in mountain_512 plain_512 mountain_1024 plain_1024; do
    for jobs in 1 2 4; do
      run $win.win $r $jobs 1 3
    done
  done
done
# Threads inside one tile (section 6.4): one tile with a pool of 8.
run mountain_512.win 10 1 8 3
run mountain_1024.win 10 1 8 3
echo "SUSTAIN at=$(date +%s)"
run mountain_512.win 10 4 1 0 180
echo "ALL_DONE at=$(date +%s)"
touch DONE
