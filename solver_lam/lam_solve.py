"""Bench/CLI adapter for Lam's solver (E18 = py/sparrow_block5.py) on top of the offline-built sparrow.
   python solver_lam/lam_solve.py INPUT.json OUTPUT.json [--effort F] [--seed N]
Budget = 105 s * effort (Lam's default; sparrow stops at T0+budget-6 s). Lanes = LAM_LANES (default 2 = 4 sparrow
threads). Needs solver_lam/build_offline.sh to have been run once. Runs fully offline."""
import json, os, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__))
exe = '.exe' if os.name == 'nt' else ''
sp = os.path.join(here, 'sparrow', 'target', 'release', 'sparrow' + exe)
ck = os.path.join(here, 'nesting', 'target', 'release', 'nesting' + exe)
for f in (sp, ck):
    if not os.path.exists(f):
        sys.exit('missing %s: run solver_lam/build_offline.sh first' % f)
def arg(n, d):
    return sys.argv[sys.argv.index(n) + 1] if n in sys.argv else d
inp, out = sys.argv[1], sys.argv[2]
effort = float(arg('--effort', 1.0)); seed = int(arg('--seed', 0))
env = dict(os.environ, LAM_SEED=str(seed))
t0 = time.time()
r = subprocess.run([sys.executable, '-I', os.path.join(here, 'py', 'sparrow_block5.py'), inp, out,
                    '--sparrow', sp, '--checker', ck, '--budget', str(105 * effort),
                    '--lanes', os.environ.get('LAM_LANES', '2')], capture_output=True, text=True, env=env)
try: info = json.loads(r.stdout.strip().splitlines()[-1])
except Exception: info = {}
sys.stderr.write('STATS ' + json.dumps({'wall_s': round(time.time() - t0, 1), 'n_claimed': info.get('n'), 'how': info.get('how')}) + '\n')
sys.exit(0 if os.path.exists(out) else 1)
