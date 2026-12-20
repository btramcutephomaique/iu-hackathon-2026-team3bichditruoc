"""Pick a small stratified dev set from the training folder + write synthetic edge cases.
usage: python3 -I tools/make_devset.py <train_dir> <bench_dir>"""
import json, glob, os, sys, random, math
train, out = sys.argv[1], sys.argv[2]
def area(v): return abs(sum(v[i][0]*v[(i+1)%len(v)][1]-v[(i+1)%len(v)][0]*v[i][1] for i in range(len(v))))/2
def concave(v):
    s=[(v[(i+1)%len(v)][0]-v[i][0])*(v[(i+2)%len(v)][1]-v[(i+1)%len(v)][1])-(v[(i+1)%len(v)][1]-v[i][1])*(v[(i+2)%len(v)][0]-v[(i+1)%len(v)][0]) for i in range(len(v))]
    return min(s)<0<max(s)
rows=[]
for f in sorted(glob.glob(train+'/*.json')):
    d=json.load(open(f)); P=d['pieces']
    A=sum(p['quantity']*area(p['vertices']) for p in P)
    rows.append(dict(f=f,types=len(P),pcs=sum(p['quantity'] for p in P),maxv=max(len(p['vertices']) for p in P),
        A=A,nub=math.floor(6000*1500/A),conc=sum(concave(p['vertices']) for p in P)/len(P)))
pick={}
def take(key,rev,tag):
    r=sorted(rows,key=lambda r:r[key],reverse=rev)[0]; pick.setdefault(r['f'],tag)
for k in ['types','pcs','maxv','A','conc']:
    take(k,False,'min_'+k); take(k,True,'max_'+k)
# quantiles of n_ub (difficulty / number of sets)
s=sorted(rows,key=lambda r:r['nub'])
for q in [0.1,0.3,0.5,0.7,0.9]: pick.setdefault(s[int(q*(len(s)-1))]['f'],f'nub_q{int(q*100)}')
random.seed(42)
for r in random.sample(rows,4): pick.setdefault(r['f'],'random')
# synthetic edge cases (outside train distribution: circles, 256 vertices, U-shape pocket)
os.makedirs(out+'/synthetic',exist_ok=True)
circ={"L":6000,"W":1500,"pieces":[{"id":"disc_big","quantity":1,"radius":120.0},{"id":"disc_small","quantity":3,"radius":25.5},
  {"id":"rect","quantity":2,"vertices":[[0,0],[300,0],[300,80],[0,80]]}]}
json.dump(circ,open(out+'/synthetic/circles.json','w'))
star=[[ (200 if i%2==0 else 120)*math.cos(2*math.pi*i/256)+200,(200 if i%2==0 else 120)*math.sin(2*math.pi*i/256)+200] for i in range(256)]
U=[[0,0],[400,0],[400,300],[300,300],[300,60],[100,60],[100,300],[0,300]]
json.dump({"L":6000,"W":1500,"pieces":[{"id":"gear256","quantity":1,"vertices":star},{"id":"U","quantity":2,"vertices":U},
  {"id":"plug","quantity":2,"vertices":[[0,0],[190,0],[190,230],[0,230]]}]},open(out+'/synthetic/concave_256.json','w'))
with open(out+'/dev_first.txt','w') as fo:
    fo.write('# stratified first-run dev set (tag in comment above each)\n')
    for f,tag in pick.items():
        r=next(r for r in rows if r['f']==f)
        fo.write(f"# {tag}: types={r['types']} pcs={r['pcs']} maxv={r['maxv']} n_ub={r['nub']} concave_frac={r['conc']:.2f}\n{f}\n")
    fo.write(f"# synthetic: circles\n{out}/synthetic/circles.json\n# synthetic: 256 vertices + U pocket\n{out}/synthetic/concave_256.json\n")
print(len(pick)+2,'files')
