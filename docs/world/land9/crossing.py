import numpy as np, sys, json, math
S='./'
X0,Z0,W,H=-220,100,440,520
G=np.fromfile(S+'base.f32',dtype='<f4').reshape(H,W)
def base(x,z):
    fx=np.clip(x-X0,0,W-1.001); fz=np.clip(z-Z0,0,H-1.001)
    i=np.floor(fx).astype(int); j=np.floor(fz).astype(int); a=fx-i; b=fz-j
    return (G[j,i]*(1-a)*(1-b)+G[j,i+1]*a*(1-b)+G[j+1,i]*(1-a)*b+G[j+1,i+1]*a*b)
def raise_(m,x,z):
    # m=(cx,cz,r,h)
    d=np.hypot(x-m[0],z-m[1]); t=np.clip(1-d/m[2],0,1); s=3*t*t-2*t**3
    return m[3]*s
def total(ms,x,z):
    y=base(x,z)
    for m in ms: y=y+raise_(m,x,z)
    return y
def catmull(pts,step=1.0):
    P=[pts[0]]+list(pts)+[pts[-1]]
    out=[]
    for k in range(1,len(P)-2):
        p0,p1,p2,p3=[np.array(q,float) for q in P[k-1:k+3]]
        n=max(2,int(np.hypot(*(p2[:2]-p1[:2]))/step))
        for u in np.linspace(0,1,n,endpoint=False):
            t=u
            pt=0.5*((2*p1)+(-p0+p2)*t+(2*p0-5*p1+4*p2-p3)*t*t+(-p0+3*p1-3*p2+p3)*t**3)
            out.append(pt)
    out.append(np.array(P[-2],float))
    return np.array(out)
def place(pts,space_k=0.8):
    """pts: (x,z,R). returns mound centres (x,z,R) along spline at spacing space_k*R"""
    c=catmull(pts,1.0)
    out=[c[0]]; acc=0
    for a,b in zip(c[:-1],c[1:]):
        acc+=np.hypot(*(b[:2]-a[:2]))
        if acc>=space_k*out[-1][2]:
            out.append(b); acc=0
    if np.hypot(*(out[-1][:2]-c[-1][:2]))>3: out.append(c[-1])
    return np.array(out)
def solve(centres,existing,target,iters=400):
    """heights h so that base+existing+sum = target(x,z) at the centres (NNLS by Gauss-Seidel)"""
    n=len(centres); h=np.zeros(n)
    M=np.zeros((n,n))
    for i in range(n):
        for j in range(n):
            M[i,j]=raise_((centres[j][0],centres[j][1],centres[j][2],1.0),centres[i][0],centres[i][1])
    cur=np.array([total(existing,c[0],c[1]) for c in centres])
    need=np.array([target(c[0],c[1]) for c in centres])-cur
    for _ in range(iters):
        for i in range(n):
            r=need[i]-(M[i]@h-M[i,i]*h[i])
            h[i]=max(0.0,r/M[i,i])
    return h

# ---- layout2.py: the crossing's land, solved ----


import numpy as np
SEED=int(sys.argv[1]) if len(sys.argv)>1 else 3
rng=np.random.default_rng(SEED)
PIECES=[(63.3,181.2),(58.3,219.4),(54.2,256.7),(48.2,294.2),(42.3,331.8),(36.5,369.3)]
def snoise(s,wl,seed):
    r=np.random.default_rng(seed); k=int(s.max()/wl)+3; v=r.uniform(-1,1,k)
    i=np.floor(s/wl).astype(int); f=s/wl-i; f=f*f*(3-2*f)
    return v[i]*(1-f)+v[i+1]*f
def wander(pts,amp,wl,rmod,seed,fix=0,pin=False):
    """densify spline, offset laterally by smooth noise, vary R; first/last `fix` points kept"""
    c=catmull([(p[0],p[1],p[2]) for p in pts],1.0)
    s=np.concatenate([[0],np.cumsum(np.hypot(*(np.diff(c[:,:2],axis=0)).T))])
    d=np.gradient(c[:,:2],axis=0); d/= (np.hypot(d[:,0],d[:,1])[:,None]+1e-9)
    nrm=np.stack([-d[:,1],d[:,0]],1)
    off=amp*snoise(s,wl,seed)*np.minimum(1,np.minimum(s,s[-1]-s)/25.0)
    if pin:
        for p in PIECES:
            d=np.hypot(c[:,0]-p[0],c[:,1]-p[1])
            off*=1-np.exp(-(d/9.0)**2)
    xy=c[:,:2]+nrm*off[:,None]
    R=c[:,2]*np.maximum(0.62,1+rmod*snoise(s,wl*0.7,seed+11))
    return np.stack([xy[:,0],xy[:,1],R],1)
