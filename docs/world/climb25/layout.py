#!/usr/bin/env python3
"""The one-minute climb's layout, checked and drawn. Metres on the map; z grows toward the fall.
   python3 layout.py            prints the table and the faults, writes side.png and plan.png here."""
import math, os
HERE = os.path.dirname(os.path.abspath(__file__))
# name, x, z, top, radius
BURSTS = {
 'start': ('shore plate', 17.59, 574.10, 0.37, 2.27),
 'stones': [
  ('A1', 10.4, 576.0, 1.9, 3.1), ('A2', 2.0, 574.6, 3.4, 3.3), ('A3', -6.4, 576.2, 4.9, 3.0),
  ('R0', -16.0, 572.5, 6.4, 5.6),
  ('R1', -24.6, 563.0, 46.0, 5.8),
  ('B1', -23.6, 552.2, 47.5, 3.2), ('B2', -17.0, 546.6, 49.0, 3.5), ('B3', -8.2, 546.8, 50.5, 3.0),
  ('R2', 2.8, 544.6, 52.0, 6.0),
  ('R3', 21.9, 546.0, 102.0, 6.0),
  ('C1', 23.2, 557.2, 103.5, 3.3), ('C2', 18.2, 564.4, 105.0, 3.2), ('C3', 9.6, 566.6, 106.5, 3.5),
  ('R4', -1.4, 563.3, 108.0, 6.0),
  ('R5', -9.8, 554.0, 152.0, 5.4),
  ('D1', -9.4, 543.6, 153.5, 3.1), ('D2', -14.6, 537.8, 155.0, 3.4), ('D3', -21.6, 542.6, 156.5, 3.0),
  ('R6', -21.2, 552.0, 158.0, 5.2),
 ]}
# name, x, z, half, from, to, seconds
SLABS = [('S1', -16.0, 564.4, 2.2, 6.4, 46.0, 3.0), ('S2', 12.0, 545.3, 3.0, 52.0, 102.0, 8.8),
         ('S3', -1.4, 554.7, 2.4, 108.0, 152.0, 3.3), ('S4', -22.5, 559.8, 2.4, 158.0, 190.0, 6.8)]
ORDER = ['start','A1','A2','A3','R0','S1','R1','B1','B2','B3','R2','S2','R3','C1','C2','C3','R4','S3','R5','D1','D2','D3','R6','S4','lid']
FALL = dict(x=(-18.0, 22.0), front=586.0)
# the hole's rim as solid (rent::FALL_TORN, a few of its points are enough here), metres
import re
src = open(os.path.join(HERE, '../../../crates/sim/src/underfall/rent.rs')).read()
torn = src[src.index('pub const FALL_TORN'):]; torn = torn[:torn.index('];')]
RIM = [(int(a)/100, int(b)/100) for a, b in re.findall(r'\((-?\d+), (\d+)\)', torn)]
S = {s[0]: s[1:] for s in BURSTS['stones']}; S['start'] = BURSTS['start'][1:]
SL = {s[0]: s[1:] for s in SLABS}

def inside(p, poly):
    r = False
    for (ax, az), (bx, bz) in zip(poly, poly[1:] + poly[:1]):
        if (az > p[1]) != (bz > p[1]) and p[0] < ax + (bx-ax)*(p[1]-az)/(bz-az): r = not r
    return r
def seg(p, a, b):
    dx, dz = b[0]-a[0], b[1]-a[1]
    t = max(0, min(1, ((p[0]-a[0])*dx+(p[1]-a[1])*dz)/(dx*dx+dz*dz)))
    return math.hypot(p[0]-a[0]-t*dx, p[1]-a[1]-t*dz)
def rim(p): return min(seg(p, a, b) for a, b in zip(RIM, RIM[1:]+RIM[:1])) * (1 if inside(p, RIM) else -1)
def box_gap(x, z, r, sx, sz, h): return math.hypot(max(abs(x-sx)-h, 0), max(abs(z-sz)-h, 0)) - r

def hop(a, b):
    xa, za, ta, ra = S[a]; xb, zb, tb, rb = S[b]
    return math.hypot(xa-xb, za-zb) - ra - rb, tb - ta

faults, rows = [], []
for a, b in zip(ORDER, ORDER[1:]):
    if a in S and b in S:
        g, up = hop(a, b); rows.append(f'hop {a}->{b}: gap {g:.2f} rise {up:.2f}')
        if not (0.5 <= g <= 2.5) or up > 1.61: faults.append(rows[-1])
    elif b in SL:
        x, z, h, lo, hi, _ = SL[b]; sx, sz, t, r = S[a]
        g = box_gap(sx, sz, r, x, z, h); rows.append(f'onto {b} from {a}: gap {g:.2f} rise {lo-t:.2f}')
        if not (-0.05 <= g <= 1.0) or abs(lo-t) > 0.01: faults.append(rows[-1])
    elif a in SL and b in S:
        x, z, h, lo, hi, _ = SL[a]; sx, sz, t, r = S[b]
        g = box_gap(sx, sz, r, x, z, h); rows.append(f'off {a} to {b}: gap {g:.2f} rise {t-hi:.2f}')
        if not (-0.05 <= g <= 1.0) or abs(hi-t) > 0.01: faults.append(rows[-1])
    else:
        x, z, h, lo, hi, _ = SL[a]; g = rim((x-h, z)); rows.append(f'off {a} to the lid: rim {g:.2f} m from its west edge')
