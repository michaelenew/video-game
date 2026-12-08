"""A contact sheet of a creature's poses, side view, from a `.parts` file
(`cargo run -p view --example wader_poses -- out.parts`): each pose is the
convex hull of every part's box, so what is judged is the silhouette and
nothing else. Usage: python3 wader_sheet.py IN.parts OUT.png [columns [cell_w_m cell_h_m [top|front]]]
(`top` draws the plan view, x across and z down, instead of the side view, and
`front` the view from the front, z across and y up -- what a fighter facing the
bird sees; the
Brackenmaw's sheets are 6 columns of 7.2 x 4 m cells.)
"""
import collections
import sys

from PIL import Image, ImageDraw


def hull(pts):
    pts = sorted(set(pts))
    if len(pts) < 3:
        return pts

    def cr(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    lo = []
    for p in pts:
        while len(lo) >= 2 and cr(lo[-2], lo[-1], p) <= 0:
            lo.pop()
        lo.append(p)
    up = []
    for p in reversed(pts):
        while len(up) >= 2 and cr(up[-2], up[-1], p) <= 0:
            up.pop()
        up.append(p)
    return lo[:-1] + up[:-1]


def load(fn):
    frames = collections.defaultdict(list)
    for line in open(fn):
        k, _, rest = line.split(' ', 2)
        c = [tuple(map(float, q.split(','))) for q in rest.strip().split(';') if q]
        frames[int(k)].append(c)
    return frames


def main():
    fr = load(sys.argv[1])
    cols = int(sys.argv[3]) if len(sys.argv) > 3 else 6
    s = 70
    cell_w = float(sys.argv[4]) if len(sys.argv) > 4 else 5.2
    cell_h = float(sys.argv[5]) if len(sys.argv) > 5 else 4.4
    top = len(sys.argv) > 6 and sys.argv[6] == 'top'
    front = len(sys.argv) > 6 and sys.argv[6] == 'front'
    if cell_w > 6:
        s = 48
    cw, ch = int(cell_w * s), int(cell_h * s)
    rows = (len(fr) + cols - 1) // cols
    im = Image.new('RGB', (cols * cw, rows * ch), 'white')
    d = ImageDraw.Draw(im)
    for k in sorted(fr):
        gx, gy = (k % cols) * cw, (k // cols) * ch
        ox, oy = gx + cw * (0.38 if cell_w > 6 and not front else 0.5 if front else 0.45), gy + ch - 18
        if top:
            oy = gy + ch * 0.5
        d.line([(gx, oy), (gx + cw, oy)], fill=(160, 160, 160))
        if cell_w < 6:
            d.line([(gx, oy - 3.6 * s), (gx + cw, oy - 3.6 * s)], fill=(235, 200, 200))
            d.line([(gx, oy - 1.8 * s), (gx + cw, oy - 1.8 * s)], fill=(200, 200, 235))
        else:
            d.line([(gx, oy - 1.5 * s), (gx + cw, oy - 1.5 * s)], fill=(200, 200, 235))
        d.text((gx + 4, gy + 3), str(k), fill='black')
        for c in fr[k]:
            if top:
                h = hull([(round(p[0], 3), round(p[2], 3)) for p in c])
                d.polygon([(ox + p[0] * s, oy + p[1] * s) for p in h],
                          fill=(190, 215, 205), outline=(30, 50, 80))
                continue
            if front:
                h = hull([(round(p[2], 3), round(p[1], 3)) for p in c])
                d.polygon([(ox + p[0] * s, oy - p[1] * s) for p in h],
                          fill=(190, 215, 205), outline=(30, 50, 80))
                continue
            h = hull([(round(p[0], 3), round(p[1], 3)) for p in c])
            d.polygon([(ox + p[0] * s, oy - p[1] * s) for p in h],
                      fill=(190, 215, 205), outline=(30, 50, 80))
    im.save(sys.argv[2])


main()
