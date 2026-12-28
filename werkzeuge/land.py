"""Zeichnet das offene Land hinter dem Neubauviertel: Berge, Hügel, Wolken, hohes Gras, Felsen, Bäume und was dort
lebt. Hier hat noch nie jemand etwas gebaut. Kein Rot, das gehört dem Faden.
"""
import math
import random

import numpy as np
from PIL import Image

from gebaeude import Blatt, c, schattieren
from gemeinsam import GRAFIK, speichern
from landschaft import BODEN, Ebene, huegel

ZIEL = GRAFIK / "land"
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0


def streifen(name, b, h, bilder):
    aus = Image.new("RGBA", (b * len(bilder), h), (0, 0, 0, 0))
    for i, malen in enumerate(bilder):
        bl = Blatt(b, h)
        if malen:
            malen(bl)
        aus.paste(bl.im, (i * b, 0))
    speichern(aus, ZIEL / f"{name}.png")


# ------------------------------------------------------------------ Ebenen

def verlauf(e, pts, oben, unten, tief):
    """Fläche unter einer Linie, die nach unten in Stufen die Farbe wechselt."""
    a = np.asarray(e.im).copy()
    xs = np.array([p[0] for p in pts], float)
    ys = np.array([p[1] for p in pts], float)
    o, u = np.array(c(oben)[:3], float), np.array(c(unten)[:3], float)
    y = np.arange(e.h)
    for x in range(e.b * 3):
        k = np.interp(x % e.b, xs, ys)
        t = np.clip((y - k) / tief, 0, 1)
        t = np.floor(t * 6 + BAYER[y % 4, x % 4]) / 6
        m = y >= k
        a[m, x, :3] = (o + (u - o) * t[:, None])[m]
        a[m, x, 3] = 255
    e.im = Image.fromarray(a.astype("uint8"), "RGBA")
    from PIL import ImageDraw
    e.d = ImageDraw.Draw(e.im)


def linie_von(z, b, hoehe, amp, wellen, spitz=0):
    ph = [z.uniform(0, 6.28) for _ in wellen]
    pts = []
    for x in range(0, b + 1):
        s = 0
        for i, (w, p) in enumerate(zip(wellen, ph)):
            v = math.sin(2 * math.pi * w * x / b + p)
            s += amp / (i + 1) * (v if not spitz else 2 * abs(v) ** spitz - 1)
        pts.append((x, BODEN - hoehe + s))
    return pts


def baumchen(e, z, x, y, r, f, hell):
    e.linie([(x, y), (x, y - r)], f)
    for _ in range(5):
        e.oval(x + z.uniform(-.5, .5) * r, y - r * z.uniform(.8, 1.5), r * z.uniform(.4, .7), r * z.uniform(.35, .55), f)
    e.oval(x - r * .25, y - r * 1.45, r * .35, r * .22, hell)