names = [n for n in S if n != 'start']
for i, a in enumerate(names):
    x, z, t, r = S[a]
    if z + r > FALL['front'] - 4: faults.append(f'{a} within 4 m of the water')
    for n, (sx, sz, h, lo, hi, _) in SL.items():
        if lo - 1.5 < t - 0.01 < hi + 3 and abs(t-lo) > 0.1 and abs(t-hi) > 0.1 and box_gap(x, z, r, sx, sz, h) < 0.8:
            faults.append(f'{a} in {n}\'s way')
    if t > 134 and rim((x, z)) < r - 0.05: faults.append(f'{a} over the rim: {rim((x,z)):.2f} m from it, radius {r}')
    for b in names[i+1:]:
        xb, zb, tb, rb = S[b]
        d = math.hypot(x-xb, z-zb) - r - rb
        if d < 0 and abs(t-tb) < 6: faults.append(f'{a} and {b} overlap {d:.2f}, {abs(t-tb):.1f} m apart in height')
        k = ORDER.index(a) - ORDER.index(b)
        if abs(k) > 1 and abs(t-tb) < 4 and d < 6: faults.append(f'{b} in reach of {a}: {d:.2f} m')
for n, (x, z, h, lo, hi, _) in SL.items():
    if hi > 134 and min(rim((x+i*h, z+j*h)) for i in (-1, 1) for j in (-1, 1)) < -0.05: faults.append(f'{n} hits the rim')
if __name__ == '__main__':
    print('| name | x | z | top | across |\n|---|---|---|---|---|')
    for n in ORDER:
        if n in S: x, z, t, r = S[n]; print(f'| {n} | {x} | {z} | {t} | {2*r:.1f} |')
        elif n in SL: x, z, h, lo, hi, s = SL[n]; print(f'| {n} (slab) | {x} | {z} | {lo} to {hi} | {2*h:.1f} square, {s} s |')
    print('\n'.join(rows)); print('FAULTS:', faults or 'none')
    from PIL import Image, ImageDraw
    def col(t):
        k = t/190; return (int(40+210*k), int(90+120*k), int(170-90*k))
    def page(w, h, title):
        im = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black'); return im, d
    def mid(d, p, t, fill='black'):
        w = d.textlength(t); d.text((p[0]-w/2, p[1]-6), t, fill=fill)
    # from above: the fall up the page
    K = 10; im, d = page(780, 1010, 'from above (the fall is up the page; dashed: the hole rim, 135-190 m)')
    P = lambda x, z: ((x+44)*K, (594-z)*K)
    d.rectangle([P(FALL['x'][0], 590), P(FALL['x'][1], 586)], fill=(130,190,255)); mid(d, P(2, 588), 'the great fall, face z 586')
    for i, (a, b) in enumerate(zip(RIM, RIM[1:]+RIM[:1])):
        if i % 2 == 0: d.line([P(*a), P(*b)], fill='black', width=2)
    for n in ORDER:
        if n in S:
            x, z, t, r = S[n]; d.ellipse([P(x-r, z+r), P(x+r, z-r)], outline=col(t), width=4); mid(d, P(x, z), f'{n} {t:g}')
    for n, (x, z, h, lo, hi, _) in SL.items():
        d.rectangle([P(x-h, z+h), P(x+h, z-h)], outline=(220,0,0), width=2); mid(d, P(x, z), f'{n}', (200,0,0)); mid(d, P(x, z-1.3), f'{lo:g}-{hi:g}', (200,0,0))
    d.line([P(-40, 498), P(-30, 498)], fill='black', width=4); mid(d, P(-35, 500), '10 m')
    im.save(os.path.join(HERE, 'plan.png'))
    # side on, from the east: z across, height up
    K, KY = 9, 5; im, d = page(900, 1030, 'side on from the east (z across, the fall to the right; height up, stretched x0.55)')
    P = lambda z, y: ((z-494)*K, 980-y*KY)
    d.line([P(494, 0), P(594, 0)], fill=(40,110,200), width=3); mid(d, P(505, 3), 'the lake, 0 m')
    d.rectangle([P(586, 190), P(590, 0)], fill=(130,190,255)); mid(d, P(588, 90), 'fall')
    d.line([P(496, 134.7), P(504, 134.7)], fill='black', width=4); d.line([P(504, 134.7), P(504, 190)], fill='black', width=4); d.line([P(504, 190), P(512, 190)], fill='black', width=4)
    mid(d, P(515, 131), "roof underside 135 m, the shaft above"); d.line([P(584, 190), P(590, 190)], fill='black', width=4); mid(d, P(575, 193), 'lid top 190 m')
    pts = []
    for n in ORDER:
        if n in S:
            x, z, t, r = S[n]; d.rectangle([P(z-r, t), P(z+r, t-1.2)], outline=col(t), width=3); mid(d, P(z, t+1.6), n); pts.append(P(z, t))
        elif n in SL:
            x, z, h, lo, hi, s = SL[n]
            for e in (z-h, z+h):
                for y in range(int(lo), int(hi), 4): d.line([P(e, y), P(e, min(y+2, hi))], fill=(220,0,0))
            mid(d, P(z, (lo+hi)/2), f'{n} {hi-lo:.0f} m {s} s', (200,0,0)); pts += [P(z, lo), P(z, hi)]
    d.line(pts, fill=(160,160,160))
    d.line([P(500, -6), P(520, -6)], fill='black', width=4); mid(d, P(510, -9), '20 m')
    for y in range(0, 191, 20): mid(d, P(496, y), f'{y}', (90,90,90))
    im.save(os.path.join(HERE, 'side.png'))
