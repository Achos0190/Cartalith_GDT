# build.sh <label>: waits for a free compile place (at most two other cargo builds), builds the release lib test with the harness, keeps a private copy.
L=$1; F=C:/cw/t8-target/fx10d; mkdir -p $F/$L; cd C:/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target
. $F/wait.sh
python -I $F/hook.py on; trap "python -I $F/hook.py off" EXIT
if [ "${Q:-0}" = 1 ]; then P=(--config 'profile.quick.inherits="release"' --config profile.quick.lto=false --config profile.quick.codegen-units=16 --profile quick); else P=(--release); fi
cargo test "${P[@]}" -j 3 -p cartalith-godot --lib --no-run > $F/$L/build.log 2>&1 || { grep -A9 '^error' $F/$L/build.log | head -80; exit 1; }
cp "$(grep -ao '(.*cartalith_godot-[0-9a-f]*\.exe)' $F/$L/build.log | tr -d '()' | tr '\\' '/' | tail -1 | sed 's#^#/#;s#^//*C:#C:#')" $F/$L/lib.exe && echo "$L built $(date +%H:%M) at $(git rev-parse --short HEAD)"
