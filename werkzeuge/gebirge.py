"""Zeichnet das Gebirge: ferne Gipfel, das Wolkenmeer, Felsen mit Schnee, Höhlen, Eis und was dort lebt.

Weiß ist hier nie einfach weiß: Im Licht ist der Schnee warm, im Schatten kräftig blau. Kein Rot, das gehört dem Faden.
"""
import math
import random
import sys

import numpy as np
from PIL import Image, ImageDraw

from gebaeude import Blatt, c
from gemeinsam import GRAFIK, entroeten, speichern
from landschaft import BODEN, Ebene

ZIEL = GRAFIK / "gebirge"
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0
SCHNEE = ("#f6f8f4", "#d3e6f2", "#a6cbe6", "#7fabd6")
FELS = ("#8a93a6", "#6d7890", "#545f7b", "#434c68")


def f3(h):
    return np.array(c(h)[:3], float)


def rauschen(b, h, gross, saat, umlauf=True):
    """Weiches Rauschen zwischen 0 und 1, waagerecht nahtlos."""
    r = np.random.default_rng(saat)
    nx, ny = max(2, round(b / gross[0])), max(2, round(h / gross[1]) + 2)
    p = r.random((ny, nx))
    x, y = np.arange(b) * nx / b, np.arange(h) / gross[1]
    x0, y0 = x.astype(int), y.astype(int)
    tx, ty = x - x0, y - y0
    tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
    x1 = (x0 + 1) % nx if umlauf else np.minimum(x0 + 1, nx - 1)
    y0, y1 = np.minimum(y0, ny - 1), np.minimum(y0 + 1, ny - 1)
    o = p[y0][:, x0 % nx] * (1 - tx) + p[y0][:, x1] * tx
    u = p[y1][:, x0 % nx] * (1 - tx) + p[y1][:, x1] * tx
    return o * (1 - ty[:, None]) + u * ty[:, None]


def grate(b, t, gross, saat, stufen=5, scharf=2.0):
    """Relief aus Graten, waagerecht nahtlos. Je Stufe halb so groß, und nur dort rau, wo es schon hoch ist."""
    h, gewicht, amp, summe = np.zeros((t, b)), np.ones((t, b)), 1.0, 0.0
    for i in range(stufen):
        n = rauschen(b, t, (gross[0] / 2 ** i, gross[1] / 2 ** i), saat + i * 7)
        n = (1 - np.abs(2 * n - 1)) ** scharf
        h += amp * n * gewicht
        gewicht = np.clip(n * 1.7, 0, 1)
        summe += amp
        amp *= .5
    return h / summe


def relief(b, spitzen, saat, hoch, fuss, schnee, fels, grenze, dunst, tief=150, gross=(150, 90), h=400, kahl=.0):
    """Schaut schräg auf ein Relief: hinten zuerst, vorn darüber. Das Licht kommt von links oben.

    spitzen: (x, Tiefe 0 hinten bis 1 vorn, Höhe, Breite). Dort ragt es heraus, sonst bleibt es flach.
    """
    form = grate(b, tief, gross, saat)
    x, t = np.arange(b)[None, :], np.arange(tief)[:, None] / tief
    huelle = np.zeros((tief, b))
    for sx, st, sh, sb in spitzen:
        dx = np.abs((x - sx + b / 2) % b - b / 2) / sb
        d = np.sqrt(dx ** 2 + ((t - st) * tief / sb * 1.5) ** 2)
        huelle = np.maximum(huelle, sh * np.clip(1 - d, 0, 1) ** 1.3)
    hoehe = hoch * (huelle * (.62 + .62 * form) + .05 * form)
    links = np.roll(hoehe, 1, axis=1)
    rechts = np.roll(hoehe, -1, axis=1)
    vorn = np.vstack([hoehe[1:], hoehe[-1:]])
    dx, dz = (rechts - links) / 2, vorn - hoehe
    licht = np.clip(.44 + dx * .3 - dz * .035, 0, 1)             # steigt es nach rechts an, schaut der Hang ins Licht
    steil = np.sqrt(dx ** 2 + dz ** 2 * .3)
    fein = rauschen(b, tief, (5, 4), saat + 91)
    aus = np.zeros((h, b, 4), np.uint8)
    s, f, nebel = [f3(q) for q in schnee], [f3(q) for q in fels], f3(dunst[0])
    decke = np.full(b, h)                                           # so weit oben ist die Spalte schon bemalt, von vorn aus
    for k in range(tief - 1, -1, -1):
        zeile = fuss - (tief - 1 - k) * .34 - hoehe[k]
        for q in range(b):
            von = int(round(zeile[q]))
            if von >= decke[q]:
                continue
            for y in range(max(0, von), decke[q]):
                m = BAYER[y % 4, q % 4]
                l = licht[k, q] + (m - .5) * .13
                stein = steil[k, q] * .5 + fein[k, q] * .55 + kahl + (y - grenze) / 260 + (m - .5) * .05 > .84
                stufe = 0 if l > .56 else 1 if l > .43 else 2 if l > .24 else 3
                farbe = (f if stein else s)[stufe]
                w = min(1, max(0, (y - dunst[1]) / dunst[2]))
                w = math.floor(w * 8 + m) / 8
                aus[y, q, :3] = farbe + (nebel - farbe) * min(1, w)
                aus[y, q, 3] = 255
            decke[q] = max(0, von)
    aus[fuss - 2:, :, :3] = nebel
    aus[fuss - 2:, :, 3] = 255
    return Image.fromarray(aus, "RGBA")


