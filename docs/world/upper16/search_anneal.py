import sys,math,random,pickle,time,os
exec(open('/tmp/claude-0/s/225845967264/scratchpad/u16/sw.py').read().split('def ok(')[0].replace("seed=int(sys.argv[1]); N=int(sys.argv[2]) if len(sys.argv)>2 else 22","seed=int(sys.argv[1]); N=22"))
TIME=float(sys.argv[2]); T0=time.time()
def build(v):
    x,z,top,a,b,yaw,th=v
    return mk(int(x),int(z),int(top),int(a),int(b),int(yaw),int(th))
def init():
    # an uneven coil that changes its sense: arcs of 4 to 9 stones
    V=[]; top=2400
    px,pz,pr=350,55200,320
    head=math.radians(rng.uniform(140,230)); sense=rng.choice((1,-1)); left=rng.randint(4,8)
    for k in range(N):
        if left==0: sense=-sense; left=rng.randint(4,9)
        left-=1
        a=rng.randint(215,265); g=rng.uniform(215,275)
        d=pr+a+g
        x=px+math.cos(head)*d; z=pz+math.sin(head)*d
        if x<-4300 or x>300 or z<54200 or z>57600:
            to=math.atan2(55900-pz,-1700-px); head+=((to-head+math.pi)%(2*math.pi)-math.pi)*0.6
            x=px+math.cos(head)*d; z=pz+math.sin(head)*d
        head+=sense*math.radians(rng.uniform(72,108))
        top+=rng.randint(195,232)
        V.append([x,z,top,a,0,0,rng.randint(70,110)]); px,pz,pr=x,z,a
    return V
ARM=[]
for l in open(D+'/stands.new'):
    q=l.split()
    if 2<=int(q[0])<=11 and int(q[1])<0: ARM.append((int(q[2]),int(q[3]),int(q[4])))
ARM.append((350,55200,2400))
def hard(S,i):
    """penalty of stone i against everything"""
    s=S[i]; c=0.0
    prev=S[i-1] if i else LOOK
    def hop(a,b):
        g=gap(a['P'],b['P']); r=b['top']-a['top']; p=0.0
        p+=max(0,200-g)/30+max(0,g-300)/30
        p+=max(0,180-r)/8+max(0,r-270)/8
        return p
    c+=hop(prev,s)
    if i<4:    # the first hops off the lookout are easy ones
        c+=max(0,gap(prev['P'],s['P'])-235)/25
        c+=max(0,255-s['row'][3])/15
    if i+1<len(S): c+=hop(s,S[i+1])
    for b in [t for j,t in enumerate(S) if j!=i]+[LOOK]+foot+above:
        if not near(s,b,120): continue
        gg=gap(s['P'],b['P'])
        if gg<60:
            hi,lo=(s,b) if s['top']>b['top'] else (b,s)
            need=580
            have=hi['top']-hi['th']-lo['top']
            if have<need: c+=(need-have)/60+0.5
    for j in (i-2,i+2):
        if -1<=j<len(S):
            a=S[j] if j>=0 else LOOK
            if abs(a['top']-s['top'])<430:
                g=gap(a['P'],s['P'])
                if g<520: c+=(520-g)/80
    # in the way of a jump (this stone's, and others' past it)
    chain=[LOOK]+S
    for n in range(len(chain)-1):
        a,b=chain[n],chain[n+1]
        for t in (S if n in (i,i-1,i+1) else [s]):
            if t is a or t is b: continue
            ya=max(a['top'],b['top'])+200
            if t['top']<=a['top']+60 or t['top']-t['th']>=ya+180: continue
            if not (near(t,a,600) or near(t,b,600)): continue
            for f in (0.3,0.45,0.6,0.75):
                if inside((a['x']+(b['x']-a['x'])*f,a['z']+(b['z']-a['z'])*f),t['E']): c+=1.0; break
    # the foot's own way up stays open: a full jump's room over every one of its hops
    if s['top']<3400:
        for (ax,az,at),(bx,bz,bt) in zip(ARM,ARM[1:]):
            if s['top']-s['th']>=max(at,bt)+450 or s['top']<=at: continue
            for f in (0,0.25,0.5,0.75,1):
                if inside((ax+(bx-ax)*f,az+(bz-az)*f),s['E']): c+=1.5; break
    if not (-5200<=s['x']<=900 and 53500<=s['z']<=58300): c+=2
    return c
def fk(S,k):
    nxt=S[k+1] if k+1<len(S) else above[0]
    g,b=falls_of(S[k],nxt,S[:k]+foot+[LOOK])
    return g-2*b
def total(S):
    return sum(fk(S,k) for k in range(N)),sum(hard(S,i) for i in range(N))
