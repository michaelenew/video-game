import sys,math,random,pickle,time
exec(open('/tmp/claude-0/s/225845967264/scratchpad/u16/geo.py').read())
seed=int(sys.argv[1]); N=int(sys.argv[2]) if len(sys.argv)>2 else 22
rng=random.Random(seed)
old=read(D+'/course.new.rs')
old_rows=old
foot=[]
for l in open(D+'/stands.new'):
    q=l.split()
    if int(q[1])<0 and q[5]=='Foot' and int(q[4])>1000:
        x,z,top=map(int,q[2:5]); import re
        m=re.search(r'(?:r|half): (\d+)',l); r=int(m.group(1))
        foot.append(dict(x=x,z=z,top=top,r=r,th=300,P=[(x+math.cos(i*math.pi/6)*r,z+math.sin(i*math.pi/6)*r) for i in range(12)]))
def mk(x,z,top,a,b,yaw,th,deep=0,rest=False):
    s=[x,z,top,a,b,yaw,th,deep,[0,0,0],rest]
    P=poly(s)
    return dict(x=x,z=z,top=top,r=a if b==0 else math.hypot(a,b),th=max(th,deep),P=P,row=s,
        E=poly(s[:3]+[a+35,b+35 if b else 0]+s[5:]))
above=[mk(*o[:8]) for o in old[N:N+10]]
LOOK=dict(x=350,z=55200,top=2400,r=450,th=300,P=[(350+320*i,55200+320*j) for i,j in ((1,1),(1,-1),(-1,-1),(-1,1))])
LOOK['E']=LOOK['P']
for f in foot: f['E']=f['P']
def near(a,b,m): return math.hypot(a['x']-b['x'],a['z']-b['z'])<a['r']+b['r']+m
def yt(vy,t):
    # height (cm) after t seconds, terminal 1800 cm/s
    tt=(vy+1800)/4200
    if t<=tt: return vy*t-2100*t*t
    return vy*tt-2100*tt*tt-1800*(t-tt)
def tdown(vy,y):
    # first time on the way down at height y (y<=0 or below apex)
    tt=(vy+1800)/4200; yy=vy*tt-2100*tt*tt
    if y<yy: return tt+(yy-y)/1800
    disc=vy*vy-8400*y
    if disc<0: return None
    return (vy+math.sqrt(disc))/4200
def edge(s,ang):
    cx,cz=math.cos(ang),math.sin(ang); r=0
    while r<900 and inside((s['x']+cx*r,s['z']+cz*r),s['P']): r+=25
    return (s['x']+cx*r,s['z']+cz*r),cx,cz
def falls_of(k,nxt,below):
    """score of the falls from stone k (with the next stone nxt); below: lower stones"""
    base=math.atan2(nxt['z']-k['z'],nxt['x']-k['x'])
    lower=sorted([b for b in below if b is not k and b['top']<k['top']-50 and math.hypot(b['x']-k['x'],b['z']-k['z'])<2400],key=lambda b:-b['top'])
    tot=0; got=0; bad=0; succ=0
    ways=[(base+d,v,vy,1.0) for d in (-0.2,0,0.2) for v,vy in ((420,0),(620,0),(600,700),(420,500),(600,1000))]
    ways+=[(i*math.pi/4,v,0,0.25) for i in range(8) for v in (0,250)]
    for ang,v,vy,w in ways:
        (px,pz),cx,cz=edge(k,ang)
        if v==0: px+=cx*60; pz+=cz*60
        # the next stone: landed on (no fall) or struck in its side
        stop=None
        if v:
            t=tdown(vy,nxt['top']-k['top'])
            if t is not None and inside((px+cx*v*t,pz+cz*v*t),nxt['E']):
                succ+=1; continue
            for i in range(1,30):
                t=i*0.05; x,z=px+cx*v*t,pz+cz*v*t; y=k['top']+yt(vy,t)
                if y+180>nxt['top']-nxt['th'] and y<nxt['top']-40 and inside((x,z),nxt['E']):
                    stop=max(0,t-0.05); break
        tot+=w
        hit=None
        for b in lower+([k] if False else []):
            t=tdown(vy,b['top']-k['top'])
            if t is None: continue
            tm=t if stop is None else min(t,stop)
            x,z=px+cx*v*tm,pz+cz*v*tm
            if abs(x-b['x'])>b['r']+60 or abs(z-b['z'])>b['r']+60: continue
            if inside((x,z),b['E']): hit=b; break
        if hit:
            drop=k['top']-hit['top']
            if drop<=900: got+=w
            elif drop<=1100: got+=w*0.6
            else: bad+=w*(1 if drop<2000 else 3)
    return (got/tot if tot else 1.0), (bad/tot if tot else 0)
