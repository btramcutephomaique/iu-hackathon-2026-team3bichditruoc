"""Max-n wrapper v7 (E20): v6 with specialised lanes: lane 0 stays walled for the whole time (as E16),
the other lanes switch to the periodic block after --pfrac (default 0.8 of post-screen time).
(v6 doc follows)
Max-n wrapper v6 (E19): v5 + hybrid ending: periodic window on [0, L-T] followed by walled blocks
(mixed sizes) on the last T mm, T chosen by enumeration. (v5 doc follows)
Max-n wrapper v5 (E18+): v4 + periodic refinement. After the walled warm chain, each lane converts
its best block into a PERIODIC block (patched sparrow, env SPARROW_PERIODIC=ext: left edge wraps onto the
right edge) and keeps compressing it; the result is cut by the best 6000 mm window of the infinite
periodic strip. Final answer = best of walled tiling, periodic window (E19: + walled tail), Rust.
--pfrac f: share of each lane's post-screen time given to the periodic phase; --pext r: ext = r*stride.
(v4 doc follows)
Max-n wrapper v4 (E16): v3 + several independent lanes (different seeds) in parallel threads,
each sparrow with --workers W; the tiling uses the best block of every size over all lanes.
Default Rust fallback = fast config (E4), niced. E17: --early stops once the tiling reaches the gap upper bound.
(v3 doc follows)
 Max-n wrapper v3 (E14): use the whole time budget.
 1) Rust fallback (raster BLF) runs concurrently in a subprocess (single thread; sparrow uses 3 workers).
 2) Screen sparrow blocks of m = 1,2,3 sets, --screen seconds each.
 3) Spend ALL remaining time compressing the block with the smallest length per set, in warm-started
    chunks (sparrow -i <previous final json>), checkpointing after every chunk.
 4) Mixed tiling: choose counts c_m >= 0 of every block type maximising sum c_m*m subject to
    sum c_m*(P_m - SEP) <= L + SEP (pieces sit in [SEP, P-SEP] of each block; stride P-SEP keeps SEP gap).
 5) Check with the Rust checker; keep the better of sparrow tiling and Rust fallback.
usage: python3 -I sparrow_block3.py <input.json> <output.json> --sparrow BIN --checker BIN
          [--budget 105] [--screen 10] [--chunk 25] [--ms 1,2,3] [--sep 1.002] [--no-rust]"""