if os.environ.get('FROM'):
    V=pickle.load(open(D+'/s2/'+os.environ['FROM'],'rb'))
else:
    cands=[]
    for _ in range(400):
        v=init(); S=[build(q) for q in v]
        cands.append((sum(fk(S,k) for k in range(N))-0.3*sum(hard(S,i) for i in range(N)) if _%1==0 else 0,_,v))
        if time.time()-T0>60: break
    cands.sort(reverse=True); V=cands[0][2]
    S=[build(q) for q in V]
    print('init tried',len(cands),'best caught %.3f hard %.1f'%(sum(fk(S,k) for k in range(N))/N,sum(hard(S,i) for i in range(N))),flush=True)
S=[build(v) for v in V]
F=[fk(S,k) for k in range(N)]
H=[hard(S,i) for i in range(N)]
t0=time.time(); it=0; best=None
while time.time()-t0<TIME:
    it+=1
    fr=(time.time()-t0)/TIME
    W=0.15+1.5*fr*fr       # how hard the musts press
    T=0.12*(1-fr)+0.01
    i=rng.randrange(N)
    old=[v[:] for v in V]
    r=rng.random()
    st=rng.choice((20,60,150,400))
    if r<0.45: V[i][0]+=rng.randint(-st,st); V[i][1]+=rng.randint(-st,st); changed=[i]
    elif r<0.6:
        dx,dz=rng.randint(-st,st),rng.randint(-st,st); changed=list(range(i,min(N,i+rng.randint(2,6))))
        for j in changed: V[j][0]+=dx; V[j][1]+=dz
    elif r<0.75: V[i][2]+=rng.randint(-40,40); changed=[i]
    elif r<0.85:
        V[i][3]=max(200,min(300,V[i][3]+rng.randint(-30,30))); changed=[i]
    elif r<0.9:
        if V[i][4]: V[i][4]=0; V[i][5]=0; V[i][3]=rng.randint(205,290)
        else: V[i][3]=rng.randint(250,330); V[i][4]=rng.randint(195,250); V[i][5]=rng.randrange(1000)
        changed=[i]
    else:
        # swing the rest of the line round this stone (a new heading)
        ang=rng.uniform(-1.2,1.2); c,s_=math.cos(ang),math.sin(ang)
        ox,oz=V[i][0],V[i][1]; changed=list(range(i+1,min(N,i+rng.randint(3,9))))
        if not changed: continue
        for j in changed:
            dx,dz=V[j][0]-ox,V[j][1]-oz; V[j][0]=ox+c*dx-s_*dz; V[j][1]=oz+s_*dx+c*dz
    oldS=S[:]; oldF=F[:]; oldH=H[:]
    for j in changed: S[j]=build(V[j])
    hi=max(S[j]['top'] for j in changed); lo=min(S[j]['top'] for j in changed)
    aff=[k for k in range(N) if any(k-j in (0,-1) for j in changed) or any(S[k]['top']>S[j]['top'] and S[k]['top']-S[j]['top']<2100 and math.hypot(S[k]['x']-S[j]['x'],S[k]['z']-S[j]['z'])<2400 for j in changed)]
    for k in aff: F[k]=fk(S,k)
    affh=set()
    for j in changed: affh.update(range(max(0,j-2),min(N,j+3))); affh.update(k for k in range(N) if near(S[k],S[j],200))
    for k in affh: H[k]=hard(S,k)
    d=(sum(F)-sum(oldF))-W*(sum(H)-sum(oldH))
    if d<0 and rng.random()>math.exp(d/T): V=old; S=oldS; F=oldF; H=oldH
    if it%500==0:
        H=[hard(S,i) for i in range(N)]
    if it%2000==0: print('it',it,'caught %.3f hard %.1f'%(sum(F)/N,sum(H)),time.strftime('%T'),flush=True)
H=[hard(S,i) for i in range(N)]
print('end it',it,'caught %.3f hard %.2f'%(sum(F)/N,sum(H)))
print('bad',[(i,round(h,2)) for i,h in enumerate(H) if h>0.01])
pickle.dump(V,open(D+'/s2/sa%d.pkl'%seed,'wb'))
rows=[s['row'] for s in S]
for i,r in enumerate(rows):
    if i%8==7: r[9]=True
write(rows+old_rows[N:],D+'/s2/sa%d.rs'%seed)
P=[s['P'] for s in S]
print('gaps',[int(gap(P[k],P[k+1])) for k in range(N-1)])
print('rises',[S[k+1]['top']-S[k]['top'] for k in range(N-1)])
print('tops',S[0]['top'],S[-1]['top'],[int(s['x']) for s in S],[int(s['z']) for s in S])
