"""Grades `phscale_mutants.py`'s runs against its control: a mutant is KILLED when any (surface, kind) count of
`PHS|BAD|` lines rises above the control's, and the rises are listed; otherwise SURVIVED. A run with no `DONE` line
did not finish and is reported as NO-RUN, never as survived or killed.

  python -I phscale_mutant_delta.py OUT_DIR      (the directory holding control.log and <mutant>.log)
"""
import collections, pathlib, sys


def counts(log: pathlib.Path):
    c = collections.Counter()
    done = False
    for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.startswith("PHS|BAD|"):
            parts = line.split("|")
            c[(parts[2], parts[3])] += 1
        elif line.startswith("PHS|DONE"):
            done = True
    return c, done


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    out = pathlib.Path(sys.argv[1])
    base, ok = counts(out / "control.log")
    print(f"control: {sum(base.values())} BAD lines, finished={ok}")
    for log in sorted(out.glob("*.log")):
        if log.stem == "control":
            continue
        c, done = counts(log)
        rises = {k: (base.get(k, 0), v) for k, v in c.items() if v > base.get(k, 0)}
        verdict = "NO-RUN" if not done else ("KILLED" if rises else "SURVIVED")
        print(f"{log.stem}: {verdict}" + "".join(f"\n    {s} {k}: {a} -> {b}" for (s, k), (a, b) in sorted(rises.items())))


if __name__ == "__main__":
    main()
