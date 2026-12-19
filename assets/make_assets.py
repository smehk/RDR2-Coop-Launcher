# Composes every image of the launcher. The figures come from public-domain photographs, see photos/README.md.
# python make_assets.py   (needs numpy and Pillow, writes next to this file)
import os
import sys
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

O = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, O)
import lettering
rng = np.random.default_rng(1899)
S = 2  # supersampling
INK, RED, DEEP, SUN, GOLD, BONE, SKIN = (0, 0, 0), (214, 16, 14), (112, 6, 8), (246, 150, 34), (206, 138, 44), (240, 232, 220), (206, 112, 62)


def smooth(w, h, cx, cy):
    n = rng.random((max(2, h // cy), max(2, w // cx))).astype("float32")
    return np.asarray(Image.fromarray(n, "F").resize((w, h), Image.BICUBIC))


def spline(pts, closed=True, n=10):
    """Catmull-Rom curve. A point given as (x, y, 0) stays a sharp corner."""
    p = [np.array(q[:2], float) for q in pts]
    hard = [len(q) > 2 for q in pts]
    out, m = [], len(p)
    for i in range(m if closed else m - 1):
        a, b = p[i], p[(i + 1) % m]
        z = p[(i - 1) % m] if closed or i else a
        d = p[(i + 2) % m] if closed or i + 2 < m else b
        ta = (b - a) * .5 if hard[i] else (b - z) * .5
        tb = (b - a) * .5 if hard[(i + 1) % m] else (d - a) * .5
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append((2 * t**3 - 3 * t**2 + 1) * a + (t**3 - 2 * t**2 + t) * ta + (3 * t**2 - 2 * t**3) * b + (t**3 - t**2) * tb)
    if not closed:
        out.append(p[-1])
    return out


class Sheet:
    def __init__(self, w, h, color=None):
        self.w, self.h = w, h
        self.im = Image.new("RGB", (w * S, h * S), color or INK)
        self.d = ImageDraw.Draw(self.im)
        self.t = lambda q: q

    def shape(self, pts, color, curve=True):
        q = spline(pts) if curve else pts
        self.d.polygon([tuple(np.array(self.t(p[:2]), float) * S) for p in q], fill=color)

    def stroke(self, pts, a, b, color):
        """Brush stroke whose width goes from a to b."""
        q = [np.array(self.t(p), float) for p in spline(pts, False, 14)]
        for i, p in enumerate(q):
            k = i / (len(q) - 1)
            r = (a + (b - a) * k) * S / 2
            x, y = p * S
            self.d.ellipse([x - r, y - r, x + r, y + r], fill=color)
            if i:
                self.d.line([tuple(q[i - 1] * S), (x, y)], fill=color, width=max(1, round(2 * r)))

    def rough(self, px):
        """Shakes the edges like a lino print."""
        w, h = self.im.size
        a = np.asarray(self.im)
        yy, xx = np.mgrid[0:h, 0:w]
        dx = (smooth(w, h, 11, 11) - .5) * 2 * px * S
        dy = (smooth(w, h, 11, 11) - .5) * 2 * px * S
        a = a[np.clip(yy + dy, 0, h - 1).astype(int), np.clip(xx + dx, 0, w - 1).astype(int)]
        self.im = Image.fromarray(a)
        self.d = ImageDraw.Draw(self.im)

    def done(self):
        return self.im.resize((self.w, self.h), Image.LANCZOS)


# ------------------------------------------------------------------ riders
# Outlines traced over two public-domain photographs by Erwin E. Smith (Library of Congress).
HORSE = [(691, 253, 0), (692, 266), (690, 279), (698, 273), (708, 255, 0), (708, 266), (704, 279), (712, 288), (720, 303), (727, 320), (733, 338), (738, 350), (745, 366), (742, 372), (740, 380), (728, 382), (716, 380), (708, 362), (699, 356), (684, 350), (676, 345), (668, 341), (658, 348), (645, 364), (632, 380), (616, 392), (604, 408), (598, 422), (592, 436), (586, 443), (570, 452), (567, 464), (563, 480), (560, 500), (557, 520), (556, 536), (555, 552), (556, 566), (560, 590), (564, 612, 0), (540, 612, 0), (538, 580), (538, 550), (539, 520), (538, 500), (537, 480), (534, 462), (530, 452), (518, 450), (505, 452), (490, 450), (478, 452), (470, 457), (462, 452), (440, 442), (424, 436), (412, 428), (402, 421), (392, 424), (388, 420), (378, 434), (370, 452), (358, 474), (350, 490), (345, 504), (343, 522), (343, 545), (343, 558), (352, 575), (360, 600, 0), (333, 600, 0), (330, 580), (327, 560), (327, 545), (328, 528), (326, 508), (323, 490), (321, 470), (319, 445), (318, 420), (316, 395), (315, 372), (316, 355), (322, 340), (332, 330), (348, 323), (365, 317), (382, 313), (396, 315), (404, 317), (425, 315), (440, 317), (455, 315), (450, 304), (446, 298), (450, 296), (460, 305), (468, 315), (474, 322), (490, 322), (502, 318), (506, 310), (514, 302), (522, 298), (520, 290), (526, 286), (534, 286), (533, 294), (538, 300), (548, 308), (556, 317), (570, 318), (582, 313), (590, 310), (600, 308), (612, 302), (628, 294), (645, 285), (660, 280), (672, 276), (680, 274), (686, 262)]
SEATED = [(584, 459, 0), (600, 456, 0), (600, 442), (603, 434), (614, 429), (625, 430), (630, 438), (631, 454, 0), (645, 458, 0), (640, 461), (628, 462, 0), (629, 468), (631, 477), (629, 483), (630, 490), (627, 500), (632, 510), (640, 522), (645, 536), (652, 546), (660, 554), (668, 560), (676, 562), (678, 570), (672, 580), (678, 584), (672, 592), (650, 604), (620, 612), (582, 612), (570, 594), (562, 575), (560, 558), (559, 544), (562, 525), (566, 508), (574, 498), (586, 488), (592, 480), (590, 476, 0), (600, 477), (601, 463, 0), (592, 461)]
REINS = [([(716, 378), (716, 400), (718, 440), (718, 480), (716, 540), (714, 604)], 5, 4), ([(732, 380), (733, 420), (733, 500), (731, 560), (731, 606)], 2, 4)]
MOUNTED = [(407, 262), (411, 260), (419, 260), (422, 265), (424, 274, 0), (433, 274, 0), (430, 281), (424, 286), (422, 290), (422, 298), (428, 303), (433, 314), (435, 324), (434, 338), (436, 344, 0), (442, 350), (452, 350), (456, 349), (461, 344, 0), (462, 354), (462, 362), (464, 372), (462, 384), (461, 400), (460, 420), (458, 436), (455, 450), (448, 458), (446, 475), (445, 500), (447, 536, 0), (437, 536, 0), (434, 500), (432, 470), (427, 457), (418, 458), (412, 470), (410, 500), (409, 536, 0), (398, 536, 0), (400, 500), (401, 475), (398, 455), (386, 452), (374, 472), (354, 494), (334, 516, 0), (346, 480), (352, 455), (354, 430), (352, 405), (356, 388), (366, 376), (380, 370), (384, 362), (389, 354), (387, 349), (389, 343), (380, 343, 0), (381, 330), (383, 315), (387, 303), (396, 294), (398, 290), (407, 288), (402, 282), (395, 278), (396, 274, 0), (408, 273, 0)]


def cut_out(s, photo, shapes, strokes, at, k, lit):
    """Prints a photograph as ink: black silhouette, a few worn highlights and a warm rim."""
    (px, py), (x, y) = at
    place = lambda p: (x + (p[0] - px) * k, y + (p[1] - py) * k, *p[2:])
    m = Sheet(s.w, s.h)
    for q in shapes:
        m.shape([place(p) for p in q], (255, 255, 255))
    for q, a, b in strokes:
        m.stroke([place(p) for p in q], a * k, b * k, (255, 255, 255))
    mask = m.im.convert("L").filter(ImageFilter.GaussianBlur(1.2))
    g = Image.open(f"{O}/photos/{photo}.jpg").convert("L")
    f = k * S
    g = g.transform(m.im.size, Image.AFFINE, (1 / f, 0, px - x / k, 0, 1 / f, py - y / k), Image.BICUBIC)
    a = np.asarray(g, float)
    local = np.asarray(g.filter(ImageFilter.GaussianBlur(26 * k)), float)
    W, H = m.im.size
    light = np.clip((a - local * .55 - lit + (smooth(W, H, 5, 5) - .5) * 26) / 14, 0, 1)
    e = np.asarray(mask, float) / 255
    rim = np.clip(e - np.roll(np.asarray(mask, float) / 255, (4, -3), (0, 1)), 0, 1) * (smooth(W, H, 26, 26) > .4)
    ink = np.array([104, 12, 8]) * light[..., None]
    ink = ink * (1 - rim[..., None]) + np.array([224, 74, 22]) * rim[..., None]
    s.im = Image.fromarray((np.asarray(s.im) * (1 - e[..., None]) + ink * e[..., None]).clip(0, 255).astype("uint8"))
    s.d = ImageDraw.Draw(s.im)


def grass(s, x0, x1, ground, tall, n):
    for x in rng.uniform(x0, x1, n):
        y, h, lean = ground(x) + 5, rng.uniform(.3, 1) * tall, rng.uniform(-.5, .5)
        s.shape([(x - 1.6, y), (x + lean * h, y - h), (x + 1.6, y)], INK, False)


def home():
    w, h = 1250, 800
    s = Sheet(w, h, (222, 17, 22))
    W, H = w * S, h * S
    yy, xx = np.mgrid[0:H, 0:W] / S
    wash = smooth(W, H, 330, 210) * .6 + smooth(W, H, 60, 50) * .25 + smooth(W, H, 9, 9) * .15
    sky = np.asarray(s.im).astype(float) * (.84 + .28 * wash)[..., None]
    # low sun, rolled on with a dry brush
    cx, cy, R = 892, 372, 300
    r = np.hypot(xx - cx, (yy - cy) * 1.06)
    turn = np.arctan2(yy - cy, xx - cx)
    ring = np.asarray(Image.fromarray(rng.random((1, 260)).astype("float32"), "F").resize((1600, 1), Image.BICUBIC))[0]
    dry = ring[np.clip(r * 3 + 20 * np.sin(turn * 2) + 9 * smooth(W, H, 120, 120), 0, 1599).astype(int)]
    worn = dry + .5 * (smooth(W, H, 34, 34) - .5)
    a = np.clip((R + 22 * (worn - .5) - r) * .8, 0, 1) * np.where(r > R * .88, np.clip((worn - .2 - (r / R - .88) * 2.6) * 7, 0, 1), 1)
    sun = np.array([246, 152, 34]) * (.93 + .1 * smooth(W, H, 80, 80))[..., None]
    sky = sky * (1 - a[..., None]) + sun * a[..., None]
    # one far range, printed in the colour of the sky
    ridge = np.interp(np.arange(W) / S, *np.array([(0, 452), (120, 446), (210, 424), (250, 428), (330, 440), (520, 444), (610, 430), (664, 404), (690, 408), (724, 392), (760, 410), (842, 424), (930, 418), (1010, 398), (1052, 366), (1078, 372), (1108, 350), (1150, 378), (1250, 396)]).T)
    ridge = ridge + 7 * (smooth(W, 4, 10, 2)[0] - .5) + 3 * (smooth(W, 4, 4, 2)[0] - .5)
    far = np.clip((yy * S - ridge * S) / 2, 0, 1)[..., None]
    sky = sky * (1 - far) + np.array([196, 26, 18]) * (.9 + .2 * wash)[..., None] * far
    s.im = Image.fromarray(np.clip(sky, 0, 255).astype("uint8"))
    s.d = ImageDraw.Draw(s.im)
    ground = lambda x: 468 - 10 * np.sin((x - 300) / 260) - 4 * np.sin(x / 61) - np.maximum(0, x - 900) * .03
    cut_out(s, "stray-man", [MOUNTED], [], ((410, 520), (634, ground(634) + 6)), .66, 92)
    s.shape([(0, 800)] + [(x, ground(x)) for x in range(0, 1256, 5)] + [(1250, 800)], INK, False)
    cut_out(s, "horse-wrangler", [HORSE, SEATED], REINS, ((530, 604), (930, ground(930) + 14)), 1.06, 78)
    s.shape([(0, 800)] + [(x, ground(x) + 10) for x in range(0, 1256, 5)] + [(1250, 800)], INK, False)
    grass(s, 0, 1250, lambda x: ground(x) + 3, 15, 1500)
    grass(s, 560, 1250, lambda x: ground(x) + 8, 26, 420)
    s.rough(.3)
    return s


# ------------------------------------------------------------------ portrait
# Nat Love, cowboy, photographed for his 1907 autobiography (public domain). Traced in pixels of the full scan.
BODY = [(1182, 545, 0), (1205, 490), (1250, 410), (1300, 250), (1385, 130), (1490, 72), (1612, 56), (1740, 90), (1824, 165), (1862, 270), (1850, 380), (1830, 430), (1844, 490), (1812, 516), (1790, 530), (1772, 552), (1742, 562), (1738, 620), (1700, 645), (1700, 664), (1760, 705), (1830, 730), (1880, 780), (1910, 850), (1922, 960), (1940, 1060), (1950, 1180), (1994, 1208), (1992, 1245), (1970, 1270), (1962, 1370), (1930, 1430), (1912, 1440), (1926, 1520), (1944, 1640), (1966, 1720), (1972, 2000, 0), (985, 2000, 0), (1004, 1800), (1056, 1740), (1066, 1690), (1062, 1600), (1030, 1602), (985, 1580), (970, 1520), (980, 1460), (1024, 1420), (1030, 1300), (1050, 1150), (1080, 1000), (1110, 860), (1150, 760), (1190, 730), (1270, 700), (1330, 668), (1346, 620), (1290, 602)]
GAPS = [[(1236, 1332), (1278, 1324), (1264, 1400), (1216, 1452), (1204, 1440)], [(1206, 1512), (1200, 1580), (1152, 1624), (1156, 1574)]]
FACE = [(1446, 400), (1480, 366), (1560, 344), (1640, 366), (1664, 440), (1662, 540), (1640, 610), (1625, 660), (1600, 740), (1530, 770), (1480, 700), (1476, 610), (1450, 520)]
HANDS = [[(1800, 1350), (1850, 1310), (1918, 1316), (1924, 1400), (1890, 1470), (1800, 1480)], [(1064, 1545), (1140, 1550), (1168, 1700), (1170, 1800), (1060, 1800)]]
HAT = [(1182, 545, 0), (1205, 490), (1250, 410), (1300, 250), (1385, 130), (1490, 72), (1612, 56), (1740, 90), (1824, 165), (1862, 270), (1850, 400), (1826, 440), (1780, 330), (1700, 275), (1600, 250), (1500, 280), (1400, 360), (1290, 480)]
PALE = [[(1345, 690), (1420, 690), (1520, 800), (1620, 700), (1720, 725), (1600, 820), (1540, 840), (1572, 1000), (1560, 1060), (1500, 1176), (1440, 1156), (1396, 1080), (1440, 960), (1470, 850), (1390, 800)], [(1200, 1400), (1500, 1440), (1800, 1400), (1800, 1480), (1500, 1600), (1220, 1600)]]


def outlaw():
    w, h = 1250, 800
    s = Sheet(w, h)
    W, H = w * S, h * S
    # dry brush sky: red on black in wide horizontal strokes
    tone = smooth(W, H, 420, 22) * .55 + smooth(W, H, 110, 7) * .3 + smooth(W, H, 26, 5) * .15
    yy = np.mgrid[0:H, 0:W][0] / H
    for y in (.31, .67):
        tone = tone - .34 * np.exp(-(((yy + .012 * (smooth(W, H, 300, 60) - .5)) - y) / .012) ** 2)
    bg = np.where(tone[..., None] > .5, RED, np.where(tone[..., None] > .42, (120, 6, 8), (26, 1, 2)))
    k, (x, y), (px, py) = .47, (925, 22), (1530, 56)
    place = lambda p: (x + (p[0] - px) * k, y + (p[1] - py) * k, *p[2:])

    def mask(shapes, gaps=(), soft=1.):
        m = Sheet(w, h)
        for q in shapes:
            m.shape([place(p) for p in q], (255, 255, 255))
        for q in gaps:
            m.shape([place(p) for p in q], INK)
        return np.asarray(m.im.convert("L").filter(ImageFilter.GaussianBlur(soft)), float)[..., None] / 255

    f = k * S / .8  # the stored scan is cropped at x 880 and reduced to 80 %
    g = Image.open(O + "/photos/nat-love.jpg").convert("L")
    g = g.transform((W, H), Image.AFFINE, (1 / f, 0, (px - 880) * .8 - x / k * .8, 0, 1 / f, py * .8 - y / k * .8), Image.BICUBIC)
    a = np.asarray(g.filter(ImageFilter.GaussianBlur(4.2)), float)
    a = a + 1.1 * (a - np.asarray(g.filter(ImageFilter.GaussianBlur(17)), float)) + (smooth(W, H, 6, 6) - .5) * 16

    def print_in(steps):
        """Flat inks, darkest first, each one starting at a grey level."""
        out = np.zeros((H, W, 3))
        for level, color in steps:
            e = np.clip((a - level) / 5, 0, 1)[..., None]
            out = out * (1 - e) + np.array(color) * e
        return out

    fig = print_in([(72, (96, 6, 8)), (112, (196, 14, 14)), (168, (236, 60, 34)), (206, BONE)])
    for zone, soft, steps in (
        (PALE, 3, [(64, (86, 22, 16)), (104, (176, 120, 88)), (150, BONE)]),
        ([FACE, *HANDS], 5, [(54, (50, 18, 12)), (88, (98, 46, 26)), (138, (146, 78, 44)), (196, (206, 134, 88))]),
    ):
        e = mask(zone, (), soft)
        fig = fig * (1 - e) + print_in(steps) * e
    # the brim is blank in the old print: dark felt, hatched towards the hair, light along its edge
    e = mask([HAT], (), 2)
    inner = mask([[(1520 + (a - 1520) * .955, 330 + (b - 330) * .95, *c) for a, b, *c in HAT]], (), 3)
    grain = smooth(W, H, 70, 9) * .6 + smooth(W, H, 14, 6) * .4
    felt = np.where((grain + .3 * (np.mgrid[0:H, 0:W][0] / (330 * S)))[..., None] < .56, np.array((92, 8, 8)), np.array((14, 2, 2)))
    lit = np.where((smooth(W, H, 40, 40) > .24)[..., None], np.array(BONE), np.array((196, 14, 14)))
    fig = fig * (1 - e) + (felt * inner + lit * (1 - inner)) * e
    outline = np.asarray(Image.fromarray((mask([BODY], GAPS)[..., 0] * 255).astype("uint8")).filter(ImageFilter.MaxFilter(13)), float)[..., None] / 255
    e = mask([BODY], GAPS)
    e = np.asarray(Image.fromarray((e[..., 0] * 255).astype("uint8")).filter(ImageFilter.MinFilter(9)), float)[..., None] / 255
    out = bg * (1 - outline)
    out = out * (1 - e) + fig * e
    s.im = Image.fromarray(out.clip(0, 255).astype("uint8"))
    s.d = ImageDraw.Draw(s.im)
    s.rough(.35)
    return s


# ------------------------------------------------------------------ lettering
def logo(text, name):
    """RDR2 over COOP or ONLINE, in two packed lines on a worn black block."""
    W, M = 1640, 64
    rows, y = [], M
    for i, (t, h) in enumerate((("RDR2", 640), (text, 540))):
        m, up = lettering.word(t, h, W - 2 * M, seed=1899 + i)
        rows.append((m, y - up, i))
        y += h + 22
    H = y - 22 + M
    both = [Image.new("L", (W, H)) for _ in rows]
    for m, top, i in rows:
        both[i].paste(m, (M - 10, top))
    a, b = (np.asarray(m, float) / 255 for m in both)
    back = np.asarray(lettering.plate(ImageChops.lighter(*both), 34), float)
    col = a[..., None] * np.array([255, 255, 255]) + b[..., None] * np.array([240, 6, 4])
    out = Image.fromarray(np.dstack([col, np.maximum(back, np.maximum(a, b) * 255)]).clip(0, 255).astype("uint8"))
    out.resize((820, round(820 * H / W)), Image.LANCZOS).save(f"{O}/{name}.png", optimize=True)


def page(s):
    a = np.asarray(s.done()).astype(float)
    x = np.arange(1250)[None, :] + 190 * (smooth(1250, 800, 60, 9) - .5) + 60 * (smooth(1250, 800, 6, 3) - .5)
    a *= (np.clip((x - 660) / 150, 0, 1) * .95)[..., None]
    a *= np.clip(np.linspace(.3, 4, 800), 0, 1)[:, None, None]
    Image.fromarray(a.astype("uint8")).save(O + "/page.png", optimize=True)


def panel():
    w, h = 520, 600
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    n = smooth(w, h, 5, 5) * .4 + smooth(w, h, 24, 24) * .6 - .5
    d = np.minimum.reduce([xx, yy, w - 1 - xx, h - 1 - yy]) - 8 + n * 15
    rgba = np.full((h, w, 4), 255, "uint8")
    rgba[..., 3] = (np.clip(d / 2, 0, 1) * 255).astype("uint8")
    Image.fromarray(rgba).save(O + "/panel.png", optimize=True)


def row():
    w, h = 768, 48
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    g = 27 + (smooth(w, h, 60, 40) - .5) * 5
    d = np.minimum.reduce([(xx + 1) / 3, (w - xx) / 3, yy + 1, h - yy]) - smooth(w, h, 10, 10) * 1.2
    rgba = np.dstack([g, g * .97, g * .96, np.clip(d + .6, 0, 1) * 235]).clip(0, 255).astype("uint8")
    Image.fromarray(rgba).save(O + "/row.png", optimize=True)


def icon(s):
    ic = s.im.crop((650 * S, 20 * S, 1220 * S, 590 * S)).resize((256, 256), Image.LANCZOS)
    yy, xx = np.mgrid[0:256, 0:256]
    q = np.minimum.reduce([xx, yy, 255 - xx, 255 - yy]) - 8 + (smooth(256, 256, 9, 9) - .5) * 12
    ic.putalpha(Image.fromarray((np.clip(q, 0, 1) * 255).astype("uint8")))
    ic.save(O + "/icon.png")
    ic.save(O + "/icon.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])


if __name__ == "__main__":
    home().done().save(O + "/home.png", optimize=True)
    man = outlaw()
    page(man)
    icon(man)
    panel()
    row()
    logo("COOP", "coop")
    logo("ONLINE", "online")
