# batch.sh ROOT PREFIX tag... : forms taken from the builder's regress_d.sh / probe headers
V=C:/cw/vsd_v; cd $V; R=$1; P=$2; shift 2
for want in "$@"; do
while read -r t probe res a; do [ "$t" = "$want" ] || continue
  h=""; [ "${res:0:2}" = "h:" ] && { h="--headless"; res=${res:2}; }
  to=600; case $t in phonescroll|autopop|nwitems_dk) to=1800;; esac
  SHOW=8 RUN_TIMEOUT=$to python -I run.py $R ${P}_$t res://_${probe}_probe.tscn $res $h -- ${a//@/$V/logs/shots} 2>&1 | cut -c1-260
done <<'L'
shr_d nwlook 1600x900 --wleg shrink --to 1000x700 --shots @ --tag shr_d
shr_t nwlook 1280x800 --wleg shrink --to 900x700 --force-touch --shots @ --tag shr_t
shr_p nwlook 393x852 --wleg shrink --to 340x780 --force-touch --shots @ --tag shr_p
shrall nwlook 1600x900 --wleg shrinkall
fit_d nwlook 1600x900 --wleg fit --shots @ --tag fit_d
fit_t nwlook 1280x800 --wleg fit --force-touch --shots @ --tag fit_t
fit320 nwlook 320x720 --wleg fit --force-touch --shots @ --tag fit320
fit340 nwlook 340x780 --wleg fit --force-touch --shots @ --tag fit340
fit393 nwlook 393x852 --wleg fit --force-touch --shots @ --tag fit393
fit150a nwlook 1230x720 --wleg fit --ui 1.5 --force-touch --shots @ --tag fit150a
fit150b nwlook 1260x720 --wleg fit --ui 1.5 --force-touch --shots @ --tag fit150b
phoneclose phoneclose 1600x1000 --vp 1080x2340 --density 2.8125 --force-touch
pc6_dk pc6ask 1600x1000 --shots @/pc6
pc6_tb pc6ask 1600x1000 --force-touch --shots @/pc6t
pc6_ph pc6ask 393x852 --force-touch --phone --shots @/pc6p
vfynw_dk vfy_nw32 h:-
vfynw_tb vfy_nw32 h:- --force-touch
nwsize_ph nwsize 1600x1000 --force-touch --vp 1080x2340 --tag p1080
nwrules newworld_rules 1600x900 --vp 1280x900 --tag desk
nwitems_dk newworld_items 1600x900 --vp 1280x900 --tag desk --shots @/nwitems
phonescroll phonescroll 393x852 --force-touch
menuwire menuwire 1600x900
menuwire_tb menuwire 1280x800 --force-touch
menuwire_ph menuwire 393x852 --force-touch
autopop autopopulate 1600x900 --vp 1280x900 --tag desk
backnav_dk backnav 1600x900
backnav_ph backnav 393x852 --force-touch
backnav_tb backnav 1280x800 --force-touch
credits_dk credits 1600x900
credits_tb credits 1280x800 --force-touch
credits_ph credits 393x852 --force-touch
popdlg popdlg 1600x1000 --form desktop
L
done