def ebenen():
    z = random.Random(41)
    e = Ebene(960)                                                  # Berge, ganz fern
    verlauf(e, linie_von(z, 960, 60, 24, (2, 3, 7, 17), .85), "#a3bccb", "#bccdd2", 60)
    verlauf(e, linie_von(z, 960, 34, 14, (3, 5, 11, 23), .9), "#8dabbb", "#abc2c6", 46)
    speichern(e.fertig(), ZIEL / "berge.png")

    e = Ebene(1280)                                                 # Hügel mit Waldstücken
    for hoehe, amp, oben, unten, wald in ((30, 11, "#7fa59a", "#9bb7a6", .5), (13, 8, "#6b9a72", "#86ab80", .62)):
        pts = linie_von(z, 1280, hoehe, amp, (2, 3, 5))
        verlauf(e, pts, oben, unten, 34)
        x = 0
        while x < 1270:
            if z.random() < wald:
                for _ in range(z.randint(6, 16)):
                    x += z.uniform(3, 7)
                    if x < 1278:
                        baumchen(e, z, x, pts[int(x)][1] + 2, z.uniform(3.5, 6.5), c(oben, .84), c(oben, .95))
            x += z.uniform(30, 120)
    speichern(e.fertig(), ZIEL / "huegel.png")

    e = Ebene(1600)                                                 # nahe Wiesen
    pts = linie_von(z, 1600, 3, 7, (2, 3, 7))
    verlauf(e, pts, "#5f9149", "#4d7c41", 40)
    for _ in range(300):
        x, t = z.randrange(1600), z.uniform(2, 34)
        e.linie([(x, pts[x][1] + t), (x + z.uniform(4, 16), pts[x][1] + t)], c(z.choice(("#6fa052", "#568645", "#7aa858"))))
    for _ in range(240):
        x, t = z.randrange(1600), z.uniform(3, 24)
        e.kasten(x, int(pts[x][1] + t), 1, 1, c(z.choice(("#d8cf7c", "#e4e2cf", "#8f8fc0"))))
    for x in (150, 178, 640, 1010, 1046, 1080, 1420):
        baumchen(e, z, x, pts[x][1] + 2, z.uniform(11, 17), c("#44703f"), c("#588649"))
    speichern(e.fertig(), ZIEL / "wiesen.png")

    e = Ebene(1700)                                                 # Halme ganz vorn
    for _ in range(1500):
        x = z.uniform(0, 1700)
        dicht = .5 + .5 * math.sin(2 * math.pi * x / 1700 * 3 + 1) * math.sin(2 * math.pi * x / 1700 * 7)
        if z.random() < dicht ** 1.5:
            l, q = z.uniform(12, 32) * (.45 + dicht * .8), z.uniform(-9, 7)
            pts = [(x + q * (t / 6) ** 2, BODEN + 78 - l * t / 6) for t in range(7)]
            e.linie(pts, (255,) * 4)
            e.linie([(px + 1, py) for px, py in pts[:4]], (255,) * 4)
    speichern(e.fertig(), ZIEL / "vorn.png")

    e = Ebene(1100)                                                 # Schönwetterwolken
    for x, y, b in ((120, 96, 70), (330, 140, 46), (560, 74, 92), (800, 128, 56), (980, 92, 40)):
        for ton, dy, k in (("#c9d6da", 5, 1.0), ("#eef1ea", 0, .96)):
            zz = random.Random(int(x))
            for i in range(9):
                t = i / 8 - .5
                r = b * .2 * (1 - (2 * t) ** 2 * .7) * zz.uniform(.8, 1.2)
                e.oval(x + t * b * 1.5, y - r * .5 + dy, r * 1.25 * k, r * k, c(ton))
        e.loesche(x - b * 1.2, y + 7, int(b * 2.4), 40)
    speichern(e.fertig(), ZIEL / "wolken.png")

    e = Ebene(1000)                                                 # die Gewitterfront hängt tief
    for ton, tief, amp in (("#59646f", 168, 15), ("#4b5661", 146, 14), ("#3f4954", 120, 12)):
        ph = [z.uniform(0, 6.28) for _ in range(5)]
        pts = [(x, tief + sum(amp / (i + 1) * math.sin(2 * math.pi * w * x / 1000 + p) for i, (w, p) in enumerate(zip((2, 5, 7, 12, 23), ph))))
               for x in range(0, 1001, 3)]
        for s in (-1000, 0, 1000):
            e.flaeche([(x + s, y) for x, y in pts] + [(1000 + s, 0), (s, 0)], c(ton))
        for x, y in pts[::5]:
            e.oval(x, y - 2, z.uniform(7, 16), z.uniform(3, 7), c(ton))
    speichern(e.fertig(), ZIEL / "gewitter.png")


# ------------------------------------------------------------------ Gras. Die Halme biegt der Shader halm.gdshader

