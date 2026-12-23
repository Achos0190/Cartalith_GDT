# Waits until no build and no Godot has run for a minute, then runs the SW-1 timing; removes the hold flag at the end.
cd C:/cw
P=C:/cw/t8/cartalith-native/docs/evidence/refactor-r1.5-c2-verify-2026-12-22/tools/quiet_time.py
O=C:/cw/quiet_sw1.txt
end=$(( $(date +%s) + 3000 )); ok=1
while [ $(date +%s) -lt $end ]; do
  still=1
  for i in 1 2 3 4 5 6; do tasklist | grep -qiE "cargo\.exe|rustc\.exe|godot" && { still=0; break; }; sleep 10; done
  if [ $still = 1 ]; then
    date > $O; python -I $P >> $O 2>&1; ok=$?; date >> $O
    grep -q "NOT QUIET" $O || break
  fi
  sleep 15
done
rm -f C:/cw/.quiet_wanted
echo "exit $ok"; cat $O
