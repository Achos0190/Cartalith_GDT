# Syncthing disk events after the baseline taken before the first vault action (PC REST API, folder wnimq-silig).
# 12-14 version of 12-13's script: key and baseline id come from C:/cw/pad1220/ (the key is read from the PC's
# Syncthing config and is never committed). Prints every event under the vault and whether it is inside the test folder.
import json, sys, urllib.request
key = open('C:/cw/pad1220/key.txt').read().strip()
base = int(open('C:/cw/pad1220/base_id.txt').read())
r = urllib.request.Request('http://127.0.0.1:8384/rest/events/disk?since=%d&limit=1000' % base, headers={'X-API-Key': key})
ev = json.load(urllib.request.urlopen(r))
n_in = n_out = 0
for e in ev:
    d = e['data']; p = d.get('path', '')
    if 'Echoes Between' in p:
        inside = '_cartalith_test_2026-12-20' in p
        n_in += inside; n_out += (not inside)
        print(e['id'], e['time'][11:19], d.get('modifiedBy'), d.get('action'), d.get('type'), 'IN ' if inside else 'OUT', p.split('Echoes Between Sky and Stone DB')[-1])
print('events after baseline', len(ev), '; vault events inside test folder', n_in, 'outside', n_out)
