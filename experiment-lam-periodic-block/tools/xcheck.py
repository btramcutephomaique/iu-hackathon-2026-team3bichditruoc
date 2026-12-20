"""Cross-check Rust checker vs team checker.py on solver outputs + random perturbations.
usage: python3 -I xcheck.py <checker_dir> <nesting_bin> <devlist> <sol_dir> <tmp_dir> <variants>"""
import sys, json, random, subprocess, os, math, copy
cdir, nbin, devlist, sold, tmp, V = sys.argv[1:7]; V=int(V)
sys.path.insert(0, cdir); import checker
files=[l.strip() for l in open(devlist) if l.strip() and not l.startswith('#')]
random.seed(7); os.makedirs(tmp, exist_ok=True)
agree=dis=0; rows=[]; tally={}
def rust(inp, outp):
    r=subprocess.run([nbin,'check',inp,outp],capture_output=True,text=True).stdout.split('\n')[0]
    kv=dict(x.split('=') for x in r.split() if '=' in x)
    return kv['valid']=='true', int(kv['n']), float(kv['min_gap'])
for f in files:
    stem=os.path.splitext(os.path.basename(f))[0]
    prob=json.load(open(f)); base=json.load(open(f"{sold}/{stem}.json"))
    variants=[('orig',base)]
    for k in range(V):
        s=copy.deepcopy(base); P=s['placements']; i=random.randrange(len(P)); kind=random.choice(['shift','shift','shift','rot','flip'])
        e=P[i]
        if kind=='shift':
            dx,dy=random.uniform(-3,3),random.uniform(-3,3)
            if 'vertices' in e: e['vertices']=[[x+dx,y+dy] for x,y in e['vertices']]
            else: e['center']=[e['center'][0]+dx,e['center'][1]+dy]
        elif kind=='rot' and 'vertices' in e:
            t=random.uniform(-0.01,0.01); cx=sum(x for x,_ in e['vertices'])/len(e['vertices']); cy=sum(y for _,y in e['vertices'])/len(e['vertices'])
            e['vertices']=[[cx+math.cos(t)*(x-cx)-math.sin(t)*(y-cy), cy+math.sin(t)*(x-cx)+math.cos(t)*(y-cy)] for x,y in e['vertices']]
        elif 'vertices' in e:
            e['vertices']=[[-x+2*e['vertices'][0][0],y] for x,y in e['vertices']]
        variants.append((kind,s))
    for kind,s in variants:
        op=f"{tmp}/{stem}_{kind}.json"; json.dump(s,open(op,'w'))
        r=checker.check_solution(prob,s,strict=True)
        rv,rn,rg=rust(f,op)
        pg=r['extra'].get('min_gap')
        same = (rv==r['valid']) and (rn==r['n'])
        agree+=same; dis+= not same; tally[(kind,r["valid"])]=tally.get((kind,r["valid"]),0)+1
        if not same or kind=='orig': rows.append((stem,kind,r['valid'],r['n'],pg,rv,rn,rg))
print(f"agree={agree} disagree={dis}", sorted(tally.items()))
for x in rows: print(*x)
