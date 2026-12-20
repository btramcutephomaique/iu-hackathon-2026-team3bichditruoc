# Experiment E15 (dig+fill, Shadoks style), measurement script; result negative (see docs/experiments.md).
# Shadoks-style sequential dig+fill measurement: insert the new set's pieces one by one (largest first),
# each time separating at fixed width (whole roll) for <= T s; report how many pieces fit.
import json, math, os, random, subprocess, sys, time
SP=os.environ.get('SPARROW_BIN', 'sparrow')
inp, base, T, budget = sys.argv[1], sys.argv[2], int(sys.argv[3]), float(sys.argv[4])
SEP=1.002; OFF=SEP-0.001
prob=json.load(open(inp)); L,W=prob['L'],prob['W']; P=prob['pieces']; H=W+2*SEP-0.002; WL=L+2*SEP-0.002
idx={p['id']:k for k,p in enumerate(P)}
items=[]
for pl in json.load(open(base))['placements']:
    k=idx[pl['piece_id']]; v=P[k]['vertices']; u=pl['vertices']
    th=math.atan2(u[1][1]-u[0][1],u[1][0]-u[0][0])-math.atan2(v[1][1]-v[0][1],v[1][0]-v[0][0]); c,s=math.cos(th),math.sin(th)
    items.append({'item_id':k,'transformation':{'rotation':math.degrees(th),'translation':[u[0][0]-(c*v[0][0]-s*v[0][1])+OFF,u[0][1]-(s*v[0][0]+c*v[0][1])+OFF]}})
def ar(v): return abs(sum(v[i][0]*v[i-1][1]-v[i-1][0]*v[i][1] for i in range(len(v))))/2
order=[k for k,p in sorted(enumerate(P),key=lambda kp:-ar(kp[1]['vertices'])) for _ in range(p['quantity'])]
work=os.path.join(os.environ.get('TMPDIR', '/tmp'), 'seqdig'); os.makedirs(work,exist_ok=True); rng=random.Random(1); t0=time.time(); fitted=0
for step,k in enumerate(order):
    if time.time()-t0>budget: break
    p=P[k]; th=rng.uniform(0,2*math.pi); c,s=math.cos(th),math.sin(th)
    xs=[c*x-s*y for x,y in p['vertices']]; ys=[s*x+c*y for x,y in p['vertices']]
    new={'item_id':k,'transformation':{'rotation':math.degrees(th),'translation':[rng.uniform(-min(xs)+SEP,WL-max(xs)-SEP),rng.uniform(-min(ys)+SEP,H-max(ys)-SEP)]}}
    cnt=[0]*len(P)
    for it in items+[new]: cnt[it['item_id']]+=1
    inst={'name':f's{step}','strip_height':H,'min_item_separation':SEP,
      'items':[{'id':j,'demand':cnt[j],'orientation':{'rotation':{'mode':'continuous'}},'shape':{'type':'simple_polygon','data':q['vertices']}} for j,q in enumerate(P) if True],
      'solution':{'strip_width':WL,'layout':{'container_id':0,'placed_items':items+[new],'density':0.5},'density':0.5,'run_time_sec':0}}
    # sparrow needs demand>=1 for every item id it sees; all types are present in the base anyway
    json.dump(inst,open(f'{work}/s{step}.json','w'))
    r=subprocess.run([SP,'-i',f's{step}.json','-e',str(T),'-c','0','-s',str(step+1)],cwd=work,capture_output=True,text=True,env=dict(os.environ,SPARROW_STOP_FIRST='1'))
    ok='SPARROW_STOP_FIRST' in r.stdout+r.stderr
    print(step,'piece',k,'area %.0f'%ar(p['vertices']),'OK' if ok else 'FAIL','%.0fs'%(time.time()-t0),flush=True)
    if ok:
        items=json.load(open(f'{work}/output/final_s{step}.json'))['solution']['layout']['placed_items']; fitted+=1
    else: break
print('fitted',fitted,'of',len(order))
