"""Ablation B: the engine's own smoothed orogeny field (the stamp on the port's real plate graph, before
compute_height mixes it with base, stress, flexure and noise), scaled to metres (p99.9 = 5 000 m) and measured with
the same code: does the stamp alone already read as stripes, and what do the later stages change?"""
import sys, os, json, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem, measure
out = sys.argv[1]; rows = []
for stem in ("region800_s12345_b1", "region800_s12345_b2", "region800_s71077345_b1", "region800_s71077345_b2"):
    o = dem.port_field(stem, "oro").astype(float); meta = json.load(open(os.path.join(dem.FIELDS, stem + ".json")))
    h = 300 + 5000 * o / np.percentile(np.abs(o), 99.9)
    axes = [pl for pl in meta["collision"] if len(pl) >= 24]
    m, _ = measure.measure(h, meta["km"] / meta["gw"], axes, "oro_" + stem); rows.append(m)
    print(m["label"], round(m["coherence_med"], 2), round(m["crests_per_50km_mean"], 2), round(m["spacing_med_km"], 1), m["ridge_len_p90_km"], round(m["ridge_ends_per_100km"], 1), round(m["belt_width_med_km"]), round(m["belt_slope_med_m_per_km"]))
json.dump(rows, open(os.path.join(out, "oro_metrics.json"), "w"), indent=1)
