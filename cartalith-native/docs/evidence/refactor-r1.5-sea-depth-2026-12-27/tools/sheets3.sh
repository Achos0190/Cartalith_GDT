#!/bin/bash
# The four worlds of the owner's three-column sheets, with their titles.   sheets3.sh <frames dir> <out dir>
python "$(dirname $0)/sheets3.py" $1 $2 \
 "7106=World 7106, 800 km, sea level 0.84=The cones round the middle|The same, closer|Another cone" \
 "9103=World 9103, 800 km, in the tropics, sea level 0.84=Stratovolcanoes round the highest of them|A stratovolcano of 14 years" \
 "9108=World 9108, 2 400 km, the far north, sea level 0.85=A stratovolcano group|Another group" \
 "~24601=World 24601, an ordinary map, 800 km, sea level 0.42=A scoria cone of 13 years|Stratovolcanoes in the mountains"
