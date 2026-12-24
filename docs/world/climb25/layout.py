#!/usr/bin/env python3
"""The one-minute climb's layout, checked and drawn. Metres on the map; z grows toward the fall.
   python3 layout.py            prints the table and the faults, writes side.png and plan.png here."""
import math, os
HERE = os.path.dirname(os.path.abspath(__file__))
# Everything is read from the shipped table, `crates/sim/src/underfall/seam.rs`.
import re
_seam = open(os.path.join(HERE, '../../../crates/sim/src/underfall/seam.rs')).read()
_i = lambda v: [int(x) for x in v]
RESTS = [_i(m) for m in re.findall(r'rest\(\((-?\d+), (\d+)\), (\d+), (\d+),', _seam)]
SL = [_i(m) for m in re.findall(r'slab\(\((-?\d+), (\d+)\), (\d+), (\d+), (\d+), (\d+)\)', _seam)]
STONES = []
for m in re.finditer(r'(disc|long)\(\((-?\d+), (\d+)\), (\d+), (\([^)]*\)|\d+), \d+\),\s*// (\w+)', _seam):
    kind, x, z, top, shape, name = m.groups()
    sh = _i(re.findall(r'\d+', shape))
    STONES.append((name, int(x)/100, int(z)/100, int(top)/100, sh[0]/100, sh[1]/100 if kind == 'long' else 0, sh[2]/1000 if kind == 'long' else 0))
STONES.insert(0, ('A1', -7.85, 537.21, 2.45, 3.2, 0, 0))
FALL = dict(x=(-18.0, 22.0), front=586.0)
# the hole's rim as solid (rent::FALL_TORN, a few of its points are enough here), metres
import re
src = open(os.path.join(HERE, '../../../crates/sim/src/underfall/rent.rs')).read()
torn = src[src.index('pub const FALL_TORN'):]; torn = torn[:torn.index('];')]
RIM = [(int(a)/100, int(b)/100) for a, b in re.findall(r'\((-?\d+), (\d+)\)', torn)]
def outline(x, z, half, wide, yaw):
    if not wide: return [(x+half*math.cos(a*math.tau/48), z+half*math.sin(a*math.tau/48)) for a in range(49)]
    c, q = math.cos(yaw*math.tau), math.sin(yaw*math.tau)
    p = [(x+c*u-q*v, z+q*u+c*v) for u, v in ((half, wide), (-half, wide), (-half, -wide), (half, -wide))]
    return p + p[:1]
from PIL import Image, ImageDraw
def col(t):
    k = t/190; return (int(40+210*k), int(90+120*k), int(170-90*k))
def page(w, h, title):
    im = Image.new('RGB', (w, h), 'white'); d = ImageDraw.Draw(im); d.text((10, 8), title, fill='black'); return im, d
def mid(d, p, t, fill='black'):
    w = d.textlength(t); d.text((p[0]-w/2, p[1]-6), t, fill=fill)
def zx(st):  # the stone's reach along x and z
    p = outline(st[1], st[2], st[4], st[5], st[6]); return (min(v[0] for v in p), max(v[0] for v in p)), (min(v[1] for v in p), max(v[1] for v in p))

# from above, the fall up the page
K = 10; im, d = page(780, 1040, 'from above, from seam.rs (the fall is up the page; dashed: the hole rim, 135-190 m)')
P = lambda x, z: ((x+44)*K, (594-z)*K)
d.rectangle([P(FALL['x'][0], 590), P(FALL['x'][1], 586)], fill=(130,190,255)); mid(d, P(2, 588), 'the great fall, face z 586')
for i, (a, b) in enumerate(zip(RIM, RIM[1:]+RIM[:1])):
    if i % 2 == 0: d.line([P(*a), P(*b)], fill='black', width=2)
for st in STONES:
    d.line([P(*v) for v in outline(st[1], st[2], st[4], st[5], st[6])], fill=col(st[3]), width=4); mid(d, P(st[1], st[2]), f'{st[0]} {st[3]:g}')
for i, (x, z, h, lo, rise, spd) in enumerate(SL):
    x, z, h = x/100, z/100, h/100
    d.rectangle([P(x-h, z+h), P(x+h, z-h)], outline=(220,0,0), width=2); mid(d, P(x, z), f'S{i+1}', (200,0,0)); mid(d, P(x, z-1.3), f'{lo/100:g}-{(lo+rise)/100:g}', (200,0,0))
d.ellipse([P(-4, 547), P(10, 533)], outline=(90,140,60), width=2); mid(d, P(3, 540), 'apron')
d.line([P(-40, 500), P(-30, 500)], fill='black', width=4); mid(d, P(-35, 502), '10 m')
im.save(os.path.join(HERE, 'plan.png'))

# side on, the whole course at one scale each way: west on the left, height up
K = 6; im, d = page(520, 1260, 'side on from the pit (x across, height up, ONE scale, from seam.rs)')
P = lambda x, y: ((x+44)*K + 20, 1200 - y*K)
d.line([P(-44, 0), P(34, 0)], fill=(40,110,200), width=3); mid(d, P(20, -3), 'the lake, 0 m')
d.line([P(-44, 134.7), P(-37, 134.7)], fill='black', width=4); d.line([P(-37, 134.7), P(-37, 190)], fill='black', width=4); d.line([P(-44, 190), P(-27, 190)], fill='black', width=4)
mid(d, P(-24, 133), "roof underside 135 m"); mid(d, P(-33, 193), 'lid top 190 m')
for st in STONES:
    (lo, hi), _ = zx(st); d.rectangle([P(lo, st[3]), P(hi, st[3]-1.2)], outline=col(st[3]), width=2)
    if st[0][0] == 'R': mid(d, P(st[1], st[3]+2.5), f'{st[0]} {st[3]:g} m')
for i, (x, z, h, lo, rise, spd) in enumerate(SL):
    x, h, lo, rise = x/100, h/100, lo/100, rise/100
    for e in (x-h, x+h):
        y = lo
        while y < lo+rise: d.line([P(e, y), P(e, min(y+2, lo+rise))], fill=(220,0,0)); y += 4
    mid(d, P(x, lo+rise/2), f'S{i+1} {rise:.0f} m', (200,0,0))
for y in range(0, 191, 20): mid(d, (12, 1200 - y*K), f'{y}', (90,90,90))
d.line([P(14, 180), P(24, 180)], fill='black', width=4); mid(d, P(19, 183), '10 m')
im.save(os.path.join(HERE, 'side.png'))
