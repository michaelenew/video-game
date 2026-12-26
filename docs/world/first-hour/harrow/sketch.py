"""A stand-in picture of the hunters' camp under Harrowgate's wall, before any of it is built.
    python3 sketch.py      (numpy, Pillow; writes plan.png and eye_*.png beside itself)
Metres, in the training yard's own frame: x along the run, z to the runner's right, y up."""
import numpy as np, os
from PIL import Image, ImageDraw
here=os.path.dirname(os.path.abspath(__file__)); rng=np.random.default_rng(7)
def bump(x,z,cx,cz,r,h): 
    s=np.clip(1-np.hypot(x-cx,z-cz)/r,0,1); return h*s*s*(3-2*s)
def seg(x,z,a,b): 
    ax,az=a;bx,bz=b;t=np.clip(((x-ax)*(bx-ax)+(z-az)*(bz-az))/((bx-ax)**2+(bz-az)**2),0,1); return np.hypot(x-ax-t*(bx-ax),z-az-t*(bz-az)),t
def ridge(x,z,a,b,r,h): d,_=seg(x,z,a,b); s=np.clip(1-d/r,0,1); return h*s*s*(3-2*s)
STREAM=[(-170,95),(-110,74),(-55,66),(0,76),(60,70),(120,84),(190,60)]
ROAD=[(-62,-36),(-62,-10),(-70,14),(-92,36),(-130,52),(-185,60)]
def near(x,z,line): return np.min([seg(x,z,a,b)[0] for a,b in zip(line,line[1:])],axis=0)
def ground(x,z):
    h=np.zeros_like(x,dtype=float)
    h-=5*np.clip((z-22)/45,0,1)**1.5                                   # falls to the stream
    for cx,cz,r,H in [(70,40,40,2.5),(-20,48,30,1.6),(-105,-5,38,2.2),(95,-15,45,4),(-150,20,50,5)]: h+=bump(x,z,cx,cz,r,H)
    for a,b,r,H in [((-240,130),(-120,150),70,44),((-120,150),(20,140),62,34),((20,140),(140,150),66,48),((140,150),(210,90),70,55),((150,-60),(165,40),60,38),((205,60),(230,-60),80,60),((-230,-60),(-215,0),60,40),((-260,20),(-250,130),60,46)]: h+=ridge(x,z,a,b,r,H)
    d=near(x,z,STREAM); h-=2.2*np.clip(1-d/9,0,1)
    r=near(x,z,ROAD); k=np.clip(1-(r-4)/14,0,1); h=h*(1-k)+k*np.minimum(h,2.0)
    flat=np.clip(1-np.maximum(np.abs(x)-33,np.abs(z)-18)/8,0,1); return h*(1-flat)
