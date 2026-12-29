"""T2-d, commit 3: cartalith-civ may name cartalith-climate (for `coarse_ocean_wind_fields`)."""
import os
import sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mover import *
N = pathlib.Path(os.environ['TREE'] + '/cartalith-native')
f = File(N / 'crates/cartalith-civ/Cargo.toml')
f.sub('cartalith-engine = { path = "../cartalith-engine" }\n', '''cartalith-engine = { path = "../cartalith-engine" }
# R2 T2-d: `pipeline::coarse_ocean_wind_fields` bakes the currents and the wind the sea lanes read with this crate's own
# functions. Already in this crate's tree via `cartalith-engine`; a new edge, not a new crate.
cartalith-climate = { path = "../cartalith-climate" }
''')
f.save()
f = File(N / 'Cargo.lock')
f.sub('name = "cartalith-civ"\nversion = "0.1.0"\ndependencies = [\n', 'name = "cartalith-civ"\nversion = "0.1.0"\ndependencies = [\n "cartalith-climate",\n'); f.save()
f = File(N / 'crates/cartalith-rng/tests/rng_it/crate_layering.rs')
f.sub('        "cartalith-civ",\n        &[\n', '        "cartalith-civ",\n        &[\n            // R2 T2-d: the ocean currents and the wind of the civilisation pass (`pipeline::coarse_ocean_wind_fields`).\n            "cartalith-climate",\n'); f.save()
