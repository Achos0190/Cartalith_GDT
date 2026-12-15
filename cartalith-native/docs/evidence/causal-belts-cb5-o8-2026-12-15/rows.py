"""Why run 3's whalebacks read as a field of equal pills: the spread of their lengths, row by row across the belt.

    python rows.py      # no world needed; prints the 10th, 50th and 90th percentile in km and the spread (sd over mean)

Run 3 (and run 2) built each row from the middles of the row before, so a length is the average of two neighbours and
the spread dies away. The same recurrence is repeated here on one long row; the last line is this run's own draw.
"""
import numpy as np

from o8 import LEN_KM, LEN_MED_KM, LEN_SIGMA, math, p1, p2


def show(name, ln):
    """One printed line."""
    print(f"{name}: {' / '.join(f'{x:.0f}' for x in np.percentile(ln, (10, 50, 90)))} km, spread {ln.std() / ln.mean():.2f}")


def main():
    """Run 3's recurrence over 20 rows, then this run's independent lengths."""
    rng = np.random.default_rng(1)
    ln = np.exp(math.log(p1.WB_MEDIAN_KM) + p1.WB_SIGMA * rng.standard_normal(400))
    a = np.concatenate([[0.0], np.cumsum(ln * (1 + rng.uniform(*p1.WB_GAP, 400)))])[:-1]
    b = a + ln
    show("run 3, row 0", b - a)
    for r in range(1, 21):
        ln = b - a
        mid = 0.5 * (a + b) + rng.uniform(-0.1, 0.1, len(a)) * ln
        gap = np.minimum(rng.uniform(*p1.WB_GAP, len(a)) * ln, (1 - 2 * p2.NOSE_SHARE) * ln)
        a, b = (mid + gap / 2)[:-1], (mid - gap / 2)[1:]
        if r in (1, 5, 10, 20):
            show(f"run 3, row {r}", b - a)
    show("this run, every row", np.clip(LEN_MED_KM * np.exp(LEN_SIGMA * rng.standard_normal(100000)), *LEN_KM))


if __name__ == "__main__":
    main()
