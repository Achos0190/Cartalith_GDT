# The PC's leg of the same matrix as bench.sh. $1 = the harness exe. Run from the folder holding the .win files.
load() { powershell.exe -NoProfile -c '(Get-CimInstance Win32_Processor).LoadPercentage' | tr -dc 0-9; }
run() { echo "# $*"; echo "L before=$(load)"; "$EXE" run "$@"; echo "exit=$?"; echo "L after=$(load)"; }
EXE=$1
for r in 6 10; do
  for win in mountain_512 plain_512 mountain_1024 plain_1024; do
    for jobs in 1 2 4; do
      run $win.win $r $jobs 1 3
    done
  done
done
run mountain_512.win 10 1 8 3
run mountain_1024.win 10 1 8 3
echo "ALL_DONE"
