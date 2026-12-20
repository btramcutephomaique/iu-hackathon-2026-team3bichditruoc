import json, sys, os
res = sys.argv[1]
E13 = {json.loads(l)['file']: json.loads(l)['n'] for l in open(sys.argv[2] if len(sys.argv) > 2 else 'out/E13/results.jsonl')}
T = json.load(open(os.environ.get('SO_SANH', 'so_sanh_dev.json'))); P3 = {k.split('/')[-1]: v['moi']['n'] for k, v in T.items()}
s = dict(n=0, e13=0, p3=0, mx=0); w = [0, 0, 0]; secs = []; hows = {}
for l in open(res):
    r = json.loads(l); f = r['file']; s['n'] += r['n']; s['e13'] += E13[f]; s['p3'] += P3[f]; s['mx'] += max(r['n'], P3[f])
    w[(r['n'] > P3[f]) - (r['n'] < P3[f]) + 1] += 1; secs.append(r['secs']); hows[r['how'].split(' ')[0] + ' ' + r['how'].split(' ')[1]] = hows.get(r['how'].split(' ')[0] + ' ' + r['how'].split(' ')[1], 0) + 1
    print(f, r['n'], 'E13', E13[f], 'P003', P3[f], r['how'], r['secs'])
secs.sort()
print(len(secs), 'files', s, 'vs P003 win/tie/loss', w[2], w[1], w[0], 'median %.1f max %.1f' % (secs[len(secs)//2], secs[-1]), hows)