def ebenen():
    hell, blass = ("#f4f7f5", "#dfeaf1", "#bdd5e8", "#a9c6e0"), ("#bccadb", "#adbdd2", "#9caeca", "#91a4c3")
    speichern(relief(1100, ((120, .4, .8, 150), (330, .3, 1.0, 170), (600, .5, .75, 150), (850, .3, 1.1, 190), (1010, .5, .6, 110)),
                     11, 170, 330, hell, blass, 330, ("#cfe0ea", 235, 80)), ZIEL / "fern.png")
    speichern(relief(1400, ((60, .4, .8, 170), (400, .35, 1.3, 230), (620, .6, .7, 140), (900, .5, .85, 160), (1120, .35, 1.15, 210), (1290, .6, .7, 130)),
                     23, 235, 360, SCHNEE, FELS, 300, ("#a9c6de", 270, 90), tief=190), ZIEL / "gipfel.png")
    e = Ebene(1300)                                                 # Wolkenmeer
    for reihe, (y, f, licht) in enumerate(((262, "#b9d0e4", "#dfeaf2"), (282, "#cbddea", "#eff4f4"), (306, "#dce9f0", "#fbfbf4"))):
        zz = random.Random(90 + reihe)
        kugeln, x = [], 0
        while x < 1300:
            haufen = .5 + .5 * math.sin(x / 1300 * 2 * math.pi * (3 + reihe) + reihe * 2)
            r = zz.uniform(6, 13) * (1 + .3 * reihe) * (.6 + 1.1 * haufen)
            kugeln.append((x, y - haufen * 9 + zz.uniform(-3, 3), r))
            x += r * zz.uniform(.6, 1.1)
        for x, ky, r in kugeln:
            e.oval(x, ky, r * 1.2, r * .8, c(licht))
        for x, ky, r in kugeln:
            e.oval(x + r * .22, ky + r * .3, r * 1.12, r * .72, c(f))
        e.kasten(0, y + 5, 1300, 400 - y, c(f))
    speichern(e.fertig(), ZIEL / "wolkenmeer.png")
    nah, dunkel = ("#dfecf4", "#bfd7ea", "#8db4da", "#7199c8"), ("#66758f", "#56647f", "#46526f", "#3a4562")
    speichern(relief(1500, ((130, .5, .7, 100), (300, .7, .5, 70), (640, .5, .85, 120), (800, .7, .5, 80), (1080, .5, .75, 110), (1350, .6, .65, 100)),
                     37, 190, 372, nah, dunkel, 262, ("#7d9cc2", 318, 90), tief=120, gross=(90, 60), kahl=.1), ZIEL / "zaehne.png")


# ------------------------------------------------------------------ Fels, Schnee und Höhlen