import json, math, os, subprocess, sys, tempfile, time, itertools, threading
T0 = time.time()
def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default
inp, out = sys.argv[1], sys.argv[2]
SP, CK = arg('--sparrow'), arg('--checker')
budget = float(arg('--budget', 105)); screen = float(arg('--screen', 10)); chunk = float(arg('--chunk', 25))
SEP = float(arg('--sep', 1.002)); MS = [int(x) for x in arg('--ms', '1,2,3').split(',')]
RUST_ARGS = arg('--rust-args', '--exact-cells').split()
LANES = int(arg('--lanes', 0)) or max(2, min(8, (os.cpu_count() or 4) // 2))  # auto: 1 lane per 2 cores, at least 2
WORKERS = arg('--workers', '2'); EARLY = '--early' in sys.argv
lock = threading.Lock()
PFRAC = float(arg('--pfrac', 0.8)); PEXT = float(arg('--pext', 0.1)); HYBRID = '--hybrid' in sys.argv
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import periodic_lib as pl
OFF = SEP - 0.001; pbest = {'n': 0}
prob = json.load(open(inp)); L, W = prob['L'], prob['W']; P = prob['pieces']
NG = 48; H = W + 2 * SEP - 0.002
work = tempfile.mkdtemp(prefix='spb3_')
DEAD = T0 + budget - 6          # sparrow work must end here; leaves time for tiling + check + write
left = lambda: DEAD - time.time()

rust = None; fb = os.path.join(work, 'rust.json')
if '--no-rust' not in sys.argv:
    rust = subprocess.Popen(['nice', '-n', '10', CK, 'solve', inp, fb] + RUST_ARGS, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

def shape(p):
    if 'radius' in p:
        R = p['radius'] / math.cos(math.pi / NG)
        return [[R * math.cos(2 * math.pi * k / NG), R * math.sin(2 * math.pi * k / NG)] for k in range(NG)]
    return p['vertices']
def area(v): return abs(sum(v[i][0]*v[(i+1)%len(v)][1]-v[(i+1)%len(v)][0]*v[i][1] for i in range(len(v))))/2
A = sum(p['quantity'] * (math.pi * p['radius']**2 if 'radius' in p else area(p['vertices'])) for p in P)
n_ub = math.floor(L * W / A)

seed = [0]
def sparrow(src, tl, tag):
    """src: dict instance (fresh) or path of a previous final json (warm start). Returns (path, width)."""
    ip = os.path.join(work, tag + '.json')
    d = src if isinstance(src, dict) else json.load(open(src))
    d = dict(d); d['name'] = tag; json.dump(d, open(ip, 'w'))
    with lock: seed[0] += 1; sd = seed[0]
    tl = int(tl)
    if tl < 2: return None
    try:
        subprocess.run([SP, '-i', ip, '-t', str(tl), '-s', str(sd), '--workers', WORKERS], cwd=work, capture_output=True, timeout=tl + 10)
    except subprocess.TimeoutExpired:
        return None
    fp = os.path.join(work, 'output', f'final_{tag}.json')
    if not os.path.exists(fp): return None
    return fp, json.load(open(fp))['solution']['strip_width']

def inst(m):
    return {'name': f'b{m}', 'strip_height': H, 'min_item_separation': SEP,
            'items': [{'id': k, 'demand': p['quantity'] * m, 'orientation': {'rotation': {'mode': 'continuous'}},
                       'shape': {'type': 'simple_polygon', 'data': shape(p)}} for k, p in enumerate(P)]}

def tiling(blocks):
    """blocks: {m: (path, P)} -> (sets, [m, m, ...] in order)"""
    ms = sorted(blocks); cap = L + SEP - 1e-6; best = (0, [], 0.0)
    st = {m: blocks[m][1] - SEP for m in ms}
    def rec(i, used, sets, cnt):
        nonlocal best
        if i == len(ms):
            if (sets, -used) > (best[0], -best[2]): best = (sets, list(cnt), used)
            return
        m = ms[i]; c = 0
        while used + c * st[m] <= cap:
            rec(i + 1, used + c * st[m], sets + c * m, cnt + [m] * c); c += 1
    rec(0, 0.0, 0, [])
    # big blocks first, small ones (worst density) at the end
    return best[0], sorted(best[1], reverse=True), best[2]

def place(sol, xshift, seen, plist):
    for it in sol['layout']['placed_items']:
        k = it['item_id']; th = math.radians(it['transformation']['rotation']); tx, ty = it['transformation']['translation']
        c, s = math.cos(th), math.sin(th); dx, dy = xshift - SEP + 0.001, -SEP + 0.001
        sid = seen[k] // P[k]['quantity']; seen[k] += 1
        if 'radius' in P[k]: plist.append((sid, P[k]['id'], 'c', [tx + dx, ty + dy]))
        else: plist.append((sid, P[k]['id'], 'v', [[c*x - s*y + tx + dx, s*x + c*y + ty + dy] for x, y in P[k]['vertices']]))

def dump(plist, path):
    with open(path, 'w') as f:
        f.write('{"placements":[\n' + ',\n'.join(
            '{"set_id":%d,"piece_id":%s,%s}' % (sid, json.dumps(pid),
            ('"center":[%.10f,%.10f]' % tuple(g)) if kind == 'c' else
            '"vertices":[' + ','.join('[%.10f,%.10f]' % (x, y) for x, y in g) + ']') for sid, pid, kind, g in plist) + '\n]}\n')

def check(path):
    r = subprocess.run([CK, 'check', inp, path], capture_output=True, text=True)
    kv = dict(x.split('=', 1) for x in r.stdout.split('\n')[0].split() if '=' in x)
    return kv.get('valid') == 'true', int(kv.get('n', 0))

log = []; blocks = {}
n_gap = n_ub
try:
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import ub_gap
    n_gap = ub_gap.bounds(inp)['new']
except Exception as e:
    log.append(('ub_gap', 'unavailable', str(e)[:60]))
stop = threading.Event()
def offer(m, r, lane, kind):
    with lock:
        if r and (m not in blocks or r[1] < blocks[m][1]): blocks[m] = r
        log.append((kind, lane, m, r and round(r[1], 2)))
        if EARLY and blocks and tiling(blocks)[0] >= n_gap: stop.set()
def poffer(m, fp, S, ext, li, it):
    sol = json.load(open(fp))['solution']
    polys = pl.piece_polys(P, sol, OFF)
    n, a, k0, k1 = pl.best_window(P, polys, S, L)
    with lock:
        log.append(('periodic', li, m, round(S, 2), round(ext, 1), n))
        if n > pbest['n']:
            pbest.update(n=n, a=a, k0=k0, k1=k1, S=S, polys=polys, m=m)
def lane(li):
    mine = {}
    for m in MS:
        if m > n_ub or left() < screen or stop.is_set(): break
        r = sparrow(inst(m), screen, f'L{li}b{m}_s')
        if r: mine[m] = r
        offer(m, r, li, 'screen')
    it = 0
    pf = 0.0 if li == 0 else PFRAC
    t_per = pf * max(0.0, left())          # time reserved for the periodic phase
    while mine and left() - t_per >= 6 and not stop.is_set():
        m = min(mine, key=lambda q: (mine[q][1] - SEP) / q)
        tl = min(chunk, left() - t_per - 2)
        r = sparrow(mine[m][0], tl, f'L{li}b{m}_w{it}'); it += 1
        if r and r[1] < mine[m][1]: mine[m] = r
        offer(m, r, li, 'warm')
    if not mine or pf <= 0: return
    # periodic phase: start from the walled block (same layout is feasible with stride P - SEP + 0.002)
    m = min(mine, key=lambda q: (mine[q][1] - SEP) / q)
    Pw = mine[m][1]; ext = max(20.0, PEXT * (Pw - SEP))
    d = json.load(open(mine[m][0])); d['solution']['strip_width'] = Pw - SEP / 2 + ext + 0.002
    src = os.path.join(work, f'L{li}p_init.json'); json.dump(d, open(src, 'w'))
    k = 0
    while left() >= 6 and not stop.is_set():
        tl = min(chunk, left() - 2)
        r = pl.run(SP, work, {'name': f'L{li}p{m}_{k}', 'min_item_separation': SEP}, tl, 100 + 10 * li + k, ext, WORKERS, warm=src)
        k += 1
        if not r: break
        fp, Wd, S = r; src = fp
        poffer(m, fp, S, ext, li, k)
ths = [threading.Thread(target=lane, args=(i,)) for i in range(LANES)]
[t.start() for t in ths]; [t.join() for t in ths]
log.append(('n_gap', n_gap, 'early_stop', stop.is_set(), 'lanes', LANES))
best_n, how = 0, 'none'
if blocks:
    n_t, seq, used = tiling(blocks)
    if n_t > 0:
        seen = [0] * len(P); plist = []; x = 0.0
        sols = {m: json.load(open(blocks[m][0]))['solution'] for m in blocks}
        for m in seq:
            place(sols[m], x, seen, plist); x += blocks[m][1] - SEP
        cp = os.path.join(work, 'cand.json'); dump(plist, cp)
        ok, n = check(cp); log.append(('check', ok, n, 'seq', ''.join(map(str, seq)), 'slack', round(L + SEP - used, 1)))
        if ok: best_n, how = n, 'sparrow tiling ' + ''.join(map(str, seq)); open(out, 'w').write(open(cp).read())
# periodic window
if pbest['n'] > 0:
    out_p = pl.assemble(P, pbest['polys'], pbest['S'], L, pbest['n'], pbest['a'], pbest['k0'], pbest['k1'])
    cp = os.path.join(work, 'cand_p.json'); pl.dump(out_p, cp)
    ok, n = check(cp); log.append(('check_periodic', ok, n, 'm', pbest['m'], 'S', round(pbest['S'], 2)))
    if ok and n > best_n: best_n, how = n, f"periodic m={pbest['m']} S={pbest['S']:.1f}"; open(out, 'w').write(open(cp).read())
    # hybrid: periodic window on [0, Lp] + walled blocks after it
    if blocks:
        ms = sorted(blocks); st = {q: blocks[q][1] - SEP for q in ms}
        combos = [()]
        for q in ms:
            combos = [c + (q,) * j for c in combos for j in range(0, 3)]
        cand = []
        for c in set(tuple(sorted(c, reverse=True)) for c in combos):
            if not c or len(c) > 2: continue
            T = 1.001 + sum(st[q] for q in c) - SEP + 0.001
            if T >= L: continue
            n_p, a_p, k0, k1 = pl.best_window(P, pbest['polys'], pbest['S'], L - T, step=1.0)
            cand.append((n_p + sum(c), -T, c, n_p, a_p, k0, k1))
        if cand:
            tot, mT, c, n_p, a_p, k0, k1 = max(cand)
            log.append(('hybrid_best', tot, 'tail', ''.join(map(str, c)), 'n_p', n_p, 'T', round(-mT, 1)))
            if tot > best_n:
                Lp = L + mT
                parts = pl.assemble(P, pbest['polys'], pbest['S'], Lp, n_p, a_p, k0, k1)
                seen = [0] * len(P); plist = []
                idx = {p['id']: k for k, p in enumerate(P)}
                for sid, pid, g in parts:
                    k = idx[pid]; plist.append((seen[k] // P[k]['quantity'], pid, 'v', g)); seen[k] += 1
                sols = {q: json.load(open(blocks[q][0]))['solution'] for q in blocks}
                x = Lp + 1.001
                for q in c:
                    place(sols[q], x, seen, plist); x += st[q]
                cp = os.path.join(work, 'cand_h.json'); dump(plist, cp)
                ok, n = check(cp); log.append(('check_hybrid', ok, n))
                if ok and n > best_n: best_n, how = n, f"hybrid periodic m={pbest['m']} + walled {''.join(map(str, c))}"; open(out, 'w').write(open(cp).read())
# 5) Rust fallback
if rust:
    try: rust.wait(timeout=max(1, T0 + budget - 2 - time.time()))
    except subprocess.TimeoutExpired: rust.kill(); log.append(('rust', 'timeout'))
    if os.path.exists(fb):
        ok, n = check(fb); log.append(('rust', ok, n))
        if ok and n > best_n: best_n, how = n, 'rust fallback'; open(out, 'w').write(open(fb).read())
print(json.dumps({'file': os.path.basename(inp), 'n': best_n, 'n_ub': n_ub, 'how': how, 'secs': round(time.time() - T0, 1), 'log': log}))
