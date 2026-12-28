#!/bin/bash
# run.sh <dll> <cfg.json> <log>: em.gd headless with this library, scratch APPDATA, three threads. No window, so no window lock.
R=/c/cw/emb_run; P=$R/gp2; mkdir -p $P/.godot $P/bin $R/appdata; cp "$1" $P/bin/c.dll || exit 9
printf 'config_version=5\n[application]\nconfig/name="emb"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://bin/c.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH="$(cygpath -m $R/appdata/cartalith.cfg)" RAYON_NUM_THREADS=3
/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path "$(cygpath -m $P)" --script res://${4:-em.gd} -- "$2" > "$3" 2>&1; echo "exit $?"
grep -E "ERROR|FATAL|^W\|" "$3" | head
