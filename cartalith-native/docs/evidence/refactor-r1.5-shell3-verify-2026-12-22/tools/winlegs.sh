cd C:/cw/s3v_scr; form=$1; legs=$2; scene=${3:-_s3v_probe}
python win.py ${scene}_$form $scene $form 900 --out @S/out --fixtures C:/cw/fx08/cartalith-native/crates --damaged C:/cw/s3v_scr/no_height.ctl --legs $legs
grep -aE "FLOW FAIL|FLOW RESULT|SCRIPT ERROR|build step failed|WATCHDOG|FLOW form" -A1 w_${scene}_$form/run.log | grep -avE "^--|FLOW ok|INFO|kinds held|WARNING|^NOTE" | cut -c1-900
