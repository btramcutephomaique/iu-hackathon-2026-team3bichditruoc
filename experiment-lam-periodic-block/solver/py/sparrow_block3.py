"""Max-n wrapper v3 (E14): use the whole time budget.
 1) Rust fallback (raster BLF) runs concurrently in a subprocess (single thread; sparrow uses 3 workers).
 2) Screen sparrow blocks of m = 1,2,3 sets, --screen seconds each.
 3) Spend ALL remaining time compressing the block with the smallest length per set, in warm-started
    chunks (sparrow -i <previous final json>), checkpointing after every chunk.
 4) Mixed tiling: choose counts c_m >= 0 of every block type maximising sum c_m*m subject to
    sum c_m*(P_m - SEP) <= L + SEP (pieces sit in [SEP, P-SEP] of each block; stride P-SEP keeps SEP gap).
 5) Check with the Rust checker; keep the better of sparrow tiling and Rust fallback.
usage: python3 -I sparrow_block3.py <input.json> <output.json> --sparrow BIN --checker BIN
          [--budget 105] [--screen 10] [--chunk 25] [--ms 1,2,3] [--sep 1.002] [--no-rust]"""
import json, math, os, subprocess, sys, tempfile, time, itertools
T0 = time.time()
def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default
inp, out = sys.argv[1], sys.argv[2]
SP, CK = arg('--sparrow'), arg('--checker')
budget = float(arg('--budget', 105)); screen = float(arg('--screen', 10)); chunk = float(arg('--chunk', 25))
SEP = float(arg('--sep', 1.002)); MS = [int(x) for x in arg('--ms', '1,2,3').split(',')]
RUST_ARGS = arg('--rust-args', '--configs 6 --exact-cells --ls-iters 60').split()
prob = json.load(open(inp)); L, W = prob['L'], prob['W']; P = prob['pieces']
NG = 48; H = W + 2 * SEP - 0.002
work = tempfile.mkdtemp(prefix='spb3_')
DEAD = T0 + budget - 6          # sparrow work must end here; leaves time for tiling + check + write
left = lambda: DEAD - time.time()

rust = None; fb = os.path.join(work, 'rust.json')
if '--no-rust' not in sys.argv:
    rust = subprocess.Popen([CK, 'solve', inp, fb] + RUST_ARGS, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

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
    seed[0] += 1; tl = int(tl)
    if tl < 2: return None
    try:
        subprocess.run([SP, '-i', ip, '-t', str(tl), '-s', str(seed[0])], cwd=work, capture_output=True, timeout=tl + 10)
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
# 2) screening
for m in MS:
    if m > n_ub or left() < screen: break
    r = sparrow(inst(m), screen, f'b{m}_s')
    if r: blocks[m] = r; log.append(('screen', m, round(r[1], 2)))
# 3) compress the densest block with all the remaining time
n0 = tiling(blocks)[0] if blocks else 0
log.append(('tiling0', n0))
it = 0
while blocks and left() >= 6:
    m = min(blocks, key=lambda q: (blocks[q][1] - SEP) / q)
    tl = min(chunk, left() - 2)
    r = sparrow(blocks[m][0], tl, f'b{m}_w{it}'); it += 1
    if r and r[1] < blocks[m][1]: blocks[m] = r
    log.append(('warm', m, int(tl), r and round(r[1], 2), tiling(blocks)[0]))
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
# 5) Rust fallback
if rust:
    try: rust.wait(timeout=max(1, T0 + budget - 2 - time.time()))
    except subprocess.TimeoutExpired: rust.kill(); log.append(('rust', 'timeout'))
    if os.path.exists(fb):
        ok, n = check(fb); log.append(('rust', ok, n))
        if ok and n > best_n: best_n, how = n, 'rust fallback'; open(out, 'w').write(open(fb).read())
print(json.dumps({'file': os.path.basename(inp), 'n': best_n, 'n_ub': n_ub, 'how': how, 'secs': round(time.time() - T0, 1), 'log': log}))
