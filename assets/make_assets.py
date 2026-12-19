# Draws every image of the launcher from scratch. No third-party artwork is used.
# python make_assets.py   (needs numpy and Pillow, writes next to this file)
import os
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

O = os.path.dirname(os.path.abspath(__file__))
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
HORSE = [(105, -211), (112, -224, 0), (118, -210), (130, -196), (147, -170), (156, -157), (155, -147), (145, -143), (133, -153), (120, -160), (110, -156), (103, -136), (101, -112), (94, -92), (92, -76), (89, -50), (86, -22), (88, -11), (95, 0, 0), (79, 0, 0), (79, -12), (77, -24), (76, -50), (70, -82), (40, -76), (0, -75), (-26, -86), (-36, -76), (-43, -58), (-51, -45), (-48, -20), (-45, -10), (-37, 0, 0), (-55, 0, 0), (-56, -12), (-59, -25), (-65, -49), (-61, -66), (-68, -90), (-72, -116), (-62, -142), (-40, -152), (-10, -147), (15, -146), (45, -155), (72, -180), (92, -202)]
FAR_FRONT = [(84, -96), (106, -84), (118, -58), (112, -34), (100, -22), (106, -14, 0), (94, -12, 0), (98, -32), (102, -54), (90, -66), (66, -80)]
FAR_HIND = [(-30, -90), (-26, -62), (-34, -46), (-24, -22), (-20, -10), (-12, 0, 0), (-29, 0, 0), (-32, -14), (-44, -44), (-48, -66), (-56, -92)]
TAIL = [(-62, -140), (-76, -134), (-88, -106), (-92, -72), (-84, -36, 0), (-78, -62), (-74, -98), (-66, -118)]
MANE = [(104, -214), (88, -208), (66, -184), (46, -160), (56, -150), (70, -160), (74, -148), (86, -172), (90, -164), (102, -192)]


def rider(s, x, y, k, flip, wave):
    s.t = lambda p: (x + p[0] * k * (-1 if flip else 1), y + p[1] * k)
    for part in (FAR_FRONT, FAR_HIND, TAIL, HORSE, MANE):
        s.shape(part, INK)
    s.shape([(-34, -168), (-12, -170), (-6, -158), (-12, -146), (-34, -146), (-40, -157)], INK)  # bedroll
    s.shape([(-8, -158), (48, -164), (54, -150), (30, -138), (-6, -140)], INK)  # saddle
    s.shape([(6, -168), (30, -172), (50, -146), (54, -122), (44, -92), (58, -82, 0), (56, -74, 0), (32, -76, 0), (28, -120), (8, -140)], INK)  # leg
    s.shape([(4, -160), (-14, -120), (-18, -100, 0), (6, -106), (22, -120, 0), (30, -150)], INK)  # coat
    s.shape([(2, -150), (0, -184), (4, -212), (18, -222), (32, -218), (42, -204), (42, -180), (36, -152)], INK)  # torso
    s.shape([(12, -214), (14, -236), (28, -242), (36, -232), (35, -222), (30, -212)], INK)  # head
    hat = (0, 0)
    if wave:  # hat held high as a greeting
        s.stroke([(12, -208), (-8, -228), (-6, -262)], 13, 8, INK)
        hat = (-34, -30)
        s.shape([(10, -232), (14, -246), (30, -246), (36, -232), (24, -226)], INK)
    h = lambda q: [(a + hat[0], b + hat[1], *r) for a, b, *r in q]
    s.shape(h([(-4, -240), (8, -235), (24, -232), (44, -236), (56, -244), (48, -230), (24, -226), (2, -230)]), INK)
    s.shape(h([(10, -232), (11, -250), (18, -257), (26, -253), (34, -256), (39, -248), (40, -232)]), INK)
    s.stroke([(38, -206), (52, -186), (72, -176)], 12, 6, INK)  # rein arm
    s.stroke([(70, -176), (100, -166), (140, -156)], 2, 2, INK)
    s.t = lambda p: p


def grass(s, x0, x1, ground, tall, n):
    for x in rng.uniform(x0, x1, n):
        y, h, lean = ground(x) + 5, rng.uniform(.3, 1) * tall, rng.uniform(-.5, .5)
        s.shape([(x - 1.6, y), (x + lean * h, y - h), (x + 1.6, y)], INK, False)


