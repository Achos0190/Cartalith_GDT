cd C:/cw/lk/cartalith-native/crates/cartalith-godot
A="off/earth;ii/earth;ki/earth;kq/earth"
for i in $(seq 1 100); do [ -f C:/cw/lk_out/baselines.txt ] && break; sleep 3; done
for g in 512 1024; do for s in 51203,246371,1,2,707,31337,71077345,3,4,5,6,7,8,9,10 11,12,42,99,1001,2024,5555,7777,8888,123456,532187,300125,640402,909090,77017; do KI_GW=$g KI_SEEDS=$s KI_WIDTHS=1600,2400,3200 KI_ARMS=$A C:/cw/lk_res.exe --ignored measure_frozen_ki --nocapture --test-threads=1 > C:/cw/lk_out/res${g}_${s%%,*}.txt 2>&1 & done; wait; done
KI_GW=2048 KI_SEEDS=51203,246371,1,2,707,31337,71077345,4,12,42,99,1001,300125,909090,77017,8,9 KI_WIDTHS=2400,3200 KI_ARMS=$A C:/cw/lk_res.exe --ignored measure_frozen_ki --nocapture --test-threads=1 > C:/cw/lk_out/res2048_x.txt 2>&1
grep -c "KI seed" C:/cw/lk_out/res*_*.txt
