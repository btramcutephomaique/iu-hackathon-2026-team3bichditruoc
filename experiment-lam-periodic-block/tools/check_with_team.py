"""Re-check every solution of a bench list with the team's checker.py (strict).
usage: python3 -I check_with_team.py <checker_dir> <list.txt> <sol_dir>"""
import sys, json, os
cdir, lst, sold = sys.argv[1:4]
sys.path.insert(0, cdir); import checker
bad = 0; tot = 0
for f in [l.strip() for l in open(lst) if l.strip() and not l.startswith('#')]:
    stem = os.path.splitext(os.path.basename(f))[0]
    r = checker.check_solution(json.load(open(f)), json.load(open(f"{sold}/{stem}.json")), strict=True)
    tot += 1
    if not r['valid']:
        bad += 1; print(stem, r['errors'][:2])
    else:
        print(stem, 'n=', r['n'], 'util=%.2f%%' % (100 * r['utilization']), 'min_gap=', r['extra'].get('min_gap'))
print(f'files={tot} invalid={bad}')