STONE=(158,150,140); DARK=(120,113,105); WOOD=(150,112,72); BOX=[]
def box(x0,x1,y0,y1,z0,z1,c): BOX.append((x0,x1,y0,y1,z0,z1,c))
# the city: one wall, towers, one shut gate
box(-150,-70,0,27,-50,-40,STONE); box(-54,160,0,27,-50,-40,STONE); box(-70,-54,15,27,-50,-40,STONE)
box(-69,-55,0,15,-47,-46,(92,66,44)); 
for y in (3,8,13): box(-69,-55,y,y+.6,-45.9,-45.7,(60,58,60))
for x in (-76,-48): box(x-6,x+6,0,40,-53,-36,STONE); box(x-7,x+7,40,44,-54,-35,DARK)
for x in (-118,-6,46,100,148): box(x-7,x+7,0,34,-53,-37,STONE); box(x-8,x+8,34,37,-54,-36,DARK)
for x in range(-148,160,5): box(x,x+2.6,27,29,-41.2,-40,STONE)
box(-150,160,0,3,-40,-38.6,DARK)
for x in (-76,-48): box(x-1.6,x+1.6,22,37,-35.9,-35.7,(150,44,40))
for x,h,w in [(-90,58,9),(10,66,8),(70,52,12)]: box(x-w,x+w,0,h,-95,-80,(176,172,170))
# the yard's own furniture (arena/yard.rs, unchanged)
def y(a,b,c): box(a[0]/100,b[0]/100,a[1]/100,b[1]/100,a[2]/100,b[2]/100,c)
y((-500,0,-1100),(-440,250,-450),WOOD);y((900,0,450),(960,250,1100),WOOD)
y((-1100,0,600),(-700,150,1000),(188,160,112));y((100,0,-1100),(500,300,-700),(188,160,112));y((1700,0,-900),(2100,500,-500),(188,160,112));y((1370,0,570),(1430,800,630),(120,86,54))
for a,b in [((-31,-16),(31,-16)),((31,-16),(31,16)),((-31,16),(31,16)),((-31,-16),(-31,-5)),((-31,5),(-31,16))]:
    n=int(np.hypot(b[0]-a[0],b[1]-a[1])//3)
    for i in range(n+1):
        px,pz=a[0]+(b[0]-a[0])*i/n,a[1]+(b[1]-a[1])*i/n; box(px-.15,px+.15,0,1.5,pz-.15,pz+.15,(112,84,56))
    box(min(a[0],b[0])-.06,max(a[0],b[0])+.06,1.0,1.2,min(a[1],b[1])-.06,max(a[1],b[1])+.06,(136,104,70))
box(-29.6,-29.4,1.4,3.2,-12.5,-9,(70,56,44)); box(-29.6,-29.4,0,1.4,-12.4,-12.2,WOOD); box(-29.6,-29.4,0,1.4,-9.3,-9.1,WOOD)
for z0 in (17.5,19): box(-20,22,0,.45+(z0-17.5)*.35,z0,z0+.9,(140,106,70))
for x,z in [(-15,0),(-11.5,2.5),(-8,-2.5),(-9.5,5.5),(8,-2),(21,2.5)]: box(x-.4,x+.4,0,1.2,z-.4,z+.4,(226,190,70))
# the camp
for x,z,s,c in [(-52,-20,3.2,(196,176,140)),(-44,-22,2.6,(170,84,66)),(-37,-19,2.8,(196,176,140)),(-41,20,3,(150,150,120)),(-50,18,2.6,(196,176,140))]:
    for k in range(6): box(x-s,x+s,k*.45,k*.45+.45,z-s*.8*(1-k/6),z+s*.8*(1-k/6),c)
for a in np.linspace(0,6.28,9)[:-1]: box(-46+1.3*np.cos(a)-.3,-46+1.3*np.cos(a)+.3,0,.4,1.3*np.sin(a)-.3,1.3*np.sin(a)+.3,DARK)
box(-46.5,-45.5,0,1.2,-.5,.5,(240,140,50))
for x,z,w,d in [(-46,4,3,.6),(-50,0,.6,2.6),(-46,-4,2.6,.6)]: box(x-w/2,x+w/2,0,.5,z-d/2,z+d/2,WOOD)
for x in (-38,-36.6,-35.2): box(x-.12,x+.12,0,2.2,-9.1,-8.9,(90,70,50))
box(-38.6,-34.6,1.5,1.7,-9.1,-8.9,WOOD); box(-55,-51,0,1.5,7,9.4,WOOD)
TREES=[]
while len(TREES)<130:
    x,z=rng.uniform(-200,200),rng.uniform(-34,150); 
    if (abs(x)<40 and abs(z)<26) or (-66<x<-30 and abs(z)<30) or near(np.array(x),np.array(z),ROAD)<7 or near(np.array(x),np.array(z),STREAM)<7 or (abs(x)<60 and z<45): continue
    TREES.append((x,z,rng.uniform(6,14)))
for x,z,h in TREES:
    g=float(ground(np.array(x),np.array(z))); box(x-.3,x+.3,g-1,g+h*.4,z-.3,z+.3,(104,80,58))
    for k in range(4): r=h*.22*(1-k/4.6); box(x-r,x+r,g+h*(.28+.18*k),g+h*(.46+.18*k),z-r,z+r,(52,104,58))
SUN=np.array([-.45,.72,.53]);SUN/=np.linalg.norm(SUN)
def shade(x,z):
    e=.5; gx=(ground(x+e,z)-ground(x-e,z)); gz=(ground(x,z+e)-ground(x,z-e)); n=np.sqrt(gx**2+gz**2+1); L=np.clip((-gx*SUN[0]+SUN[1]-gz*SUN[2])/n,0,1)
    st=np.hypot(gx,gz); c=np.array([118,156,66.])*np.ones(x.shape+(3,)); c=np.where((st>.95)[...,None],np.array([150,142,130.]),c)
    r=near(x,z,ROAD); c=np.where((r<3.2)[...,None],np.array([168,132,92.]),c)
    c=np.where(((np.abs(x)<31)&(np.abs(z)<16))[...,None],np.array([178,146,104.]),c); c=np.where((near(x,z,STREAM)<4.5)[...,None],np.array([92,142,178.]),c)
    c=np.where((np.hypot((x+46)/14,z/22)<1)[...,None],c*.6+np.array([168,132,92.])*.4,c); return c*(.45+.65*L)[...,None]
def eye(name,p,yaw,pitch=0.02,W=960,H=540,fov=80):
    f=W/2/np.tan(np.radians(fov/2)); u,v=np.meshgrid(np.arange(W)-W/2+.5,H/2-np.arange(H)-.5)
    F=np.array([np.cos(yaw)*np.cos(pitch),np.sin(pitch),np.sin(yaw)*np.cos(pitch)]); R=np.array([-np.sin(yaw),0,np.cos(yaw)]); U=np.cross(R,F)
    D=F*f+u[...,None]*R+v[...,None]*U; D/=np.linalg.norm(D,axis=2,keepdims=True)
    o=np.array([p[0],float(ground(np.array(p[0]*1.),np.array(p[1]*1.)))+p[2],p[1]])
    T=np.full((H,W),1e9); C=np.zeros((H,W,3)); t=np.clip(v/H+.5,0,1)[...,None]; C[:]=np.array([206,222,232])*(1-t)+np.array([120,164,212])*t
    live=np.ones((H,W),bool); s=.5; prev=np.zeros((H,W))
    while s<420:
        q=o+D*s; under=live&(q[...,1]<ground(q[...,0],q[...,2]))
        if under.any():
            lo=np.full(under.sum(),max(s/1.03-.3,0.)); hi=np.full(under.sum(),s); d=D[under]
            for _ in range(12):
                m=(lo+hi)/2; pm=o+d*m[:,None]; b=pm[:,1]<ground(pm[:,0],pm[:,2]); hi=np.where(b,m,hi); lo=np.where(b,lo,m)
            pm=o+d*hi[:,None]; T[under]=hi; C[under]=shade(pm[:,0],pm[:,2]); live&=~under
        s=s*1.03+.12
    with np.errstate(divide='ignore',invalid='ignore'):
        for x0,x1,y0,y1,z0,z1,c in BOX:
            a=(np.array([x0,y0,z0])-o)/D; b=(np.array([x1,y1,z1])-o)/D; n=np.minimum(a,b); tn=n.max(2); tf=np.maximum(a,b).min(2); hit=(tn<tf)&(tn>.05)&(tn<T)
            if not hit.any(): continue
            ax=n.argmax(2)[hit]; sg=-np.sign(D[hit][np.arange(ax.size),ax]); L=np.clip(sg*SUN[ax],0,1); T[hit]=tn[hit]; C[hit]=np.array(c)*(.5+.62*L)[:,None]
    far=T<1e8; k=(1-np.exp(-np.where(far,T,0)/420))[...,None]; C=np.where(far[...,None],C*(1-k)+np.array([190,206,220])*k,C)
    Image.fromarray(np.clip(C,0,255).astype('u1')).save(os.path.join(here,name))
def plan():
    s=3; X,Z=np.meshgrid(np.arange(-200,200,1/s),np.arange(-100,160,1/s)); c=shade(X,Z); h=ground(X,Z); c=np.where((np.abs(h%5)<.12)[...,None],c*.8,c)
    im=Image.fromarray(np.clip(c,0,255).astype('u1')); d=ImageDraw.Draw(im); P=lambda x,z:((x+200)*s,(z+100)*s)
    for x0,x1,y0,y1,z0,z1,k in sorted(BOX,key=lambda b:b[3]): d.rectangle([P(x0,z0),P(x1,z1)],fill=k)
    for t,x,z in [("the city (not built)",-20,-90),("gate, shut",-80,-62),("camp",-52,27),("training yard 60 x 30",-22,-3),("start",-28,-3),("stream",20,82),("road",-120,40),("time board",-36,-15)]: d.text(P(x,z),t,fill=(20,20,20))
    d.line([P(100,120),P(150,120)],fill=(20,20,20),width=3); d.text(P(115,122),"50 m",fill=(20,20,20)); im.save(os.path.join(here,"plan.png"))
if __name__=="__main__":
    plan(); eye("eye_start.png",(-28,0,2.6),0.0); eye("eye_arrive.png",(-96,38,2.6),-.75,.09); eye("eye_camp.png",(-60,9,2.6),-.12,.06); eye("eye_back.png",(24,8,2.6),3.35,.06)