def halme(name, b, h, zahl, hoch, farben, spitzen, blumen, saat, fuss=1, bueschel=0):
    z = random.Random(saat)
    e = Ebene(b, h)
    for i in range(zahl):
        x = z.uniform(0, b)
        if bueschel:                                                # in Büscheln statt überall
            m = z.randrange(bueschel)
            x = (m + .5 + .48 * math.sin(m * 12.7 + saat * 2.3)) * b / bueschel + z.gauss(0, 2.2 + 2.4 * abs(math.sin(m * 5.1 + saat)))
        l = z.uniform(*hoch) * (.75 + .25 * math.sin(2 * math.pi * x / b * 3 + saat))
        q = z.uniform(-3, 3)
        f = c(z.choice(farben), z.uniform(.92, 1.06))
        u = h - 1 - z.choice((0, 0, 1, 2, 3, 5)) * fuss
        p = [(x, u), (x + q * .25, u - l * .55), (x + q, u - l)]
        e.linie(p, f)
        if z.random() < .3:
            e.linie([(x + 1, u), (x + 1 + q * .25, u - l * .4)], f)
        if spitzen and z.random() < .2:
            e.linie([p[2], (p[2][0] + q * .1, p[2][1] + 3)], c(z.choice(spitzen)))
        if blumen and z.random() < .06:
            bx, by = int(p[2][0]), int(p[2][1])
            f = c(z.choice(blumen))
            e.kasten(bx - 1, by, 3, 1, f)
            e.kasten(bx, by - 1, 1, 3, f)
    speichern(e.fertig(), ZIEL / f"{name}.png")


def gras():
    halme("gras_vorn", 512, 30, 560, (10, 25), ("#6fae44", "#5f9c3d", "#83bb52", "#4f8a38"), ("#c9bd74", "#a9a85e"),
          ("#e6d25a", "#e8e6d6", "#8f93cf"), 3)
    halme("gras_hinten", 512, 34, 620, (12, 30), ("#4f8a3c", "#457c38", "#5b9644"), ("#b1a866",), ("#d8c65a",), 8)
    halme("gras_trocken", 512, 24, 420, (7, 20), ("#a7a865", "#949a58", "#b8b376", "#7f8c4e"), ("#d0c68c",), (), 5)
    for i, (hoch, zahl, bueschel) in enumerate((((3, 8), 120, 15), ((4, 11), 120, 13), ((6, 14), 120, 11), ((8, 19), 130, 9))):
        halme(f"bueschel{i + 1}", 512, 14 + i * 4, zahl, hoch, ("#5c9540", "#50863a", "#69a346"), (),
              ("#e8e6d6", "#e6d25a") if i % 2 else (), 21 + i, 1, bueschel)
    z = random.Random(12)
    e = Ebene(256, 52)
    for i in range(74):
        x, l = z.uniform(0, 256), z.uniform(20, 47)
        q = z.uniform(-4, 4)
        f = c(z.choice(("#5d8a49", "#4d7841", "#71984f")))
        e.linie([(x, 51), (x + q * .2, 51 - l * .6), (x + q, 51 - l)], f)
        if i % 4 == 0:
            e.kasten(x + q * .5 - 1, 51 - l * .86, 2, 7, c("#6b5c3c"))
    speichern(e.fertig(), ZIEL / "schilf.png")


# ------------------------------------------------------------------ Felsen und Bäume