def ok(path,s,prev):
    # head room over every stone, and no jump's way blocked
    g=gap(prev['P'],s['P'])
    if not 200<=g<=300 and len(path)>0: return False
    for j,b in enumerate(path+[LOOK]+foot+above):
        if b is prev: 
            continue
        if near(s,b,120):
            gg=gap(s['P'],b['P'])
            if gg<60:
                hi,lo=(s,b) if s['top']>b['top'] else (b,s)
                if hi['top']-hi['th']-lo['top']<(300 if lo['th']==300 else 580): return False
    if len(path)>=2:
        a=path[-2]
        if s['top']-a['top']<430 and gap(a['P'],s['P'])<520: return False
    elif len(path)==1:
        if s['top']-LOOK['top']<430 and gap(LOOK['P'],s['P'])<520: return False
    chain=[LOOK]+path
    for i in range(len(chain)-1):
        a,b=chain[i],chain[i+1]
        ya=max(a['top'],b['top'])+200
        if s['top']<=a['top']+60: continue
        if s['top']-s['th']>=ya+180: continue
        if not (near(s,a,600) or near(s,b,600)): continue
        for f in (0.3,0.45,0.6,0.75):
            if inside((a['x']+(b['x']-a['x'])*f,a['z']+(b['z']-a['z'])*f),s['E']): return False
    return True
class Node:
    __slots__=('path','head','left','leg','signs','score','bad')
    def __init__(s,**k):
        for n,v in k.items(): setattr(s,n,v)
def child(n,i):
    path=n.path; prev=path[-1] if path else LOOK
    head,left,leg,signs=n.head,n.left,n.leg,n.signs
    if left==0:
        sg=rng.choice((1,-1))
        if len(signs)>=2 and signs[-1]==signs[-2]==sg: sg=-sg
        head=head+sg*math.radians(180-rng.uniform(5,35))
        leg2=rng.choice([x for x in (3,4,5) if x!=leg]); left=leg=leg2; signs=signs+[sg]
    ang=head+math.radians(rng.uniform(-22,22))
    top=prev['top']+rng.randint(185,268) if path else 2400+rng.randint(150,260)
    th=rng.randint(70,130)
    if rng.random()<0.3:
        a=rng.randint(240,330); b=rng.randint(190,250); yaw=rng.randrange(1000)
    else:
        a=rng.randint(205,295); b=0; yaw=0
    g=rng.uniform(210,290)
    d=prev['r']*0.8+a+g
    for it in range(3):
        x=prev['x']+math.cos(ang)*d; z=prev['z']+math.sin(ang)*d
        s=mk(int(x),int(z),top,a,b,yaw,th)
        err=gap(prev['P'],s['P'])-g
        if abs(err)<15: break
        d-=err
    if not (-5200<=s['x']<=900 and 53500<=s['z']<=58300): return None
    if not ok(path,s,prev): return None
    return s,head,left-1,leg,signs
def run():
    beam=[Node(path=[],head=math.radians(rng.uniform(100,230)),left=4,leg=4,signs=[],score=0.0,bad=0.0)]
    W=int(os.environ.get('W',40)); C=int(os.environ.get('C',70))
    for step in range(N):
        out=[]
        for n in beam:
            kids=[]
            for i in range(C):
                c=child(n,i)
                if not c: continue
                s,head,left,leg,signs=c
                sc,bd=n.score,n.bad
                if n.path:
                    k=n.path[-1]
                    g,b=falls_of(k,s,n.path[:-1]+foot+[LOOK])
                    sc+=g-3*b; bd+=b
                # wander sideways as it goes up
                wx=-900-2200*(step/N)
                key=sc-0.00012*abs(s['x']-wx)-0.00006*abs(s['z']-56000)+rng.uniform(0,0.02)
                kids.append((key,Node(path=n.path+[s],head=head,left=left,leg=leg,signs=signs,score=sc,bad=bd)))
            kids.sort(key=lambda t:-t[0]); out+=kids[:4]
        out.sort(key=lambda t:-t[0]); beam=[n for _,n in out[:W]]
        if not beam: print('dead end at',step); sys.exit(1)
        if step%4==3 or step==N-1: print(step,'caught %.2f bad %.3f'%(beam[0].score/max(1,step),beam[0].bad),time.strftime('%T'),flush=True)
    return beam[0]
import os
n=run()
pickle.dump(n.path,open(D+'/s2/sw%d.pkl'%seed,'wb'))
rows=[s['row'] for s in n.path]
for i,r in enumerate(rows):
    if i%8==7: r[9]=True
write(rows+old[N:],D+'/s2/sw%d.rs'%seed)
P=[s['P'] for s in n.path]
print('gaps',[int(gap(P[k],P[k+1])) for k in range(N-1)])
print('tops',[s['top'] for s in n.path])
