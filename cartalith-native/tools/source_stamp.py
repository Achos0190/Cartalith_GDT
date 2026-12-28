"""What a build or a gate run is of: the newest source file and the commit (REFACTOR_PLAN.md P-3).

Used by `gate_check.py` (a run's log must be newer than its sources) and `run_probe.py` (the library it loads must be
newer than its sources).  Must never: read a build folder, or call a tree clean when git cannot be asked.
"""
import os
import pathlib
import subprocess

# What the build compiles: Rust, the shaders `include_str!` takes in, and the manifests and lock file.
_NAMES, _ENDS = ("Cargo.toml", "Cargo.lock"), (".rs", ".wgsl")


def newest_source(workspace, library_only=False):
    """(mtime, path) of the newest source under `workspace` (`cartalith-native/`): its `crates/` tree and its root
    manifests; with `library_only`, without the `tests/`, `benches/` and `examples/` folders no library is built from.
    (0.0, None) when there is none."""
    skip = {"target"} | ({"tests", "benches", "examples"} if library_only else set())
    workspace = pathlib.Path(workspace)
    files = [workspace / n for n in _NAMES]
    for top, dirs, names in os.walk(workspace / "crates"):
        dirs[:] = [d for d in dirs if d not in skip]
        files += [pathlib.Path(top, n) for n in names if n in _NAMES or n.endswith(_ENDS)]
    return max(((f.stat().st_mtime, f) for f in files if f.is_file()), default=(0.0, None))


def git_state(folder):
    """(HEAD's hash, number of changed or untracked source files) of the checkout holding `folder`; ("unknown", -1) when
    git cannot say."""
    git = lambda *a: subprocess.run(["git", "-C", str(folder), *a], capture_output=True, text=True, check=True).stdout
    try:
        head = git("rev-parse", "HEAD").strip()
        changed = git("status", "--porcelain", "--", ".").splitlines()
    except (OSError, subprocess.CalledProcessError):
        return "unknown", -1
    return head, sum(1 for l in changed if l.rstrip('"').endswith(_ENDS + _NAMES))
