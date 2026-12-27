#!/bin/bash
# run.sh <head|base> <dll> <cfg.json> <log>: headless, scratch APPDATA, 3 threads.
R=/c/cw/embv_run; P=$R/gp_$1; mkdir -p $P/.godot $P/bin $R/appdata; cp "$2" $P/bin/c.dll || exit 9; cp $R/${5:-drive.gd} $P/drive.gd
printf 'config_version=5\n[application]\nconfig/name="embv"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://bin/c.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH="$(cygpath -m $R/appdata/cartalith.cfg)" RAYON_NUM_THREADS=3
if [ -f "$3" ]; then ARGS="$(cygpath -m "$(realpath $3)")"; else ARGS="$3"; fi
$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path "$(cygpath -m $P)" --script res://drive.gd -- $ARGS > "$4" 2>&1; echo "exit $?"
grep -E "ERROR|FATAL" "$4" | head -8
