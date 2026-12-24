"""Draw kinds before and after a change to the builder, one scale a kind.

    ./target/release/breedcheck bred all > before.txt      (the old build)
    ./target/release/breedcheck bred all > after.txt       (the new one)
    python3 scripts/bred-before-after.py . before.txt after.txt 7,24,17 out.png

A row is the side view, the front three-quarter and the rear three-quarter of
the boxes a blow is tested against, at rest. A last argument: `flat` draws them black,
`at` at one scale, the size they are on a screen at 15 m (`at-flat` the same in black), and `area` prints the
area there is to hit from the side and from ahead, `sheet` puts every kind on one page, each at its
own scale, before over after. It reads the dump `scripts/bred-sheet.py` does."""
import sys,importlib.util,numpy as np
from PIL import Image,ImageDraw
sys.dont_write_bytecode=True
R=sys.argv[1]; a,b,rows,out=sys.argv[2],sys.argv[3],[int(x) for x in sys.argv[4].split(',')],sys.argv[5]
mode=sys.argv[6] if len(sys.argv)>6 else ''
sil=mode.endswith('flat')
av=sys.argv; sys.argv=av[:1]
sp=importlib.util.spec_from_file_location('bs',R+'/scripts/breed-sheet.py'); bs=importlib.util.module_from_spec(sp); sp.loader.exec_module(bs); sys.argv=av
def load(p):
    d={};cur=None
    for l in open(p):
        if l.startswith('creature'): cur=int(l.split()[2]); d[cur]=[]
        elif l.startswith('obox') and cur is not None:
            t=l.split(); n=len(t)-9
            d[cur].append((t[1],' '.join(t[2:n]),*map(float,t[n:])))
    return d
FACES=[(0,1,3,2),(4,5,7,6),(0,1,5,4),(2,3,7,6),(0,2,6,4),(1,3,7,5)]
def view(boxes,yaw,tilt,W,H,scale,cx,gy):
    img=np.full((H,W,3),244,np.uint8); z=np.full((H,W),-1e9)
    ca,sa=np.cos(np.radians(yaw)),np.sin(np.radians(yaw)); ct,st=np.cos(np.radians(tilt)),np.sin(np.radians(tilt))
    for b in boxes:
        P=np.array(bs.corners(b)); x,y,w=P[:,0],P[:,1],P[:,2]
        X=x*ca+w*sa; D=-x*sa+w*ca; Y=y*ct-D*st*1.0; Dp=D*ct+y*st
        S=np.stack([cx+X*scale,gy-Y*scale,Dp],1)
        nm=b[1]
        col=np.array((205,95,70) if nm.startswith(('head','jaw')) else (120,160,170) if nm in('frill','sail','shell','ridge') else (150,140,120) if '.' in nm else (185,165,130))
        cen=P.mean(0)
        for f in FACES:
            q=P[list(f)]; n=q.mean(0)-cen; n=n/(np.linalg.norm(n)+1e-9)
            k=0.62+0.38*max(0,n[1])+0.12*n[0]+0.12*n[2]
            if sil:k=.35;c=(30,30,40)
            else:c=np.clip(col*k,0,255)
            s=S[list(f)]
            for t in((0,1,2),(0,2,3)):
                A,B,C=s[t[0]],s[t[1]],s[t[2]]
                x0,x1=int(max(0,min(A[0],B[0],C[0]))),int(min(W-1,max(A[0],B[0],C[0])+1))
                y0,y1=int(max(0,min(A[1],B[1],C[1]))),int(min(H-1,max(A[1],B[1],C[1])+1))
                if x1<x0 or y1<y0: continue
                xx,yy=np.meshgrid(np.arange(x0,x1+1),np.arange(y0,y1+1))
                d=(B[0]-A[0])*(C[1]-A[1])-(C[0]-A[0])*(B[1]-A[1])
                if abs(d)<1e-9: continue
                u=((xx-A[0])*(C[1]-A[1])-(C[0]-A[0])*(yy-A[1]))/d; v=((B[0]-A[0])*(yy-A[1])-(xx-A[0])*(B[1]-A[1]))/d
                zz=A[2]+u*(B[2]-A[2])+v*(C[2]-A[2])
                m=(u>=0)&(v>=0)&(u+v<=1)&(zz>z[y0:y1+1,x0:x1+1])
                z[y0:y1+1,x0:x1+1][m]=zz[m]; img[y0:y1+1,x0:x1+1][m]=c
    return Image.fromarray(img)
