# on device: g6t19_rec.sh X Y SECS
screenrecord --time-limit $3 --bit-rate 8000000 /data/local/tmp/g6t19_rec.mp4 &
sleep 1.5
input tap $1 $2
wait
