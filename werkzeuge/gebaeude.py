"""Zeichnet Verfallsviertel, verlassene Häuser und Stadt: Ebenen, Fassaden, Gegenstände.

Rot kommt hier nirgends vor, es gehört dem Faden.
"""
import math
import random

import numpy as np
from PIL import Image, ImageDraw

from gemeinsam import GRAFIK, hexfarbe, speichern, verkleinern
from landschaft import BODEN, Ebene, ast, busch, g, huegel

BAYER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + .5) / 16


def c(h, m=1.0):
    r = hexfarbe(h) if isinstance(h, str) else h[:3]
    return tuple(int(max(0, min(255, v * m))) for v in r) + (255,)


def schattieren(im, oben=1.06, unten=.78, seite=.9):
    """Weicher Schatten nach unten und rechts, in groben Stufen gerastert."""
    a = np.asarray(im).astype(float)
    h, b = a.shape[:2]
    y, x = np.mgrid[0:h, 0:b]
    f = oben + (unten - oben) * y / h
    f *= 1 + (seite - 1) * (x / b)
    m = np.tile(BAYER, (h // 4 + 1, b // 4 + 1))[:h, :b]
    f = np.floor(f * 14 + m) / 14
    a[..., :3] = np.clip(a[..., :3] * f[..., None], 0, 255)
    return Image.fromarray(a.astype(np.uint8), "RGBA")


class Blatt:
    def __init__(self, b, h):
        self.b, self.h = b, h
        self.im = Image.new("RGBA", (b, h), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def kasten(self, x, y, b, h, f):
        if b < 1 or h < 1:
            return
        self.d.rectangle([x, y, x + b - 1, y + h - 1], fill=f)

    def linie(self, p, f, w=1):
        self.d.line([tuple(q) for q in p], fill=f, width=w)

    def flaeche(self, p, f):
        self.d.polygon([tuple(q) for q in p], fill=f)

    def oval(self, x, y, rx, ry, f):
        self.d.ellipse([x - rx, y - ry, x + rx, y + ry], fill=f)


# ------------------------------------------------------------------ Verfallsviertel

def wellblech(bl, z, x, y, b, h, f):
    bl.kasten(x, y, b, h, c(f))
    for i in range(0, b, 3):
        bl.linie([(x + i, y), (x + i, y + h - 1)], c(f, .82))
    for _ in range(max(1, b * h // 260)):
        rx, ry = x + z.randint(0, b - 1), y + z.randint(0, h - 2)
        bl.linie([(rx, ry), (rx, min(y + h - 1, ry + z.randint(2, 9)))], c("#8f7f55", z.uniform(.7, 1)))


def bretter(bl, z, x, y, b, h, f, quer=False):
    bl.kasten(x, y, b, h, c(f, .6))
    if quer:
        yy = y
        while yy < y + h:
            hh = min(z.randint(4, 6), y + h - yy)
            bl.kasten(x + z.randint(0, 1), yy, b - z.randint(0, 2), hh - 1, c(f, z.uniform(.82, 1.12)))
            yy += hh
    else:
        xx = x
        while xx < x + b:
            bb = min(z.randint(4, 7), x + b - xx)
            bl.kasten(xx, y + z.randint(0, 3), bb - 1, h, c(f, z.uniform(.82, 1.12)))
            xx += bb
    for _ in range(b * h // 160):
        px, py = x + z.randint(0, b - 1), y + z.randint(0, h - 1)
        bl.im.putpixel((min(bl.b - 1, px), min(bl.h - 1, py)), c(f, .5))


def huette(name, b, h, saat, stoffe, licht=False, rohr=True):
    z = random.Random(saat)
    bl = Blatt(b, h)
    teile = z.randint(2, 3)
    x = 6
    oben = h
    for i in range(teile):
        tb = (b - 12) // teile + z.randint(-6, 6)
        tb = min(tb, b - 6 - x)
        th = z.randint(int(h * .48), int(h * .72))
        f = stoffe[(i + saat) % len(stoffe)]
        y = h - th
        oben = min(oben, y)
        if z.random() < .55:
            bretter(bl, z, x, y, tb, th, f, z.random() < .4)
        else:
            wellblech(bl, z, x, y, tb, th, f)
        neig = z.randint(-5, 5)
        dach = [(x - 5, y - 3 + neig), (x + tb + 5, y - 3 - neig), (x + tb + 5, y + 1 - neig), (x - 5, y + 1 + neig)]
        bl.flaeche(dach, c("#5b6468", z.uniform(.7, .95)))
        for k in range(0, tb + 8, 3):
            t = k / (tb + 8)
            yy = y - 3 + neig - 2 * neig * t
            bl.linie([(x - 4 + k, yy), (x - 4 + k, yy + 3)], c("#3f474b"))
        if i == saat % teile:
            db = 15
            dx = x + (tb - db) // 2
            bl.kasten(dx, h - 31, db, 31, c("#14181a"))
            bl.linie([(dx - 1, h - 32), (dx + db, h - 32)], c("#8c835f"))
            bl.flaeche([(dx, h - 31), (dx + 6, h - 31), (dx + 4, h - 3), (dx, h)], c("#8a8357", .85))
        elif th > 40:
            fx, fy = x + tb // 2 - 6, y + 12
            bl.kasten(fx - 1, fy - 1, 14, 12, c("#3a3a30"))
            bl.kasten(fx, fy, 12, 10, c("#d8bd62") if licht else c("#1a2023"))
            bl.linie([(fx + 6, fy), (fx + 6, fy + 9)], c("#3a3a30"))
            if not licht:
                bl.linie([(fx - 2, fy + 8), (fx + 13, fy + 1)], c("#7f7752"), 2)
        x += tb - z.randint(0, 4)
    if rohr:
        rx = z.randint(12, b - 16)
        bl.kasten(rx, max(0, oben - 16), 4, 20, c("#50585b"))
        bl.kasten(rx - 1, max(0, oben - 18), 6, 3, c("#3b4245"))
    speichern(schattieren(bl.im, 1.04, .72), GRAFIK / f"verfall/{name}.png")


def verfall():
    z = random.Random(31)
    e = Ebene(900)
    huegel(e, z, 12, 5, g(.94))
    for i in range(34):
        x, b, h = z.uniform(0, 900), z.randint(18, 52), z.randint(12, 40)
        y = BODEN - 8 - h
        e.kasten(x, y, b, h + 20, g(z.uniform(.88, 1)))
        n = z.randint(-4, 4)
        e.flaeche([(x - 3, y + n), (x + b + 3, y - n), (x + b + 3, y - n + 3), (x - 3, y + n + 3)], g(.86))
        if z.random() < .3:
            e.linie([(x + b / 2, y), (x + b / 2, y - z.randint(6, 18))], g(.9))
    for i in range(6):
        x = i * 150 + z.uniform(-30, 30)
        e.linie([(x, BODEN), (x + z.uniform(-5, 5), BODEN - z.uniform(70, 110))], g(.95), 2)
    speichern(e.fertig(), GRAFIK / "verfall/fern.png")

    e = Ebene(1100)
    huegel(e, z, 3, 3, g(1))
    maste = []
    for i in range(17):
        x, b, h = i * 65 + z.uniform(-14, 14), z.randint(34, 78), z.randint(28, 74)
        y = BODEN - h
        t = z.uniform(.86, 1)
        e.kasten(x, y, b, h + 10, g(t))
        n = z.randint(-6, 6)
        e.flaeche([(x - 5, y + n - 1), (x + b + 5, y - n - 1), (x + b + 5, y - n + 3), (x - 5, y + n + 3)], g(t * .82))
        for k in range(int(x), int(x + b), 4):
            e.linie([(k, y + 5), (k, BODEN)], g(t * .94))
        if z.random() < .7:
            e.kasten(x + b * .3, y + h * .3, 9, 9, g(t * .62))
        if z.random() < .5:
            rx = x + z.uniform(4, b - 4)
            e.kasten(rx, y - 16, 3, 18, g(t * .85))
        if z.random() < .4:
            e.kasten(x + b * .2, y - 18, b * .55, 18, g(t * .92))
    for i in range(5):
        x = i * 220 + z.uniform(-40, 40)
        top = BODEN - z.uniform(120, 150)
        e.linie([(x, BODEN), (x + 4, top)], g(.8), 3)
        e.linie([(x - 9, top + 8), (x + 17, top + 6)], g(.8), 2)
        maste.append((x + 4, top + 7))
    for i in range(5):
        (x0, y0), (x1, y1) = maste[i], maste[(i + 1) % 5]
        if i == 4:
            x1 += 1100
        for v in (0, 5):
            pts = [(x0 + (x1 - x0) * t / 16, y0 + (y1 - y0) * t / 16 + math.sin(math.pi * t / 16) * (20 + v)) for t in range(17)]
            e.linie(pts, g(.82))
    speichern(e.fertig(), GRAFIK / "verfall/mitte.png")

    e = Ebene(1700)
    koepfe = []
    for x in (140, 900, 1380):
        kopf = x + z.uniform(-8, 8)
        e.linie([(x, BODEN + 80), (kopf, -10)], g(1), 9)
        for k in range(3):                         # Träger, an denen die Drähte hängen
            e.linie([(kopf - 12, 19 + k * 13), (kopf + 12, 18 + k * 13)], g(1), 2)
        koepfe.append(kopf)
    for a, b in zip(koepfe, koepfe[1:] + [koepfe[0] + 1700]):
        for k in range(3):
            tief = 34 + (b - a) * .02 + k * 3
            e.linie([(a + (b - a) * t / 40, 19 + k * 13 + tief * (1 - (t / 20 - 1) ** 2)) for t in range(41)], g(1))
    for x in (420, 1130):
        e.flaeche([(x, BODEN + 80), (x + 4, BODEN + 32), (x + 78, BODEN + 26), (x + 90, BODEN + 80)], g(1))
        for k in range(6):
            e.linie([(x + k * 14, BODEN + 30), (x + k * 14 + z.uniform(-9, 9), BODEN + 12)], g(1), 2)
    speichern(e.fertig(), GRAFIK / "verfall/vorn.png")

    stoffe = ["#7d7452", "#66757a", "#8a7f5a", "#59676a", "#736d57", "#6d7a66"]
    huette("huette1", 128, 96, 1, stoffe)
    huette("huette2", 150, 112, 5, stoffe, True)
    huette("huette3", 104, 84, 9, stoffe)
    huette("huette4", 170, 104, 14, stoffe, True)

    bl = Blatt(26, 34)                                  # Tonne mit Glut
    bl.kasten(3, 8, 20, 26, c("#4c565a"))
    for y in (8, 16, 25, 33):
        bl.linie([(2, y), (23, y)], c("#333b3e"))
    for x, y in ((8, 20), (15, 22), (11, 29), (18, 13)):
        bl.kasten(x, y, 2, 2, c("#e8c25a"))
    bl.oval(12.5, 8, 10, 2, c("#f0d780"))
    speichern(schattieren(bl.im, 1.05, .8), GRAFIK / "verfall/tonne.png")

    bl = Blatt(24, 17)
    bretter(bl, z, 0, 0, 24, 17, "#7a7050", True)
    bl.linie([(0, 0), (23, 16)], c("#8f8560"), 2)
    speichern(schattieren(bl.im), GRAFIK / "verfall/kiste.png")
    bl = Blatt(56, 36)
    bretter(bl, z, 2, 18, 26, 18, "#776d4e", True)
    bretter(bl, z, 29, 19, 25, 17, "#6a6a58", True)
    bretter(bl, z, 12, 0, 27, 18, "#837953", True)
    bl.linie([(12, 0), (38, 17)], c("#948a62"), 2)
    speichern(schattieren(bl.im), GRAFIK / "verfall/kisten.png")

    bl = Blatt(150, 120)                                # eingestürztes Dach zum Ducken
    for x in (10, 134):
        bl.kasten(x, 60, 5, 60, c("#4e4c3a"))
    wellblech(bl, z, 14, 0, 122, 74, "#5f6c70")
    bretter(bl, z, 22, 62, 108, 30, "#6f6749", True)
    bl.flaeche([(4, 84), (146, 90), (146, 99), (4, 95)], c("#56605f"))
    for k in range(6, 146, 4):
        bl.linie([(k, 86 + k // 30), (k, 95 + k // 40)], c("#434c4c"))
    for _ in range(9):
        x = z.randint(12, 138)
        bl.linie([(x, 95), (x + z.randint(-2, 2), 95 + z.randint(2, 6))], c("#434c4c"))
    speichern(schattieren(bl.im, 1.02, .75), GRAFIK / "verfall/dach.png")

    bl = Blatt(16, 170)                                 # Mast
    bl.linie([(8, 170), (7, 4)], c("#3f4140"), 4)
    bl.linie([(0, 14), (15, 12)], c("#3f4140"), 2)
    for x in (1, 14):
        bl.kasten(x - 1, 9, 2, 4, c("#7f8f92"))
    speichern(bl.im, GRAFIK / "verfall/mast.png")

    bl = Blatt(9, 46)                                   # Pfahl
    bl.flaeche([(2, 46), (3, 1), (6, 0), (7, 46)], c("#4a4a3c"))
    bl.linie([(3, 4), (3, 44)], c("#66654c"))
    speichern(bl.im, GRAFIK / "verfall/pfahl.png")

    bl = Blatt(150, 46)                                 # Wäscheleine
    leine = lambda x: 4 + math.sin(math.pi * x / 150) * 7
    bl.linie([(x, leine(x)) for x in range(0, 151, 5)], c("#3a4144"))
    for x, b, h, f in ((14, 16, 22, "#a89a5e"), (36, 12, 15, "#7d9096"), (54, 20, 26, "#c0bd9d"), (80, 11, 13, "#5f7f78"),
                       (97, 17, 21, "#8f8b6a"), (120, 13, 17, "#74868f")):
        y = leine(x + b / 2)
        bl.flaeche([(x, y), (x + b, y), (x + b - 1, y + h), (x + b * .5, y + h - 2), (x + 1, y + h + 1)], c(f))
        bl.linie([(x + b - 3, y + 2), (x + b - 3, y + h - 2)], c(f, .82))
    speichern(bl.im, GRAFIK / "verfall/leine.png")

    bl = Blatt(64, 26)                                  # Schrotthaufen
    for _ in range(46):
        x = z.gauss(32, 13)
        y = 26 - abs(z.gauss(0, 1)) * 10 * max(.1, 1 - abs(x - 32) / 34)
        w = z.uniform(0, 3.14)
        l = z.uniform(4, 11)
        bl.linie([(x - math.cos(w) * l, min(25, y + math.sin(w) * l * .5)), (x + math.cos(w) * l, min(25, y - math.sin(w) * l * .5))],
                 c(z.choice(("#5a666a", "#746c4d", "#434c50", "#857c57"))), 2)
    speichern(bl.im, GRAFIK / "verfall/schrott.png")


# ------------------------------------------------------------------ Spuren von Leben

def grob(b, h, malen, f=8):
    """Zeichnet achtmal so groß und rechnet auf harte Pixel herunter."""
    im = Image.new("RGBA", (b * f, h * f), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    p = lambda pts: [(x * f, y * f) for x, y in pts]
    malen(d, p, f)
    return verkleinern(im, f, .42)


def pferd(heil):
    """Schaukelpferd: in der Stadt neu, im Viertel zerbrochen. Gleiche Form, gleiche Flecken."""
    m = (lambda h, k=1.0: c(h, k)) if heil else (lambda h, k=1.0: tuple(int(v * .62 + w * .38) for v, w in zip(c(h, k * .86)[:3], (104, 102, 88))) + (255,))
    leib, dunkel, sattel, hell, holz = m("#3f9a94"), m("#2f7672"), m("#d9b63f"), m("#e4e2d2"), m("#a98a52")

    def malen(d, p, f):
        kufe = [(2, 21.5), (6, 24), (11, 25.2), (17, 25.4), (23, 24.6), (28, 22), (30, 19.5)]
        if not heil:
            kufe = kufe[2:]
        d.line(p(kufe), fill=holz, width=int(1.7 * f), joint="curve")
        for a, b in (((9, 16), (6.5, 24.4)), ((20, 16), (24, 24.2))):
            d.line(p([a, b]), fill=dunkel, width=int(2.2 * f))
        for a, b in (((11, 16), (11, 25)), ((18.5, 16), (19.5, 25))):
            d.line(p([a, b]), fill=leib, width=int(2.4 * f))
        if heil:
            d.polygon(p([(7, 11), (3, 13), (2, 19), (4.5, 18), (6, 14.5), (8.5, 13.5)]), fill=hell)
        d.ellipse(p([(6.5, 9.5), (22.5, 18.5)])[0] + p([(6.5, 9.5), (22.5, 18.5)])[1], fill=leib)
        d.polygon(p([(17, 11), (21, 3.5), (25.5, 5), (22.5, 16)]), fill=leib)
        d.polygon(p([(20.5, 3.5), (25, 2.8), (30, 7.4), (28.6, 10), (24.5, 8.6)]), fill=leib)
        if heil:
            d.polygon(p([(21, 4), (21.6, .2), (24, 3.4)]), fill=leib)
        d.polygon(p([(16, 11.5), (19.6, 3.2), (21.6, 3.4), (18.8, 12)]), fill=hell)
        d.polygon(p([(10, 9.2), (17, 9.2), (17, 11), (15.6, 14.5), (11.4, 14.5)]), fill=sattel)
        for x, y in ((8.6, 13.4), (19.6, 14.6), (22.2, 10.4)):
            d.ellipse([(x - 1) * f, (y - 1) * f, (x + 1) * f, (y + 1) * f], fill=hell)
        d.ellipse([25 * f, 5 * f, 26.2 * f, 6.2 * f], fill=c("#1c2328"))
        if not heil:
            d.line(p([(12, 9), (13.4, 13), (12.4, 18.6)]), fill=c("#22282a"), width=f)
    im = grob(31, 27, malen)
    if not heil:
        gross = Image.new("RGBA", (37, 37), (0, 0, 0, 0))
        gross.alpha_composite(im, (3, 5))
        im = gross.rotate(24, Image.NEAREST)
        im = im.crop(im.getbbox())
    return im


def spuren():
    """Alles, was die Leute liegen gelassen haben."""
    z = random.Random(77)
    ziel = GRAFIK / "verfall"
    speichern(pferd(False), ziel / "pferd.png")
    speichern(pferd(True), GRAFIK / "stadt/pferd.png")

    # Fahrrad, zum Flicken auf den Kopf gestellt. Das vordere Rad ist ein eigenes Bild und dreht sich.
    bl = Blatt(42, 27)
    rahmen, grau = c("#2f5a60"), c("#565d5c")
    bl.d.ellipse([2, 1, 16, 15], outline=c("#1f2526"))
    for w in np.linspace(0, math.pi, 4)[:-1]:
        bl.linie([(9 - 6 * math.cos(w), 8 - 6 * math.sin(w)), (9 + 6 * math.cos(w), 8 + 6 * math.sin(w))], grau)
    bl.linie([(9, 8), (18, 13), (14, 21), (9, 8)], rahmen, 2)
    bl.linie([(14, 21), (28, 20), (18, 13)], rahmen, 2)
    bl.linie([(31, 8), (28, 20), (27, 24)], rahmen, 2)
    bl.kasten(9, 23, 10, 3, c("#2a2b26"))
    bl.linie([(14, 21), (14, 24)], grau)
    bl.linie([(27, 24), (33, 25), (34, 23)], c("#3a3b34"), 1)
    bl.oval(18, 13, 1.6, 1.6, c("#a5a894"))
    bl.linie([(18, 13), (21, 9)], grau)
    speichern(bl.im, ziel / "fahrrad.png")
    bl = Blatt(15, 15)
    bl.d.ellipse([0, 0, 14, 14], outline=c("#1f2526"))
    for w in np.linspace(0, math.pi, 4)[:-1]:
        bl.linie([(7 - 6 * math.cos(w), 7 - 6 * math.sin(w)), (7 + 6 * math.cos(w), 7 + 6 * math.sin(w))], grau)
    bl.kasten(10, 6, 2, 2, c("#e0c25c"))
    speichern(bl.im, ziel / "speichenrad.png")
    bl = Blatt(26, 9)                                   # Werkzeug
    bl.kasten(0, 3, 13, 6, c("#6d6a4a"))
    bl.linie([(2, 3), (4, 0), (9, 0), (11, 3)], c("#4b4a38"))
    bl.linie([(16, 8), (24, 7)], c("#98a1a2"))
    bl.kasten(23, 6, 3, 3, c("#98a1a2"))
    speichern(bl.im, ziel / "werkzeug.png")

    # Wäsche: Die Hälfte hängt, beim letzten Stück fehlt die zweite Klammer.
    bl = Blatt(172, 62)
    for x in (3, 166):
        bl.kasten(x, 3, 2, 59, c("#57543f"))
        bl.kasten(x - 3, 3, 8, 2, c("#57543f"))
    leine = lambda x: 5 + math.sin(math.pi * x / 172) * 5
    bl.linie([(x, leine(x)) for x in range(4, 169, 4)], c("#3a4144"))
    for x, b, h, f in ((12, 24, 29, "#b7b7a2"), (39, 12, 16, "#7d9096"), (54, 12, 16, "#7d9096"), (70, 21, 25, "#a89a5e")):
        y = leine(x + b / 2)
        bl.flaeche([(x, y), (x + b, y), (x + b - 1, y + h), (x + b * .5, y + h - 1), (x + 1, y + h + 1)], c(f))
        for k in (.35, .72):
            bl.linie([(x + b * k, y + 3), (x + b * k, y + h - 3)], c(f, .86))
        for k in (1, b - 2):
            bl.kasten(int(x + k), int(y) - 2, 1, 4, c("#c9b98a"))
    for x in (126, 133, 141, 152):
        bl.kasten(x, int(leine(x)) - 1, 1, 4, c("#c9b98a"))
    speichern(bl.im, ziel / "waesche.png")
    bl = Blatt(16, 34)                                  # hängt nur noch an einer Ecke
    bl.flaeche([(2, 1), (4, 0), (14, 17), (12, 27), (7, 33), (3, 24), (1, 10)], c("#c3c6bb"))
    bl.linie([(4, 5), (9, 19), (8, 29)], c("#c3c6bb", .82))
    bl.linie([(3, 8), (5, 22)], c("#c3c6bb", .88))
    bl.kasten(2, 0, 1, 4, c("#c9b98a"))
    speichern(bl.im, ziel / "waesche_lose.png")
    bl = Blatt(30, 17)                                  # Korb, ein Ärmel hängt heraus
    bl.oval(13, 5, 10, 4, c("#b7b7a2"))
    bl.oval(17, 4, 6, 3, c("#7d9096"))
    bl.kasten(1, 6, 24, 11, c("#7d7550"))
    for y in range(8, 17, 3):
        bl.linie([(1, y), (24, y)], c("#665f40"))
    bl.flaeche([(21, 5), (27, 7), (29, 14), (26, 15), (24, 9), (20, 8)], c("#a89a5e"))
    speichern(bl.im, ziel / "korb.png")

    # Offene Stube: gedeckt für vier, niemand da.
    bl = Blatt(176, 100)
    bretter(bl, z, 8, 14, 160, 86, "#4d4a3a", False)
    bl.kasten(8, 90, 160, 10, c("#38362b"))
    for x in range(8, 168, 13):
        bl.linie([(x, 90), (x - 4, 99)], c("#2b2a22"))
    bl.kasten(20, 34, 30, 2, c("#77704e"))              # Regal
    for x, hh, f in ((22, 6, "#8d9a92"), (27, 4, "#c1b98e"), (32, 7, "#6f8a90"), (38, 4, "#c1b98e"), (43, 5, "#8d9a92")):
        bl.kasten(x, 34 - hh, 4, hh, c(f))
    bl.kasten(136, 30, 16, 14, c("#7b7454"))            # Kalender
    bl.kasten(137, 31, 14, 12, c("#c8c5ad"))
    for q in range(3):
        for s in range(4):
            if q * 4 + s < 7:
                bl.linie([(138 + s * 3, 35 + q * 3), (139 + s * 3, 34 + q * 3)], c("#5e6668"))
    bl.kasten(118, 40, 1, 3, c("#c1b98e"))              # Haken mit Jacke
    bl.flaeche([(115, 42), (122, 42), (124, 60), (113, 60)], c("#5f7480"))
    bl.linie([(118, 43), (118, 59)], c("#4b5d67"))
    bl.linie([(86, 14), (86, 33)], c("#22231d"))        # Lampe
    bl.flaeche([(80, 38), (92, 38), (88, 33), (84, 33)], c("#8a8357"))
    bl.kasten(84, 38, 5, 2, c("#f0dc95"))
    tuch = c("#c4c2ac")
    bl.kasten(60, 78, 2, 16, c("#5d5639"))              # Tisch mit Tuch
    bl.kasten(110, 78, 2, 16, c("#5d5639"))
    bl.kasten(56, 76, 60, 2, tuch)
    bl.flaeche([(56, 78), (115, 78), (113, 84), (104, 82), (92, 85), (78, 82), (66, 85), (58, 83)], c("#c4c2ac", .86))
    for x in (59, 71, 95, 107):                         # vier Teller, vier Becher
        bl.kasten(x, 75, 7, 1, c("#e6e6da"))
        bl.kasten(x + 1, 74, 5, 1, c("#b99f55"))
        bl.kasten(x - 2, 73, 2, 3, c("#7f9ea6"))
    bl.kasten(81, 69, 11, 7, c("#5b686c"))              # Topf
    bl.kasten(79, 70, 15, 1, c("#8b999b"))
    bl.linie([(88, 69), (93, 62)], c("#a5a894"))
    stuhl(bl, 45, 94, 1)
    stuhl(bl, 128, 94, -1)
    bl.flaeche([(140, 94), (142, 89), (157, 90), (158, 94)], c("#6f6747"))   # einer ist umgefallen
    bl.linie([(142, 89), (141, 84), (151, 85), (152, 89)], c("#6f6747"))
    for x in (6, 166):
        bl.kasten(x, 12, 5, 88, c("#5a5540"))
    bl.flaeche([(11, 16), (24, 16), (17, 44), (14, 88), (11, 90)], c("#6d7a66"))    # Vorhang zur Seite
    bl.linie([(16, 18), (13, 80)], c("#58644f"))
    bl.flaeche([(0, 10), (175, 5), (175, 11), (0, 16)], c("#5b6468"))
    for k in range(2, 175, 4):
        bl.linie([(k, 11 - k / 35), (k, 15 - k / 35)], c("#454e52"))
    speichern(bl.im, ziel / "stube.png")
    bl = Blatt(32, 5)                                   # vier Paar Schuhe, eins davon klein
    for x, b, f in ((0, 4, "#3a3a34"), (9, 4, "#6a5d3f"), (18, 4, "#4c5a62"), (27, 3, "#8a7d45")):
        for k in (0, 3):
            bl.kasten(x + k, 3, b, 2, c(f, 1 if k else .8))
            bl.kasten(x + k, 1, 2, 2, c(f, 1 if k else .8))
    speichern(bl.im, ziel / "schuhe.png")

    bl = Blatt(20, 21)                                  # Radio
    bl.linie([(15, 9), (18, 0)], c("#9aa3a3"))
    bl.kasten(1, 9, 18, 12, c("#6e6545"))
    bl.kasten(1, 9, 18, 1, c("#8d835a"))
    for y in range(12, 19, 2):
        bl.linie([(3, y), (9, y)], c("#3c3a2c"))
    bl.kasten(12, 12, 5, 3, c("#efd987"))
    bl.kasten(12, 17, 2, 2, c("#b9b7a0"))
    bl.kasten(15, 17, 2, 2, c("#b9b7a0"))
    speichern(bl.im, ziel / "radio.png")
    bl = Blatt(14, 22)
    stuhl(bl, 7, 21, 1)
    speichern(bl.im, ziel / "stuhl.png")
    speichern(bl.im.rotate(-90, Image.NEAREST, expand=True).crop((0, 0, 22, 14)), ziel / "stuhl_liegt.png")
    bl = Blatt(11, 5)
    bl.flaeche([(0, 4), (2, 1), (8, 1), (10, 4)], c("#7d8f95"))
    bl.kasten(2, 0, 7, 2, c("#8a7a50"))
    speichern(bl.im, ziel / "napf.png")
    bl = Blatt(5, 5)
    bl.kasten(0, 0, 4, 5, c("#7f9ea6"))
    bl.kasten(4, 1, 1, 2, c("#7f9ea6"))
    speichern(bl.im, ziel / "becher.png")

    # Handwagen zum Schieben
    bl = Blatt(50, 20)
    bretter(bl, z, 2, 5, 46, 10, "#837953", True)
    bl.kasten(0, 4, 50, 2, c("#98906a"))
    for x in (2, 24, 46):
        bl.kasten(x, 4, 2, 11, c("#5f593f"))
    bl.oval(14, 4, 8, 3, c("#7d9096"))
    bl.oval(33, 4, 9, 3, c("#a89a5e"))
    bl.kasten(0, 3, 50, 2, c("#98906a"))
    speichern(schattieren(bl.im), ziel / "wagen.png")
    bl = Blatt(13, 13)
    bl.d.ellipse([0, 0, 12, 12], fill=c("#33362f"), outline=c("#20231f"))
    bl.d.ellipse([2, 2, 10, 10], fill=(0, 0, 0, 0))
    bl.linie([(1, 6), (11, 6)], c("#77704e"))
    bl.linie([(6, 1), (6, 11)], c("#77704e"))
    bl.kasten(5, 5, 3, 3, c("#98906a"))
    speichern(bl.im, ziel / "wagenrad.png")
    bl = Blatt(34, 90)                                  # Stützmauer
    y = 0
    while y < 90:
        hh = z.randint(7, 11)
        x = -z.randint(0, 12)
        while x < 34:
            bb = z.randint(11, 19)
            bl.kasten(max(0, x), y, min(34, x + bb) - max(0, x) - 1, hh - 1, c("#4c5148", z.uniform(.72, 1.02)))
            x += bb
        y += hh
    for k in range(34):                                 # rechts läuft sie in die Erde aus
        for y in range(90):
            if k > 10 and (k - 10) / 24 > BAYER[y % 4][k % 4] * 1.02:
                bl.im.putpixel((k, y), (0, 0, 0, 0))
    bl.kasten(0, 0, 30, 3, c("#7d7a5c"))
    bl.kasten(0, 3, 26, 1, c("#2b2e28"))
    speichern(bl.im, ziel / "mauer.png")

    bl = Blatt(100, 46)                                 # Bretterzaun
    bretter(bl, z, 2, 3, 96, 43, "#4a4e47", False)
    for y in (10, 36):
        bl.kasten(0, y, 100, 3, c("#3a3d37"))
    speichern(schattieren(bl.im, 1.04, .8), ziel / "zaun.png")

    # Kinderzeichnung aus Kreide. Die vierte Figur ist nicht fertig.
    bl = Blatt(52, 30)
    w, gelb, blau = c("#d3d6cd"), c("#d6c062"), c("#8db0bf")
    bl.linie([(2, 27), (12, 26), (30, 27), (49, 26)], w)
    bl.linie([(4, 26), (4, 15), (15, 15), (15, 26)], w)
    bl.linie([(2, 15), (9, 7), (17, 15)], blau)
    bl.linie([(8, 26), (8, 20), (11, 20), (11, 26)], w)
    bl.linie([(12, 10), (12, 6)], w)
    for q in ((13, 4), (15, 2), (18, 1)):
        bl.im.putpixel(q, w)
    bl.d.ellipse([42, 1, 48, 7], outline=gelb)
    for a, b in (((40, 4), (39, 4)), ((45, 9), (45, 10)), ((41, 8), (40, 9)), ((50, 4), (51, 4)), ((49, 8), (50, 9))):
        bl.linie([a, b], gelb)
    for x, hoch, f in ((21, 14, w), (28, 13, blau), (35, 9, gelb)):
        y = 26 - hoch
        bl.d.ellipse([x - 1, y - 1, x + 1, y + 1], outline=f)
        bl.linie([(x, y + 2), (x, y + hoch - 4)], f)
        bl.linie([(x - 3, y + 4), (x + 3, y + 4)], f)
        bl.linie([(x, y + hoch - 4), (x - 2, 26)], f)
        bl.linie([(x, y + hoch - 4), (x + 2, 26)], f)
    bl.d.ellipse([41, 15, 43, 17], outline=w)
    bl.linie([(42, 18), (42, 20)], w)
    speichern(bl.im, ziel / "kreidebild.png")
    bl = Blatt(8, 3)
    bl.kasten(0, 1, 4, 2, c("#d3d6cd"))
    bl.kasten(6, 2, 2, 1, c("#d6c062"))
    speichern(bl.im, ziel / "kreide.png")

    # Bus. Steht mitten auf dem Weg, die Tür ist offen.
    bl = Blatt(168, 58)
    lack, hell = "#5f7f7c", "#b9b594"
    bl.flaeche([(4, 6), (8, 1), (156, 1), (163, 8), (166, 30), (167, 50), (2, 50), (2, 12)], c(lack))
    bl.flaeche([(4, 6), (8, 1), (156, 1), (163, 8), (164, 14), (2, 14), (2, 12)], c(hell))
    bl.kasten(8, 0, 146, 2, c("#8d8c74"))
    bl.kasten(2, 32, 164, 2, c(hell, .9))
    for i in range(6):
        x = 9 + i * 19
        bl.kasten(x, 14, 16, 14, c("#262d2f"))
        bl.flaeche([(x + 1, 27), (x + 9, 14), (x + 12, 14), (x + 4, 27)], c("#354145"))
        bl.kasten(x + 3, 22, 6, 6, c("#4a4a3c"))        # Lehne
    bl.kasten(69, 19, 5, 3, c("#6f7a5c"))               # ein Hut liegt auf der Lehne
    bl.kasten(67, 21, 9, 1, c("#6f7a5c"))
    bl.kasten(125, 12, 16, 40, c("#15191a"))            # offene Tür
    bl.kasten(123, 11, 2, 41, c(hell, .8))
    bl.kasten(141, 11, 2, 41, c(hell, .8))
    bl.kasten(125, 48, 16, 2, c("#6c6a55"))
    bl.kasten(127, 43, 12, 2, c("#4c4b3e"))
    bl.flaeche([(146, 13), (160, 13), (163, 28), (146, 28)], c("#262d2f"))
    bl.flaeche([(148, 27), (154, 13), (157, 13), (152, 27)], c("#354145"))
    bl.kasten(160, 37, 5, 5, c("#f0dc95"))              # Scheinwerfer
    bl.kasten(161, 33, 4, 2, c("#d8b24a"))              # Blinker
    bl.kasten(2, 35, 2, 4, c("#d8b24a"))
    bl.kasten(0, 47, 168, 3, c("#3a3f3e"))
    for x in (34, 108):
        bl.oval(x, 49, 10, 10, c("#22282a"))
        bl.oval(x, 49, 7.4, 7.4, c("#15191a"))
        bl.oval(x, 49, 3, 3, c("#8b8d80"))
    for _ in range(46):                                 # Staub und Rost
        x, y = z.randint(3, 162), z.randint(34, 46)
        if not 121 < x < 145:
            bl.linie([(x, y), (x + z.randint(1, 5), y)], c(z.choice(("#8a8258", "#4f6b69", "#77714f"))))
    speichern(schattieren(bl.im, 1.06, .74, .95), ziel / "bus.png")
    bl = Blatt(40, 21)                                  # Koffer, noch nicht eingeladen
    bl.kasten(1, 8, 24, 13, c("#7a6c46"))
    bl.kasten(1, 13, 24, 1, c("#5c5034"))
    bl.kasten(5, 8, 2, 13, c("#988a5c"))
    bl.kasten(19, 8, 2, 13, c("#988a5c"))
    bl.kasten(26, 5, 13, 16, c("#5a6f7a"))
    bl.kasten(26, 5, 13, 1, c("#7c929d"))
    bl.kasten(31, 3, 4, 2, c("#3c4a51"))
    bl.kasten(3, 1, 20, 7, c("#8a8f6a"))
    bl.kasten(3, 1, 20, 1, c("#a5aa82"))
    bl.kasten(11, 0, 5, 1, c("#5c5f45"))
    speichern(schattieren(bl.im), ziel / "koffer.png")

    # Die Stadt in der Ferne: dieselben Türme wie später im Hintergrund der Stadt.
    # Unten löst sie sich im Dunst auf, nur die Lichter kommen durch.
    e, an = Ebene(680, 130), Ebene(680, 130)
    b0 = 130
    x = 120
    while x < 570:
        b = z.randint(8, 17)
        nah = math.exp(-((x - 345) / 150) ** 2)
        h = int(z.uniform(16, 26) + 26 * nah)
        t = z.uniform(.95, 1.04)
        e.kasten(x, b0 - h, b, h, c("#5a6f7b", t))
        e.flaeche([(x - 1, b0 - h), (x + b / 2, b0 - h - b * .4), (x + b, b0 - h)], c("#526773", t))
        for wy in range(b0 - h + 3, b0 - 3, 4):
            for wx in range(x + 1, x + b - 1, 3):
                if z.random() < .2 + .36 * nah:
                    an.kasten(wx, wy, 1, 1, c(z.choice(("#f8dd6c", "#f0d264", "#fdf0b4"))))
        x += b + z.choice((0, 0, 1, 3))
    for x, h in ((282, 66), (398, 58)):
        e.kasten(x, b0 - h, 8, h, c("#50656f"))
        an.loesche(x, b0 - h, 8, h)
        e.flaeche([(x - 2, b0 - h), (x + 4, b0 - h - 19), (x + 10, b0 - h)], c("#4a5f6a"))
        an.kasten(x + 3, b0 - h + 5, 2, 3, c("#fdf0b4"))
    a = np.asarray(e.fertig()).copy()
    for y in range(130):
        dunst = min(1.0, max(0.0, (130 - y) / 58)) ** .8
        a[y, :, 3] = np.where(a[y, :, 3] > 0, int(40 + 190 * round(dunst * 12) / 12), 0)
    im = Image.fromarray(a, "RGBA")
    im.alpha_composite(an.fertig())
    speichern(im, ziel / "lichter.png")


def stuhl(bl, x, y, blick):
    """Stuhl von der Seite, Füße auf y. blick 1: Lehne links."""
    f, d = c("#7b7250"), c("#5f583d")
    l = x - 5 * blick
    bl.kasten(min(x - 5, x + 4), y - 9, 11, 2, f)
    for k in (x - 5, x + 4):
        bl.kasten(k, y - 7, 1, 8, d)
    bl.kasten(l, y - 20, 1, 12, f)
    bl.kasten(l - (1 if blick < 0 else 0), y - 20, 2, 2, f)
    bl.kasten(l - (1 if blick < 0 else 0), y - 15, 2, 2, f)


# ------------------------------------------------------------------ Fassaden

DUNKLE = []          # dunkle Fenster des letzten Hauses, für die Ebene "alle Lichter an"


def fenster(bl, z, x, y, b, h, art, rahmen, laden=None):
    if art == "dunkel":
        DUNKLE.append((x, y, b, h, rahmen))
    if laden:
        for sx in (x - b // 2 - 1, x + b + 1):
            bl.kasten(sx, y - 1, b // 2, h + 2, c(laden))
            for k in range(y, y + h, 2):
                bl.linie([(sx, k), (sx + b // 2 - 1, k)], c(laden, .8))
    bl.kasten(x - 1, y - 1, b + 2, h + 2, c(rahmen))
    if art == "licht":
        bl.kasten(x, y, b, h, c("#e3c86c"))
        bl.kasten(x, y, b, max(1, h // 4), c("#f0dc95"))
        if z.random() < .5:
            bl.flaeche([(x, y), (x + b * .4, y), (x, y + h - 1)], c("#c2a655"))
            bl.flaeche([(x + b - 1, y), (x + b * .6, y), (x + b - 1, y + h - 1)], c("#c2a655"))
    elif art == "loch":
        bl.kasten(x, y, b, h, c("#12171b"))
        for _ in range(3):
            px = x + z.randint(0, b - 1)
            if z.random() < .5:
                bl.flaeche([(px, y), (px + 3, y), (px + 1, y + z.randint(2, 6))], c("#6e7f86"))
            else:
                bl.flaeche([(px, y + h - 1), (px + 3, y + h - 1), (px + 1, y + h - z.randint(3, 7))], c("#6e7f86"))
    elif art == "bretter":
        bl.kasten(x, y, b, h, c("#12171b"))
        for k in range(3):
            yy = y + 1 + k * (h // 3)
            n = z.randint(-2, 2)
            bl.linie([(x - 2, yy + n), (x + b + 1, yy - n)], c("#8b815c", z.uniform(.8, 1.05)), 2)
    elif art == "neu":                          # nie benutzt, das Klebeband vom Einbau ist noch dran
        bl.kasten(x, y, b, h, c("#35505f"))
        bl.flaeche([(x + 1, y + h * .55), (x + b * .55, y), (x + b * .85, y), (x + 1, y + h * .85)], c("#5b7d8c"))
        for p in ([(x + 2, y + 2), (x + b - 3, y + h - 3)], [(x + b - 3, y + 2), (x + 2, y + h - 3)]):
            bl.linie(p, c("#d9dccb"))
    else:
        bl.kasten(x, y, b, h, c("#2c3a44"))
        bl.flaeche([(x + 1, y + h * .55), (x + b * .55, y), (x + b * .85, y), (x + 1, y + h * .85)], c("#42545f"))
    if art not in ("bretter", "neu"):
        bl.linie([(x + b // 2, y), (x + b // 2, y + h - 1)], c(rahmen, .9))
        if h > 12 and art != "loch":
            bl.linie([(x, y + h // 2 - 1), (x + b - 1, y + h // 2 - 1)], c(rahmen, .9))
    bl.kasten(x - 2, y + h + 1, b + 4, 2, c(rahmen, 1.08))


def haus(pfad, b, h, wand, dachfarbe, saat, spalten, reihen, arten=("dunkel",), dach="giebel", laden=None, tuer=None,
         kaputt=0.0, laden_unten=None, rahmen="#a9aba0", sockel="#5c625f", dachhoehe=38, licht_in=None):
    """Fassade mit Dach. tuer: (Spalte, Farbe), laden_unten: (Farbe der Markise, Schaufensterlicht)."""
    z = random.Random(saat)
    DUNKLE.clear()
    bl = Blatt(b, h)
    m = 7
    wy = dachhoehe
    if dach == "giebel":
        bl.flaeche([(m, wy + 1), (b // 2, 3), (b - m - 1, wy + 1)], c(wand, .94))
        for s in (-1, 1):
            x0 = b // 2
            x1 = 0 if s < 0 else b - 1
            bl.flaeche([(x0, 0), (x1, wy + 1), (x1, wy + 6), (x0, 6)], c(dachfarbe))
            bl.linie([(x0, 0), (x1, wy + 1)], c(dachfarbe, 1.25))
        fenster(bl, z, b // 2 - 4, int(wy * .48), 8, 10, z.choice(arten), rahmen)
    else:
        n = 9 if dach == "walm" else 2
        bl.flaeche([(n + 2, 6), (b - n - 3, 6), (b - 1, wy + 1), (0, wy + 1)], c(dachfarbe))
        for y in range(9, wy, 4):
            t = (y - 6) / (wy - 5)
            l, r = (n + 2) * (1 - t), b - 1 - (n + 2) * (1 - t)
            bl.linie([(l, y), (r, y)], c(dachfarbe, .82))
            for x in range(int(l) + (y % 8) // 2 * 2, int(r), 7):
                bl.linie([(x, y - 3), (x, y)], c(dachfarbe, .88))
        bl.linie([(n + 2, 6), (b - n - 3, 6)], c(dachfarbe, 1.25))
        if b > 110:
            for gx in (b // 3 - 7, 2 * b // 3 - 7):
                bl.kasten(gx - 2, wy - 24, 18, 22, c(wand, .95))
                bl.flaeche([(gx - 5, wy - 24), (gx + 7, wy - 33), (gx + 18, wy - 24)], c(dachfarbe, 1.12))
                fenster(bl, z, gx + 2, wy - 19, 10, 12, z.choice(arten), rahmen)
    kx = z.choice((b // 4, 3 * b // 4))
    ky = 4 if dach != "giebel" else int(wy * .28)
    unter = bl.im.copy()
    k = Blatt(b, h)
    k.kasten(kx, max(0, ky - 8), 9, 26, c(sockel, .95))
    k.kasten(kx - 1, max(0, ky - 9), 11, 3, c(sockel, 1.2))
    k.im.alpha_composite(unter)
    bl.im, bl.d = k.im, k.d
    bl.kasten(m, wy, b - 2 * m, h - wy, c(wand))
    bl.kasten(m - 2, wy, b - 2 * m + 4, 4, c(rahmen, .95))
    bl.kasten(m, wy + 4, b - 2 * m, 1, c(wand, .72))
    # Putz
    for _ in range(int(b * h / 210)):
        x, y = z.randint(m, b - m - 2), z.randint(wy + 6, h - 14)
        bl.linie([(x, y), (x + z.randint(1, 4), y)], c(wand, z.choice((.93, 1.05))))
    if kaputt:
        for _ in range(int(3 + kaputt * 7)):
            x, y, r = z.randint(m + 6, b - m - 8), z.randint(wy + 10, h - 16), z.randint(4, 12)
            pts = [(max(m, min(b - m - 1, x + math.cos(w) * r * z.uniform(.6, 1.3))), max(wy + 5, y + math.sin(w) * r * z.uniform(.5, 1))) for w in np.linspace(0, 5.6, 9)]
            bl.flaeche(pts, c("#77766a", z.uniform(.82, 1)))
            for q in range(int(min(p[1] for p in pts)) + 2, int(max(p[1] for p in pts)), 4):
                bl.linie([(x - r * .5, q), (x + r * .5, q)], c("#5f5e55"))
        for _ in range(4):
            x, y = z.randint(m + 4, b - m - 4), wy + 6
            for _ in range(9):
                nx, ny = x + z.randint(-3, 3), y + z.randint(3, 8)
                bl.linie([(x, y), (nx, ny)], c(wand, .62))
                x, y = nx, ny
        for _ in range(int(kaputt * 3)):
            x, y = z.randint(14, b - 24), z.randint(12, max(13, wy - 12))
            bl.flaeche([(x, y), (x + 9, y - 2), (x + 12, y + 5), (x + 4, y + 8)], c("#171c1f"))
    sh = 9
    bl.kasten(m, h - sh, b - 2 * m, sh, c(sockel))
    bl.linie([(m, h - sh), (b - m - 1, h - sh)], c(sockel, 1.2))
    # Fenster
    rh = (h - wy - 12) / reihen
    sb = (b - 2 * m) / spalten
    for r in range(reihen):
        for s in range(spalten):
            fx = int(m + sb * (s + .5)) - 6
            fy = int(wy + 11 + r * rh)
            unterste = r == reihen - 1
            if unterste and tuer and tuer[0] == s:
                tx = fx - 2
                bl.kasten(tx - 2, h - 35, 20, 35, c(rahmen))
                if kaputt > .4 and z.random() < .6:
                    bl.kasten(tx, h - 33, 16, 33, c("#0f1316"))
                    bl.flaeche([(tx, h - 33), (tx + 5, h - 31), (tx + 5, h - 3), (tx, h)], c(tuer[1], .8))
                else:
                    bl.kasten(tx, h - 33, 16, 33, c(tuer[1]))
                    for ky in (h - 29, h - 15):
                        bl.kasten(tx + 3, ky, 4, 10, c(tuer[1], .8))
                        bl.kasten(tx + 9, ky, 4, 10, c(tuer[1], .8))
                    bl.kasten(tx + 13, h - 17, 1, 2, c("#d8c67a"))
                bl.kasten(tx - 4, h - 3, 24, 3, c(sockel, 1.25))
                continue
            if unterste and laden_unten:
                continue
            art = z.choice(arten)
            fenster(bl, z, fx, fy, 12, min(17, int(rh - 11)), "licht" if licht_in == (s, r) else art, rahmen, laden)
    if laden_unten:
        mf, licht = laden_unten
        tx0 = m + 5
        breite = b - 2 * m - 10
        markise_bis = b
        if tuer:
            # Schaufenster und Markise hören vor dem Türrahmen auf.
            assert tuer[0] == spalten - 1, "Neben einem Laden steht die Tür rechts."
            rahmen_x = int(m + sb * (tuer[0] + .5)) - 10
            breite = rahmen_x - 7 - tx0
            markise_bis = rahmen_x - 1
        bl.kasten(tx0 - 2, h - 36, breite + 4, 29, c(rahmen))
        bl.kasten(tx0, h - 34, breite, 25, c("#d9bd68") if licht else c("#2c3a44"))
        if licht:
            bl.kasten(tx0, h - 34, breite, 6, c("#eed68b"))
        if not licht:                           # noch nichts eingeräumt
            for y in (h - 26, h - 17):
                bl.kasten(tx0 + 3, y, breite - 6, 1, c("#5b7d8c"))
        for q in range(tx0 + 4, tx0 + breite - 6, 11) if licht else ():
            hh = z.randint(5, 11)
            bl.kasten(q, h - 9 - hh, 8, hh, c(z.choice(("#5b6c50", "#7a7048", "#4f6673", "#8b8455"))))
        bl.linie([(tx0 + breite // 2, h - 34), (tx0 + breite // 2, h - 10)], c(rahmen))
        for q in range(0, breite + 10, 6):
            f = mf if (q // 6) % 2 == 0 else "#cfd0bf"
            x = tx0 - 5 + q
            if x + 6 > markise_bis:
                break
            bl.flaeche([(x + 1, h - 47), (x + 6, h - 47), (x + 5, h - 36), (x - 1, h - 36)], c(f))
            bl.oval(x + 2, h - 36, 2.6, 2, c(f, .9))
    speichern(schattieren(bl.im, 1.05, .8, .92), GRAFIK / f"{pfad}.png")
    if pfad.startswith("stadt/haus"):
        # Dieselben Fenster noch einmal erleuchtet, sonst leer. Liegt im Spiel über dem Haus.
        an, z2 = Blatt(b, h), random.Random(saat + 100)
        for x, y, fb, fh, r in list(DUNKLE):
            fenster(an, z2, x, y, fb, fh, "licht", r)
        speichern(schattieren(an.im, 1.05, .8, .92), GRAFIK / f"{pfad}_an.png")


# ------------------------------------------------------------------ Verlassene Häuser

def skyline(e, z, n, hoehen, breiten, ton, fensterton, giebel=.6, dy=0):
    x = 0
    while x < e.b:
        b, h = z.randint(*breiten), z.randint(*hoehen)
        t = z.uniform(*ton)
        y = BODEN + dy - h
        e.kasten(x, y, b, h + 40, g(t))
        if z.random() < giebel:
            e.flaeche([(x - 2, y + 1), (x + b / 2, y - b * z.uniform(.3, .5)), (x + b + 2, y + 1)], g(t * .97))
        else:
            e.flaeche([(x - 2, y + 1), (x + 5, y - 9), (x + b - 5, y - 9), (x + b + 2, y + 1)], g(t * .97))
        if z.random() < .7:
            kx = x + z.uniform(4, b - 8)
            e.kasten(kx, y - b * .32, 4, b * .32, g(t * .94))
        for wy in range(int(y) + 7, BODEN + dy - 8, 15):
            for wx in range(int(x) + 6, int(x + b) - 7, 12):
                if z.random() < .8:
                    e.kasten(wx, wy, 5, 7, g(t * (fensterton if z.random() < .85 else 1.0)))
        x += b + z.choice((0, 0, 0, z.randint(3, 16)))


def haeuser():
    z = random.Random(41)
    e = Ebene(980)
    huegel(e, z, 4, 3, g(.95))
    skyline(e, z, 0, (34, 78), (30, 56), (.9, 1), .88, dy=-4)
    speichern(e.fertig(), GRAFIK / "haeuser/fern.png")
    e = Ebene(1240)
    huegel(e, z, 0, 2, g(1))
    skyline(e, z, 0, (70, 128), (56, 92), (.9, 1), .7, .7)
    for _ in range(5):
        x = z.uniform(0, 1240)
        ast(e, z, x, BODEN, -math.pi / 2, z.uniform(70, 110), 5, g(.85))
    speichern(e.fertig(), GRAFIK / "haeuser/mitte.png")
    e = Ebene(1750)
    for x in (260, 1180):
        e.kasten(x, 40, 6, BODEN + 60, g(1))
        e.flaeche([(x - 14, 44), (x + 20, 44), (x + 13, 34), (x - 7, 34)], g(1))
    for x in range(560, 900, 9):
        h = z.randint(24, 34)
        e.kasten(x, BODEN + 80 - h, 5, h, g(1))
    e.kasten(556, BODEN + 58, 348, 3, g(1))
    for _ in range(12):
        busch(e, z, z.uniform(900, 1750), z.uniform(30, 70), z.uniform(14, 30), g(1), BODEN + 64)
    speichern(e.fertig(), GRAFIK / "haeuser/vorn.png")

    L = ("loch", "loch", "bretter", "dunkel")
    haus("haeuser/haus1", 150, 186, "#7e8f7c", "#4a5457", 3, 3, 2, L, "walm", None, (1, "#5d6a58"), .9)
    haus("haeuser/haus2", 118, 168, "#7f93a0", "#454f56", 8, 2, 2, L, "giebel", "#5e7480", (0, "#4f6470"), .7)
    haus("haeuser/haus3", 170, 176, "#a39a72", "#4e5553", 12, 4, 2, L, "walm", "#6d7a5c", (2, "#6b6a4c"), 1.0)
    haus("haeuser/haus4", 126, 190, "#6f8a8a", "#424c50", 17, 2, 3, L, "giebel", None, (1, "#4c6262"), .8)

    bl = Blatt(20, 28)
    bl.kasten(2, 5, 16, 22, c("#4f6660"))
    bl.kasten(0, 3, 20, 4, c("#3f544f"))
    bl.kasten(7, 0, 6, 3, c("#3f544f"))
    for x in (6, 10, 14):
        bl.linie([(x, 9), (x, 24)], c("#435852"))
    speichern(bl.im, GRAFIK / "haeuser/muelltonne.png")
    bl = Blatt(12, 34)
    bl.kasten(5, 12, 2, 22, c("#3d454a"))
    bl.kasten(0, 2, 12, 11, c("#7f8a4e"))
    bl.kasten(0, 0, 12, 3, c("#6c763f"))
    bl.linie([(2, 6), (9, 6)], c("#2d3338"))
    speichern(bl.im, GRAFIK / "haeuser/briefkasten.png")
    bl = Blatt(18, 104)
    bl.kasten(8, 14, 3, 90, c("#39434a"))
    bl.kasten(6, 96, 7, 8, c("#2f383e"))
    bl.flaeche([(2, 14), (16, 14), (13, 5), (5, 5)], c("#2f383e"))
    bl.kasten(5, 14, 8, 4, c("#e6d490"))
    bl.kasten(8, 1, 2, 4, c("#2f383e"))
    speichern(bl.im, GRAFIK / "haeuser/laterne.png")
    bl = Blatt(20, 62)
    bl.kasten(9, 10, 2, 52, c("#4a545a"))
    bl.oval(9.5, 9, 9, 9, c("#8d9a55"))
    bl.oval(9.5, 9, 6.5, 6.5, c("#c9c79c"))
    bl.linie([(6, 6), (6, 13)], c("#4d5a3a"), 1)
    bl.linie([(12, 6), (12, 13)], c("#4d5a3a"), 1)
    bl.linie([(6, 9), (12, 9)], c("#4d5a3a"), 1)
    bl.kasten(4, 26, 12, 16, c("#8f9a98"))
    speichern(bl.im, GRAFIK / "haeuser/haltestelle.png")
    bl = Blatt(96, 26)
    for x in range(1, 95, 8):
        if z.random() < .16:
            continue
        n, h = z.randint(-1, 1), z.randint(20, 25)
        bl.flaeche([(x + n, 26 - h), (x + 2 + n, 24 - h), (x + 5 + n, 26 - h), (x + 5, 26), (x, 26)], c("#8d9184", z.uniform(.8, 1)))
    bl.linie([(0, 9), (95, 11)], c("#7a7e72"), 2)
    bl.linie([(0, 19), (95, 18)], c("#7a7e72"), 2)
    speichern(bl.im, GRAFIK / "haeuser/zaun.png")
    bl = Blatt(70, 78)                                  # Schaukelgestell, das Brett kommt extra
    for x0, x1 in ((4, 14), (24, 14), (46, 56), (66, 56)):
        bl.linie([(x0, 77), (x1, 3)], c("#4b5a5c"), 2)
    bl.linie([(10, 3), (60, 3)], c("#4b5a5c"), 3)
    speichern(bl.im, GRAFIK / "haeuser/schaukel.png")
    bl = Blatt(17, 54)
    bl.linie([(2, 0), (2, 50)], c("#5f6e70"))
    bl.linie([(14, 0), (14, 50)], c("#5f6e70"))
    bl.kasten(0, 50, 17, 3, c("#8a8256"))
    speichern(bl.im, GRAFIK / "haeuser/brett.png")
    bl = Blatt(92, 34)                                  # Wrack
    bl.flaeche([(4, 26), (6, 16), (22, 13), (32, 3), (60, 3), (72, 13), (88, 16), (90, 26)], c("#5f7479"))
    bl.flaeche([(26, 13), (34, 5), (45, 5), (45, 13)], c("#14191c"))
    bl.flaeche([(48, 5), (59, 5), (67, 13), (48, 13)], c("#14191c"))
    bl.linie([(6, 19), (89, 19)], c("#4d6065"))
    for x in (20, 72):
        bl.oval(x, 27, 7, 6, c("#20272a"))
        bl.oval(x, 27, 3, 3, c("#566265"))
    for _ in range(16):
        x, y = z.randint(8, 86), z.randint(15, 24)
        bl.linie([(x, y), (x + z.randint(1, 5), y)], c("#8d835a", z.uniform(.8, 1)))
    speichern(schattieren(bl.im), GRAFIK / "haeuser/wrack.png")


# ------------------------------------------------------------------ Stadt

def stadt():
    z = random.Random(51)
    e = Ebene(1040)
    huegel(e, z, 6, 2, g(.96))
    skyline(e, z, 0, (46, 104), (28, 52), (.9, 1), .9, .5, -4)
    for x, h in ((300, 158), (820, 140)):          # Türme
        e.kasten(x, BODEN - h, 24, h, g(.95))
        e.flaeche([(x - 3, BODEN - h), (x + 12, BODEN - h - 38), (x + 27, BODEN - h)], g(.93))
        e.oval(x + 12, BODEN - h + 14, 5, 5, g(.8))
    speichern(e.fertig(), GRAFIK / "stadt/fern.png")
    e = Ebene(1360)
    skyline(e, z, 0, (92, 150), (50, 86), (.88, 1), 1.28, .5)
    speichern(e.fertig(), GRAFIK / "stadt/mitte.png")
    e = Ebene(2100)
    for x in (380, 1500):
        e.kasten(x, 30, 6, BODEN + 70, g(1))
        for y, b, h in ((92, 10, 3), (98, 8, 2), (196, 10, 3), (204, 8, 40), (244, 12, 3), (247, 10, 150)):
            e.kasten(x + 3 - b // 2, y, b, h, g(1))  # Ringe und Sockel
        e.linie([(x + 3, 36), (x + 34, 30)], g(1), 3)
        e.flaeche([(x + 24, 34), (x + 46, 34), (x + 40, 26), (x + 30, 26)], g(1))
    for x in (900, 1900):
        for k in range(5):
            ast(e, z, x + z.uniform(-10, 10), -4, math.pi / 2 + z.uniform(-.9, .9), z.uniform(40, 80), 3, g(1))
    speichern(e.fertig(), GRAFIK / "stadt/vorn.png")

    A = ("licht", "dunkel", "dunkel", "licht")
    haus("stadt/haus1", 142, 188, "#c2a552", "#4c5f6a", 2, 3, 3, A, "walm", None, (0, "#3f6f6c"), rahmen="#d3cfb8")
    haus("stadt/haus2", 116, 196, "#5f8fa8", "#4a5a52", 5, 2, 3, A, "giebel", "#3d6076", (1, "#c0a24a"), rahmen="#d0d4cf")
    haus("stadt/haus3", 168, 182, "#8fa872", "#54625f", 9, 4, 3, A, "walm", None, (3, "#4a5f7d"), 0, ("#c2a446", True), rahmen="#d6d6c2")
    haus("stadt/haus4", 124, 200, "#cfc49a", "#56656f", 13, 2, 3, A, "giebel", "#6b8a63", (0, "#5b7a52"), rahmen="#a7a88f")
    haus("stadt/haus5", 156, 190, "#7c86a8", "#474f63", 19, 3, 3, A, "walm", None, (2, "#c2a552"), 0, ("#3f8f8a", True), rahmen="#d2d4d2")
    haus("stadt/haus6", 132, 178, "#6fa396", "#4b5a5e", 23, 3, 2, A, "walm", "#c4b06a", (1, "#46557a"), rahmen="#d8d6c0")
    for name, licht in (("heim", (1, 1)), ("heim_aus", None)):      # Unten brennt noch Licht
        haus(f"stadt/{name}", 120, 172, "#a9b4b0", "#465562", 29, 2, 2, ("dunkel",), "giebel", "#4f6f86", (0, "#34506b"), rahmen="#dcdcd0", licht_in=licht)

    bl = Blatt(46, 24)
    for y in (6, 11):
        bl.kasten(2, y, 42, 3, c("#8a8455"))
    bl.kasten(0, 15, 46, 3, c("#98915f"))
    for x in (5, 38):
        bl.kasten(x, 5, 2, 19, c("#38444c"))
    speichern(bl.im, GRAFIK / "stadt/bank.png")
    bl = Blatt(24, 112)
    bl.kasten(10, 20, 3, 92, c("#34434c"))
    bl.kasten(8, 102, 7, 10, c("#2b3840"))
    bl.oval(11.5, 14, 6, 7, c("#f0dda0"))
    bl.oval(11.5, 14, 3, 4, c("#fbf3cf"))
    bl.kasten(6, 20, 12, 2, c("#2b3840"))
    bl.kasten(8, 5, 7, 2, c("#2b3840"))
    speichern(bl.im, GRAFIK / "stadt/laterne.png")
    bl = Blatt(110, 66)                                 # Brunnen
    bl.flaeche([(4, 48), (106, 48), (98, 66), (12, 66)], c("#8b9896"))
    bl.kasten(0, 44, 110, 5, c("#a7b2ae"))
    bl.kasten(6, 46, 98, 2, c("#5f9bb0"))
    bl.kasten(50, 14, 10, 32, c("#8b9896"))
    bl.flaeche([(32, 18), (78, 18), (66, 27), (44, 27)], c("#9aa6a3"))
    bl.oval(55, 9, 6, 6, c("#a7b2ae"))
    for x in (34, 40, 70, 76):
        bl.linie([(x, 20), (x + (-3 if x < 55 else 3), 45)], c("#a9ccd6"))
    speichern(schattieren(bl.im, 1.05, .85), GRAFIK / "stadt/brunnen.png")
    bl = Blatt(78, 48)                                  # Marktstand
    for x in (4, 71):
        bl.kasten(x, 10, 3, 38, c("#6f6a4c"))
    bl.kasten(0, 30, 78, 18, c("#8c8254"))
    for x in range(0, 78, 8):
        bl.linie([(x, 31), (x, 47)], c("#746c46"))
    for i in range(12):
        bl.oval(5 + i * 6, 28, 3, 2.6, c(("#c9b13c", "#7f9a4a", "#d2c27a", "#5f8a55")[i // 3]))
    for q in range(0, 78, 6):
        bl.flaeche([(q, 0), (q + 6, 0), (q + 6, 12), (q, 12)], c("#3f8f8a" if (q // 6) % 2 else "#d6d6c2"))
        bl.oval(q + 2.5, 12, 3, 2.4, c("#3f8f8a" if (q // 6) % 2 else "#d6d6c2", .92))
    speichern(schattieren(bl.im, 1.04, .84), GRAFIK / "stadt/stand.png")
    bl = Blatt(150, 58)                                 # Wäscheleine der Nachbarin
    for x in (3, 145):
        bl.kasten(x, 4, 2, 54, c("#6c6a50"))
        bl.kasten(x - 3, 4, 8, 2, c("#6c6a50"))
    leine = lambda x: 6 + math.sin(math.pi * x / 150) * 4
    bl.linie([(x, leine(x)) for x in range(4, 147, 4)], c("#4b545a"))
    for x, b, h, f in ((14, 26, 30, "#d8dad0"), (44, 13, 17, "#c0a552"), (61, 22, 27, "#b9c9cf"), (118, 18, 21, "#7fa39a")):
        y = leine(x + b / 2)
        bl.flaeche([(x, y), (x + b, y), (x + b, y + h), (x + b * .5, y + h + 1), (x, y + h)], c(f))
        for k in (.3, .7):
            bl.linie([(x + b * k, y + 3), (x + b * k, y + h - 2)], c(f, .88))
        for k in (1, b - 2):
            bl.kasten(int(x + k), int(y) - 2, 1, 4, c("#6c6a50"))
    speichern(bl.im, GRAFIK / "stadt/leine.png")
    bl = Blatt(26, 20)
    bl.kasten(1, 6, 24, 14, c("#9a9058"))
    for y in range(8, 20, 3):
        bl.linie([(1, y), (24, y)], c("#7f7647"))
    bl.oval(12, 6, 10, 4, c("#cfd3cb"))
    speichern(bl.im, GRAFIK / "stadt/korb.png")
    bl = Blatt(70, 116)                                 # Straßenbaum
    for w in range(15):
        bl.oval(35 + z.gauss(0, 13), 36 + z.gauss(0, 13), z.uniform(8, 15), z.uniform(7, 13), c("#5f8456", z.uniform(.78, 1.12)))
    bl.linie([(35, 116), (34, 56)], c("#4b4c3c"), 5)
    bl.linie([(34, 72), (22, 48)], c("#4b4c3c"), 2)
    bl.linie([(34, 66), (48, 44)], c("#4b4c3c"), 2)
    for _ in range(60):
        x, y = 35 + z.gauss(0, 15), 34 + z.gauss(0, 13)
        if 0 < x < 69 and 0 < y < 70:
            bl.linie([(x, y), (x + 2, y)], c("#86a86a", z.uniform(.8, 1.1)))
    speichern(bl.im, GRAFIK / "stadt/baum.png")


if __name__ == "__main__":
    verfall()
    haeuser()
    stadt()
    spuren()
