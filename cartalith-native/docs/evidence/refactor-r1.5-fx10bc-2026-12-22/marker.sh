cd C:/cw/maths/cartalith-native; export CARGO_TARGET_DIR=C:/cw/merge-target CARGO_INCREMENTAL=0 RUSTC_WORKSPACE_WRAPPER=C:/cw/mathsx/wrap/mathswrap.exe
F=crates/cartalith-climate/src/lib.rs
printf '\n/// Build-isolation marker, never committed.\n#[used]\npub static MARK: [u8; 21] = *b"FX10BC-LANE-MARKER-01";\n' >> $F
cargo test -j 3 -p cartalith-climate --test climate_it --no-run 2>&1 | grep -a "Compiling\|Executable\|^error"
E=$(ls -t C:/cw/merge-target/debug/deps/climate_it-*.exe | head -1); echo "$E marker: $(grep -ac FX10BC-LANE-MARKER-01 $E)"
for r in $(ls C:/cw/merge-target/debug/deps/libcartalith_climate-*.rlib); do echo "$(basename $r) marker: $(grep -ac FX10BC-LANE-MARKER-01 $r)"; done
git checkout -q HEAD -- $F; git status --short
