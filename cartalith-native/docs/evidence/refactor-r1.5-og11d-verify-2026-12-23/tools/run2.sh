#!/bin/bash
# run2.sh <scratch> <older dll> <this dll> <root of run_og11d.sh>: the check of the second form, with run.sh's legs and the new ones.
set -u; O=$1; H=$(cd $(dirname $0) && pwd); mkdir -p $O; source <(sed -e '/^leg old make/,$d' -e "s#^set -u; O=.*#set -u#" $H/run.sh)
(leg new wide $O new > $O/wide_new.txt) &
(leg new chain $O new > $O/chain.txt; leg new wide $O new half > $O/half_new.txt; leg new there $O new > $O/there.txt) &
{ leg old make $O A; leg old read $O old A; leg new read $O new A; same read_old_A read_new_A "1 2 3"; leg new read $O new2 Anew; same read_new_A read_new2_Anew "1 2 3"
leg new make $O B; leg new read $O new B; leg old read $O old B; leg new read $O back Bold; same read_new_B read_back_Bold "1 2 3"
leg old region $O old; leg new region $O new; same region_old region_new "1 2 3 4 5 6 7 8 9 10"; same regionre_old regionre_new "1 2 3 4 5 6 7 8 9 10"
mkdir -p $O/og; cp $4 $O/og/old.ctl; leg new quiet $O new make; leg old quiet $O byold read quiet; leg new quiet $O bynew read quiet_byold; leg new turn $O new; } > $O/run.txt 2>&1
echo > $O/run.done; wait; echo > $O/all.done
