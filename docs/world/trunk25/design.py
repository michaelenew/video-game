import math
from PIL import Image, ImageDraw
CX,CZ=-250.0,640.0
def rt(y): return 95-55.1*(y+5)/140
def P(b,r): a=math.radians(b); return (CX+r*math.cos(a), CZ+r*math.sin(a))
# root nodes: bearing, r from axis, crest y, crest half width, foot half width (metres)
ROOTS={
 "G1 the way": [(357,62,56,3.0,6.0),(356,88,32,3.6,8.0),(352,108,19.5,4.0,9.5),(357,126,11.0,4.2,10.0),(1,143,4.0,3.8,8.5),(358,159,-1.5,2.2,4.0)],
 "G2 far great": [(252,56,62,3.0,8.0),(250,94,36,3.0,10.0),(261,122,21,2.6,10.5),(264,146,9,2.4,9.0),(258,172,1.0,1.4,4.0)],
 "M1": [(16,60,38,2.2,6.0),(18,95,17,2.0,7.0),(12,120,8,2.0,6.5),(16,150,-0.5,1.0,3.0)],
 "M1 fork": [(12,120,8,1.6,4.0),(27,133,4,1.3,3.5),(30,146,-0.5,0.8,2.0)],
 "M2": [(235,58,36,2.0,6.0),(232,94,15,1.8,6.5),(239,116,7,1.6,5.0),(236,134,-0.5,1.0,3.0)],
 "s1": [(38,70,16,1.5,4.5),(42,100,6,1.2,4.0),(38,118,-0.5,0.8,2.0)],
 "s2": [(216,68,12,1.4,4.0),(212,92,6,1.2,3.5),(215,104,-0.5,0.8,2.0)],
 "s3": [(142,70,14,1.6,4.5),(150,96,5,1.2,4.0),(147,112,-0.5,0.8,2.0)],
}
# head lobes: segments (y0,y1, bearing of centre, distance of centre, r0, r1)
CORE=(65,135,67.0,44.0)
# three tiers each: the centre walks out, so a bough leans out of the trunk into the roof
LOBES={
 "over G1":[(68,92,357,40,27,34),(92,114,355,56,28,28),(114,135,350,70,24,48)],
 "over G2":[(74,100,255,40,27,31),(100,118,258,52,25,27),(118,135,263,64,22,40)],
 "bay, small":[(94,116,318,40,18,22),(116,135,312,52,16,32)],
 "north":  [(80,108,40,44,23,26),(108,135,46,56,18,36)],
 "back":   [(86,135,140,44,22,48)],
}
# the way: nodes (bearing, r, top, half)
LIMBS={
 "low limb":[(325,66,31,3.4),(322,88,33.5,3.0),(316,102,36,2.6),(310,114,38,2.2),(304,126,38.6,1.7)],
 "leaning limb":[(307,132,41.5,1.6),(312,122,43,2.0),(322,108,45.5,2.4),(332,96,48,2.8),(338,82,49.5,3.1),(341,66,50,3.6)],
 "crown limb":[(326,60,55.5,3.6),(322,84,56,3.2),(321,100,57,2.8),(315,120,57.5,2.2),(313,142,56,1.4)],
}
RESTS={"burl":(355,91,22,7.5),"shelf 1":(345,88,25.6,5.6),"shelf 2":(333.5,86,29,5.0),"knot":(333,76,53,4.0)}
BREAKS=None

def xy_nodes(n): return [P(b,r)+(y,h,f) for b,r,y,h,f in n]
def head_radius(y,bear):
    a=math.radians(bear); u=(math.cos(a),math.sin(a))
    best=0
    if CORE[0]<=y<=CORE[1]: best=CORE[2]+(CORE[3]-CORE[2])*(y-CORE[0])/(CORE[1]-CORE[0])
    elif y<CORE[0]: return rt(y)
    for segs in LOBES.values():
        for y0,y1,b,d,r0,r1 in segs:
            if y0<=y<=y1:
                R=r0+(r1-r0)*(y-y0)/(y1-y0)
                c=(d*math.cos(math.radians(b)),d*math.sin(math.radians(b)))
                t=c[0]*u[0]+c[1]*u[1]; perp=abs(c[0]*u[1]-c[1]*u[0])
                if perp<R: best=max(best,t+math.sqrt(R*R-perp*perp))
    return best
