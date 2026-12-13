# Fetch the Terrain Tiles z8 behind the eight real coast windows (coast_metrics.py's REAL) with the mountain-belt
# study's fetcher. Usage: bash fetch_coasts.sh <dl_dir> (keep it apart from the scripts; read it with python -I).
F="$(dirname "$0")/../../mountain-belt-study-2026-12-13/tools/fetch.py"
DL="$1"
B="$(mktemp)"
# lat lon centre; box half-sizes: 256 km north-south (2.4 deg), 400 km east-west scaled by cos(lat)
while read name lat lon; do
  python -I - "$lat" "$lon" > "$B" <<'PY'
import sys, math
lat, lon = float(sys.argv[1]), float(sys.argv[2])
dlat = 270/111.32; dlon = 420/(111.32*math.cos(math.radians(abs(lat)+2.5)))
print(lat-dlat, lat+dlat, lon-dlon, lon+dlon)
PY
  read a b c d < "$B"
  echo "$name: $(python -I $F $DL 8 $a $b $c $d)"
done <<'L'
zagros_gulf 28.9 52.8
texas_gulf 28.6 -96.0
namibia -23.0 15.5
brittany 48.2 -3.6
aegean 38.3 24.5
dalmatia 43.6 15.8
kyushu 32.8 130.6
west_scotland 57.0 -5.6
L
rm -f "$B"