def fels(name, b, h, saat, ton="#8b9490", moos="#6f8f52", flach=False):
    z = random.Random(saat)
    bl = Blatt(b, h)
    n = max(6, b // 9)
    oben = []
    for i in range(n + 1):
        t = i / n
        k = (1 - abs(2 * t - 1) ** (5 if flach else 2.4)) ** (.35 if flach else .6)
        oben.append((round(t * (b - 1)), round(h - 1 - (h - 3) * k * (z.uniform(.94, 1) if flach else z.uniform(.78, 1)))))
    bl.flaeche(oben + [(b - 1, h), (0, h)], c(ton))
    kerne = [(z.uniform(0, b), z.uniform(0, h)) for _ in range(max(5, b * h // 210))]
    px = bl.im.load()
    for y in range(h):                                              # Bruchflächen: links heller, rechts und unten dunkler
        for x in range(b):
            if px[x, y][3]:
                kx, ky = min(kerne, key=lambda k: (k[0] - x) ** 2 + ((k[1] - y) * 1.25 + (k[0] - x) * .35) ** 2)
                w = 1.12 - .2 * kx / b - .12 * ky / h + .13 * math.sin(kx * 7.3 + ky * 3.1)
                px[x, y] = c(ton, w)
    for _ in range(max(2, b // 14)):
        x, y = z.uniform(b * .15, b * .85), z.uniform(h * .35, h * .9)
        bl.linie([(x, y), (x + z.uniform(-4, 4), y + z.uniform(3, 8))], c(ton, .68))
    a = np.asarray(schattieren(bl.im, 1.06, .74)).copy()
    for x in range(b):                                              # Licht und Moos auf der Oberkante
        voll = np.nonzero(a[:, x, 3])[0]
        if len(voll):
            y = voll[0]
            a[y, x, :3] = c(moos if z.random() < .42 else ton, 1.0 if z.random() < .5 else 1.22)[:3]
            if z.random() < .3 and y + 1 < h:
                a[y + 1, x, :3] = c(moos, .9)[:3]
    speichern(Image.fromarray(a, "RGBA"), ZIEL / f"{name}.png")


def felsen():
    fels("fels_gross", 104, 62, 4)
    fels("fels_mittel", 58, 36, 9)
    fels("findling", 30, 17, 2)
    for i, (b, h) in enumerate(((30, 19), (24, 17), (36, 20))):
        fels(f"tritt{i + 1}", b, h, 20 + i, "#7f8a8a", "#7d9a5c", True)
    fels("sitzstein", 46, 11, 31, "#98a09a", "#7d9a5c", True)


def baum(name, b, h, saat, neigung=0.0, laub=("#4a7f38", "#5b9341", "#74a94d", "#3c6b33"), dicht=1.0, breit=1.0):
    z = random.Random(saat)
    bl = Blatt(b, h)
    holz, dunkel = c("#5b5342"), c("#463f34")
    x0, kopf = b / 2 - neigung * b * .28, h * .46
    st = [(x0 + neigung * b * .3 * (t ** 1.6), h - (h - kopf) * t) for t in (0, .25, .5, .75, 1)]
    for i in range(4):
        w = int(h * .075 * (1 - i * .17))
        bl.linie([st[i], st[i + 1]], holz, w)
        bl.linie([(st[i][0] + w * .3, st[i][1]), (st[i + 1][0] + w * .3, st[i + 1][1])], dunkel, max(1, w // 3))
    for s in (-1, 1):                                               # Wurzelanlauf
        bl.flaeche([(x0, h - 9), (x0 + s * h * .075, h), (x0, h)], holz)
    ax, ay = st[-1]
    ballen = []
    for i in range(7):
        w = math.pi * (.05 + .9 * i / 6)
        l = h * z.uniform(.18, .29) * breit
        px, py = ax + math.cos(w) * l * 1.25 + neigung * b * .12, ay - math.sin(w) * l * .8
        bl.linie([(ax, ay + 4), ((ax + px) / 2, (ay + py) / 2 + 3), (px, py)], holz, 2)
        ballen.append((px, py, h * z.uniform(.12, .17) * breit))
    ballen.append((ax + neigung * b * .1, ay - h * .16, h * .19 * breit))
    ballen += [(ax + s * h * .15 * breit + neigung * b * .1, ay - h * .05, h * .16 * breit) for s in (-1, 1)]
    ballen.append((ax + neigung * b * .1, ay - h * .25 * breit, h * .15 * breit))
    for ton, dx, dy, k in ((laub[3], 2, 4, 1.05), (laub[0], 0, 0, 1.0), (laub[1], -2, -3, .74), (laub[2], -4, -6, .42)):
        for px, py, r in ballen:                                    # viele kleine Tupfen statt glatter Kreise
            for _ in range(int(r * 5 * dicht)):
                w, q = z.uniform(0, 6.28), math.sqrt(z.random()) * r * k
                s = z.uniform(1.4, 3.4)
                bl.oval(px + dx + math.cos(w) * q * 1.2, py + dy + math.sin(w) * q * .85, s * 1.2, s, c(ton, z.uniform(.95, 1.05)))
    speichern(bl.im, ZIEL / f"{name}.png")


def baeume():
    baum("baum_gross", 212, 176, 6)
    baum("baum_schief", 150, 112, 11, -1.0, ("#587f45", "#6b9350", "#83a65c", "#466a3c"), .8, .85)
    z = random.Random(77)
    bl = Blatt(150, 34)                                             # umgestürzter Stamm, längst abgeschält
    f = "#8f8a76"
    bl.flaeche([(4, 33), (4, 13), (10, 9), (120, 15), (146, 20), (148, 28), (120, 33)], c(f))
    for _ in range(46):
        x, y = z.uniform(8, 136), z.uniform(14, 32)
        bl.linie([(x, y), (x + z.uniform(6, 22), y + 1)], c(f, z.choice((.8, .88, 1.1))))
    bl.oval(7, 21, 5, 11, c(f, .82))
    bl.oval(7, 21, 3, 7, c(f, .62))
    bl.linie([(60, 13), (66, 2), (72, 0)], c(f, .9), 2)
    bl.linie([(98, 15), (94, 6)], c(f, .9), 2)
    for x in range(12, 140, 3):
        if z.random() < .45:
            bl.kasten(x, 10 + x * .06 + (0 if x < 120 else 2), 3, 2, c("#7f9d58", z.uniform(.9, 1.1)))
    speichern(bl.im, ZIEL / "stamm.png")


# ------------------------------------------------------------------ Was dort lebt

def punkte(bl, zeilen, farben, x0=0, y0=0):
    for y, zeile in enumerate(zeilen):
        for x, k in enumerate(zeile):
            if k in farben:
                bl.kasten(x0 + x, y0 + y, 1, 1, c(farben[k]))


def kleines():
    G = {"g": "#7f9c46", "d": "#5c7638", "h": "#a9bd68", "k": "#23261f", "w": "#cfe0d8"}

    def sitz(bl):
        punkte(bl, [".....k.", "...ggg.", ".gggghh", "dggdgh.", "dd..dd."], G, 2, 9)

    def sprung(i, n):
        t = i / n
        def malen(bl):
            y = 9 - round(math.sin(math.pi * t) * 8)
            punkte(bl, ["......k.", "...gggg.", ".gggghh.", "ddd..d..", "dd......"], G, 2 + i // 2, y)
        return malen

    def ringe(i):
        def malen(bl):
            r = 1 + i * 1.6
            bl.linie([(8 - r, 13), (8 - r * .3, 13)], c(G["w"]))
            bl.linie([(8 + r * .3, 13), (8 + r, 13)], c(G["w"]))
            if i == 0:
                for x, y in ((6, 10), (8, 8), (10, 10)):
                    bl.kasten(x, y, 1, 2, c(G["w"]))
        return malen
    streifen("frosch", 18, 15, [sitz] + [sprung(i, 6) for i in range(1, 6)] + [ringe(i) for i in range(4)] + [None])

    L = {"b": "#3f8ca0", "h": "#7fc0c4", "k": "#22343b", "f": "#c9dcd8"}

    def libelle(i):
        def malen(bl):
            if i % 2:
                punkte(bl, ["...f.f...", "....ff...", "bbhbbkk.."], L)
            else:
                punkte(bl, [".........", "bbhbbkk..", "...fff..."], L)
        return malen
    streifen("libelle", 9, 4, [libelle(1)] + [libelle(i) for i in range(14)] + [None])

    def fisch(i):
        def malen(bl):
            if i < 6:
                w = math.pi * (i + .5) / 6
                x, y = 6 + i * 3, 17 - math.sin(w) * 13
                r = math.cos(w)
                bl.linie([(x - 3, y + r * 3), (x + 3, y - r * 3)], c("#a9bcc0"), 2)
                bl.kasten(x - 4, y + r * 4, 2, 2, c("#7c9298"))
            for k in (0, 1):
                j = i - (0 if k == 0 else 5)
                if 0 <= j < 5:
                    r = 1 + j * 2
                    m = 6 if k == 0 else 22
                    bl.linie([(m - r, 19), (m - r * .4, 19)], c(G["w"]))
                    bl.linie([(m + r * .4, 19), (m + r, 19)], c(G["w"]))
        return malen
    streifen("fisch", 32, 21, [None] + [fisch(i) for i in range(10)] + [None])

    z = random.Random(9)
    bl = Blatt(46, 6)                                               # Seerosen, von der Seite
    for x in (2, 14, 29):
        b = z.randint(9, 13)
        bl.kasten(x, 4, b, 1, c("#5d8c4c"))
        bl.kasten(x + 1, 5, b - 2, 1, c("#456c3f"))
    punkte(bl, ["..w..", ".wyw.", "wwyww"], {"w": "#ecebe0", "y": "#e2c95c"}, 17, 1)
    speichern(bl.im, ZIEL / "seerosen.png")


if __name__ == "__main__":
    ebenen()
    gras()
    felsen()
    baeume()
    kleines()
