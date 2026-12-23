cd C:/cw/shellc/cartalith-native; export CARGO_TARGET_DIR=C:/cw/shellc-target CARGO_BUILD_JOBS=3 RAYON_NUM_THREADS=3 RUST_TEST_THREADS=3
python -I tools/par_test.py --out C:/cw/s3v_scr/suite5_logs --workers 1 --threads 3 --heavy-threads 3 > C:/cw/s3v_scr/suite5.txt 2>&1; echo "par rc $?" >> C:/cw/s3v_scr/suite5.txt
