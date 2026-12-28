#!/bin/bash
# The three worlds of the owner's sheets, with their titles.   sheets3.sh <this round's run dir> <the run dir before> <out dir>
python "$(dirname $0)/sheets3.py" $1 $2 $3 \
 "7106=World 7106, 800 km, sea level 0.84=The highest group|A group of seven" \
 "9601=World 9601, 350 km, the far north, sea level 0.67=Three stratovolcanoes on a range|A group of five" \
 "9104=World 9104, 600 km, sea level 0.73=The highest group, three stratovolcanoes|A group of five"
