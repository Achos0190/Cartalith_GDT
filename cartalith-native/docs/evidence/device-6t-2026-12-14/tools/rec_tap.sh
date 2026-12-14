# on device: rec_tap.sh X Y SECS
screenrecord --time-limit $3 --bit-rate 8000000 /data/local/tmp/rec.mp4 &
sleep 1.5
input tap $1 $2
wait
