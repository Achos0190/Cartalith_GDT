. C:/cw/lcv/env.sh; cd $N; until grep -q chain2done $V/chain2.log; do sleep 3; done; echo $$ > $V/chain.pid
git -C $W status --short; python -I $V/mut.py; git -C $W status --short
python -I tools/par_test.py --workers 1 --threads 3 --heavy-threads 3 --out $V/par > $V/par.txt 2>&1; grep 'par_test:\|PROBLEM' $V/par.txt; git -C $W status --short; echo chain3done
