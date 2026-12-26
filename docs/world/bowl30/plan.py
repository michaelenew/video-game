"""The bowl over the Underfall, on paper: its table, its checks, its drawing.
python3 docs/world/bowl30/plan.py [pit scan]   (map metres; x, z as the pit's)
"""
import math, sys
from PIL import Image, ImageDraw, ImageFont
# --- the table -------------------------------------------------------------
FLOOR = 190
FALL_HOLE = [(7,584),(-7,584),(-17,581),(-24,568),(-28,548),(-26,538),(-38,522),(-30,508),(-12,500),(8,498),(26,504),(30,520),(22,536),(26,549),(24,568),(17,581)]
NEW_HOLE = [(-84,67),(-83,45),(-79,18),(-70,-4),(-56,-16),(-38,-22),(-20,-18),(-6,-6),(4,14),(11,40),(15,64),(16,78),(-8,74),(-34,86),(-60,80)]
WRECK = (-34,34); EXIT = (-24,574); PEAK = [(-380,543,48),(-376,603,35)]
# the floor's edge (foot of the ridges) and the crest
FOOT = [(0,-190),(-130,-190),(-260,-130),(-350,-10),(-385,130),(-375,270),(-400,400),(-440,520),(-420,660),(-330,760),(-230,810),(-120,850),(20,845),(150,830),(270,770),(350,660),(385,520),(370,400),(395,300),(365,170),(290,30),(170,-110)]
CREST = [(10,-285,48),(-170,-275,66),(-340,-190,52),(-450,-40,70),(-480,130,58),(-460,275,44),(-500,410,62),(-545,560,75),(-520,740,55),(-400,870,68),(-262,905,30),(-140,960,74),(30,945,58),(190,930,80),(350,850,60),(460,700,72),(490,540,56),(475,410,46),(480,318,22),(470,190,50),(390,0,74),(230,-200,60)]
RIVER = [(-262,960),(-250,880),(-205,810),(-130,765),(-60,740),(10,715),(38,670),(18,625),(0,586)]
TRAIL = [(560,335),(480,318),(400,335),(300,372),(190,392),(90,385)]          # over the east saddle to where the tail comes up
RUN   = [(90,385),(10,372),(-70,335),(-130,270),(-150,190),(-128,115),(-85,62),(-34,30)]
BODY  = [(-34,30),(0,-30),(-25,-95),(-100,-128),(-190,-100),(-262,-20),(-300,90),(-305,210),(-300,320),(-315,420),(-355,505)]
CAMP = (-52,592)
GROVES = [(150,300,55),(230,470,60),(-30,270,38),(-215,270,34),(60,110,45),(170,60,50),(-215,20,38),(-60,-160,28),(240,180,55),(120,560,45),(210,660,60),(-150,690,40),(-250,420,40),(60,470,30),(100,760,40)]
KNOLLS = [(35,300,16,5),(-60,200,20,6),(300,560,30,9),(120,200,24,7),(-240,170,18,6),(90,640,22,6),(-10,130,14,4)]
SHELF = [("tower",-126,612),("tumble",-90,560),("great bones",-204,556),("thicket",-188,602),("ring",-148,632),("seep",-112,462),("bones by the hole",-112,80),("quarrel",-248,520),("quarrel",-56,182),("quarrel",-236,348),("carpet",-192,246)]
# --- sums --------------------------------------------------------------------
def smooth(p, n=24):
    q=[p[0]]+p+[p[-1]]; out=[]
    for i in range(1,len(q)-2):
        a,b,c,d=q[i-1:i+3]
        for k in range(n):
            t=k/n; out.append(tuple(.5*((2*b[j])+(-a[j]+c[j])*t+(2*a[j]-5*b[j]+4*c[j]-d[j])*t*t+(-a[j]+3*b[j]-3*c[j]+d[j])*t**3) for j in(0,1)))
    return out+[p[-1]]
