R=/c/cw/embv_run; cd /c/cw/emb/cartalith-native/crates/cartalith-godot || exit 9
X=C:/cw/emb-target/quick/deps/cartalith_godot-ba1fc4888bd147c0.exe
export RAYON_NUM_THREADS=2 APPDATA='C:\cw\embv_run\appdata' CARTALITH_CONFIG_PATH=C:/cw/embv_run/appdata/cartalith.cfg
for i in 1 2 3; do TILE_REPS=1 $X lod_tile_bench --ignored --nocapture --test-threads 1 > $R/lod$i.txt 2>&1; echo "lod$i $(grep -o 'digest-of-digests.*' $R/lod$i.txt | tr -d '\r')"; done
for g in export_digest info_tile_digest; do $X $g --ignored --nocapture --test-threads 1 > $R/$g.txt 2>&1; echo "$g $(grep -io 'digest-of-digests.*' $R/$g.txt | tr -d '\r') $(grep -o 'test result.*' $R/$g.txt | tr -d '\r')"; done
SNAP_REPS=1 $X device_stage_bench --ignored --nocapture --test-threads 1 > $R/snap.txt 2>&1; echo "bench $(grep -o 'terrain=.*' $R/snap.txt | sort -u | cut -c1-200)"
SNAP_WORLD=1 SNAP_REPS=1 $X device_stage_bench --ignored --nocapture --test-threads 1 > $R/snapw.txt 2>&1; echo "planet $(grep -o 'terrain=.*' $R/snapw.txt | sort -u | cut -c1-200)"
