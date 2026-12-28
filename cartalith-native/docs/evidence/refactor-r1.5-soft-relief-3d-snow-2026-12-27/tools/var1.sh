. /c/cw/emb_run/var.sh
OFF='s/snow_shoulder > 0.5/snow_shoulder > 5.0/'
for f in p d; do v off $f "$OFF"; v a97 $f ''; v a90 $f 's/SNOW_ALBEDO = 0.97/SNOW_ALBEDO = 0.90/'; v a85 $f 's/SNOW_ALBEDO = 0.97/SNOW_ALBEDO = 0.85/'; done
