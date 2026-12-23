. C:/cw/lcv/env.sh; echo $$ > $V/chain.pid; cd $N/crates/cartalith-godot; say() { echo "$(date +%H:%M) $*"; }
LCV_N=50 $V/v2.exe lcv::far_half $X 2>/dev/null | tr -d '\r' | grep -o 'FAR|.*' > $V/far.txt; cat $V/far.txt
LCV_N=50 $V/v2.exe lcv::discs $X 2>/dev/null | tr -d '\r' | grep -o 'DISC|.*' > $V/discs2.txt; say discs
$V/v2.exe lcv::valley $X 2>/dev/null | tr -d '\r' | grep -o 'VALLEY|.*' > $V/valley.txt; say valley
LCV_GW=2048 LCV_KMS=40075 LCV_N=6 $V/v2.exe lcv::valley $X 2>/dev/null | tr -d '\r' | grep -o 'VALLEY|.*' > $V/valley2048.txt; say chain2done
