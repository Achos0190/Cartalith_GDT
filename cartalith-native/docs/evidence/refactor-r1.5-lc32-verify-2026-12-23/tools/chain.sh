. C:/cw/lcv/env.sh; echo $$ > $V/chain.pid; cd $V; say() { echo "$(date +%H:%M) $*"; }
python -I wirev.py $V/s.exe smv; python -I wirev.py $V/t.exe trace; git -C $W status --short
cd $N/crates/cartalith-godot
run() { $V/v.exe lcv::$1 $X > $V/$2.log 2>&1; say "$2 $(grep -a 'test result' $V/$2.log | cut -c1-90)"; }
$V/s.exe smv_worlds $X 2>/dev/null | tr -d '\r' | grep -o 'SMV|.*' > $V/off.txt; SMV_FIT=1 SMV_WORLDS=r800,r1600,r3200,r400-rivers,arch800,slow-spin,aged-craters $V/s.exe smv_worlds $X 2>/dev/null | tr -d '\r' | grep -o 'SMV|.*' > $V/reg_on.txt; say "records $(wc -l < $V/off.txt) $(wc -l < $V/reg_on.txt)"
run shapes shapes; run discs discs; LCV_N=16 run rain rain; LCV_N=8 run import import
LCV_N=50 run rank rank; LCV_N=50 run band band
LCV_ARM=all,gpu,allgpu LCV_N=8 run combos combos; LCV_GW=2048 LCV_N=10 run keep keep
LCV_GW=1024 LCV_ARM=plain LCV_FROM=0 LCV_N=50 $V/t.exe lcv::combos $X 2>/dev/null | tr -d '\r' | grep -aE 'STAGE_TRACE|COMBO' > $V/trace.txt; say "trace $(wc -l < $V/trace.txt)"
say chaindone
