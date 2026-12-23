#!/bin/bash
# Builds a program or the app's library with a scratch switch that takes OG-11b's and OG-11c's own part out on a planet (OG_OLD), so that both arms have
# LC-32's `seam_fit`. wire_og.sh <workspace> <out .exe or .dll> [more of wire.py's arguments]
W=$1; O=$2; shift 2; L=crates/cartalith-engine/src/stages/late.rs; V='std::env::var_os("OG_OLD").is_none()'
python -I $W/docs/evidence/refactor-r1.5-lc32-2026-12-23/tools/wire.py $W $O "$@" "$L@@fill_edifice_pits(gw, gh, p.world && p.seam_fit,@@fill_edifice_pits(gw, gh, p.world && p.seam_fit && $V," "$L@@let wrap = p.world && p.seam_fit;@@let wrap = p.world && p.seam_fit && $V;" "$L@@if p.world { p.seam_fit } else@@if p.world { p.seam_fit && $V } else" "$L@@p.gh, p.world && p.seam_fit, largest_is_open(p)@@p.gh, p.world && p.seam_fit && $V, largest_is_open(p)"
