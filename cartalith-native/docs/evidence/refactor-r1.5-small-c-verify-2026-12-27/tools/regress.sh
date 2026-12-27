# regress.sh ROOT PREFIX [tags...] : builder-side shell probes that reach the changed scripts
V=C:/cw/fx08c_v; cd $V; R=$1; P=$2; shift 2
while read -r t probe res a; do [ -z "$t" ] && continue; [ $# -gt 0 ] && ! [[ " $* " == *" $t "* ]] && continue
  h=""; [ "${res:0:2}" = "h:" ] && { h="--headless"; res=${res:2}; }
  SHOW=4 RUN_TIMEOUT=300 python -I run.py $R ${P}_$t res://_${probe}_probe.tscn $res $h -- ${a//@/$V/logs} 2>&1 | cut -c1-200
done <<'L'
nwcard_ph nwcard 393x852 --force-touch --nowelcome --size 1080x2400
nwcard_dk nwcard 1600x900 --nowelcome --size 1920x1080
nwclip_ph nwclip h:- --force-touch --vp 1080x2340 --tag p1080
nwsize_ph nwsize 1600x1000 --force-touch --vp 1080x2340 --tag p1080
nwtab_p nwtablet 1600x900 --force-touch --vp 1600x2560 --tag t1600
nwtab_l nwtablet 1600x900 --force-touch --vp 2560x1600 --tag t2560
nwrules newworld_rules 1600x900 --vp 1280x900 --tag desk
nwsync_dk newworld_sync 1600x900 --vp 1280x900 --tag desk
nwsync_tb newworld_sync 1600x900 --force-touch --vp 1600x2560 --tag tab
nwitems_dk newworld_items 1600x900 --vp 1280x900 --tag desk --shots @/nwitems
vfynw_dk vfy_nw32 h:-
vfynw_tb vfy_nw32 h:- --force-touch
winleast window_least 1600x900 --wleg least
winlow window_least 1600x900 --wleg low --ui 1.5
menuwire menuwire 1600x900
guitext_dk guitext 1600x900 --vp 1600x900 --out @/gt_dk
guitext_tb guitext 1280x800 --vp 1280x800 --force-touch --out @/gt_tb
guitext_ph guitext 393x852 --vp 393x852 --force-touch --out @/gt_ph
phoneclose phoneclose 1600x1000 --vp 1080x2340 --density 2.8125 --force-touch
phonescroll phonescroll 393x852 --force-touch
widthfloor widthfloor h:- --force-touch
theme_collide themeflip h:- --leg collide
theme_flip themeflip h:- --leg flip
theme_boot themeflip h:- --leg flip --theme light
llmapply_dk llmapply 1600x900 --shots @/la
llmapply_tb llmapply 1700x1000 --force-touch --density=1.0 --shots @/la
llmapply_ph llmapply 393x852 --force-touch --shots @/la
pc6_dk pc6ask 1600x1000 --shots @/pc6
pc6_tb pc6ask 1600x1000 --force-touch --shots @/pc6
pc6_ph pc6ask 393x852 --force-touch --phone --shots @/pc6
tabrefit tabrefit 1600x1000 --force-touch --vp 1600x1000
undo_dk llmundoregen 1600x900
undo_tb llmundoregen 1700x1000 --force-touch --density=1.0
undo_ph llmundoregen 393x852 --force-touch
credits_dk credits 1600x900
credits_tb credits 1280x800 --force-touch
credits_ph credits 393x852 --force-touch
regen_dk regenflow 1600x900 --vp 1600x900 --out @/rg_dk --fixtures C:/cw/fx08c_v/crates --legs waiting,beside,form,rest,words
regen_tb regenflow 1280x800 --vp 1280x800 --force-touch --out @/rg_tb --fixtures C:/cw/fx08c_v/crates --legs waiting,beside,form,rest,words
regen_ph regenflow 393x852 --vp 393x852 --force-touch --out @/rg_ph --fixtures C:/cw/fx08c_v/crates --legs waiting,beside,form,rest,words
ms1_quiet ms1swap 1600x1000 --leg quiet --force-touch --vp 1800x3200 --density 1
backnav_dk backnav 1600x900
backnav_ph backnav 393x852 --force-touch
asstfix_ph asstfix 1600x1000 --force-touch --vp 1080x2340 --density 2.8125
asstfix_tb asstfix 1600x1000 --force-touch --vp 1600x1000
popdlg popdlg 1600x1000 --form desktop
popset_dk popout_settings 1400x900 --form desktop
popset_on popout_settings 1400x900 --form desktop --setting on
popset_tb popout_settings 1280x800 --form tablet --force-touch
popset_ph popout_settings 393x852 --form phone --force-touch
legacy legacyimport 1600x900
projpath projpath 1600x900 --tag desktop
pc10mod pc10modules 1600x1000 --phase main
claims claimsabsent 1600x1000
L