def gestein(maske, saat, ton="#69748e", korn=15, schnee=0, dunkler=0.0):
    """Füllt eine Maske mit Bruchflächen. Auf allem, was nach oben schaut, liegt Schnee."""
    z = np.random.default_rng(saat)
    h, b = maske.shape
    n = max(6, b * h // (korn * korn))
    kx, ky = z.uniform(-4, b + 4, n), z.uniform(-4, h + 4, n)
    kw = z.uniform(-.13, .13, n) - .16 * kx / b - .16 * ky / h + .14
    y, x = np.mgrid[0:h, 0:b]
    erster, fuge = np.zeros((h, b), int), np.zeros((h, b))
    # Große Flächen in Streifen, sonst reicht der Speicher nicht.
    streifen = b if b * h * n < 6e7 else 60
    for links in range(0, b, streifen):
        s = slice(links, links + streifen)
        nah = np.nonzero((kx > links - 6 * korn) & (kx < links + streifen + 6 * korn))[0]
        d = (x[:, s, None] - kx[nah]) ** 2 + ((y[:, s, None] - ky[nah]) * 1.3 + (x[:, s, None] - kx[nah]) * .5) ** 2
        ordnung = np.argpartition(d, 1, axis=2)[..., :2]
        weit = np.sqrt(np.take_along_axis(d, ordnung, 2))
        erster[:, s] = nah[np.where(weit[..., 0] <= weit[..., 1], ordnung[..., 0], ordnung[..., 1])]
        fuge[:, s] = abs(weit[..., 1] - weit[..., 0])
    w = 1 + kw[erster] - dunkler
    w = np.where((fuge < 1.1) & (z.random((h, b)) < .8), w - .17, w)
    w = np.where((fuge >= 1.1) & (fuge < 2.4) & (kw[erster] > .02), w + .07, w)
    w += (z.random((h, b)) < .03) * -.08
    f = f3(ton)[None, None] * w[..., None]
    f[..., 2] += (1 - w) * 26                                       # im Schatten wird er blauer
    aus = np.zeros((h, b, 4), np.uint8)
    aus[..., :3] = np.clip(f, 0, 255)
    aus[..., 3] = np.where(maske, 255, 0)
    if schnee:
        for q in range(b):
            v = maske[:, q].astype(int)
            for o in np.nonzero(np.diff(np.concatenate([[0], v])) == 1)[0]:
                if o > h - 3:
                    continue
                dick = schnee * (.55 + .3 * math.sin(q * .21 + saat) + .25 * math.sin(q * .47 + saat * 2)) + z.uniform(0, 1.2)
                nachbar = [int(np.argmax(maske[:, r])) if maske[:, r].any() else h for r in (max(0, q - 3), min(b - 1, q + 3))]
                dick *= max(0.0, 1 - abs(nachbar[0] - nachbar[1]) / 13)
                for t in range(int(round(dick))):
                    if o + t < h and maske[o + t, q]:
                        aus[o + t, q, :3] = f3(SCHNEE[0] if t < dick * .55 else SCHNEE[1] if t < dick - 1.5 else SCHNEE[2])
    return aus


def haufen(b, h, saat, flach=.6, rauh=.16):
    """Umriss eines Felsens."""
    z = random.Random(saat)
    n = max(7, b // 11)
    pts = []
    for i in range(n + 1):
        t = i / n
        k = (1 - abs(2 * t - 1) ** 2.6) ** flach
        pts.append((t * (b - 1), h - (h - 2) * k * z.uniform(1 - rauh * 1.6, 1)))
    im = Image.new("L", (b, h), 0)
    ImageDraw.Draw(im).polygon(pts + [(b, h + 2), (0, h + 2)], fill=255)
    return np.asarray(im) > 0


def malen(a, name):
    speichern(Image.fromarray(a, "RGBA"), ZIEL / f"{name}.png")


def felsen():
    for name, b, h, saat, flach in (("fels1", 74, 58, 3, .5), ("fels2", 52, 40, 8, .6), ("fels3", 104, 66, 14, .42), ("fels4", 34, 20, 21, .5), ("zahn", 58, 96, 5, .8)):
        malen(gestein(haufen(b, h, saat, flach), saat, schnee=6), name)
    # Vorn, dunkel und groß
    for i, (b, h) in enumerate(((150, 70), (210, 54))):
        malen(gestein(haufen(b, h, 50 + i, .45), 50 + i, "#3a4562", 22, 7), f"vorn{i + 1}")
    # Die Wand hinten in den Spalten: oben eisig, nach unten immer dunkler
    for i, (b, h) in enumerate(((94, 92), (104, 120))):
        a = gestein(np.ones((h, b), bool), 90 + i, "#4a5676", 13)
        t = np.linspace(0, 1, h)[:, None, None]
        f = a[..., :3] * (1.05 - .5 * t) + f3("#6d9cc8") * .3 * (1 - t) ** 2
        a[..., :3] = np.clip(f, 0, 255)
        malen(a, f"spaltwand{i + 1}")
    schneesims()
    # Simse, auf denen man steht
    for i, b in enumerate((64, 88, 120)):
        h = 26
        im = Image.new("L", (b, h), 0)
        z = random.Random(70 + i)
        unten = [(x, h - 2 - abs(2 * x / b - 1) ** 2 * 15 - z.uniform(0, 6)) for x in range(b, -1, -9)]
        ImageDraw.Draw(im).polygon([(0, 3), (b, 3)] + unten, fill=255)
        malen(gestein(np.asarray(im) > 0, 70 + i, "#5f6b86", 12, 5), f"sims{i + 1}")


def schneesims():
    """Sieht von Weitem aus wie die Simse aus Fels. Darunter ist aber kein Stein, nur gefrorener Schnee."""
    for i, b in enumerate((64, 88)):
        h = 18
        im = Image.new("L", (b, h), 0)
        z = random.Random(80 + i)
        unten = [(x, h - 2 - abs(2 * x / b - 1) ** 2 * 10 - z.uniform(0, 5)) for x in range(b, -1, -7)]
        ImageDraw.Draw(im).polygon([(0, 2), (b, 2)] + unten, fill=255)
        malen(gestein(np.asarray(im) > 0, 80 + i, "#a9c6df", 9, 5), f"schneesims{i + 1}")


def hohl(b, h, saat, hoch, tief=0):
    """Der Hohlraum: unten flach, oben gewölbt und zackig."""
    z = random.Random(saat)
    pts = [(0, h - tief - hoch * .62)]
    n = b // 12
    for i in range(1, n):
        t = i / n
        k = .62 + .38 * math.sin(math.pi * t) ** .7
        pts.append((t * b, h - tief - hoch * k * z.uniform(.88, 1.03)))
    pts += [(b, h - tief - hoch * .62), (b, h - tief), (0, h - tief)]
    im = Image.new("L", (b, h), 0)
    ImageDraw.Draw(im).polygon(pts, fill=255)
    return np.asarray(im) > 0


def hoehle(name, b, h, saat, hoch, eis=0, moos=False, licht="#7f86a0"):
    """Zwei Bilder: der Berg mit der Höhle darin und die Wand davor, die verschwindet, sobald er hineingeht."""
    z = random.Random(saat)
    berg = haufen(b, h, saat, .3, .12)
    leer = hohl(b, h, saat + 1, hoch) & berg
    a = gestein(berg, saat, "#66718c", 17, 9)
    innen = gestein(leer, saat + 2, "#3f4560", 13)
    y, x = np.mgrid[0:h, 0:b]
    # Die Wand hinten wird zur Mitte hin wärmer, zum Rand hin dunkel.
    mitte = np.clip(1 - np.abs(x / b - .5) * 2.2, 0, 1)[..., None]
    f = innen[..., :3].astype(float)
    f = f * (.62 + .3 * mitte) + f3(licht) * .13 * mitte
    innen[..., :3] = np.clip(f, 0, 255)
    a[leer] = innen[leer]
    decke = np.array([np.argmax(leer[:, q]) if leer[:, q].any() else h for q in range(b)])
    for q in range(b):                                              # Kante der Decke
        if decke[q] < h - 4:
            a[decke[q], q, :3] = f3("#262b40")
            a[decke[q] + 1, q, :3] = f3("#2f3650")
    im = Image.fromarray(a, "RGBA")
    d = ImageDraw.Draw(im)
    for _ in range(eis):                                            # Eiszapfen
        q = z.randrange(14, b - 14)
        lang, breit = z.uniform(6, 17), z.uniform(1.2, 2.6)
        d.polygon([(q - breit, decke[q]), (q + breit, decke[q]), (q, decke[q] + lang)], fill=c("#9cc8e6"))
        d.line([(q - 1, decke[q]), (q - .4, decke[q] + lang * .7)], fill=c("#e8f5fb"))
    if moos:
        for _ in range(b // 3):
            q = z.randrange(10, b - 10)
            d.line([(q, h - 1), (q, h - 1 - z.randint(1, 3))], fill=c(z.choice(("#6f9a5c", "#86b06a", "#5b8453"))))
    speichern(im, ZIEL / f"{name}_innen.png")
    vorn = gestein(leer, saat, "#66718c", 17)
    rand = 46
    zack = [np.interp(np.arange(h), *zip(*[(q * 9, rand + z.uniform(-9, 9)) for q in range(h // 9 + 2)])) for _ in range(2)]
    offen = (x < zack[0][:, None]) | (x > b - zack[1][:, None])
    vorn[offen] = 0
    kante = ~offen & (np.roll(offen, 1, 1) | np.roll(offen, -1, 1))
    vorn[kante & leer, :3] = f3("#3a4260")
    malen(vorn, f"{name}_vorn")


def hoehlen():
    hoehle("hoehle1", 330, 150, 11, 74, eis=9)
    hoehle("hoehle2", 420, 170, 17, 88, eis=4, moos=True, licht="#9fae9a")
    hoehle("hoehle3", 340, 150, 26, 76, eis=12, licht="#b09a78")
    hoehle("hoehle4", 260, 130, 33, 70, eis=26, licht="#8fc4e6")


def eishalle():
    """Eine Halle im Berg, 1780 lang. Der Boden steigt, und die Decke steigt mit."""
    sys.path.insert(0, "szenen")
    from eishalle import BREIT, HOCH, boden
    unten = 60
    b, h = BREIT, 520
    z = random.Random(41)
    grund = h - unten                                                # Bildzeile, auf der der Eingang steht
    pts = [(0, grund - 62)]
    for x in range(22, b, 22):
        rand = min(1, x / 90, (b - x) / 90)
        wo = grund + boden(x, True) - (62 + (HOCH - 62) * rand) + z.uniform(-9, 7)
        pts.append((x, wo))
    pts += [(b, grund + boden(b, True) - 62), (b, h), (0, h)]
    im = Image.new("L", (b, h), 0)
    ImageDraw.Draw(im).polygon(pts, fill=255)
    leer = np.asarray(im) > 0
    # Vorn und hinten fällt der Berg schräg ab, der Eingang liegt in der Schräge.
    ein, aus_ = grund - 66, grund + boden(b, True) - 66
    gipfel = [(0, h), (0, ein), (16, ein - 26), (34, ein - 34), (58, ein - 96), (84, ein - 118), (112, ein - 190), (150, ein - 214)]
    gipfel += [(x, 34 + z.uniform(-26, 34)) for x in range(196, b - 180, 31)]
    gipfel += [(b - 150, aus_ - 206), (b - 118, aus_ - 150), (b - 84, aus_ - 122), (b - 60, aus_ - 62), (b - 30, aus_ - 34), (b - 14, aus_ - 20), (b, aus_), (b, h)]
    im = Image.new("L", (b, h), 0)
    ImageDraw.Draw(im).polygon(gipfel, fill=255)
    berg = np.asarray(im) > 0
    a = gestein(berg, 300, "#66718c", 19, 9)
    innen = gestein(leer, 700, "#46648c", 14)
    y, x = np.mgrid[0:h, 0:b]
    decke = np.array([int(np.argmax(leer[:, q])) for q in range(b)])
    t = np.clip((y - decke[None]) / HOCH, 0, 1)[..., None]
    f = innen[..., :3] * (.62 + .3 * t)
    licht = sum(np.exp(-((x - m) / w) ** 2) for m, w in ((240, 90), (620, 120), (1120, 100), (1500, 110)))[..., None]
    f = f + f3("#8fd0ee") * .2 * licht * (1 - .6 * t)
    # Im Eis hinten ziehen sich helle Schlieren.
    schliere = (np.sin(x * .034 + 3 * np.sin(y * .05) + y * .09) > .94)[..., None]
    f = np.where(schliere, f + 16, f)
    innen[..., :3] = np.clip(f, 0, 255)
    a[leer] = innen[leer]
    for q in range(b):
        a[decke[q]:decke[q] + 2, q, :3] = f3("#263350")
    im = Image.fromarray(a, "RGBA")
    d = ImageDraw.Draw(im)
    for _ in range(170):
        q = z.randrange(20, b - 20)
        lang, breit = z.uniform(5, 26), z.uniform(1.2, 3.4)
        o = decke[q]
        d.polygon([(q - breit, o), (q + breit, o), (q, o + lang)], fill=c("#8fc0e2"))
        d.line([(q - 1, o), (q - .4, o + lang * .7)], fill=c("#e8f5fb"))
    # Säulen, die von oben bis unten gefroren sind. In zweien steckt ein Fisch.
    for i, m in enumerate((250, 610, 720, 1140, 1370, 1610)):
        o, u, w = decke[m], int(grund + boden(m, True)), z.uniform(13, 20)
        for yy in range(o, u):
            k = (yy - o) / (u - o)
            ww = w * (.55 + .45 * abs(2 * k - 1) ** 1.5) + math.sin(yy * .3 + i) * 1.2
            for xx in range(int(m - ww), int(m + ww) + 1):
                r = (xx - m) / ww
                ton = "#e4f4fb" if -.72 < r < -.5 else "#a8d3ec" if r < .1 else "#7fb4da" if r < .72 else "#5a8cba"
                if im.getpixel((xx, yy))[3]:
                    im.putpixel((xx, yy), c(ton))
        if i in (1, 4):
            fy = (o + u) // 2 + 8
            d.polygon([(m - 7, fy), (m - 2, fy - 3), (m + 4, fy - 1), (m + 8, fy - 4), (m + 8, fy + 3), (m + 4, fy + 1), (m - 2, fy + 3)], fill=c("#4d7296"))
            d.point((m - 5, fy - 1), fill=c("#1f3350"))
    speichern(im, ZIEL / "eishalle_innen.png")
    vorn = gestein(leer & berg, 300, "#66718c", 19)
    zack = [np.interp(np.arange(h), *zip(*[(q * 9, 46 + z.uniform(-9, 9)) for q in range(h // 9 + 2)])) for _ in range(2)]
    offen = (x < zack[0][:, None]) | (x > b - zack[1][:, None])
    vorn[offen] = 0
    vorn[y > grund + np.array([boden(q, True) for q in range(b)])[None] + 3] = 0
    malen(vorn, "eishalle_vorn")


def eiswand():
    """Acht Bilder: Erst glänzt sie, dann wird sie dünn, dann bleibt eine Pfütze."""
    b, h = 34, 112
    z = random.Random(12)
    kante = np.interp(np.arange(h), np.arange(0, h + 9, 9), [z.uniform(-2.4, 2.4) for _ in range(0, h + 9, 9)])
    aus = Image.new("RGBA", (b * 8, h), (0, 0, 0, 0))
    for i in range(8):
        t = i / 7
        for y in range(h):
            k = y / h
            w = (13 + 2.5 * math.sin(y * .11) + kante[y]) * (1 - t ** 1.4 * (.75 + .5 * math.sin(math.pi * k)))
            loch = t > .5 and abs(k - .55) < (t - .5) * .8
            if w < 1.5 or loch or i == 7:
                continue
            for x in range(int(17 - w), int(17 + w) + 1):
                r = (x - 17) / w
                ton = "#f0fafd" if -.7 < r < -.45 else "#b4dcf0" if r < .15 else "#8abfe0" if r < .7 else "#6399c6"
                if math.sin((x + y * .7) * .5) > .93:
                    ton = "#d4edf7"
                aus.putpixel((b * i + x, y), c(ton))
        if i:
            ImageDraw.Draw(aus).ellipse((b * i + 17 - 16 * t, h - 3, b * i + 17 + 16 * t, h - 1), fill=c("#7fc0dc"))
    speichern(aus, ZIEL / "eiswand.png")


# ------------------------------------------------------------------ Was herumliegt und wächst

def streifen(name, b, h, bilder):
    aus = Image.new("RGBA", (b * len(bilder), h), (0, 0, 0, 0))
    for i, m in enumerate(bilder):
        bl = Blatt(b, h)
        m(bl)
        aus.paste(bl.im, (i * b, 0))
    speichern(entroeten(aus), ZIEL / f"{name}.png")


def arve(name, b, h, saat, schief=0.0, schnee=True):
    """Eine Zirbe an der Baumgrenze: dicker Stamm, dichte dunkle Büschel, auf jedem liegt Schnee."""
    z = random.Random(saat)
    bl = Blatt(b, h)
    def achse(t):
        return b * .46 + schief * t * t * b + math.sin(t * 5 + saat) * 1.6
    for i in range(60):
        t = i / 59
        w = 3.6 * (1 - t) + .8
        bl.kasten(round(achse(t) - w), round(h - 1 - t * h * .9), round(w * 2), 3, c("#5a5348", .8 + .25 * (i % 3 == 0)))
    q = .16
    while q < .97:
        weit = b * .47 * (1 - q) ** .7 * z.uniform(.7, 1.05) + 3
        y = h - 1 - q * h * .9
        for seite in (-1, 1):
            if z.random() < .16:
                continue
            ex = achse(q) + seite * weit
            n = max(3, int(weit / 3.4))
            for i in range(n + 1):
                t = i / n
                x, yy = achse(q) + (ex - achse(q)) * t, y + t * weit * .12 - math.sin(t * 3) * 1.5
                r = 3.6 * (1 - .4 * t) + z.uniform(-.4, .6)
                bl.oval(x, yy + 1.2, r + .6, r * .72, c("#22424a"))
                bl.oval(x, yy, r, r * .6, c("#2f5a58" if z.random() < .7 else "#3c6b62"))
                if schnee and z.random() < .8:
                    bl.oval(x, yy - r * .5, r * .86, 1.1, c("#eef4f3"))
                    bl.kasten(round(x - r * .4), round(yy - r * .5 + 1), max(1, round(r)), 1, c("#b3d0e6"))
        q += z.uniform(.055, .085)
    speichern(bl.im, ZIEL / f"{name}.png")


def latsche(name, b, h, saat, schnee=True):
    z = random.Random(saat)
    bl = Blatt(b, h)
    for i in range(b * 2):
        t = z.random()
        x = 4 + t * (b - 8)
        hoch = (1 - abs(2 * t - 1) ** 2.2) * (h - 7)
        y = h - 2 - z.random() * hoch
        bl.oval(x, y, z.uniform(2, 4), z.uniform(1.5, 2.6), c(z.choice(("#274a4b", "#2f5a55", "#3a6a5c", "#22404a"))))
    a = np.asarray(bl.im).copy()
    if schnee:
        for q in range(b):
            v = np.nonzero(a[:, q, 3])[0]
            if len(v) and math.sin(q * .5 + saat) + z.random() > .1:
                for t in range(z.randint(1, 3)):
                    a[min(h - 1, v[0] + t), q, :3] = f3("#eef4f3" if t < 2 else "#b3d0e6")
    malen(a, name)


def blumen():
    def blume(bl, x, h, f, licht, kelch, wieg=0.0, auf=1.0):
        bl.linie([(x, 15), (x + wieg, 15 - h)], c("#4d7d52"))
        bl.kasten(round(x) - 1, 13, 3, 1, c("#5f9460"))
        k = round(x + wieg)
        if kelch:                                                   # Enzian
            bl.kasten(k - 1, 15 - h - 3, 3, 4, c(f))
            bl.kasten(k - 1 - round(auf), 15 - h - 4, 3 + 2 * round(auf), 1, c(licht))
            bl.kasten(k, 15 - h - 4, 1, 1, c("#1f2f6b"))
        else:                                                       # Edelweiß
            for dx, dy in ((-2, 0), (2, 0), (0, -1), (-1, 1), (1, 1), (-1, -1), (1, -1)):
                bl.kasten(k + dx, 15 - h - 2 + dy, 1, 1, c(f if (dx + dy) % 2 else licht))
            bl.kasten(k, 15 - h - 2, 1, 1, c("#d9cc7a"))
    for name, f, l, kelch, orte in (("enzian", "#3459c4", "#5b86e8", True, ((5, 5), (11, 7), (17, 4))), ("edelweiss", "#dfe5dc", "#f7f8f0", False, ((6, 6), (13, 8), (19, 5)))):
        def bild(i, f=f, l=l, kelch=kelch, orte=orte):
            def m(bl):
                for j, (x, h) in enumerate(orte):
                    blume(bl, x, h, f, l, kelch, 1.6 * math.sin(i * .9 + j) * (i > 0) * (1 - i / 9), 0 if kelch and i > 5 else 1)
            return m
        streifen(name, 24, 16, [bild(i) for i in range(9)])


def kleines():
    z = random.Random(3)

    def bruecke(bl):                                                # Schnee über einer Spalte. Unten sieht man, wie dünn er ist
        for x in range(bl.b):
            t = 2 * x / (bl.b - 1) - 1
            dick = 5 + 7 * t * t + math.sin(x * .7) * 1.1 + z.uniform(0, 1)
            for y in range(int(dick)):
                bl.kasten(x, y, 1, 1, c(SCHNEE[0] if y < 2 else SCHNEE[1] if y < 4 else SCHNEE[2] if y < dick - 2 else SCHNEE[3]))
        for x in (24, 25, 51, 74):
            bl.linie([(x, 1), (x + z.uniform(-2, 2), 5)], c(SCHNEE[3]))
    streifen("schneebruecke", 96, 14, [bruecke])

    def eis(bl):
        for x in range(bl.b):
            for y in range(9):
                f = "#dff1f8" if y == 0 else "#a9d6ec" if y < 3 else "#7fbcdf" if y < 6 else "#5a9ccb"
                if (x * 2 + y * 5) % 23 == 0 or (x - y * 2) % 31 == 0:
                    f = "#eefaff"
                bl.kasten(x, y, 1, 1, c(f))
    streifen("eisplatte", 72, 9, [eis])

    # Der Schneeball: Reihe für Reihe größer, daneben dieselbe Kugel weitergedreht
    gross, dreh = 8, 12
    B = 52
    blatt = Image.new("RGBA", (B * dreh, B * gross), (0, 0, 0, 0))
    flecken = [(z.uniform(0, 6.28), z.uniform(.2, .92), z.uniform(.06, .17), z.choice((SCHNEE[1], SCHNEE[1], SCHNEE[2], "#c9cdc6"))) for _ in range(17)]
    for r_ in range(gross):
        r = 5 + r_ * 2.6
        for d_ in range(dreh):
            bl = Blatt(B, B)
            m = B / 2
            for y in range(B):
                for x in range(B):
                    dx, dy = (x + .5 - m) / r, (y + .5 - m) / r
                    if dx * dx + dy * dy > 1 + .06 * math.sin(5 * math.atan2(dy, dx) + d_ * 6.28 / dreh):
                        continue
                    f = SCHNEE[0]
                    for w, a, gr, ff in flecken:
                        ww = w + d_ * 6.28 / dreh
                        if (dx - a * math.cos(ww)) ** 2 + (dy - a * math.sin(ww)) ** 2 < gr * gr:
                            f = ff
                    s = dx * .55 + dy * .85
                    if s > .62 + .1 * BAYER[y % 4, x % 4]:
                        f = SCHNEE[2] if s < .88 else SCHNEE[3]
                    elif s > .3 + .2 * BAYER[y % 4, x % 4] and f == SCHNEE[0]:
                        f = SCHNEE[1]
                    bl.kasten(x, y, 1, 1, c(f))
            blatt.paste(bl.im, (d_ * B, r_ * B))
    speichern(blatt, ZIEL / "schneeball.png")

    def zapfen(i):
        def m(bl):
            for j, (x, l, b) in enumerate(((4, 13, 2.4), (10, 22, 3), (16, 17, 2.6), (22, 25, 3), (28, 12, 2.2))):
                w = 1.4 * math.sin(i * 1.7 + j) * (i > 0) * (1 - i / 9)
                bl.flaeche([(x - b, 0), (x + b, 0), (x + w, l)], c("#94c4e4"))
                bl.linie([(x - 1, 0), (x + w - .4, l * .8)], c("#eefaff"))
                if i and (i + j) % 4 == 1:
                    bl.kasten(round(x + w), round(l * .5), 1, 1, c("#ffffff"))
        return m
    streifen("zapfen", 32, 28, [zapfen(i) for i in range(10)])

    def horst(bl):
        zz = random.Random(8)
        for _ in range(150):
            x = zz.uniform(6, 110)
            t = 2 * x / 116 - 1
            y = 30 - 3 - (1 - t * t) * 2 - zz.random() * (9 + 9 * t * t)
            l, w = zz.uniform(6, 17), zz.uniform(-.35, .35)
            bl.linie([(x - l * math.cos(w) / 2, y - l * math.sin(w) / 2), (x + l * math.cos(w) / 2, y + l * math.sin(w) / 2)], c("#6a5c45", zz.uniform(.6, 1.35)))
    streifen("horst", 116, 30, [horst])

    def feder(bl):
        bl.linie([(1, 8), (16, 2)], c("#8d8574"))
        for i in range(12):
            x, y = 4 + i, 7 - i * .4
            bl.linie([(x, y), (x - 2, y - 2)], c("#3f3d43"))
            bl.linie([(x, y), (x - 1, y + 2)], c("#55525a"))
    streifen("feder", 18, 10, [feder])

    def holz(bl):                                                   # ein Arm voll Äste
        zz = random.Random(2)
        for i in range(11):
            y, w = 9 - (i % 4) * 1.7, zz.uniform(-.13, .13)
            x, l = zz.uniform(12, 18), zz.uniform(9, 13)
            bl.linie([(x - l, y - w * l), (x + l, y + w * l)], c("#7a694e", zz.uniform(.62, 1.25)))
        bl.kasten(13, 2, 2, 9, c("#4d4333"))
    streifen("holz", 30, 12, [holz])

    def fuellung(bl):                                               # Schnee, der in der Spalte festsitzt
        zz = random.Random(8)
        bl.flaeche([(0, 3), (20, 1), (54, 0), (88, 1), (108, 3), (108, 60), (90, 82), (54, 94), (18, 80), (0, 58)], c("#c6dbe9"))
        bl.flaeche([(0, 3), (20, 1), (54, 0), (88, 1), (108, 3), (108, 9), (70, 7), (30, 8), (0, 10)], c("#f6f8f4"))
        for _ in range(26):
            x, y, r = zz.uniform(4, 104), zz.uniform(14, 66), zz.uniform(3, 10)
            bl.flaeche([(x + r * math.cos(k * .7), y + r * .7 * math.sin(k * .7)) for k in range(9)], c(zz.choice(("#d8e8f1", "#a9c9e2", "#b9d3e6", "#e8f1f4"))))
    streifen("fuellung", 108, 96, [fuellung])

    def ring(bl):
        zz = random.Random(4)
        bl.oval(20, 9, 13, 3, c("#3b3a40"))
        for i in range(9):
            bl.oval(4 + i * 4, 10 - abs(i - 4) * -.3, zz.uniform(2.4, 3.3), zz.uniform(1.8, 2.5), c("#7d869b", zz.uniform(.75, 1.1)))
            bl.kasten(3 + i * 4, 8, 2, 1, c("#a9b2c4"))
    streifen("feuerring", 40, 13, [ring])

    def quelle(bl):                                                 # ein warmes Becken im Fels
        for x in range(bl.b):
            t = 2 * x / (bl.b - 1) - 1
            tief = 13 * (1 - abs(t) ** 4)
            for y in range(int(tief)):
                f = "#c8f0e4" if y == 0 else "#7fd0c4" if y < 3 else "#4fb0ad" if y < 7 else "#36909a"
                bl.kasten(x, y, 1, 1, c(f))
    streifen("quelle", 118, 14, [quelle])


def panorama():
    """Vom Gipfel sieht er zurück: ganz unten der See, die Dächer darin, das Land, und am Rand im Dunst die Stadt."""
    b, h = 900, 400
    z = random.Random(12)
    a = np.zeros((h, b, 4), np.uint8)
    dunst, wiese, wasser = f3("#c3d6e4"), f3("#7fa98d"), f3("#5f9fc6")
    r = rauschen(b, h, (90, 9), 5, False) * .6 + rauschen(b, h, (30, 4), 6, False) * .4
    horizont, fuss = 214, 330
    for y in range(horizont, fuss):
        t = (y - horizont) / (fuss - horizont)
        for x in range(b):
            m = BAYER[y % 4, x % 4]
            see = r[y, x] + .34 * math.exp(-((x - 520) / 150) ** 2 - ((t - .55) / .24) ** 2) > .66 + .02 * m
            f = wasser if see else wiese * (.86 + .3 * (r[y, x] > .5))
            w = math.floor((1 - t) ** .8 * 9 + m) / 9
            a[y, x, :3] = f + (dunst - f) * min(1, w * .92)
            a[y, x, 3] = 255
    im = Image.fromarray(a, "RGBA")
    d = ImageDraw.Draw(im)
    def ferne(f, w):
        return tuple(int(v) for v in f3(f) + (dunst - f3(f)) * w) + (255,)
    for x in range(476, 560, 5):                                    # Dächer im See
        y = 276 + (x * 7) % 9
        d.polygon([(x, y), (x + 2, y - 2), (x + 4, y)], fill=ferne("#5a6878", .3))
    d.rectangle([530, 266, 532, 279], fill=ferne("#5a6878", .3))
    for i in range(26):                                             # das Neubauviertel, daneben ein Kran
        x = 250 + i * 4 + z.randint(0, 2)
        d.rectangle([x, 236 - z.randint(2, 7), x + 2, 237], fill=ferne("#6c7a8c", .5))
    d.line([(300, 236), (300, 224)], fill=ferne("#6c7a8c", .5)); d.line([(295, 224), (310, 224)], fill=ferne("#6c7a8c", .5))
    for i in range(64):                                             # die Stadt, kaum noch zu sehen
        x = 60 + i * 2.6 + z.uniform(-1, 1)
        hoch = 3 + 13 * math.exp(-((i - 34) / 13) ** 2) * z.uniform(.5, 1)
        d.rectangle([x, 219 - hoch, x + 2, 220], fill=ferne("#7485a0", .62))
    speichern(im, ZIEL / "panorama.png")


def baeume():
    arve("arve1", 58, 104, 3)
    arve("arve2", 46, 78, 8, .12)
    arve("arve3", 66, 120, 15, -.08)
    latsche("latsche1", 62, 24, 2)
    latsche("latsche2", 44, 19, 6)
    latsche("latsche3", 58, 26, 9, False)


if __name__ == "__main__":
    ebenen()
    felsen()
    hoehlen()
    eishalle()
    eiswand()
    baeume()
    blumen()
    kleines()
    panorama()
