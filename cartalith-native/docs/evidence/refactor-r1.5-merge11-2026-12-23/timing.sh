# Times merge10 (new) against SW-1's live order (old = C:/cw/c2v/new.exe), alternating, one process a run.
cd C:/cw/t8/cartalith-native
CARGO_TARGET_DIR=C:/cw/t8-target cargo test -j 3 --release -p cartalith-godot --lib --no-run > C:/cw/tm10/build.log 2>&1 || { tail -20 C:/cw/tm10/build.log; exit 1; }
exe=$(grep -o '(.*cartalith_godot-[0-9a-f]*\.exe)' C:/cw/tm10/build.log | tr -d '()' | tr '\\' '/' | tail -1)
case "$exe" in /*|?:*) ;; *) exe="C:/cw/t8/cartalith-native/$exe";; esac
cp "$exe" C:/cw/tm10/new.exe && cp C:/cw/c2v/new.exe C:/cw/tm10/old.exe
cd C:/cw/tm10; : > runs.txt
for w in 0 1; do for i in 1 2 3 4 5; do
  o="old new"; [ $((i%2)) = 0 ] && o="new old"
  for a in $o; do
    r=$(if [ $w = 1 ]; then export SNAP_WORLD=1; fi; SNAP_REPS=2 SNAP_WARM=1 ./$a.exe device_stage_bench --ignored --nocapture --test-threads 1 2>&1)
    echo "$r" | grep -oE "TOTAL rep=[0-9]+ +[0-9.]+|TOTAL rep=[0-9]+ [0-9.]+ ms" | sed "s/^/w$w $a /" >> runs.txt
    [ $i = 1 ] && echo "$r" | grep -oE "DIGEST.{0,70}" | sed "s/^/w$w $a /" >> runs.txt
  done; done; done
python -I - <<'P'
import re,statistics as s
d={}
for l in open('C:/cw/tm10/runs.txt'):
    m=re.match(r'(w\d) (\w+) TOTAL rep=\d+ +([\d.]+)',l)
    if m: d.setdefault(m.group(1),{}).setdefault(m.group(2),[]).append(float(m.group(3)))
    elif 'DIGEST' in l: print(l.strip())
for w,a in d.items():
    o,n=a['old'],a['new']; print(w,'old median %.0f [%.0f..%.0f]'%(s.median(o),min(o),max(o)),'new %.0f [%.0f..%.0f]'%(s.median(n),min(n),max(n)),'ratio medians %.3f, ratio of minima %.3f'%(s.median(n)/s.median(o),min(n)/min(o)))
P
date