LEDGE=(-21.0,24.0,46.8)
# ---- plan
S=2.2
def plan(path):
    W,H=1100,1100
    im=Image.new("RGB",(W,H),(232,230,222)); d=ImageDraw.Draw(im,"RGBA")
    # screen: +x left, +z down-to-up (as seen from the wake ledge: ledge at the bottom)
    def M(x,z): return (W/2-(x-CX)*S, H/2-(z-CZ)*S)
    def circ(c,r,**k):
        a=M(*c); d.ellipse([a[0]-r*S,a[1]-r*S,a[0]+r*S,a[1]+r*S],**k)
    # deep water sector
    pts=[M(*P(b,92 if b>=308 or b<=2 else 112)) for b in range(300,371,2)]+[M(*P(b,215)) for b in range(370,299,-2)]
    d.polygon(pts,fill=(120,160,200,110))
    circ((CX,CZ),rt(0),fill=(120,105,85,255))
    for n,segs in LOBES.items():
        y0,y1,b,dd,r0,r1=segs[-1]; circ(P(b,dd),r1,outline=(60,90,60,255),width=2)
        a=M(*P(b,dd+r1-8)); d.text((a[0]-20,a[1]),"lobe "+n,fill=(30,70,30))
    circ((CX,CZ),CORE[3],outline=(60,90,60,120),width=1)
    def ribbon(pts,col,wi):
        L=[];R=[]
        for i,p in enumerate(pts):
            a=pts[max(i-1,0)];b=pts[min(i+1,len(pts)-1)]
            dx,dz=b[0]-a[0],b[1]-a[1];l=math.hypot(dx,dz)
            nx,nz=-dz/l,dx/l;w=p[wi]
            L.append(M(p[0]+nx*w,p[1]+nz*w));R.append(M(p[0]-nx*w,p[1]-nz*w))
        d.polygon(L+R[::-1],fill=col)
    for n,no in ROOTS.items():
        p=xy_nodes(no)
        ribbon(p,(150,125,90,190),4); ribbon(p,(95,70,45,255),3)
        a=M(p[-1][0],p[-1][1]); d.text((a[0]-20,a[1]+4),n,fill=(0,0,0))
    cols={"low limb":(200,90,30,255),"leaning limb":(230,150,20,255),"crown limb":(200,30,30,255)}
    for n,no in LIMBS.items():
        p=[P(b,r)+(y,h) for b,r,y,h in no]; ribbon(p,cols[n],3)
    for n,(b,r,y,R) in RESTS.items():
        circ(P(b,r),R,fill=(240,200,80,230),outline=(0,0,0,255))
    y=20
    for n,c in cols.items():
        d.rectangle([20,y,40,y+10],fill=c); d.text((46,y-1),n+" (way)",fill=(0,0,0)); y+=16
    d.rectangle([20,y,40,y+10],fill=(240,200,80)); d.text((46,y-1),"burl, shelves, knot (way)",fill=(0,0,0)); y+=16
    d.rectangle([20,y,40,y+10],fill=(120,160,200)); d.text((46,y-1),"water 1.6 m or deeper (measured, rough outline)",fill=(0,0,0))
    # sight line
    lx,lz=LEDGE[0]-CX,LEDGE[1]-CZ; l=math.hypot(lx,lz)
    a=M(CX+lx/l*240,CZ+lz/l*240); c=M(CX,CZ)
    d.line([a,c],fill=(200,0,0,200),width=2); d.text((a[0]-40,a[1]-24),"to the wake ledge (657 m)",fill=(160,0,0))
    d.line([(W-150,H-30),(W-150+50*S,H-30)],fill=(0,0,0),width=4); d.text((W-130,H-50),"50 m",fill=(0,0,0))
    d.text((20,H-30),"PLAN from above. +x is LEFT, +z is up (as from the wake ledge). trunk axis (-250, 640). circle: bark at the water",fill=(0,0,0))
    im.save(path)
