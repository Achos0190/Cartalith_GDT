S=/c/cw/gtv/ex7; [ -d $S ] || { mkdir -p $S/target/debug; cp -r /c/cw/gtv/m7/godot-project $S/; cp /c/cw/gtv/m7/target/debug/*.dll $S/target/debug/; cp -r /c/cw/gtv/m7/crates $S/; }
cd /c/cw/t8/cartalith-native; for i in 1 2 3 4 5; do python -I tools/exit_check.py --proj C:/cw/gtv/ex7/godot-project --scratch C:/cw/m7/exs$i 2>&1 | tail -1 | cut -c1-200; done
