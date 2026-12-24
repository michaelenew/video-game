# The roof's geology as a table, and two pictures of it. Metres on the map. python3 plan.py
import math, random, re
from PIL import Image, ImageDraw, ImageFont, ImageFilter
R = random.Random(7)
# name, how strong (0..1: how much mineral has come down it), points (x, z)
SEAMS = [
 ("S1 the long seam", 1.0, [(-30,80),(-14,120),(-34,170),(-20,225),(12,300),(2,360),(-22,410),(-14,466),(-10,498)]),
 ("S2 to the trunk", .8, [(-36,520),(-78,540),(-112,585),(-150,600),(-190,618)]),
 ("S3 past the trunk", .45, [(-318,600),(-352,548),(-420,520),(-470,455),(-545,440)]),
 ("S4 east", .6, [(30,520),(82,505),(140,470),(205,500),(292,492),(360,440),(470,430)]),
 ("S5 the branch", .55, [(12,300),(70,282),(118,232),(205,214),(262,176),(330,95)]),
 ("S6 the far one", .5, [(-262,540),(-300,462),(-292,392),(-372,330),(-410,262),(-520,215)]),
 ("S7 behind the fall", .35, [(2,586),(36,660),(24,740),(-44,800),(-30,900)]),
]
# hanging folds of the rock: name, half width, how low they hang (m), points
RIBS = [
 ("R1", 46, 8, [(-520,90),(-330,150),(-190,260),(-120,392),(-150,500)]),
 ("R2", 58, 9, [(120,70),(150,180),(232,330),(250,420),(330,600),(330,760)]),
 ("R3", 34, 6, [(-105,110),(-96,200),(-60,262)]),
 ("R4", 52, 7, [(-420,640),(-300,800),(-110,850),(90,870),(300,900)]),
 ("R5", 40, 5, [(420,140),(470,300),(560,380)]),
]
DOMES = [((130,640),85,6),((-400,410),60,5),((430,560),70,5)]
# the great ones: where, metres long
GREAT = [((12,300),18),((0,326),11),((-14,466),14),((-112,585),17),((-92,560),9),((-136,604),7),((140,470),8),
         ((262,176),12),((-372,330),13),((-394,298),8)]
TRUNK=((-250,640),84)
ROOTS=[[(-172,620),(-112,590),(-76,543)],[(-322,596),(-352,552),(-428,524)],[(-258,556),(-298,466),(-292,398),(-344,350)],
       [(-190,700),(-120,742),(-60,735)],[(-300,715),(-330,790),(-420,830)],[(-196,575),(-168,505),(-184,440)]]
src=open('../../../crates/sim/src/underfall/rent.rs').read()
def poly(n):
    b=src[src.index('pub const '+n+':'):]; b=b[:b.index('];')]
    return [(int(a),int(c)) for a,c in re.findall(r'\((-?\d+), (-?\d+)\)',b)]
HOLE=poly('FALL_HOLE'); BACK=poly('NEW_HOLE_BACK'); FRONT=[p for p in poly('FRONT') if -90<=p[0]<=20]
NEW=BACK+[(16,78)]+sorted(FRONT,reverse=True)
def inside(x,z,P):
    c=False
    for i in range(len(P)):
        (a,b),(d,e)=P[i],P[i-1]
        if (b>z)!=(e>z) and x<(d-a)*(z-b)/(e-b)+a: c=not c
    return c
def near(x,z,P,r): return any(inside(x+r*math.cos(t*.785),z+r*math.sin(t*.785),P) for t in range(8)) or inside(x,z,P)
def along(P,step):
    out=[]
    for (a,b),(c,d) in zip(P,P[1:]):
        L=math.hypot(c-a,d-b); n=max(1,int(L/step))
        for k in range(n): t=k/n; out.append((a+(c-a)*t,b+(d-b)*t))
    return out
def ok(x,z): return not near(x,z,HOLE,25) and not near(x,z,NEW,9) and math.hypot(x+250,z-640)>86 and 60<z<955
C=[]
for (x,z),l in GREAT:
    C.append((x,z,l,1))
    for _ in range(R.randint(9,15)):
        a=R.uniform(0,6.28); r=3+abs(R.gauss(0,11)); C.append((x+r*math.cos(a),z+r*math.sin(a),max(.8,l*.42*math.exp(-r/16)*R.uniform(.6,1.3)),0))
