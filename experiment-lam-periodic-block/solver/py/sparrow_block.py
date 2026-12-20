"""Max-n wrapper v2: sparrow on a small block of m sets, tile blocks along the fabric, then
sparrow on the tail for r extra sets. Keeps a valid fallback (Rust baseline) if nothing beats it.

usage: python3 -I sparrow_block.py <input.json> <output.json> --sparrow BIN --checker BIN
          [--fallback sol.json] [--budget 90] [--sep 1.002] [--ms 1,2,3] [--seed 1]
Geometry (strip coordinates, before the final -SEP shift): jagua-rs keeps pieces SEP away
from every strip edge, so a block of width P holds pieces in [SEP, P-SEP]. Copies with
stride P-SEP are exactly SEP apart. K copies end at K(P-SEP); a tail strip of width Pr
fits iff K(P-SEP) + Pr - 2*SEP <= L."""
import json, math, os, subprocess, sys, tempfile, time

def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default

inp, out = sys.argv[1], sys.argv[2]
SP, CK = arg('--sparrow'), arg('--checker')
fallback = arg('--fallback'); budget = float(arg('--budget', 90)); SEP = float(arg('--sep', 1.002)); seed = arg('--seed', '1')
MS = [int(x) for x in arg('--ms', '1,2,3').split(',')]
T0 = time.time()
prob = json.load(open(inp)); L, W = prob['L'], prob['W']; P = prob['pieces']
NG = 48
H = W + 2 * SEP - 0.002
work = tempfile.mkdtemp(prefix='spb_')

def shape(p):
    if 'radius' in p:
        R = p['radius'] / math.cos(math.pi / NG)
        return [[R * math.cos(2 * math.pi * k / NG), R * math.sin(2 * math.pi * k / NG)] for k in range(NG)]
    return p['vertices']

def area(v): return abs(sum(v[i][0]*v[(i+1)%len(v)][1]-v[(i+1)%len(v)][0]*v[i][1] for i in range(len(v))))/2
A = sum(p['quantity'] * (math.pi * p['radius']**2 if 'radius' in p else area(p['vertices'])) for p in P)
n_ub = math.floor(L * W / A)

def sparrow(m, tl, tag):
    inst = {'name': tag, 'strip_height': H, 'min_item_separation': SEP,
            'items': [{'id': k, 'demand': p['quantity'] * m, 'orientation': {'rotation': {'mode': 'continuous'}},
                       'shape': {'type': 'simple_polygon', 'data': shape(p)}} for k, p in enumerate(P)]}
    ip = os.path.join(work, tag + '.json'); json.dump(inst, open(ip, 'w'))
    subprocess.run([SP, '-i', ip, '-t', str(max(2, int(tl))), '-s', seed], cwd=work, capture_output=True)
    fp = os.path.join(work, 'output', f'final_{tag}.json')
    if not os.path.exists(fp): return None
    return json.load(open(fp))['solution']

def check(path):
    r = subprocess.run([CK, 'check', inp, path], capture_output=True, text=True)
    kv = dict(x.split('=', 1) for x in r.stdout.split('\n')[0].split() if '=' in x)
    return kv.get('valid') == 'true', int(kv.get('n', 0))

def place(sol, xshift, seen, plist):
    for it in sol['layout']['placed_items']:
        k = it['item_id']; th = math.radians(it['transformation']['rotation']); tx, ty = it['transformation']['translation']
        c, s = math.cos(th), math.sin(th)
        dx, dy = xshift - SEP + 0.001, -SEP + 0.001
        sid = seen[k] // P[k]['quantity']; seen[k] += 1
        if 'radius' in P[k]:
            plist.append((sid, P[k]['id'], 'c', [tx + dx, ty + dy]))
        else:
            plist.append((sid, P[k]['id'], 'v', [[c*x - s*y + tx + dx, s*x + c*y + ty + dy] for x, y in P[k]['vertices']]))

def dump(plist, path):
    with open(path, 'w') as f:
        f.write('{"placements":[\n' + ',\n'.join(
            '{"set_id":%d,"piece_id":%s,%s}' % (sid, json.dumps(pid),
            ('"center":[%.10f,%.10f]' % tuple(g)) if kind == 'c' else
            '"vertices":[' + ','.join('[%.10f,%.10f]' % (x, y) for x, y in g) + ']') for sid, pid, kind, g in plist) + '\n]}\n')

best_n, how = 0, 'none'
if fallback and os.path.exists(fallback):
    ok, n = check(fallback)
    if ok: best_n, how = n, 'fallback'; open(out, 'w').write(open(fallback).read())
log = []
# 1) blocks
blocks = {}
t_block = 0.6 * budget / len(MS)
for m in MS:
    if m > n_ub: break
    sol = sparrow(m, t_block, f'b{m}')
    if sol:
        Pm = sol['strip_width']; K = math.floor((L + SEP) / (Pm - SEP))
        blocks[m] = (sol, Pm, K); log.append(('block', m, round(Pm, 2), K, K * m))
if blocks:
    m = max(blocks, key=lambda q: (blocks[q][2] * q, -blocks[q][1] / q))
    sol, Pm, K = blocks[m]
    if K * m > 0:
        # 2) tail: r extra sets in width <= L - K(P-SEP) + 2 SEP
        room = L - K * (Pm - SEP) + 2 * SEP
        r = max(0, math.floor((room - 2 * SEP) * W * 0.75 / A))  # optimistic start
        tail = None
        while r >= 1:
            left = budget - (time.time() - T0)
            if left < 4: break
            ts = sparrow(r, min(left, max(5, 0.4 * budget)), f'tail{r}')
            if ts and ts['strip_width'] <= room:
                tail = (r, ts); log.append(('tail', r, round(ts['strip_width'], 1), round(room, 1), 'ok')); break
            log.append(('tail', r, ts and round(ts['strip_width'], 1), round(room, 1), 'no'))
            r -= 1
        seen = [0] * len(P); plist = []
        for k in range(K):
            place(sol, k * (Pm - SEP), seen, plist)
        if tail:
            place(tail[1], K * (Pm - SEP), seen, plist)
        cp = os.path.join(work, 'cand.json'); dump(plist, cp)
        ok, n = check(cp)
        log.append(('check', ok, n))
        if ok and n > best_n:
            best_n, how = n, f'sparrow block m={m} x{K}' + (f' + tail {tail[0]}' if tail else '')
            open(out, 'w').write(open(cp).read())
print(json.dumps({'file': os.path.basename(inp), 'n': best_n, 'n_ub': n_ub, 'how': how, 'secs': round(time.time() - T0, 1), 'log': log}))
