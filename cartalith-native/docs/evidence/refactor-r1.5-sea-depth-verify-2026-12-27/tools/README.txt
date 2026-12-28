wire.py <exe>            builds v14.rs into a scratch test binary (sources are written back); then, with V_SEEDS, V_ARMS, V_GW, V_REP:
  <exe> v14::worlds      every line of a world per arm. "-" off, h height limit, f sea floor, l lava course, c craters
  <exe> v14::why         which part of a changed world moves the towns
  <exe> v14::mouths      the land the later stages make of the sea
  <exe> v14::timing      seconds, off and all on
piles.py <out of worlds> [arm]   volcanoes that stand on each other: the count of the first message, for use after `r1.5-volcano-groups`
read2.py <out of worlds>         every other table
dll.py, gd.sh, on_v.gd   the app's own library with the switches read from V_ON: sea, readers (old projects), styles, slider, specks
