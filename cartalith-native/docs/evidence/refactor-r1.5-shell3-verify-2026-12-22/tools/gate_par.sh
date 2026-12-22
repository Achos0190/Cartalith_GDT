cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=3 RAYON_NUM_THREADS=3 RUST_TEST_THREADS=3; G=C:/cw/s3v_scr/gates
python -I tools/par_test.py --out $G/par_logs --workers 1 --threads 3 --heavy-threads 3 > $G/par.log 2>&1; echo "par rc $?" | tee -a $G/par.log; grep -E "par_test:|PROBLEM|FAILED" $G/par.log | tail -5
