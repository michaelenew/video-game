# The roof as it stands in the game's own table, from below. Remake the table first:
#   ./scripts/cargo.sh run --release -p sim --example roof_table > docs/world/roof21/table.txt
import re
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops
src=open('../../../crates/sim/src/underfall/rent.rs').read()
def poly(n):
    b=src[src.index('pub const '+n+':'):]; b=b[:b.index('];')]
    return [(int(a),int(c)) for a,c in re.findall(r'\((-?\d+), (-?\d+)\)',b)]
NEW=poly('NEW_HOLE_BACK')+[(16,78)]+sorted([p for p in poly('FRONT') if -90<=p[0]<=20],reverse=True)
C,X,L,Q,G=[],[],{},{},{}
for l in open('table.txt'):
    f=l.split()
    if f[0]=='C': C.append(tuple(map(int,f[1:4])))
    if f[0]=='L': L.setdefault(f[1],[]).append((int(f[2])/100,int(f[3])/100,int(f[4])/100))
    if f[0]=='R': Q.setdefault(f[1],[]).append((int(f[2]),int(f[3]),int(f[4])/100))
    if f[0]=='G': G[int(f[1]),int(f[2])]=(int(f[3]),int(f[4]))
S=1.3; W,H=1500,1290
P=lambda x,z:(W/2-x*S,1250-z*S)
im=Image.new('RGB',(W,H),(20,24,30)); d=ImageDraw.Draw(im)
for (x,z),(l,h) in G.items():
    r=G.get((x+12,z),(l,h))[0]; u=G.get((x,z+12),(l,h))[0]
    k=1+(-l)/1900+((l-r)+(l-u)*.4)/520
    c=(58,54,48) if h>=134 else tuple(max(0,min(255,int(v*max(.35,min(2.5,k))))) for v in (46,54,72))
    a,b=P(x,z); d.rectangle([a-12*S-1,b-12*S-1,a,b],fill=c)
for p in L.values():
    for a,b in zip(p,p[1:]): d.line([P(*a[:2]),P(*b[:2])],fill=(6,7,10),width=max(1,round(a[2]*S)))
x,y=P(-250,640); r=84*S; d.ellipse([x-r,y-r,x+r,y+r],fill=(66,50,36),outline=(120,92,62),width=3)
for p in Q.values():
    for a,b in zip(p,p[1:]): d.line([P(*a[:2]),P(*b[:2])],fill=(118,88,58),width=max(2,round(a[2]*S*1.4)))
for p in (poly('FALL_HOLE'),NEW): d.polygon([P(*q) for q in p],fill=(214,224,214))
g=Image.new('RGB',im.size); e=ImageDraw.Draw(g)
for x,z,s in C:
    a,b=P(x,z); r=5+2.4*s; e.ellipse([a-r,b-r,a+r,b+r],fill=(18,int(70+9*s),int(105+9*s)))
im=ImageChops.add(im,g.filter(ImageFilter.GaussianBlur(7))); d=ImageDraw.Draw(im)
for x,z,s in C:
    a,b=P(x,z); r=1.4+.55*s; d.ellipse([a-r,b-r,a+r,b+r],fill=(165,238,255) if s>4 else (95,205,240))
F=lambda n,b=0: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),n)
x,y=P(-21,24); d.ellipse([x-6,y-6,x+6,y+6],fill=(230,90,40)); d.text((x+10,y-9),'you wake here',font=F(17,1),fill=(200,70,20))
def t(x,z,s,c=(225,230,235)): d.text(P(x,z),s,font=F(16,1),fill=c)
t(18,556,'the fall',(40,60,60)); t(-196,650,'the great trunk',(235,205,170)); t(-6,312,'   the greatest: 18 m'); t(470,300,'mountain'); t(-330,300,'mountain')
d.rectangle([0,0,W,78],fill=(20,24,30)); d.text((24,12),'The roof from below, from the game\'s own table',font=F(24,1),fill=(240,240,240))
d.text((24,46),f'{len(C)} clusters, 7 great (were 1,265, none great).  Black: a crack.  Pale: rock that hangs.  Brown: roots of the trunk.',font=F(16),fill=(205,210,220))
d.line([(24,1262),(24+100*S,1262)],fill=(240,240,240),width=3); d.text((30,1238),'100 m',font=F(15),fill=(240,240,240))
im.save('plan_below.png')
