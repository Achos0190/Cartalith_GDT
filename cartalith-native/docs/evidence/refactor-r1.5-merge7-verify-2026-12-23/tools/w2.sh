cd C:/cw/gtv; export MAXS=600; F="--out @OUT --fixtures C:/cw/t8/cartalith-native/crates"
python run.py m7 _m7x_probe rdesk --leg x
for e in free storm xmain; do M7_END=$e TAG=_${e}1 python run.py m7 _m7x_probe rdesk --leg x; done
python run.py m7 _popicon_probe pdesk --only state
python run.py m7 _shellmerge_x_probe rdesk --vleg escafter
python run.py m7 _shellmerge_probe desktop $F --legs ringpic,ring3d
python run.py m7 _shellmerge_probe tablet $F --legs ring3d
python run.py m7 _regenflow_probe desktop $F --legs picture,beside
python run.py m7 _closebutton_probe rdesk --leg world
python run.py m7 _closebutton_probe rphone --leg world
python run.py m7 _closebutton_probe rtab --leg busy_exit
M7_END=quit TAG=_quit2 python run.py m7 _m7x_probe rdesk --leg x

echo W2DONE
