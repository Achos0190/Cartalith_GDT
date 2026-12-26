#!/bin/bash
# fit.sh <exe> <worlds> <wear> ...: the bars, per wear, against measure/off.txt.
E=$1; W=$2; shift 2; M="$(cd "$(dirname "$0")/../measure" && pwd)"
for k in "$@"; do bash "$(dirname "$0")/run.sh" $E $M/fit_$k.txt $W K_WEAR=$k C4_ARMS=on > /dev/null; echo "wear $k"; python -I "$(dirname "$0")/bars.py" $M/off.txt $M/fit_$k.txt; done
