import re,math,random
D='/tmp/claude-0/s/225845967264/scratchpad/u16'
SRC='/home/user/wt-upper16/crates/sim/src/underfall/course.rs'
def read(path):
    src=open(path).read()
    a=src.index('//FALLEN\n')+9; b=src.index('\n];',a)
    pat=re.compile(r'\s*\((.*), \((-?\d+), (-?\d+), (-?\d+)\), (true|false)\),')
    rows=[]
    for row in src[a:b].split('\n'):
        m=pat.match(row); v=[int(t) for t in m.group(1).split(',')]
        rows.append(v+[[int(m.group(i)) for i in (2,3,4)], m.group(5)=='true'])
    return rows
def along(b,r):
    a=b/1000*2*math.pi; return (math.cos(a)*r, math.sin(a)*r)
def poly(s):
    x,z,top,a,b,yaw,th,deep,fl,rest=s
    if b==0:
        dx,dz,fr=fl
        if fr>0:
            out=[]
            for k in range(32):
                ux,uz=along(k*1000/32,1); on=dx*ux+dz*uz; q=on*on-(dx*dx+dz*dz)+fr*fr
                far=on+math.sqrt(q) if q>0 else 0
                R=max(a,far); out.append((x+ux*R,z+uz*R))
            return out
        return [(x+math.cos(k*math.pi/8)*a, z+math.sin(k*math.pi/8)*a) for k in range(16)]
    lx,lz=along(yaw,a); wx,wz=along(yaw+250,b)
    return [(x+i*lx+j*wx, z+i*lz+j*wz) for i,j in ((1,1),(1,-1),(-1,-1),(-1,1))]
def seg(p,a,b):
    ax,az=a; bx,bz=b; dx,dz=bx-ax,bz-az; L=dx*dx+dz*dz or 1
    t=max(0,min(1,((p[0]-ax)*dx+(p[1]-az)*dz)/L))
    return math.hypot(p[0]-ax-t*dx,p[1]-az-t*dz)
def inside(p,P):
    c=False; j=len(P)-1
    for i in range(len(P)):
        xi,zi=P[i]; xj,zj=P[j]
        if (zi>p[1])!=(zj>p[1]) and p[0]<(xj-xi)*(p[1]-zi)/(zj-zi)+xi: c=not c
        j=i
    return c
def gap(A,B):
    if any(inside(p,B) for p in A) or any(inside(p,A) for p in B): return 0
    best=1e9
    for P,Q in ((A,B),(B,A)):
        for p in P:
            for i in range(len(Q)):
                d=seg(p,Q[i],Q[(i+1)%len(Q)])
                if d<best: best=d
    return best
def write(rows,dst=SRC,base=D+'/course.new.rs'):
    src=open(base).read()
    a=src.index('//FALLEN\n')+9; b=src.index('\n];',a)
    out=['    (%s, (%d, %d, %d), %s),'%(', '.join(str(int(t)) for t in s[:8]),*s[8],'true' if s[9] else 'false') for s in rows]
    open(dst,'w').write(src[:a]+'\n'.join(out)+src[b:])
