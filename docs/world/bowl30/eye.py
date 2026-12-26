"""Views of the bowl's height field from a standing eye (1.7 m).

    DUMP=/tmp/grid.f32 cargo run --release -p sim --example bowl_map -- -900 -600 900 1300 1.5
    python3 docs/world/bowl30/eye.py /tmp/grid.f32     (writes eye_*.png beside itself)
"""
import numpy as np, sys, math
from PIL import Image, ImageDraw
X0,Z0,X1,Z1,M=-900,-600,900,1300,1.5
W,H=int((X1-X0)/M),int((Z1-Z0)/M)
d=np.fromfile(sys.argv[1],'<f4'); h=d[:W*H].reshape(H,W); wet=d[W*H:].reshape(H,W)
gz,gx=np.gradient(h,M)
n=np.sqrt(gx**2+gz**2+1)
L=np.array([-.55,.62,.45]); L/=np.linalg.norm(L)  # x, up, z
light=np.clip((-gx*L[0]+L[1]-gz*L[2])/n,0,1)
steep=np.hypot(gx,gz)
def look(x,z,yaw,out,pitch=.06,fov=92):
    w,hh=900,420
    f=(w/2)/math.tan(math.radians(fov/2))
    def at(a,px,pz):
        i=np.clip(((px-X0)/M).astype(int),0,W-1); j=np.clip(((pz-Z0)/M).astype(int),0,H-1); return a[j,i]
    ey=float(at(h,np.array(x),np.array(z)))+1.7
    cols=np.arange(w)-w/2
    ang=np.arctan(cols/f)
    # yaw 0 = +x, pi/2 = +z; screen right is yaw minus
    dirs=yaw-ang
    img=np.zeros((hh,w,3))
    for r in range(hh): 
        t=r/hh; img[r,:]=(np.array([150,185,225])*(1-t)+np.array([215,225,235])*t)
    horizon=hh/2+f*math.tan(pitch)
    top=np.full(w,hh)
    t=1.0
    while t<1500:
        px=x+np.cos(dirs)*t; pz=z+np.sin(dirs)*t
        y=at(h,px,pz); s=at(light,px,pz); st=at(steep,px,pz); wa=at(wet,px,pz)
        dist=t*np.cos(ang)
        sy=np.clip((horizon-(y-ey)*f/dist).astype(int),0,hh)
        rock=np.clip((st-.95)/.4,0,1)[:,None]
        high=np.clip((y-60)/70,0,1)[:,None]
        col=np.array([96,128,62])*(1-rock)+np.array([140,126,108])*rock
        col=col*(1-high)+np.array([150,142,130])*high
        col=col*(.42+.9*s)[:,None]
        col=np.where((wa>0)[:,None],np.array([70,120,185]),col)
        fog=1-math.exp(-t/1900)
        col=col*(1-fog)+np.array([195,210,228])*fog
        for i in np.nonzero(sy<top)[0]:
            img[sy[i]:top[i],i]=col[i]
        top=np.minimum(top,sy)
        t+=max(.4,t*.004)
    im=Image.fromarray(np.clip(img,0,255).astype(np.uint8))
    if out: im.save(out)
    return im
if __name__=='__main__':
    import os
    here=os.path.dirname(os.path.abspath(__file__))
    to=lambda a,b:math.atan2(b[1]-a[1],b[0]-a[0])
    def one(name,x,z,yaw,pitch):
        look(x,z,yaw,os.path.join(here,name),pitch,fov=60)
    one('eye_climb_out.png',-24,574,math.radians(200),.0)
    one('eye_tail.png',-111,297,to((-111,297),(-150,190)),-.02)
    one('eye_saddle.png',500,320,to((500,320),(-60,330)),-.07)