def thin(path,k=0.8):
    out=[path[0]]; acc=0
    for a,b in zip(path[:-1],path[1:]):
        acc+=np.hypot(b[0]-a[0],b[1]-a[1])
        if acc>=k*out[-1][2]:
            out.append(b); acc=0
    if np.hypot(*(out[-1][:2]-path[-1][:2]))>3: out.append(path[-1])
    return np.array(out)
chains={}
A=[(70,150,13),(64,178,14),(60,202,13),(55,224,14),(59,242,13),(53,262,14),(47,282,13),(50,300,14),(44,320,14),(41,340,14),(36,360,14),(37,374,15),
 (41,392,16),(47,408,17),(44,424,18),(31,436,18),(15,445,19),(3,459,18),(-2,476,18),(5,492,18),(12,505,19),(10,520,20),(5,533,22)]
B=[(122,318,14),(110,332,14),(97,347,14),(84,360,14),(71,372,15),(67,392,16),(75,410,18),(83,430,18),(80,452,19),(70,472,18),(55,488,18),(39,502,19),(25,516,20),(12,530,22)]
chains['A']=wander(A,9,44,0.7,SEED,0,True)
chains['B']=wander(B,10,40,0.65,SEED+1)
chains['L1']=wander([(47,408,13),(58,402,12),(67,396,13)],2,20,0.2,SEED+2)
chains['I1']=wander([(62,213,10),(70,212,9),(80,214,10)],1,20,0.2,SEED+5)
chains['F1']=wander([(40,345,16),(30,352,20),(22,364,17)],1,20,0.2,SEED+6)
chains['F2']=wander([(70,466,12),(62,452,16),(56,440,13)],1,20,0.2,SEED+7)
chains['S']=wander([(-2,476,15),(-18,470,15),(-34,463,17)],2,20,0.3,SEED+3)
isl=[(56,428,9),(40,454,11),(30,482,12),(-40,440,9),(92,380,8),(20,402,8),(70,350,7),(14,300,9),(30,250,8),(26,196,8),(85,300,7),(-26,416,7),(-20,500,9),(46,520,8)]
apron=(3,540,34)
allm=[]
ap_h=solve(np.array([apron]),[],lambda x,z:1.0)
allm.append((apron[0],apron[1],apron[2],ap_h[0]))
existing=list(allm)
for name,path in chains.items():
    c=thin(path,0.75)
    top=lambda x,z,ph=rng.uniform(0,6): 1.15+(0.06 if z<385 else 0.4)*math.sin(0.06*z+0.04*x+ph)
    h=solve(c,existing,top)
    for cc,hh in zip(c,h):
        if hh>0.05: allm.append((cc[0],cc[1],cc[2],hh))
    existing=list(allm)
pk=[]
for k,zt in enumerate([240,305,352,398,424,452,500]):
    A_=chains['A']; i=int(np.argmin(np.abs(A_[:,1]-zt)))
    d=A_[min(i+3,len(A_)-1),:2]-A_[max(i-3,0),:2]; d/=np.hypot(*d)
    nrm=np.array([-d[1],d[0]]); side=1 if k%2==0 else -1
    c=A_[i,:2]+nrm*side*11.0
    pk.append((c[0],c[1],26.0))
isl=pk+isl
for (x,z,r) in isl:
    c=np.array([[x,z,r]])
    h=solve(c,existing,lambda x_,z_:0.95)
    allm.append((x,z,r,h[0])); existing=list(allm)
for rep in range(6):
    added=0
    for name,path in chains.items():
        y=total(allm,path[:,0],path[:,1])
        for i in np.where(y<0.62)[0]:
            if added>=0 and total(allm,np.array([path[i,0]]),np.array([path[i,1]]))[0]<0.62:
                allm.append((path[i,0],path[i,1],max(9.0,path[i,2]*0.8),0.95-total(allm,np.array([path[i,0]]),np.array([path[i,1]]))[0])); added+=1
    if not added: break
for name,path in chains.items():
    y=total(allm,path[:,0],path[:,1])
    print(name,'min %.2f max %.2f mean %.2f'%(y.min(),y.max(),y.mean()))
    bad=np.where(y<0.5)[0]
    if len(bad): print('  low at',[(int(path[i,0]),int(path[i,1]),round(float(y[i]),2)) for i in bad[::4]][:12])
