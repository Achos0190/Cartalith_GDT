. C:/cw/c6b_smv/env.sh; F=$N/crates/cartalith-engine/src/stages/passes.rs; cp $F $V/p.orig; mkdir -p $V/fin/on $V/fin/off
python -I - <<'P'
p='C:/cw/c6b/cartalith-native/crates/cartalith-engine/src/stages/passes.rs'; b=open(p,'rb').read(); o=b'wrap: p.world, '; assert b.count(o)==1
open(p,'wb').write(b.replace(o,b'wrap: p.world && std::env::var_os("SMV_NOWRAP").is_none(), '))
P
sed -i '/towns.rs/s/^/#/' $V/hook.py 2>/dev/null; python -I - <<'P'
from pathlib import Path
G=Path('C:/cw/c6b/cartalith-native/crates/cartalith-godot/src/world_digest.rs'); b=G.read_bytes(); Path('C:/cw/c6b_smv/wd.orig').write_bytes(b); G.write_bytes(b+b'\r\n#[path = "C:/cw/c6b_smv/smv.rs"]\r\nmod smv;\r\n')
P
cd $N; cargo test --release -j 3 -p cartalith-godot --lib --no-run > $V/fin/build.log 2>&1; grep -A8 '^error' $V/fin/build.log | head -30
p=$(grep -a Executable $V/fin/build.log | sed 's/.*(\(.*\)).*/\1/;s/\\/\//g'); cp C:/cw/c6b-target/release/${p##*release/} $V/fin/lib.exe
cp $V/p.orig $F; cp $V/wd.orig $N/crates/cartalith-godot/src/world_digest.rs; cd $W; git status --short; echo built
cd $N/crates/cartalith-godot; $V/fin/lib.exe _baseline:: $X > $V/fin/base.txt 2>&1; grep -a "test result" $V/fin/base.txt
SMV_TIDES=1 SMV_FIELD=C:/cw/c6b_smv/fin/on $V/fin/lib.exe smv_worlds $X 2>/dev/null | tr -d '\r' | grep -o 'SMV|.*' > $V/fin/on.txt
SMV_NOWRAP=1 SMV_TIDES=1 SMV_FIELD=C:/cw/c6b_smv/fin/off $V/fin/lib.exe smv_worlds $X 2>/dev/null | tr -d '\r' | grep -o 'SMV|.*' > $V/fin/off.txt; wc -l $V/fin/on.txt $V/fin/off.txt; echo findone
