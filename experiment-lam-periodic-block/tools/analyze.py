"""Summarise a bench CSV (and compare with a previous one).
usage: python3 -I analyze.py <run.csv> [<baseline.csv>] [--ub ub_gap.csv]"""
import csv, sys, os, re, statistics as st
args = sys.argv[1:]
ub = {}
if '--ub' in args:
    i = args.index('--ub'); ub = {r['file']: int(r['n_ub_new']) for r in csv.DictReader(open(args[i+1]))}; del args[i:i+2]
def load(p): return {os.path.basename(r['file']): r for r in csv.DictReader(open(p))}
cur = load(args[0]); base = load(args[1]) if len(args) > 1 else None
def grp(f):
    if f.startswith('set_'): return 'official'
    m = re.match(r'extra_\d+_(.+)_\d+\.json', f)
    return 'extra:' + m.group(1) if m else 'synthetic'
groups = {}
for f, r in cur.items(): groups.setdefault(grp(f), []).append(f)
print(f"{'group':<24}{'files':>6}{'util%':>8}{'n/ub_gap':>10}" + (f"{'d_util':>8}{'up':>4}{'down':>5}" if base else ''))
def row(name, fs):
    u = st.mean(float(cur[f]['util_pct']) for f in fs)
    r = st.mean(int(cur[f]['n']) / max(1, ub.get(f, int(cur[f]['n_ub']))) for f in fs)
    s = f"{name:<24}{len(fs):>6}{u:>8.2f}{r:>10.3f}"
    if base:
        d = [int(cur[f]['n']) - int(base[f]['n']) for f in fs]
        s += f"{u - st.mean(float(base[f]['util_pct']) for f in fs):>+8.2f}{sum(x > 0 for x in d):>4}{sum(x < 0 for x in d):>5}"
    print(s)
for g in sorted(groups): row(g, groups[g])
row('ALL', list(cur))
inv = [f for f in cur if cur[f]['valid'] != 'true']
t = sorted(float(r['secs']) for r in cur.values())
print(f"invalid={len(inv)} {inv[:5]}  time median={st.median(t):.2f}s p95={t[int(0.95*(len(t)-1))]:.2f}s max={t[-1]:.2f}s")
print('worst util:', ', '.join(f"{f}({float(cur[f]['util_pct']):.1f}%)" for f in sorted(cur, key=lambda f: float(cur[f]['util_pct']))[:8]))
if base:
    ch = sorted(cur, key=lambda f: int(cur[f]['n']) - int(base[f]['n']))
    print('biggest losses:', [(f, int(cur[f]['n']) - int(base[f]['n'])) for f in ch[:4] if int(cur[f]['n']) < int(base[f]['n'])])
    print('biggest gains :', [(f, int(cur[f]['n']) - int(base[f]['n'])) for f in ch[::-1][:4] if int(cur[f]['n']) > int(base[f]['n'])])
