. /c/cw/emb_run/var.sh
A='s/SNOW_ALBEDO = 0.97/SNOW_ALBEDO = 0.90/'
v k80 d "$A;s/KNEE = 0.76/KNEE = 0.80/"; v k84 d "$A;s/KNEE = 0.76/KNEE = 0.84/"; v k84 p "$A;s/KNEE = 0.76/KNEE = 0.84/"
v a93k82 d "s/SNOW_ALBEDO = 0.97/SNOW_ALBEDO = 0.93/;s/KNEE = 0.76/KNEE = 0.82/"