def home():
    w, h = 1250, 800
    s = Sheet(w, h, RED)
    yy, xx = np.mgrid[0:h * S, 0:w * S] / S
    sky = np.asarray(s.im).astype(float)
    sky *= (.86 + .24 * smooth(w * S, h * S, 420, 46) + .1 * np.clip(1 - yy / 500, 0, 1))[..., None]
    # sun laid down in dry, curved brush strokes
    cx, cy, R = 862, 326, 272
    r = np.hypot(xx - cx, yy - cy)
    ring = np.asarray(Image.fromarray(rng.random((1, 150)).astype("float32"), "F").resize((1200, 1), Image.BICUBIC))[0]
    dry = ring[np.clip(r * 2.2 + 26 * smooth(w * S, h * S, 260, 260), 0, 1199).astype(int)]
    edge = R + 10 * (smooth(w * S, h * S, 70, 30) - .5) + 34 * (dry - .62) * (np.sin(np.arctan2(yy - cy, xx - cx) * 2 + 1) > -.2)
    a = np.clip((edge - r) * .8, 0, 1) * np.where(r > R * .86, np.clip((dry - .3) * 5, 0, 1), 1)
    glow = np.array(SUN) * (1 - .16 * np.clip((yy - cy) / R, -1, 1))[..., None] + np.array([6, 34, 20]) * np.clip(1 - r / 190, 0, 1)[..., None]
    sky = sky * (1 - a[..., None]) + glow * a[..., None]
    s.im = Image.fromarray(np.clip(sky, 0, 255).astype("uint8"))
    s.d = ImageDraw.Draw(s.im)
    # two ranges of mesas
    for color, base, mesas in [((204, 44, 18), 440, [(470, 120, 92), (742, 70, 120), (850, 34, 150), (1060, 150, 104)]), ((132, 10, 10), 468, [(560, 90, 66), (1004, 60, 88), (1180, 90, 128)])]:
        for x, b, t in mesas:
            s.shape([(x - b * 2.1, base + 60, 0), (x - b * 1.25, base - t * .3, 0), (x - b * 1.02, base - t * .38, 0), (x - b * .93, base - t, 0), (x - b * .3, base - t * 1.05, 0), (x + b * .2, base - t * .98, 0), (x + b * .9, base - t, 0), (x + b, base - t * .42, 0), (x + b * 1.3, base - t * .3, 0), (x + b * 2.3, base + 60, 0)], color, False)
        s.shape([(0, base + 8), (300, base - 8), (700, base + 6), (1000, base - 6), (1250, base + 4), (1250, 620, 0), (0, 620, 0)], color)
    ground = lambda x: 472 - 20 * np.sin((x - 380) / 270) - 8 * np.sin(x / 71) + np.maximum(0, 560 - x) * .02
    s.shape([(0, 800)] + [(x, ground(x)) for x in range(0, 1256, 5)] + [(1250, 800)], INK, False)
    # cactus and telegraph line
    for x, k in ((1196, 1.0), (546, .62)):
        g = ground(x) + 6
        s.stroke([(x, g), (x - 1, g - 70 * k), (x, g - 142 * k)], 20 * k, 17 * k, INK)
        s.stroke([(x, g - 58 * k), (x - 30 * k, g - 62 * k), (x - 36 * k, g - 84 * k), (x - 35 * k, g - 112 * k)], 14 * k, 12 * k, INK)
        s.stroke([(x, g - 76 * k), (x + 26 * k, g - 78 * k), (x + 34 * k, g - 96 * k), (x + 33 * k, g - 130 * k)], 13 * k, 11 * k, INK)
    s.rough(1.1)
    rider(s, 690, ground(690) + 5, 1.04, False, False)
    rider(s, 1034, ground(1034) + 5, 1.04, True, True)
    grass(s, 0, 1250, ground, 19, 900)
    grass(s, 600, 1080, ground, 30, 130)
    for x, y, k in ((610, 170, 11), (646, 152, 8), (1030, 108, 9)):
        s.stroke([(x - k * 1.6, y - k * .5), (x - k * .7, y - k * .7), (x, y)], 1, 2.6, INK)
        s.stroke([(x, y), (x + k * .7, y - k * .8), (x + k * 1.7, y - k * .4)], 2.6, 1, INK)
    s.rough(.35)
    return s


