cd C:/cw/s3v_scr; export PYTHONIOENCODING=utf-8
until grep -q ATDONE atchain.txt; do sleep 3; done
python sf.py fix mt movetick; python sf.py base mt movetick; python sf.py fix ways2 ways; python sf.py fix prov2 prov; python sf.py base prov2 prov
echo SF2DONE