# ---- elevation seen from the lake (orthographic along the ledge's sight line)
def elev(path,persp):
    W,H=1300,800
    im=Image.new("RGB",(W,H),(170,188,200)); d=ImageDraw.Draw(im,"RGBA")
    lx,lz=LEDGE[0]-CX,LEDGE[1]-CZ; l=math.hypot(lx,lz); f=(-lx/l,-lz/l); right=(-f[1],f[0])
    ex,ez,ey=LEDGE
    def M(x,y,z):
        u=(x-CX)*right[0]+(z-CZ)*right[1]
        if not persp:
            S=3.3; return (W/2+u*S, H-90-y*S)
        depth=(x-ex)*f[0]+(z-ez)*f[1]; uu=(x-ex)*right[0]+(z-ez)*right[1]
        F=1900
        return (W/2+uu*F/depth, H/2+60-(y-ey)*F/depth)
    # water
    d.rectangle([0,M(CX,0,CZ)[1],W,H],fill=(70,100,120))
    items=[]
    def depthof(x,z): return (x-CX)*f[0]+(z-CZ)*f[1]
    def poly(pts3,fill,outline=None):
        dp=sum(depthof(p[0],p[2]) for p in pts3)/len(pts3)
        items.append((dp,[M(*p) for p in pts3],fill,outline))
    def cone(c,y0,y1,r0,r1,col,near=0):
        n=20
        pr=[]
        ang=math.atan2(-f[1],-f[0])
        for i in range(n):
            a=ang-math.pi/2+math.pi*i/n; b=ang-math.pi/2+math.pi*(i+1)/n
            sh=0.65+0.5*math.sin(math.pi*(i+0.5)/n)*0.8+0.12*(i/n)
            cc=tuple(int(min(255,v*sh)) for v in col)
            def q(a,y,r): return (c[0]+r*math.cos(a),y,c[1]+r*math.sin(a))
            poly([q(a,y0,r0),q(b,y0,r0),q(b,y1,r1),q(a,y1,r1)],cc)
    for i in range(14):
        a,b=0+i*65/14,0+(i+1)*65/14
        cone((CX,CZ),a,b,rt(a),rt(b),(92,82,68))
    cone((CX,CZ),CORE[0],CORE[1],CORE[2],CORE[3],(92,82,68))
    for segs in LOBES.values():
        for y0,y1,b,dd,r0,r1 in segs:
            cone(P(b,dd),y0,y1,r0,r1,(100,90,72))
    def slabs(pts,col,low):
        for a,b in zip(pts,pts[1:]):
            dx,dz=b[0]-a[0],b[1]-a[1];l=math.hypot(dx,dz);nx,nz=-dz/l,dx/l
            n=int(l//4)+1
            for i in range(n):
                t0,t1=i/n,(i+1)/n
                def q(t,s,w,y): return (a[0]+dx*t+nx*w*s, y, a[1]+dz*t+nz*w*s)
                L=lambda t,k: a[k]+(b[k]-a[k])*t
                for s in (1,-1):
                    if low is None:
                        hf0,hf1=L(t0,4),L(t1,4)
                        poly([q(t0,s,L(t0,3),L(t0,2)),q(t1,s,L(t1,3),L(t1,2)),q(t1,s,hf1,-2),q(t0,s,hf0,-2)],tuple(int(v*(1.0 if s*(-nx*f[0]-nz*f[1])>0 else 0.6)) for v in col))
                    else:
                        poly([q(t0,s,L(t0,3),L(t0,2)),q(t1,s,L(t1,3),L(t1,2)),q(t1,s,L(t1,3)*0.6,L(t1,2)-low),q(t0,s,L(t0,3)*0.6,L(t0,2)-low)],tuple(int(v*(1 if s>0 else 0.75)) for v in col))
                poly([q(t0,1,L(t0,3),L(t0,2)),q(t1,1,L(t1,3),L(t1,2)),q(t1,-1,L(t1,3),L(t1,2)),q(t0,-1,L(t0,3),L(t0,2))],tuple(int(min(255,v*1.45)) for v in col))
    for n,no in ROOTS.items(): slabs(xy_nodes(no),(112,88,60),None)
    cols={"low limb":(190,95,40),"leaning limb":(215,140,30),"crown limb":(190,40,35)}
    for n,no in LIMBS.items(): slabs([P(b,r)+(y,h) for b,r,y,h in no],cols[n],3.0)
    for n,(b,r,y,R) in RESTS.items(): cone(P(b,r),y-2.5,y,R*0.6,R,(200,165,70))
    for dp,pts,fill,outline in sorted(items,key=lambda i:-i[0]):
        d.polygon(pts,fill=fill,outline=outline)
    if not persp:
        S=3.3
        y=M(CX,46.8,CZ)[1]; d.line([(0,y),(W,y)],fill=(200,0,0,160),width=1); d.text((8,y-14),"wake ledge eye, y 46.8 (its view is straight into this page)",fill=(150,0,0))
        for h in (0,25,50,75,100,135):
            yy=H-90-h*S; d.line([(W-60,yy),(W-40,yy)],fill=(0,0,0)); d.text((W-36,yy-6),f"{h} m",fill=(0,0,0))
        d.line([(30,H-40),(30+50*S,H-40)],fill=(0,0,0),width=4); d.text((50,H-60),"50 m",fill=(0,0,0))
        # a person
        px=60; d.line([(px,H-90),(px,H-90-1.8*S)],fill=(255,255,255),width=2); d.text((px+6,H-105),"1.8 m",fill=(255,255,255))
        d.text((200,H-24),"SIDE ON from the lake (orthographic, looking along the wake ledge's line). top of picture is +x-side LEFT",fill=(255,255,255))
    else:
        d.text((20,H-24),"FROM THE WAKE LEDGE'S EYE (perspective, roof at y135 not drawn)",fill=(255,255,255))
    im.save(path)
plan("plan.png"); elev("side.png",False); elev("ledge.png",True)
for y in (75,100,134):
    print(y,[int(head_radius(y,b)) for b in range(0,360,20)])