# ------------------------------------------------------------------ outlaw
def outlaw():
    w, h = 1250, 800
    s = Sheet(w, h, (150, 6, 8))
    W, H = w * S, h * S
    tone = smooth(W, H, 300, 26) * .6 + smooth(W, H, 90, 9) * .4
    bg = np.where(tone[..., None] > .56, RED, np.where(tone[..., None] > .4, (166, 8, 10), (84, 3, 5)))
    s.im = Image.fromarray(bg.astype("uint8"))
    s.d = ImageDraw.Draw(s.im)
    c = 935
    m = lambda pts: [(2 * c - p[0], *p[1:]) for p in pts]
    # hair and coat
    s.shape([(836, 280), (818, 380), (826, 470), (880, 520), (990, 520), (1044, 470), (1052, 380), (1034, 280)], INK)
    s.shape([(600, 830, 0), (628, 700), (690, 606), (800, 552), (860, 500), (1010, 500), (1070, 552), (1180, 606), (1240, 700), (1270, 830, 0)], INK)
    # face between brim and scarf: warm light from the right
    s.shape([(850, 262), (850, 340), (862, 392), (935, 400), (1008, 392), (1020, 340), (1020, 262)], (122, 48, 28))
    s.shape([(944, 262), (950, 330), (940, 400), (1008, 392), (1020, 340), (1020, 262)], SKIN)
    s.shape([(846, 250, 0), (846, 318), (890, 314), (935, 324), (980, 312), (1024, 316), (1024, 250, 0)], INK)  # shade of the brim
    for f in (lambda q: q, m):
        s.shape(f([(862, 330), (892, 326), (922, 340), (900, 350), (874, 346)]), INK)
        s.shape(f([(870, 337), (894, 333), (917, 342), (897, 347), (878, 344)]), BONE)
        s.shape(f([(888, 332), (904, 334), (905, 344), (897, 348), (889, 344)]), INK)
        s.shape(f([(850, 312, 0), (850, 326), (884, 327), (928, 345, 0), (935, 330, 0), (935, 312, 0)]), INK)
    s.stroke([(1000, 338), (1012, 334)], 3, 1, INK)
    s.stroke([(998, 344), (1012, 346)], 3, 1, INK)
    # scarf over the nose
    s.shape([(842, 356), (890, 350), (935, 336), (980, 350), (1028, 356), (1024, 430), (1010, 492), (978, 560), (940, 628, 0), (892, 566), (860, 492), (846, 430)], RED)
    s.shape([(842, 356), (890, 352), (912, 400), (900, 480), (916, 560), (940, 628, 0), (892, 566), (860, 492), (846, 430)], DEEP)
    for q, a, b in [([(935, 340), (944, 380), (938, 420)], 4, 1), ([(1022, 396), (990, 416), (952, 418)], 5, 1), ([(1016, 440), (984, 462), (946, 470)], 6, 1), ([(1000, 494), (974, 512), (944, 520)], 6, 1), ([(850, 396), (880, 420), (912, 424)], 5, 1), ([(858, 456), (888, 474), (916, 478)], 6, 1)]:
        s.stroke(q, a, b, INK)
    for x, y in [(972, 378), (1000, 380), (962, 440), (992, 436), (968, 490), (950, 548), (970, 536), (872, 386), (874, 440), (890, 506), (916, 600)]:
        s.shape([(x - 4, y), (x, y - 5), (x + 4, y), (x, y + 5)], BONE)
    # knot tails
    s.shape([(1030, 430), (1060, 452), (1092, 500, 0), (1064, 496), (1074, 530, 0), (1040, 494), (1020, 460)], RED)
    # hat
    s.shape([(806, 250), (812, 160), (834, 98), (872, 70), (908, 74), (935, 84), (964, 73), (1000, 68), (1038, 98), (1058, 160), (1064, 250)], INK)
    s.shape([(966, 84), (1000, 78), (1030, 106), (1046, 158), (1050, 200), (1010, 208), (1012, 156), (998, 112)], DEEP)
    s.stroke([(1010, 82), (1036, 116), (1050, 172)], 2, 7, BONE)
    s.stroke([(935, 98), (924, 130), (930, 168)], 6, 1, DEEP)
    s.shape([(806, 206), (860, 222), (935, 228), (1010, 222), (1064, 206), (1066, 240), (1010, 256), (935, 262), (860, 256), (804, 240)], RED)
    s.shape([(806, 206), (860, 222), (910, 227), (910, 260), (860, 256), (804, 240)], DEEP)
    s.shape([(664, 206), (700, 216), (790, 244), (935, 256), (1080, 244), (1170, 216), (1206, 206), (1180, 258), (1092, 300), (1010, 314), (935, 318), (860, 314), (778, 300), (690, 258)], INK)
    s.stroke([(1200, 212), (1150, 236), (1078, 256), (1000, 266)], 7, 1, BONE)
    s.stroke([(1176, 256), (1110, 286), (1030, 302)], 5, 1, RED)
    s.stroke([(676, 216), (730, 240), (800, 258)], 2, 5, RED)
    # coat: lapels, folds, rim light
    s.shape([(1024, 520), (1066, 560), (1040, 640), (990, 800, 0), (1060, 800, 0), (1112, 690), (1128, 590), (1080, 548)], (44, 8, 8))
    s.shape(m([(1024, 520), (1066, 560), (1040, 640), (990, 800, 0), (1060, 800, 0), (1112, 690), (1128, 590), (1080, 548)]), (30, 4, 5))
    s.stroke([(1078, 560), (1168, 606), (1226, 690), (1248, 790)], 2, 9, BONE)
    s.stroke([(1148, 640), (1176, 710), (1184, 800)], 8, 2, RED)
    s.stroke([(1066, 566), (1048, 640), (1000, 780)], 5, 2, RED)
    s.stroke([(700, 620), (662, 690), (648, 790)], 2, 7, RED)
    s.stroke([(800, 570), (824, 650), (866, 760)], 2, 5, DEEP)
    # cartridge belt
    P, Q = np.array([742, 596]), np.array([1010, 812])
    u = (Q - P) / np.hypot(*(Q - P))
    v = np.array([-u[1], u[0]])
    at = lambda a, b: tuple(P + u * a + v * b)
    s.shape([at(-20, -27), at(360, -27), at(360, 27), at(-20, 27)], (92, 34, 16), False)
    s.shape([at(-20, 4), at(360, 4), at(360, 15), at(-20, 15)], INK, False)
    for i in range(16):
        a = i * 22 - 8
        s.shape([at(a, -22), at(a + 5, -36), at(a + 12, -36), at(a + 17, -22)], BONE if i % 3 else SUN)
        s.shape([at(a, -22), at(a + 17, -22), at(a + 17, 24), at(a, 24)], GOLD, False)
        s.shape([at(a + 11, -22), at(a + 17, -22), at(a + 17, 24), at(a + 11, 24)], (92, 46, 14), False)
        s.shape([at(a + 2, -20), at(a + 5, -20), at(a + 5, 20), at(a + 2, 20)], (250, 206, 120), False)
    s.rough(.9)
    return s


