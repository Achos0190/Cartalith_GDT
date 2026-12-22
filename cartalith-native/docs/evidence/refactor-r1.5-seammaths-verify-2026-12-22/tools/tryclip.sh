# Fault 7: what clippy's disallowed-methods would say in the four guarded crates, with a config outside the tree
. C:/cw/c6b_smv/env.sh; mkdir -p $V/clipconf; python -I - <<'P'
N="sin cos tan sin_cos asin acos atan atan2 sinh cosh tanh asinh acosh atanh exp exp2 exp_m1 ln ln_1p log log2 log10 powf hypot cbrt".split()
open('C:/cw/c6b_smv/clipconf/clippy.toml','w').write('disallowed-methods = ['+', '.join(f'"{t}::{n}"' for t in ('f64','f32') for n in N)+']\n')
P
cd $N; for k in lib all; do for c in climate hydrology civ assets; do touch crates/cartalith-$c/src/lib.rs; T=$([ $k = lib ] && echo --lib || echo --all-targets); CLIPPY_CONF_DIR=C:/cw/c6b_smv/clipconf cargo clippy -j 3 -p cartalith-$c $T --no-deps 2>&1 > /dev/null | grep -c "use of a disallowed method" | sed "s/^/$k $c /"; done; done
