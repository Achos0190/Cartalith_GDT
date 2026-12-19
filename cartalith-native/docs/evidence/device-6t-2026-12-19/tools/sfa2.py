# Reads an sft dump: frames presented after the tap (marker minus the 60 ms swipe = touch down) and the gaps.
import sys
t = open(sys.argv[1]).read().split('\n')
mark = [l for l in t if l.startswith('MARK')][0].split()
up = float(mark[1]) * 1e9          # logcat -v monotonic: seconds since boot, monotonic
down = up - 60e6
r = [l.split() for l in t[1:] if l.strip() and not l.startswith('MARK')]
p = sorted(int(x[1]) for x in r if len(x) == 3 and 0 < int(x[1]) < 9e18)
rel = [round((x - down) / 1e6) for x in p]
gaps = [b - a for a, b in zip([0] + rel, rel)]
print('presents ms after touch-down:', rel, '| largest step', max(gaps) if gaps else None)