A,B=load(a),load(b)
if mode.startswith("at"):
    # Every kind at one scale: as many pixels to a metre as a 1080-line screen
    # has at 15 m through the game's 57 degree field, seen from a little above.
    M=1080/2/np.tan(np.radians(28.5))/15
    W,H=460,420
    im=Image.new('RGB',(W*4,H*len(rows)),(244,244,244)); dr=ImageDraw.Draw(im)
    for r,k in enumerate(rows):
        for j,d in enumerate((A,B)):
            for i,(yw,tl) in enumerate(((0,6),(-50,10))):
                P=np.array([c for bx in d[k] for c in bs.corners(bx)]); mx=(P[:,0].max()+P[:,0].min())/2
                im.paste(view(d[k],yw,tl,W,H,M,W/2-mx*np.cos(np.radians(yw))*M,H-70),((j*2+i)*W,r*H))
        dr.text((8,r*H+8),f"kind {k}, 15 m, before",fill=(0,0,0)); dr.text((2*W+8,r*H+8),"after",fill=(0,0,0))
    im.save(out); sys.exit()
if mode=="area":
    # How much of it there is to hit: the area its boxes cover, looked at
    # straight from the side and from ahead, square metres.
    sil=True
    for k in rows:
        for what,d in (("before",A),("after",B)):
            for part in ("all","but the frill"):
                bx=[b for b in d[k] if not(part!="all" and b[1]=="frill")]
                ar=[(np.array(view(bx,yw,0,1400,1000,100,700,900))[:,:,0]<200).sum()/1e4 for yw in (0,-90)]
                print(f"kind {k} {what}, {part}: side {ar[0]:.2f} m2, front {ar[1]:.2f} m2")
    sys.exit()
if mode=="sheet":
    # One page: from ahead and to one side, before over after, four kinds a row.
    W,H,N=480,330,4
    im=Image.new('RGB',(W*N,2*H*((len(rows)+N-1)//N)),(244,244,244)); dr=ImageDraw.Draw(im)
    for r,k in enumerate(rows):
        x,y=r%N*W,r//N*2*H
        flat=lambda d:np.array([(c[0]*np.cos(np.radians(-40))+c[2]*np.sin(np.radians(-40)),c[1]) for bx in d[k] for c in bs.corners(bx)])
        P=np.concatenate((flat(A),flat(B))); lo,hi=P.min(0),P.max(0)
        sc=min(W*.86/(hi[0]-lo[0]),H*.66/(hi[1]-lo[1])); mx=(lo[0]+hi[0])/2
        Q=np.array([c for bx in B[k] for c in bs.corners(bx)]); long=Q[:,0].max()-Q[:,0].min()
        for j,d in enumerate((A,B)):
            im.paste(view(d[k],-40,14,W,H,sc,W/2-mx*sc,H-50),(x,y+j*H))
        dr.text((x+8,y+6),f"kind {k}, {long:.1f} m long: before",fill=(0,0,0)); dr.text((x+8,y+H+6),"after",fill=(0,0,0))
        dr.line((x,y,x,y+2*H),fill=(170,170,170)); dr.line((x,y,x+W,y),fill=(90,90,90),width=2)
    im.save(out); sys.exit()
W,H=620,400;V=((0,3),(-50,18),(130,18))
im=Image.new('RGB',(W*3,H*2*len(rows)),(244,244,244)); dr=ImageDraw.Draw(im)
for r,k in enumerate(rows):
    allp=np.array([c for bx in A[k]+B[k] for c in bs.corners(bx)]); ext=max(allp[:,0].max()-allp[:,0].min(),(allp[:,1].max())*1.5,1e-3)
    sc=W*.86/ext; mx=(allp[:,0].max()+allp[:,0].min())/2
    for j,d in enumerate((A,B)):
        for i,(yw,tl) in enumerate(V):
            c=np.cos(np.radians(yw)); 
            v=view(d[k],yw,tl,W,H,sc*(1 if i==0 else .9),W/2-mx*c*sc,H-(40 if i==0 else 120))
            im.paste(v,(i*W,(2*r+j)*H))
        dr.text((8,(2*r+j)*H+8),f"kind {k} {'BEFORE' if j==0 else 'AFTER'} ({len(d[k])} boxes)",fill=(0,0,0))
im.save(out)
