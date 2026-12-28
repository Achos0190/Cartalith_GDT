#!/bin/bash
# sheets.sh <frames dir> <out dir>: this lane's sheets, titles and places
T=$(dirname "$0"); O='Off: the app today'; H='On: heights limited'
python "$T/sheets.py" "$1" "$2" \
 "9108=World 9108, 2 400 km, volcanic, sea level 0.85=$O=$H=680,447,6;140,124,8=A volcano of 39.0 km (4.9 km on) that made this island|A volcano of 38.0 km (4.7 km on), under the sea" \
 "7106=World 7106, 800 km, volcanic, sea level 0.84=$O=$H=502,366,5;518,335,12;283,89,10=The volcanoes of 33.7, 14.8, 12.1 and 11.6 km (4.8, 3.9, 3.2 and 3.1 km on)|Closer: a scoria cone of 5.0 km (0.7 km on) among them|A shield of 10.2 km (2.7 km on)" \
 "123456=An ordinary map, 123456, 800 km: the one that changes most=$O=$H=458,478,5;446,361,14=A stratocone of 7.2 km (4.5 km on)|Two scoria cones of 1.4 and 0.9 km (0.7 and 0.5 km on)" \
 "7113=An ordinary map, 7113, 800 km=$O=$H=835,200,8=Scoria cones of 1.5, 1.4, 1.1 and 0.9 km (0.7, 0.7, 0.7 and 0.5 km on)" \
 "9104c=World 9104, 600 km: a living volcano=Off: heights limited=On: and no town at a living crater=479,640,10=A stratocone of 55 000 years: a hamlet of 143 people inside its crater, 2.1 km from the vent=towns" \
 "9601c=World 9601, 350 km: a living volcano=Off: heights limited=On: and no town at a living crater=443,239,14=A stratocone of 1 606 years: a hamlet of 129 people 3.2 km from its crater=towns" \
 "9603c=World 9603, 1 000 km: a dead volcano=$O=On: no town on a crater's poor soil=340,292,10=A stratocone of 572 000 years, its caldera 37 km across: one hamlet stays in the caldera, on soil better than this world's middle land=towns" \
 "24601l=Lava on an ordinary map, 24601, 800 km=$O=On: lava keeps to the ground=303,543,20=An active scoria cone of 13 years and its flow" \
 "7107l=Lava on world 7107, 1 200 km=$O=On: lava keeps to the ground=940,296,16=An active stratocone of 27 years and its flows" \
 "9301l=Lava on world 9301, 800 km=$O=On: lava keeps to the ground=178,449,24=An active scoria cone of 29 years: its flow climbs 190 m today" \
 "9104l=Lava on world 9104, 600 km=$O=On: lava keeps to the ground=489,398,16;503,387,24=A scoria cone of 171 years: its flow climbs 1 759 m today|An active scoria cone of 27 years beside it"
