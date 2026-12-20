"""Helpers for periodic blocks (E18+): run the patched sparrow in periodic mode and cut the best
window of length L out of the infinite periodic layout."""
import json, math, os, subprocess
import numpy as np

def diam(v):
    return max(math.dist(a, b) for a in v for b in v)

def run(SP, work, inst, tl, seed, ext, workers='2', warm=None):
    """inst: sparrow instance dict (name = tag). Returns (final_path, W, S) or None."""
    tag = inst['name']; ip = os.path.join(work, tag + '.json')
    d = dict(inst)
    if warm:  # warm start from a previous final json (same instance, other name)
        w = json.load(open(warm)); w['name'] = tag; d = w
    json.dump(d, open(ip, 'w'))
    env = dict(os.environ, SPARROW_PERIODIC=repr(float(ext)))
    try:
        subprocess.run([SP, '-i', ip, '-t', str(int(tl)), '-s', str(seed), '--workers', str(workers)],
                       cwd=work, capture_output=True, env=env, timeout=int(tl) + 15)
    except subprocess.TimeoutExpired:
        return None
    fp = os.path.join(work, 'output', f'final_{tag}.json')
    if not os.path.exists(fp): return None
    sol = json.load(open(fp))['solution']; W = sol['strip_width']
    return fp, W, W - inst['min_item_separation'] / 2 - ext

def piece_polys(P, sol, OFF):
    """[(type k, vertices in strip coords minus OFF)] for every placed item of one period."""
    out = []
    for it in sol['layout']['placed_items']:
        k = it['item_id']; th = math.radians(it['transformation']['rotation']); tx, ty = it['transformation']['translation']
        c, s = math.cos(th), math.sin(th)
        out.append((k, [(c*x - s*y + tx - OFF, s*x + c*y + ty - OFF) for x, y in P[k]['vertices']]))
    return out

def best_window(P, polys, S, L, step=0.25):
    """Choose shift a so that the copies (k*S) of the period that lie fully in [a, a+L] give the most
    complete sets. Returns (n, a, kmin, kmax)."""
    nt = len(P); qty = np.array([p['quantity'] for p in P])
    mn = np.array([min(x for x, _ in v) for _, v in polys]); mx = np.array([max(x for x, _ in v) for _, v in polys])
    ty = np.array([k for k, _ in polys])
    kmin = int(math.floor((-mx.max()) / S)) - 1; kmax = int(math.ceil((L + S) / S)) + 1
    best = (0, 0.0)
    a = 0.0
    eps = 0.0005
    ks = np.arange(kmin, kmax + 1)
    MN = mn[None, :] + ks[:, None] * S; MX = mx[None, :] + ks[:, None] * S
    T = np.broadcast_to(ty[None, :], MN.shape)
    for a in np.arange(0.0, S, step):
        inside = (MN - a >= eps) & (MX - a <= L - eps)
        cnt = np.bincount(T[inside], minlength=nt)
        n = int((cnt // qty).min())
        if n > best[0]: best = (n, float(a))
    return best[0], best[1], kmin, kmax

def assemble(P, polys, S, L, n, a, kmin, kmax):
    """Placements (set_id, piece_id, vertices in fabric coords) for n sets using window shift a."""
    eps = 0.0005; used = [0] * len(P); out = []
    for k in range(kmin, kmax + 1):
        for t, v in polys:
            vv = [(x + k * S - a, y) for x, y in v]
            if min(x for x, _ in vv) < eps or max(x for x, _ in vv) > L - eps: continue
            if used[t] >= n * P[t]['quantity']: continue
            out.append((used[t] // P[t]['quantity'], P[t]['id'], vv)); used[t] += 1
    return out

def dump(plist, path):
    with open(path, 'w') as f:
        f.write('{"placements":[\n' + ',\n'.join('{"set_id":%d,"piece_id":%s,"vertices":[%s]}' % (
            sid, json.dumps(pid), ','.join('[%.10f,%.10f]' % (x, y) for x, y in g)) for sid, pid, g in plist) + '\n]}\n')
