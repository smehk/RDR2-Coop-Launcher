# Composes the README artwork from the launcher's own drawings, fonts and screenshots.
# python make_readme.py   (needs numpy and Pillow, writes next to this file)
import math
import os
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

O = os.path.dirname(os.path.abspath(__file__))
A, DOCS = os.path.dirname(O), os.path.join(O, "..", "..", "docs")
sys.dont_write_bytecode = True
sys.path.insert(0, A)
import lettering
import make_assets as art

W = 2400  # shown at about 900 px
BONE, ASH, HOT, INK = art.BONE, (184, 174, 166), (236, 8, 6), (0, 0, 0)
text = lambda s: ImageFont.truetype(A + "/KellySlab-Regular.ttf", s)


def title_at(im, t, x, y, height, limit=None, anchor="l", color=(255, 255, 255)):
    """Hand-cut capitals; y is the middle of the capitals."""
    m, up = lettering.word(t, height, seed=len(t) * 31 + ord(t[0]))
    if limit and m.width > limit:
        k = limit / m.width
        return title_at(im, t, x, y, int(height * k), None, anchor, color)
    im.paste(color, (round(x - (m.width / 2 if anchor == "m" else 10)), round(y - up - height / 2)), m)


def save(im, name):
    im.save(f"{O}/{name}.webp", quality=90, method=6, alpha_quality=90)


def torn(im, depth=26):
    """Torn poster edges on a transparent page, so light and dark themes both work."""
    w, h = im.size
    yy, xx = np.mgrid[0:h, 0:w].astype(float)
    n = art.smooth(w, h, 16, 16) * .35 + art.smooth(w, h, 110, 110) * .65
    d = np.minimum.reduce([xx, yy, w - 1 - xx, h - 1 - yy]) - 2 - n * depth
    out = im.convert("RGBA")
    out.putalpha(Image.fromarray((np.clip(d / 2, 0, 1) * 255).astype("uint8")))
    return out


def frame(d, box, w=5, q=34, gap=11):
    """The double frame of the in-app headers, with a three-petal leaf in each corner."""
    x0, y0, x1, y1 = box
    corners = [((x0, y0), 90), ((x1, y0), 180), ((x1, y1), 270), ((x0, y1), 0)]
    for g, r in ((0, q), (gap, q + gap)):
        cut, pts = math.degrees(math.asin(g / r)), []
        for (x, y), start in corners:
            for i in range(13):
                a = math.radians(start - cut - (90 - 2 * cut) * i / 12)
                pts.append((x + math.cos(a) * r, y + math.sin(a) * r))
        d.line(pts + pts[:2], fill=BONE, width=w, joint="curve")
    for (x, y), _ in corners:
        sx, sy = (1 if x == x0 else -1), (1 if y == y0 else -1)
        base = np.array([18., 18.])
        for tip in ((1, 1), (22, -1), (-1, 22)):
            v = np.array(tip, float) - base
            side = np.array([-v[1], v[0]]) / np.hypot(*v) * 4.5
            mid = base + v * .55
            d.polygon([(x + p[0] * sx, y + p[1] * sy) for p in (base, mid + side, np.array(tip), mid - side)], fill=BONE)


