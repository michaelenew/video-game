import sys,collections
def hull(pts):
    pts=sorted(set(pts))
    if len(pts)<3:return pts
    def cr(o,a,b):return (a[0]-o[0])*(b[1]-o[1])-(a[1]-o[1])*(b[0]-o[0])
    lo=[]
    for p in pts:
        while len(lo)>=2 and cr(lo[-2],lo[-1],p)<=0:lo.pop()
        lo.append(p)
    up=[]
    for p in reversed(pts):
        while len(up)>=2 and cr(up[-2],up[-1],p)<=0:up.pop()
        up.append(p)
    return lo[:-1]+up[:-1]
def load(fn):
    fr=collections.defaultdict(list)
    for l in open(fn):
        k,i,rest=l.split(' ',2)
        c=[tuple(map(float,q.split(','))) for q in rest.strip().split(';') if q]
        fr[int(k)].append(c)
    return fr

from PIL import Image,ImageDraw
def draw(fn,out,title,frames=(0,2,4,6)):
    fr=load(fn)
    allp=[p for k in fr for c in fr[k] for p in c]
    xs=[p[0] for p in allp];ys=[p[1] for p in allp];zs=[p[2] for p in allp]
    x0,x1=min(xs),max(xs);z0,z1=min(zs),max(zs);y1=max(ys)
    s=int(900/(x1-x0+0.5))
    W=int((x1-x0)*s+40);Hs=int((y1+0.2)*s+24);Ht=int((z1-z0)*s+30)
    H=Hs*len(frames)+Ht+40
    im=Image.new('RGB',(W,H),'white');d=ImageDraw.Draw(im)
    d.text((5,3),title+f'  ({s} px/m)',fill='black')
    y=20
    for f in frames:
        oy=y+Hs-10
        d.line([(0,oy),(W,oy)],fill=(150,150,150))
        d.text((5,y+2),{8:'standing side',9:'reaching side'}.get(f,f'phase {f}/8 side'),fill='black')
        for c in fr[f]:
            h=hull([(round(p[0],3),round(p[1],3)) for p in c])
            d.polygon([(20+(p[0]-x0)*s,oy-p[1]*s) for p in h],fill=(190,215,205),outline=(30,50,80))
        y+=Hs
    oy=y+14
    d.text((5,y+2),'top view, phase 0',fill='black')
    for c in fr[frames[0]]:
        h=hull([(round(p[0],3),round(p[2],3)) for p in c])
        d.polygon([(20+(p[0]-x0)*s,oy+(p[1]-z0)*s) for p in h],fill=(225,200,170),outline=(90,50,20))
    im.save(out+'.png')
if __name__=='__main__':
    # python3 draw_parts.py IN.parts OUT TITLE [frames, e.g. 0,2,4,6]; with no
    # arguments, the previous spike's three pictures.
    if len(sys.argv)>=4:
        fs=tuple(int(x) for x in sys.argv[4].split(',')) if len(sys.argv)>4 else (0,2,4,6)
        draw(sys.argv[1],sys.argv[2],sys.argv[3],fs)
    else:
        for n,t in [('fa_adult','(a) wader adult'),('fa_young','(a) wader young'),('fb_ambusher','(b) ambusher')]:
            draw(n+'.parts',n,t)