for n,s,P in SEAMS:
    pts=along(P,4); i=0
    while i<len(pts):
        i+=int(R.expovariate(1/ (9/s)))+3       # a dark stretch
        for _ in range(int(R.uniform(2,8)*s)+1): # then a run of small ones, tight to the crack
            if i<len(pts):
                x,z=pts[i]; C.append((x+R.gauss(0,2.2),z+R.gauss(0,2.2),R.uniform(.7,2.6)*(.6+s/2),0)); i+=1
C=[c for c in C if ok(c[0],c[1])]
def F(n,b=0): return ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
def glow(im,pts,rad):
    g=Image.new('RGB',im.size,(0,0,0)); d=ImageDraw.Draw(g)
    for x,y,r,k in pts: d.ellipse([x-r,y-r,x+r,y+r],fill=(int(20*k),int(120*k),int(170*k)))
    from PIL import ImageChops
    return ImageChops.add(im,g.filter(ImageFilter.GaussianBlur(rad)))
# --- from below, the recruit's right on the right (+x is left)
S=1.25; W,H=1500,1290
P=lambda x,z:(W/2-20-x*S, 1235-z*S)
im=Image.new('RGB',(W,H),(38,44,58)); d=ImageDraw.Draw(im)
def band(P0,w,col,passes=9):
    for k in range(passes):
        ww=int(2*w*S*(1-k/passes)); c=tuple(int(38+(col[0]-38)*(k+1)/passes) if j==0 else int([38,44,58][j]+(col[j]-[38,44,58][j])*(k+1)/passes) for j in range(3))
        q=[P(*p) for p in along(P0,6)+[P0[-1]]]
        for x,y in q: d.ellipse([x-ww/2,y-ww/2,x+ww/2,y+ww/2],fill=c)
for (c,r,l) in DOMES:
    x,y=P(*c)
    for k in range(8): rr=r*S*(1-k/8); d.ellipse([x-rr,y-rr,x+rr,y+rr],fill=(38-2*k,44-2*k,58-2*k))
for n,w,l,Q in RIBS: band(Q,w,(86,92,104))
for n,s,Q in SEAMS: d.line([P(*p) for p in Q],fill=(10,12,18),width=int(3+5*s),joint='curve')
for Q in ROOTS: 
    for i,(a,b) in enumerate(zip(Q,Q[1:])): d.line([P(*a),P(*b)],fill=(104,78,52),width=11-3*i)
x,y=P(*TRUNK[0]); r=TRUNK[1]*S; d.ellipse([x-r,y-r,x+r,y+r],fill=(66,50,36),outline=(120,92,62),width=3)
for Q in (HOLE,NEW): d.polygon([P(*p) for p in Q],fill=(214,224,214))
im=glow(im,[(*P(x,z),5+l*2.2,min(1,.35+l/12)) for x,z,l,g in C],7); d=ImageDraw.Draw(im)
for x,z,l,g in C:
    a,b=P(x,z); r=1.3+l*(.55 if g else .8); d.ellipse([a-r,b-r,a+r,b+r],fill=(150,235,255) if g else (90,200,240))