def hand(d, box, color=HOT, w=8):
    """Hand-drawn red outline: the active line of the menu."""
    x0, y0, x1, y1 = box
    pts = []
    for (ax, ay), (bx, by) in (((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
        n = max(1, int(math.hypot(bx - ax, by - ay) / 50))
        for i in range(n):
            k = math.sin(i * 2.3 + ax * .013 + ay * .007) * 1.6
            pts.append((ax + (bx - ax) * i / n + (k if ax == bx else 0), ay + (by - ay) * i / n + (k if ay == by else 0)))
    d.line(pts + pts[:2], fill=color, width=w, joint="curve")


def ink(w, h):
    return Image.new("RGB", (w, h), INK)


def hero(words, name):
    s = art.home()
    im = s.im.crop((0, 60, 2500, 1260)).resize((W, 1152), Image.LANCZOS)
    logo = Image.open(A + "/coop.png").convert("RGBA")
    logo = logo.resize((790, round(790 * logo.height / logo.width)), Image.LANCZOS)
    im.paste(logo, (110, 110), logo)
    title_at(im, words[0], 120, 968, 84)
    ImageDraw.Draw(im).text((122, 1038), words[1], font=text(46), fill=BONE)
    save(torn(im), name)


def wall(lang):
    """Real screenshots, pinned over the outlaw's red sky."""
    h = 1600
    tone = art.smooth(W, h, 420, 34) * .6 + art.smooth(W, h, 120, 12) * .4
    bg = np.where(tone[..., None] > .56, art.RED, np.where(tone[..., None] > .4, (150, 8, 10), (74, 3, 5)))
    im = Image.fromarray(bg.astype("uint8")).convert("RGBA")
    for shot, width, angle, at in ((f"settings-{lang}", 1390, 3.2, (915, 56)), (f"home-{lang}", 1480, -2.2, (72, 560))):
        p = Image.open(f"{DOCS}/{shot}.png").convert("RGB")
        p = p.resize((width, round(width * p.height / p.width)), Image.LANCZOS)
        card = Image.new("RGBA", (p.width + 20, p.height + 20), BONE + (255,))
        card.paste(p, (10, 10))
        card = card.rotate(angle, Image.BICUBIC, expand=True)
        dark = Image.new("RGBA", im.size)
        dark.paste((0, 0, 0, 150), (at[0] + 14, at[1] + 22), card.getchannel("A").point(lambda v: v * 150 // 255))
        im.alpha_composite(dark.filter(ImageFilter.GaussianBlur(16)))
        im.alpha_composite(card, at)
    save(torn(im.convert("RGB")), f"wall-{lang}")


def title(t, name):
    im = ink(W, 250)
    d = ImageDraw.Draw(im)
    frame(d, (60, 48, W - 60, 202))
    title_at(im, t, W / 2, 126, 84, 2100, "m")
    save(torn(im), name)


def trails(words, name):
    """Why there are two buttons: one trail installs the mod, the other removes it."""
    im = ink(W, 660)
    d = ImageDraw.Draw(im)
    strip = Image.open(A + "/row.png").convert("RGBA")
    xs, w, h = (70, 850, 1630), 700, 210
    for r, line in enumerate(words):
        y = 80 + r * 290
        for i, (x, (big, small)) in enumerate(zip(xs, line)):
            s = strip.resize((w, h), Image.BICUBIC)
            im.paste(s, (x, y), s)
            if not i:
                hand(d, (x, y, x + w, y + h))
            title_at(im, big, x + 42, y + 78, 54, 620)
            d.text((x + 40, y + 146), small, font=text(42), fill=ASH, anchor="lm")
            if i:
                cx, cy = x - 40, y + h / 2
                for s2 in (-1, 1):
                    d.polygon([(cx - 18, cy + s2 * 26), (cx + 2, cy + s2 * 26), (cx + 22, cy), (cx + 2, cy)], fill=(255, 255, 255))
    save(torn(im), name)


def button(t, name):
    im = ink(1160, 190)
    d = ImageDraw.Draw(im)
    strip = Image.open(A + "/row.png").convert("RGBA").resize((1060, 118), Image.BICUBIC)
    im.paste(strip, (50, 36), strip)
    hand(d, (50, 36, 1110, 154))
    title_at(im, t, 580, 96, 62, 980, "m")
    save(torn(im, 20), name)


def farewell(t, name):
    s = art.outlaw()
    im = s.im.crop((0, 20, 2500, 730)).resize((W, 682), Image.LANCZOS)
    a = np.asarray(im).astype(float)
    x = np.arange(W)[None, :] + 320 * (art.smooth(W, 682, 120, 18) - .5)
    a *= np.clip((x - 1180) / 260, 0, 1)[..., None]
    im = Image.fromarray(a.astype("uint8"))
    d = ImageDraw.Draw(im)
    title_at(im, t[0], 110, 280, 112)
    d.text((112, 400), t[1], font=text(48), fill=BONE, anchor="lm")
    save(torn(im), name)


EN = dict(
    hero=("PLAY THE STORY WITH A FRIEND", "One click installs the coop mod. One click takes it off before you go online."),
    trails=([("RED DEAD COOP STORY", "You click here"), ("MOD INSTALLED", "203 files checked"), ("STORY, TOGETHER", "Join with a private code")],
            [("RED DEAD ONLINE", "You click here"), ("MOD REMOVED", "Your settings are kept"), ("ONLINE, CLEAN", "The standard game starts")]),
    titles=dict(trails="TWO BUTTONS, TWO TRAILS", ride="RIDE TOGETHER", features="IN THE SADDLEBAG", safety="STAY OUT OF TROUBLE", build="BUILD IT YOURSELF", credits="CREDITS"),
    button="DOWNLOAD FOR WINDOWS", bye=("SEE YOU ON THE TRAIL", "Unofficial fan project. Bring your own game."))
FR = dict(
    hero=("JOUE L'HISTOIRE AVEC UN AMI", "Un clic installe le mod coop. Un clic le retire avant d'aller en ligne."),
    trails=([("RED DEAD COOP HISTOIRE", "Tu cliques ici"), ("MOD INSTALLÉ", "203 fichiers contrôlés"), ("L'HISTOIRE, À DEUX", "Connexion par code privé")],
            [("RED DEAD ONLINE", "Tu cliques ici"), ("MOD RETIRÉ", "Tes réglages sont gardés"), ("EN LIGNE, SANS MOD", "Le jeu standard se lance")]),
    titles=dict(trails="DEUX BOUTONS, DEUX PISTES", ride="CHEVAUCHER À DEUX", features="DANS LES SACOCHES", safety="ÉVITER LES ENNUIS", build="COMPILER", credits="CRÉDITS"),
    button="TÉLÉCHARGER POUR WINDOWS", bye=("À BIENTÔT SUR LA PISTE", "Projet de fan non officiel. Le jeu n'est pas fourni."))

for lang, t in (("en", EN), ("fr", FR)):
    hero(t["hero"], f"hero-{lang}")
    wall(lang)
    trails(t["trails"], f"trails-{lang}")
    for k, v in t["titles"].items():
        title(v, f"title-{k}-{lang}")
    button(t["button"], f"download-{lang}")
    farewell(t["bye"], f"farewell-{lang}")