# ------------------------------------------------------------------ lettering
def logo(word, name):
    """RDR2 over COOP or ONLINE, in the title typeface, worn like wood type."""
    W, H = 2200, 900
    white, red = Image.new("L", (W, H)), Image.new("L", (W, H))

    def line(t, box, img):
        f = ImageFont.truetype(O + "/titre.ttf", 800)
        x0, y0, x1, y1 = f.getbbox(t)
        g = Image.new("L", (x1 - x0, y1 - y0))
        ImageDraw.Draw(g).text((-x0, -y0), t, font=f, fill=255)
        img.paste(g.resize((box[2] - box[0], box[3] - box[1]), Image.LANCZOS), box[:2])

    line("RDR2", (60, 50, W - 60, 460), white)
    line(word, (60, 510, W - 60, 850), red)
    grain = smooth(W, H, 5, 5) * .5 + smooth(W, H, 22, 22) * .5
    ink = lambda m: np.clip((np.asarray(m.filter(ImageFilter.GaussianBlur(5)), float) / 255 - .5 + (grain - .5) * .34) * 9, 0, 1)
    specks = np.clip((smooth(W, H, 9, 6) * .6 + smooth(W, H, 60, 34) * .4 - .2) * 14, 0, 1)
    a, b = ink(white) * specks, ink(red) * specks
    k = np.maximum(a, b)
    col = (a[..., None] * np.array(BONE) + b[..., None] * np.array([226, 12, 10])) / np.maximum(a + b, 1e-3)[..., None]
    out = Image.fromarray(np.dstack([col, k * 255]).clip(0, 255).astype("uint8"))
    out.resize((900, round(900 * H / W)), Image.LANCZOS).save(f"{O}/{name}.png", optimize=True)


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
