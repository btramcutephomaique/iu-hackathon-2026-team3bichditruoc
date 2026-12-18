#!/usr/bin/env python3
"""bench.py - chạy solver (mặc định E18) trên một manifest, chấm bằng checker/checker.py (--strict),
in bảng từng file và tổng số bộ / % vải / thời gian. Có thể so ghép cặp với một lần chạy trước.

  python3 bench.py bench/team_dev40.txt --label E18
  python3 bench.py bench/team_dev40.txt --label E16 --script sparrow_block4.py
  python3 bench.py bench/team_dev40.txt --label thu --budget 30 --limit 3
  python3 bench.py bench/team_dev40.txt --label E18 --compare experiments/results/E16_dev40.jsonl

Nghiệm lưu ở out/<label>/, kết quả ở out/<label>/results.jsonl (out/ không đưa lên repo).
Biến môi trường SPARROW_BIN / NESTING_BIN như solver/solve.sh."""
import argparse, json, os, subprocess, sys, time
ROOT = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(ROOT, 'checker')); import checker

ap = argparse.ArgumentParser()
ap.add_argument('manifest'); ap.add_argument('--label', required=True)
ap.add_argument('--script', default='sparrow_block5.py'); ap.add_argument('--budget', type=float, default=105)
ap.add_argument('--limit', type=int, default=0); ap.add_argument('--compare', default=None)
a = ap.parse_args()
files = [l.strip() for l in open(a.manifest) if l.strip() and not l.startswith('#')]
if a.limit: files = files[:a.limit]
od = os.path.join(ROOT, 'out', a.label); os.makedirs(od, exist_ok=True)
prev = {}
if a.compare:
    prev = {json.loads(l)['file']: json.loads(l)['n'] for l in open(a.compare)}
env = dict(os.environ, BUDGET=str(a.budget), SCRIPT=a.script)
tot_n = 0; tot_u = 0.0; bad = 0; times = []; up = dn = 0
print(f"{'file':28s} {'n':>4s} {'vai%':>7s} {'s':>6s}  {'ok':5s} {'so sanh':>8s}")
with open(os.path.join(od, 'results.jsonl'), 'w') as res:
    for f in files:
        stem = os.path.splitext(os.path.basename(f))[0]; outp = os.path.join(od, stem + '.json')
        t0 = time.time()
        r = subprocess.run([os.path.join(ROOT, 'solver', 'solve.sh'), os.path.join(ROOT, f), outp], env=env, capture_output=True, text=True)
        secs = time.time() - t0
        try:
            c = checker.check_solution(json.load(open(os.path.join(ROOT, f))), json.load(open(outp)), strict=True)
            ok, n, util = c['valid'], (c['n'] if c['valid'] else 0), 100 * c.get('utilization', 0.0)
        except Exception as e:
            ok, n, util = False, 0, 0.0
        bad += not ok; tot_n += n; tot_u += util; times.append(secs)
        key = stem + '.json'; cmp = ''
        if key in prev:
            d = n - prev[key]; up += d > 0; dn += d < 0; cmp = f'{d:+d}'
        print(f'{stem:28s} {n:4d} {util:7.2f} {secs:6.1f}  {str(ok):5s} {cmp:>8s}', flush=True)
        res.write(json.dumps({'file': key, 'n': n, 'valid': ok, 'util_pct': round(util, 3), 'secs': round(secs, 1),
                              'solver_log': (r.stdout.strip().splitlines() or [''])[-1][:2000]}) + '\n')
times.sort(); k = len(files)
print(f'\nTONG: {k} file, {tot_n} bo, vai dung TB {tot_u / max(1, k):.2f}%, loi {bad}/{k}, '
      f'median {times[k // 2]:.1f} s, max {times[-1]:.1f} s' + (f', so voi moc: tang {up} / giam {dn}' if prev else ''))