def length(p): return sum(math.dist(a,b) for a,b in zip(p,p[1:]))
def tight(p):
    best=1e9
    for i in range(12,len(p)-12,3):
        a,b,c=p[i-12],p[i],p[i+12]; s=abs((b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]))/2
        if s>1e-6: best=min(best,math.dist(a,b)*math.dist(b,c)*math.dist(a,c)/(4*s))
    return best
def area(p): return abs(sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(p,p[1:]+p[:1])))/2
def near(p,q): return min(math.dist(a,b) for a in p for b in q)
river,trail,run,body=map(smooth,(RIVER,TRAIL,RUN,BODY))
foot=smooth(FOOT+FOOT[:1]); crest=smooth([c[:2] for c in CREST]+[CREST[0][:2]])
print("floor %.2f km2, crest to crest %.2f km2, crest x %d..%d z %d..%d"%(area(foot)/1e6,area(crest)/1e6,min(c[0] for c in CREST),max(c[0] for c in CREST),min(c[1] for c in CREST),max(c[1] for c in CREST)))
for n,p in(("river",river),("trail",trail),("run",run),("body",body)): print("%-6s %4d m, tightest turn %3d m"%(n,length(p),tight(p)))
print("run to body, past the first 120 m: %d m"%near(run[:-40],body[60:]))
for n,x,z in SHELF: print("  %-18s run %3d body %3d m"%(n,near(run,[(x,z)]),near(body,[(x,z)])))
for g in GROVES: 
    d=min(near(run,[g[:2]]),near(trail,[g[:2]]))-g[2]
    if d<8: print("  grove",g[:2],"edge to the cart's line %d m"%d)
print("fall hole to new hole %d m; climb out to the fall's lip %d m"%(near(FALL_HOLE,NEW_HOLE),math.dist(EXIT,(0,584))))
# --- the drawing -------------------------------------------------------------
S=1.0; X0,Z0,X1,Z1=-760,-330,760,1010; TOP=70; W,H=int((X1-X0)*S),int((Z1-Z0)*S)+TOP+350
im=Image.new("RGB",(W,H),(236,231,218)); d=ImageDraw.Draw(im,"RGBA")
F=lambda s,b=0: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf"%("-Bold" if b else ""),s)
P=lambda p:((p[0]-X0)*S,(Z1-p[1])*S+TOP)
L=lambda pts,c,w: d.line([P(p) for p in pts],fill=c,width=w,joint="curve")
C=lambda x,z,r,c,o=None,w=1: d.ellipse([*P((x-r,z+r)),*P((x+r,z-r))],fill=c,outline=o,width=w)
def T(x,z,s,f=15,c=(30,30,30),b=0,a="lm"): d.text(P((x,z)),s,font=F(f,b),fill=c,anchor=a,stroke_width=3,stroke_fill=(255,255,255,215))
d.polygon([P(p) for p in crest],fill=(176,162,136)); 
d.polygon([P(p) for p in foot],fill=(170,192,134))
for x,z,r in GROVES: C(x,z,r,(88,128,76,190))
for x,z,r,h in KNOLLS: C(x,z,r,(150,146,120),(110,105,85))
for x,z,h in CREST:
    C(x,z,34,(140,124,100,170)); T(x,z,"+%d"%h,12,(60,45,30),0,"mm")
for x,z,r in PEAK: C(x,z,r,(112,98,112),(60,50,60),2)
if len(sys.argv)>1:
    g={}
    for l in open(sys.argv[1]):
        x,z,h=l.split(); g[int(x),int(z)]=float(h)
    st=[(0,300)];seen={(0,300)}
    while st:
        x,z=st.pop()
        for e in((10,0),(-10,0),(0,10),(0,-10)):
            n=(x+e[0],z+e[1])
            if n in seen or n not in g or g[n]>135 or n[1]>960: continue
            seen.add(n);st.append(n)
    for x,z in seen:
        for e in((10,0),(-10,0),(0,10),(0,-10)):
            if (x+e[0],z+e[1]) not in seen: 
                q=P((x+e[0]/2,z+e[1]/2)); d.ellipse([q[0]-2,q[1]-2,q[0]+2,q[1]+2],fill=(40,60,150))
