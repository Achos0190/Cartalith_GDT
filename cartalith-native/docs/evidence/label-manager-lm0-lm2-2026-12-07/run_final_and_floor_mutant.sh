G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
cd /c/cw/lm_wt/cartalith-native/tools
run() { tag=$1; shift; env "$@" python -I fennara_drive.py "$G" --shell desktop res://tools/lm_drive.gd --dll C:/cw/lm_target/debug/cartalith_godot.dll --out C:/cw/lm_scratch/out_$tag --root C:/cw/lm_drive --timeout 1500 > /c/cw/lm_scratch/run_$tag.log 2>&1; echo "$tag exit $?"; }
mut() { # file literal replacement tag
  f=/c/cw/lm_drive/godot-project/$1; cp "$f" /c/cw/lm_scratch/keep.gd
  python -I /c/cw/lm_scratch/mutate.py "$f" "$2" "$3" || { echo "$4 BUILD_ERROR"; return; }
  run $4 LM_MODE=window
  cp /c/cw/lm_scratch/keep.gd "$f"
}
run final6 LM_MODE=window LM_SHOTS=C:/cw/lm_scratch/shots_final6
mut shell/label_manager_window.gd 'min_size = Vector2i(1000, 460)' 'min_size = Vector2i(760, 460)' mut_floor6
