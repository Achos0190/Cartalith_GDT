# rk.sh NAME [PROJ]: the regenerate-keep probe, then its Rust gate is run apart. Output rk/NAME.
N=$1; P=${2:-C:/cw/os_s/godot-project}; F=C:/cw/exitc/cartalith-native/crates
rm -rf rk/$N rk/$N.vault; mkdir -p rk/$N rk/$N.vault
python run.py rk_$N res://_regenkeep_probe.gd --proj $P -- --out C:/cw/os_s/rk/$N --vault C:/cw/os_s/rk/$N.vault --pack $F/cartalith-assets/tests/fixtures/reference_pack.zip --old $F/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl --presub $F/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip --legacy $F/cartalith-io/tests/fixtures/legacy_records_seed24601.zip