L(river,(70,130,190),14)
lane=[run[0]]; 
for p in run[1:]:
    lane.append(p)
    if length(lane)>=300: break
L(lane,(250,225,150,150),40)
L(trail,(120,78,44),18); L(run,(200,90,30),9); L(body,(120,20,40),20); L(body,(190,70,70),6)
for h in(FALL_HOLE,NEW_HOLE): d.polygon([P(p) for p in h],fill=(20,24,40),outline=(0,0,0))
for n,x,z in SHELF: C(x,z,5,(90,60,130))
C(*CAMP,9,(230,180,40),(90,60,0),2); C(*EXIT,5,(255,255,255),(0,0,0),2); C(*WRECK,5,(255,120,40),(0,0,0),2); C(*RUN[0],9,(200,90,30),(0,0,0),2)
T(45,535,"the fall's hole: the river goes down here; the climb comes out at its west rim",15,b=1)
T(40,25,"the new hole: the cart falls in, over the wreck",15,b=1)
T(-262,935,"+30",12,(60,45,30),0,"mm"); T(-95,905,"river, in over the north-west notch",14,(20,70,130)); T(300,420,"trail of torn ground",14,(100,55,20)); T(505,300,"the east saddle:",14,(100,55,20)); T(505,280,"trail in, road out",14,(100,55,20))
T(98,408,"the tail comes up",15,(170,60,10),1); T(-330,372,"cart's run: 549 m, the first",14,(170,60,10),1); T(-330,352,"300 m clear, 40 m wide (pale)",14,(170,60,10),1); T(-250,-60,"the body rises, on past the hole and round the west",15,(120,20,40),1)
T(-740,628,"the two-horned",14); T(-740,608,"mountain (there now):",14); T(-740,588,"its head end is under it",14); T(-95,628,"camp",14,(110,75,0),1)
T(-745,985,"",10)
d.text((16,12),"The place above the pit, from above. Up is out from the start (+z); right is +x. The square is 100 m.",font=F(19,1),fill=(20,20,20))
d.text((16,40),"Green: floor, 190 to 200 m over the lake.  Brown: ridges, crest height over the floor in metres.  Blue dots: the pit's own wall, 55 m below.  Dark green: trees.  Purple: the Shelf's things.",font=F(13),fill=(40,40,40))
d.rectangle([*P((560,-190)),*P((660,-290))],outline=(0,0,0),width=2)
# section along x -20, z -330..1010, 1:1
by=TOP+int((Z1-Z0)*S)+315; q=lambda z,y:((z-Z0)*W/(Z1-Z0), by-y*W/(Z1-Z0))
d.rectangle([0,by-315,W,H],fill=(250,248,242)); 
d.polygon([q(-330,135)]+[q(-330,215),q(-285,240),q(-230,215),q(-190,196),(q(-22,190))]+[q(-22,135)],fill=(150,130,100))
d.polygon([q(78,190),q(300,192),q(498,190),q(498,135),q(78,135)],fill=(150,130,100))
d.polygon([q(584,189),q(720,191),q(845,197),q(900,225),q(950,255),q(1010,235),q(1010,135),q(584,135)],fill=(150,130,100))
d.rectangle([*q(498,3),*q(1010,-3)],fill=(120,170,215)); d.line([q(586,189),q(588,0)],fill=(90,150,210),width=9); d.line([q(586,190),q(740,193)],fill=(70,130,190),width=4)
d.line([q(-140,135),q(-110,45),q(25,45),q(30,36),q(75,0),q(498,0)],fill=(60,60,60),width=3)
for z,y,s in((-270,262,"south ridge"),(25,205,"new hole"),(541,205,"fall's hole"),(905,262,"north ridge"),(300,205,"bowl floor, 190"),(300,60,"the pit")): d.text(q(z,y),s,font=F(13,1),fill=(20,20,20),anchor="mm")
d.text(q(300,162),"55 m of rock",font=F(13),fill=(255,255,255),anchor="mm")
d.text((16,by+18),"Cut through both along the middle, start at the left. Heights and lengths to one scale.",font=F(12),fill=(60,60,60))
im.save("plan.png")