pieces=[(63.3,181.2),(58.3,219.4),(54.2,256.7),(48.2,294.2),(42.3,331.8),(36.5,369.3)]
for p in pieces: print('piece',p,'%.2f'%total(allm,np.array([p[0]]),np.array([p[1]]))[0])
print('apron centre %.2f'%total(allm,np.array([3.]),np.array([540.]))[0])
for rr in (5,7,10,12):
    th=np.linspace(0,2*np.pi,24,endpoint=False)
    y=total(allm,3+rr*np.cos(th),540+rr*np.sin(th)); print('apron ring',rr,'min %.2f max %.2f'%(y.min(),y.max()))
cen=total(allm,np.array([3.]),np.array([540.]))[0]
allm[0]=(allm[0][0],allm[0][1],allm[0][2],allm[0][3]+(1.25-cen)*0.9)
print('apron centre now %.2f'%total(allm,np.array([3.]),np.array([540.]))[0])
print(len(allm),'mounds')
def line_of(path,step=9.0):
    out=[path[0][:2]]; acc=0
    for a,b in zip(path[:-1],path[1:]):
        acc+=np.hypot(b[0]-a[0],b[1]-a[1])
        if acc>=step: out.append(b[:2]); acc=0
    out.append(path[-1][:2]); return out
def rust_line(name,pts,doc):
    t="%s\npub const %s: [(i32, i32); %d] = [\n"%(doc,name,len(pts))
    line="   "
    for x,z in pts:
        s=" (%d, %d),"%(round(x*100),round(z*100))
        if len(line)+len(s)>96: t+=line+"\n"; line="   "
        line+=s
    return t+line+"\n];\n"
A=chains['A']; Bc=chains['B']
mainp=A[A[:,1]<=508,:2].copy()
bank=np.array([[60,110],[72,135],[86,162],[92,200],[110,222],[122,245],[127,285],[123,316]],float)
othp=np.vstack([bank,Bc[:,:2],[[3,540]]])
def avoid(line,minimum=4.2,push=4.9):
    for it in range(40):
        moved=False
        for p_ in PIECES:
            P=np.array(p_)
            for k in range(len(line)-1):
                a,b=line[k],line[k+1]
                v=b-a; L2=float(v@v)
                t=0 if L2==0 else max(0,min(1,float((P-a)@v)/L2))
                q=a+v*t; d=float(np.hypot(*(q-P)))
                if d<minimum:
                    u=(q-P)/(d+1e-9) if d>0.05 else np.array([-1.0,0.0])
                    # the side with more ground
                    y1=total(allm,np.array([q[0]+u[0]*push]),np.array([q[1]+u[1]*push]))[0]
                    y2=total(allm,np.array([q[0]-u[0]*push]),np.array([q[1]-u[1]*push]))[0]
                    if y2>y1+0.3: u=-u
                    mv=u*(push-d)
                    line[k]=line[k]+mv; line[k+1]=line[k+1]+mv; moved=True
        if not moved: break
    return line
mainp=np.array(line_of(np.hstack([mainp,np.zeros((len(mainp),1))]),6.0),float)
mainp=avoid(mainp)
othp=np.array(line_of(np.hstack([othp,np.zeros((len(othp),1))]),9.0),float)
for rep in range(4):
    added=0
    for ln in (mainp,othp):
        for q in range(len(ln)):
            y=total(allm,np.array([ln[q,0]]),np.array([ln[q,1]]))[0]
            if y<0.75:
                allm.append((ln[q,0],ln[q,1],9.0,0.95-y)); added+=1
    if not added: break
print('repairs; mounds now',len(allm))
for ln,nm in ((mainp,'main'),(othp,'other')):
    y=total(allm,ln[:,0],ln[:,1]); print(nm,'line min %.2f'%y.min(), 'points',len(ln))
for p_ in PIECES:
    d=min(np.hypot(*(np.array(p_)-ln_)) for ln_ in mainp); print('piece',p_,'nearest vertex %.1f'%d)
with open(S+'mounds.txt','w') as f:
    for m in allm: f.write('%.1f %.1f %.1f %.2f\n'%m)
open(S+'lines.rs.txt','w').write(
 rust_line("MAIN_WAY",[tuple(q) for q in mainp],"/// **The main way**, down the middle of the bar along the cart's trail and over the lake to the apron, map centimetres.")+
 rust_line("OTHER_WAY",[tuple(q) for q in othp],"/// **The other way**: down the east bank, then the second bridge to the apron, map centimetres."))