x,y=P(-21,24); d.ellipse([x-6,y-6,x+6,y+6],fill=(230,90,40)); d.text((x+10,y-8),'you wake here',font=F(17,1),fill=(255,170,120))
d.text(P(26,560),'the fall',font=F(17,1),fill=(40,60,60)); a,b=P(-205,650); d.text((a-10,b),'the great trunk',font=F(17,1),fill=(235,205,170))
for n,s,Q in SEAMS: a,b=P(*Q[len(Q)*2//3]); d.text((a+12,b+8),n[3:],font=F(15),fill=(190,200,215))
for n,w,l,Q in RIBS: a,b=P(*Q[1]); d.text((a-30,b-8),'fold, %d m low'%l,font=F(14),fill=(28,30,36))
d.text((24,16),'The roof from below: a plan, not a picture of the game',font=F(24,1),fill=(240,240,240))
d.text((24,48),f'{len(C)} clusters, {len(GREAT)} great ones (today: 1,265, none great)   pale: a fold that hangs   black: a crack   brown: a root',font=F(16),fill=(205,210,220))
d.line([(24,1262),(24+100*S,1262)],fill=(240,240,240),width=3); d.text((30,1238),'100 m',font=F(15),fill=(240,240,240))
im.save('plan_below.png')
# --- as the recruit sees it: eye over the wake ledge, the game's own look
W2,H2=1600,760; f=790; ey=(-21,48,19); pt=-0.155; 
def V(x,y,z):
    dx,dy,dz=x-ey[0],y-ey[1],z-ey[2]; c,s=math.cos(pt),math.sin(pt)
    zz=dz*c+dy*s; yy=dy*c-dz*s
    return None if zz<4 else (W2/2-dx*f/zz, H2/2-yy*f/zz, zz)
im=Image.new('RGB',(W2,H2),(16,22,34)); d=ImageDraw.Draw(im)
def low(x,z):
    h=0
    for n,w,l,Q in RIBS:
        m=min(math.hypot(x-a,z-b) for a,b in ribpts[n]); 
        if m<w: h=max(h,l*(.5+.5*math.cos(math.pi*m/w)))
    for (c,r,l) in DOMES:
        m=math.hypot(x-c[0],z-c[1]); 
        if m<r: h-=l*(.5+.5*math.cos(math.pi*m/r))
    return h
ribpts={n:along(Q,10) for n,w,l,Q in RIBS}
G=12; cells=[(x,z) for z in range(948,60,-G) for x in range(-600,600,G)]
for x,z in cells:
    if inside(x+G/2,z+G/2,HOLE): col=(200,215,205)
    elif inside(x+G/2,z+G/2,NEW): continue
    else:
        l=low(x+G/2,z+G/2); g=low(x+G/2,z)-low(x+G/2,z+G); k=max(.25,min(2.4,1+l*.05+g*.55))*max(.5,1.25-z/1500); col=(int(34*k),int(42*k),int(60*k))
    q=[V(a,135-low(a,b),b) for a,b in ((x,z),(x+G,z),(x+G,z+G),(x,z+G))]
    if all(q): d.polygon([(a,b) for a,b,_ in q],fill=col)
for n,s,Q in SEAMS:
    q=[V(a,135-low(a,b),b) for a,b in along(Q,6)]
    for a,b in zip(q,q[1:]):
        if a and b: d.line([a[:2],b[:2]],fill=(5,7,12),width=max(1,int(2600*s/a[2]/2)))
for Q in ROOTS:
    q=[V(a,133-low(a,b),b) for a,b in along(Q,8)]
    for i,(a,b) in enumerate(zip(q,q[1:])): d.line([a[:2],b[:2]],fill=(74,56,40),width=max(2,int(4200*(1-.7*i/len(q))/a[2])))
t=[(V(-250+s*r,y,640)[:2]) for s,rr in ((1,[(0,95),(40,78),(75,64),(100,72),(120,80),(135,84)]),(-1,[(135,84),(120,80),(100,72),(75,64),(40,78),(0,95)])) for y,r in rr]
d.polygon(t,fill=(46,38,32))
a,b=V(18,135,586)[:2],V(-18,0,586)[:2]; d.polygon([a,(b[0],a[1]),(b[0]+4,b[1]),(a[0]-4,b[1])],fill=(190,214,235))
def shape(c):
    x,z,l,g=c; y=135-low(x,z); a=V(x,y,z); b=V(x,y-l,z); return a,b
vis=[(c,*shape(c)) for c in sorted(C,key=lambda c:-c[1])]
vis=[v for v in vis if v[1] and v[2]]
im=glow(im,[(a[0],(a[1]+b[1])/2,max(3,1.5*abs(b[1]-a[1])),.9 if c[3] else .5) for c,a,b in vis],9); d=ImageDraw.Draw(im)
for c,a,b in vis:
    h=b[1]-a[1]; w=max(1,h*.17); d.polygon([(a[0]-w,a[1]),(a[0]+w,a[1]),(b[0]+w*.4,b[1]-h*.25),(b[0],b[1]),(b[0]-w,b[1]-h*.35)],fill=(150,235,255) if c[3] else (80,190,235))
# floor
q=V(0,0,955)[1]; d.rectangle([0,int(q),W2,H2],fill=(14,40,44)); d.polygon([a for a in [V(60,0,586)[:2],V(-60,0,586)[:2],V(-160,0,120)[:2],V(120,0,120)[:2]]],fill=(18,64,92))
d.polygon([V(18,135,586)[:2],(V(-18,0,586)[0],V(18,135,586)[1]),V(-18,0,586)[:2],V(18,0,586)[:2]],fill=(190,214,235))
d.polygon(t,fill=(46,38,32))
d.text((20,H2-60),'The same plan from the wake ledge, with the game\'s own look. A drawing: shapes and places, not the finish.',font=F(18,1),fill=(230,235,240))
d.text((20,H2-34),'The walls, trees and hanging roots are left out.',font=F(16),fill=(190,200,210))
im.save('plan_wake.png'); print(len(C),'clusters')
