"""Dig + fill (E15): start from a valid layout of n sets, drop one more set's pieces into the fabric
(overlapping), and let sparrow's separator resolve overlaps at FIXED fabric length: overlapping items
are moved to low-overlap spots ("fill") and the pieces they hit get pushed away ("dig").
Needs the patched sparrow (env SPARROW_STOP_FIRST=1: stop exploration at the first feasible layout).
usage: python3 -I digfill.py <input.json> <base_sol.json> <out.json> --sparrow BIN --checker BIN
          [--time 60] [--seed 1] [--sep 1.002] [--region 1.0] [--extra 1]
--region r: new pieces start at random x in the last r fraction of the fabric (1.0 = anywhere)."""
import json, math, os, random, subprocess, sys, tempfile, time
T0 = time.time()
def arg(n, d=None): return sys.argv[sys.argv.index(n) + 1] if n in sys.argv else d
inp, base, out = sys.argv[1:4]
SP, CK = arg('--sparrow'), arg('--checker'); tl = int(float(arg('--time', 60))); seed = int(arg('--seed', 1))
SEP = float(arg('--sep', 1.002)); region = float(arg('--region', 1.0)); extra = int(arg('--extra', 1)); window = float(arg('--window', 0))
prob = json.load(open(inp)); L, W = prob['L'], prob['W']; P = prob['pieces']
H = W + 2 * SEP - 0.002; WL = L + 2 * SEP - 0.002; OFF = SEP - 0.001
idx = {p['id']: k for k, p in enumerate(P)}
sol = json.load(open(base))['placements']
n = 1 + max(pl['set_id'] for pl in sol)
rng = random.Random(seed)
fixed = []; X0 = 0.0
if window > 0:   # only pieces right of a free vertical line near L - window are re-optimised
    iv = sorted((min(x for x, _ in pl['vertices']), max(x for x, _ in pl['vertices'])) for pl in sol)
    c = L - window
    while any(lo < c < hi for lo, hi in iv): c += 0.5
    a = max([hi for lo, hi in iv if hi <= c] or [0.0])
    fixed = [pl for pl in sol if max(x for x, _ in pl['vertices']) <= c]
    sol = [pl for pl in sol if max(x for x, _ in pl['vertices']) > c]
    X0 = a + SEP                          # fabric x = strip x + X0 - OFF -> window pieces >= a + SEP + 0.001
    WL = L - X0 + 2 * SEP - 0.002
items = []
for pl in sol:          # recover (rotation, translation) of each placed copy from its vertices
    k = idx[pl['piece_id']]; v = P[k]['vertices']; u = pl['vertices']
    a0 = math.atan2(v[1][1] - v[0][1], v[1][0] - v[0][0]); a1 = math.atan2(u[1][1] - u[0][1], u[1][0] - u[0][0])
    th = a1 - a0; c, s = math.cos(th), math.sin(th)
    tx = u[0][0] - (c * v[0][0] - s * v[0][1]) + OFF - X0; ty = u[0][1] - (s * v[0][0] + c * v[0][1]) + OFF
    items.append({'item_id': k, 'transformation': {'rotation': math.degrees(th), 'translation': [tx, ty]}})
for _ in range(extra):  # the new set(s): random pose fully inside the strip, x biased to the last `region`
    for k, p in sorted(enumerate(P), key=lambda kp: -abs(sum(kp[1]['vertices'][i][0]*kp[1]['vertices'][i-1][1]-kp[1]['vertices'][i-1][0]*kp[1]['vertices'][i][1] for i in range(len(kp[1]['vertices']))))):
        for _ in range(p['quantity']):
            th = rng.uniform(0, 2 * math.pi); c, s = math.cos(th), math.sin(th)
            xs = [c*x - s*y for x, y in p['vertices']]; ys = [s*x + c*y for x, y in p['vertices']]
            lo_x, hi_x = -min(xs) + SEP, WL - max(xs) - SEP
            lo_x = max(lo_x, hi_x - region * (hi_x - lo_x))
            tx = rng.uniform(lo_x, hi_x); ty = rng.uniform(-min(ys) + SEP, H - max(ys) - SEP)
            items.append({'item_id': k, 'transformation': {'rotation': math.degrees(th), 'translation': [tx, ty]}})
work = tempfile.mkdtemp(prefix='dig_')
inst = {'name': 'dig', 'strip_height': H, 'min_item_separation': SEP,
        'items': [{'id': k, 'demand': sum(1 for pl in sol if pl['piece_id'] == p['id']) + p['quantity'] * extra, 'orientation': {'rotation': {'mode': 'continuous'}},
                   'shape': {'type': 'simple_polygon', 'data': p['vertices']}} for k, p in enumerate(P)],
        'solution': {'strip_width': WL, 'layout': {'container_id': 0, 'placed_items': items, 'density': 0.5}, 'density': 0.5, 'run_time_sec': 0}}
json.dump(inst, open(os.path.join(work, 'dig.json'), 'w'))
env = dict(os.environ, SPARROW_STOP_FIRST='1')
r = subprocess.run([SP, '-i', 'dig.json', '-e', str(tl), '-c', '0', '-s', str(seed)], cwd=work, capture_output=True, text=True, env=env, timeout=tl + 30)
fp = os.path.join(work, 'output', 'final_dig.json')
res = {'file': os.path.basename(inp), 'window_items': len(sol), 'strip': round(WL, 1), 'n_base': n, 'target': n + extra, 'ok': False, 'secs': None}
sepok = 'SPARROW_STOP_FIRST' in (r.stdout + r.stderr)
if os.path.exists(fp) and sepok:
    S = json.load(open(fp))['solution']; seen = [0] * len(P); pl = []
    for f in fixed:  # unchanged pieces keep their vertices; set ids are re-assigned below anyway
        k = idx[f['piece_id']]; sid = seen[k] // P[k]['quantity']; seen[k] += 1
        pl.append('{"set_id":%d,"piece_id":%s,"vertices":[%s]}' % (sid, json.dumps(f['piece_id']), ','.join('[%.10f,%.10f]' % tuple(q) for q in f['vertices'])))
    for it in S['layout']['placed_items']:
        k = it['item_id']; th = math.radians(it['transformation']['rotation']); tx, ty = it['transformation']['translation']
        c, s = math.cos(th), math.sin(th); sid = seen[k] // P[k]['quantity']; seen[k] += 1
        pl.append('{"set_id":%d,"piece_id":%s,"vertices":[%s]}' % (sid, json.dumps(P[k]['id']), ','.join(
            '[%.10f,%.10f]' % (c*x - s*y + tx - OFF + X0, s*x + c*y + ty - OFF) for x, y in P[k]['vertices'])))
    cp = os.path.join(work, 'cand.json'); open(cp, 'w').write('{"placements":[\n' + ',\n'.join(pl) + '\n]}\n')
    ck = subprocess.run([CK, 'check', inp, cp], capture_output=True, text=True).stdout.split('\n')[0]
    res['check'] = ck
    if 'valid=true' in ck and f'n={n + extra} ' in ck:
        res['ok'] = True; open(out, 'w').write(open(cp).read())
res['separated'] = sepok; res['secs'] = round(time.time() - T0, 1)
print(json.dumps(res))
