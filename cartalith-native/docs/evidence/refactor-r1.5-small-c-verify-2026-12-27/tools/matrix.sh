# matrix.sh ROOT PREFIX : the eleven New World runs
V=C:/cw/fx08c_v; cd $V; R=$1; P=$2
while read -r t r a; do [ -z "$t" ] && continue; [ -n "$ONLY" ] && ! [[ " $ONLY " == *" $t "* ]] && continue
  SHOW=8 RUN_TIMEOUT=200 python -I run.py $R ${P}_$t res://_fx08cv_nw.tscn $r -- $a --contrast 1 --shots $V/logs/shots --tag ${P}_$t
  grep -E '^MEAS (form|seed on|.*contrast)|^MEAS resize ' logs/${P}_$t.log | cut -c1-260
done <<'L'
d100 1600x900 --ui 1 --resize 1000x700,1600x900
d150 1600x900 --ui 1.5 --resize 1100x800,1600x900
d200 1600x900 --ui 2 --resize 1100x800,1600x900
t100 1280x800 --force-touch --ui 1 --resize 800x800,1280x800
t150 1280x800 --force-touch --ui 1.5 --resize 1000x800,1280x800
t200 1280x800 --force-touch --ui 2 --resize 1180x720,1280x800
s100 1180x720 --force-touch --ui 1 --resize 800x720,1180x720
s150 1180x720 --force-touch --ui 1.5 --resize 1060x720,1180x720
s200 1180x720 --force-touch --ui 2 --resize 1000x720,1180x720
p100 393x852 --force-touch --ui 1 --resize 340x780,393x852,852x393,393x852
p150 393x852 --force-touch --ui 1.5 --resize 340x780,393x852,852x393,393x852
L
