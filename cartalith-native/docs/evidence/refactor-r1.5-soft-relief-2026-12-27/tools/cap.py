"""How far the added fine relief asks past its limit. amp = strength 2 x gain 11 x rho x max(local relief, floor); limit ('cap') = 0.1 x (1 - sea level). The octave sum
has rms 0.126 and tops near 0.365 (`amplify.rs`, KM_AMP_HOLD_CAPS), so from 8 caps on a bump's top is cut flat. rho 0.5 (forest) here, 0.8 on cold ground."""
import json, sys, glob, os
import numpy as np
D = sys.argv[1]
for f in sorted(glob.glob(D + '/*.json')):
    t = os.path.basename(f)[:-5]; j = json.load(open(f)); gw, gh = j['gw'], j['gh']; a = np.array(j['pts'], float); i, k = a[:, 1].argmax(), a[:, 1].argmin()
    mpu = (a[i, 1] - a[k, 1]) / (a[i, 0] - a[k, 0]); sea = a[i, 0] - a[i, 1] / mpu
    h = np.fromfile(f'{D}/{t}_height.f32', 'f4').reshape(gh, gw).astype(float); l = np.fromfile(f'{D}/{t}_water.f32', 'f4').reshape(gh, gw) == 0
    gy, gx = np.gradient(h); lap = np.zeros_like(h); lap[1:-1, 1:-1] = (h[1:-1, 2:] + h[1:-1, :-2] + h[2:, 1:-1] + h[:-2, 1:-1]) / 4 - h[1:-1, 1:-1]
    r = np.sqrt(gx**2 + gy**2 + lap**2); amp = 22 * .5 * np.maximum(r, .00153); cap = .1 * (1 - sea); q = (amp / cap)[l]
    print(f"{t:14} sea level {sea:.2f}  peak {mpu*(1-sea):6.0f} m  limit {cap*mpu:5.0f} m  asked, in limits: p50 {np.median(q):5.1f} p90 {np.percentile(q,90):5.1f} p99 {np.percentile(q,99):5.1f}   land over 4 limits {100*(q>4).mean():4.1f} %, over 8 {100*(q>8).mean():4.1f} %")
print('\nshare of the steepest tenth of the land where the added height stands within a fifth of the limit (a top cut flat), by how many limits the ground may ask (none = today)')
n = np.clip(np.random.default_rng(1).normal(0, .126, 4000), -.4, .4)  # the octave sum's measured spread (KM_AMP_HOLD_CAPS)
for f in sorted(glob.glob(D + '/*.json')):
    t = os.path.basename(f)[:-5]
    if '@' in t: continue
    j = json.load(open(f)); gw, gh = j['gw'], j['gh']; a = np.array(j['pts'], float); i, k = a[:, 1].argmax(), a[:, 1].argmin(); mpu = (a[i, 1]-a[k, 1])/(a[i, 0]-a[k, 0]); cap = .1*(1 - (a[i, 0]-a[i, 1]/mpu))
    h = np.fromfile(f'{D}/{t}_height.f32', 'f4').reshape(gh, gw).astype(float); l = np.fromfile(f'{D}/{t}_water.f32', 'f4').reshape(gh, gw) == 0
    gy, gx = np.gradient(h); lap = np.zeros_like(h); lap[1:-1, 1:-1] = (h[1:-1, 2:]+h[1:-1, :-2]+h[2:, 1:-1]+h[:-2, 1:-1])/4 - h[1:-1, 1:-1]
    q = np.sort(11*np.maximum(np.sqrt(gx**2+gy**2+lap**2), .00153)[l]/cap); q = q[-len(q)//10:]; q = np.random.default_rng(2).choice(q, 2000)[:, None]
    if t == 'planet': q = 4*np.tanh(q/4)  # its own hold
    print(f'{t:7}', '  '.join(f"{c or 'none'}: {100*(np.abs(np.tanh(n*(c*np.tanh(q/c) if c else q))) > .8).mean():.1f} %" for c in (0, 4, 2, 1.5, 1)))
