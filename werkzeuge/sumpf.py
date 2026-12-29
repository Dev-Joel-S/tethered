"""Zeichnet den Sumpf hinter dem See: Bäume auf Stelzwurzeln, Moos, Stege, die Pfahlhütte und die großen stillen Tiere,
die man für Steine hält. Farben: tiefes Grün und Türkis. Kein Rot, das gehört dem Faden.
"""
import math
import random

import numpy as np
from PIL import Image

from gebaeude import Blatt, c, schattieren
from gemeinsam import GRAFIK, speichern
from land import BAYER, linie_von, punkte, verlauf
from landschaft import BODEN, Ebene
from tiere import Leinwand, blatt

ZIEL = GRAFIK / "sumpf"
MOOS = ("#5f8f5c", "#4f7f54", "#77a566", "#3f6e4d")


def lege(bl, name):
    speichern(bl.im if isinstance(bl, Blatt) else bl, ZIEL / f"{name}.png")


def streifen(name, b, h, bilder):
    aus = Image.new("RGBA", (b * len(bilder), h), (0, 0, 0, 0))
    for i, malen in enumerate(bilder):
        bl = Blatt(b, h)
        if malen:
            malen(bl)
        aus.paste(bl.im, (i * b, 0))
    speichern(aus, ZIEL / f"{name}.png")


# ------------------------------------------------------------------ Bäume

def moosbart(e, z, x, y, lang, f, dicht=5):
    """Moos, das in Fäden aus grünen Pixeln herunterhängt, unten ausgefranst."""
    for i in range(dicht):
        l = lang * z.uniform(.35, 1)
        dx = (i - dicht / 2) * 1.6 + z.uniform(-.6, .6)
        e.linie([(x + dx, y), (x + dx + z.uniform(-1, 1), y + l)], f)


def stelzbaum(e, z, x, boden, hoch, f, moos=None, dick=4.0, krone=1.0, wurzel=1.0):
    """Eine alte Sumpfzypresse: unten breit auslaufend und von Wurzeln gestützt, oben zerzaust, überall hängt Moos."""
    neig = z.uniform(-.06, .06) * hoch
    oben = boden - hoch * .86
    n = 9
    st = [(x + neig * (i / n) ** 1.7 + z.uniform(-.9, .9), boden + 4 + (oben - boden) * i / n) for i in range(n + 1)]
    breit = lambda t: dick * (.32 + .75 * (1 - t) ** .8 + 1.5 * max(0, 1 - t / .2) ** 1.7 * wurzel)
    links = [(px - breit(i / n) / 2, py) for i, (px, py) in enumerate(st)]
    rechts = [(px + breit(i / n) / 2, py) for i, (px, py) in enumerate(st)]
    e.flaeche(links + rechts[::-1], f)
    for i in range(z.randint(4, 6)):                                 # Wurzeln, die ins Wasser greifen
        s = z.choice((-1, 1))
        von = boden - hoch * z.uniform(.05, .13) * wurzel
        weit = s * (dick * 1.2 + hoch * z.uniform(.05, .13) * wurzel)
        e.linie([(x + s * dick * .4, von), (x + weit * .6, von + (boden - von) * .25), (x + weit, boden + 5)], f, max(1, int(dick * .34)))
    aeste = []
    for i in range(int(z.randint(8, 11) * min(1, krone + .1))):
        t = .36 + .62 * (i + z.random()) / 11
        ax, ay = st[min(n, int(t * n))]
        s = 1 if i % 2 else -1
        l = hoch * z.uniform(.12, .27) * krone * (1.25 - .7 * t)
        sink = z.uniform(-.12, .28)                                  # die unteren hängen schwer herunter
        p = [(ax, ay), (ax + s * l * .45, ay - l * .22), (ax + s * l, ay + l * sink)]
        e.linie(p, f, max(1, int(dick * .3)))
        aeste.append(p)
    for p in aeste:
        for q in (.35, .6, .85, 1.0):
            px, py = p[0][0] + (p[2][0] - p[0][0]) * q, p[1][1] + (p[2][1] - p[1][1]) * q
            for _ in range(int(5 * krone) + 1):                      # Laub in kleinen, zerrissenen Büscheln
                e.oval(px + z.gauss(0, hoch * .028), py - z.uniform(-.012, .035) * hoch, hoch * z.uniform(.012, .032), hoch * z.uniform(.009, .02), f)
            if moos and z.random() < .85:
                moosbart(e, z, px, py, hoch * z.uniform(.05, .2), moos, z.randint(3, 6))
    ax, ay = st[-1]
    for _ in range(int(30 * krone)):
        e.oval(ax + z.gauss(0, hoch * .055 * krone), ay + z.uniform(-.06, .1) * hoch, hoch * z.uniform(.015, .036), hoch * z.uniform(.012, .026), f)


def ebenen():
    z = random.Random(303)
    e = Ebene(960)                                                   # ganz hinten, fast nur Nebel
    for x in range(10, 960, 44):
        stelzbaum(e, z, x + z.uniform(-14, 14), BODEN + 2, z.uniform(96, 150), c("#8fb3a6", z.uniform(.97, 1.03)), None, 2.4, .9)
    verlauf(e, linie_von(z, 960, 2, 2, (3, 5, 9)), "#93b5a7", "#a6c3b1", 30)
    speichern(e.fertig(), ZIEL / "fern.png")

    e = Ebene(1280)
    for x in range(30, 1280, 98):
        stelzbaum(e, z, x + z.uniform(-26, 26), BODEN + 3, z.uniform(130, 196), c("#5f8d80", z.uniform(.94, 1.05)), c("#6f9c86"), 4.2, 1.05)
    verlauf(e, linie_von(z, 1280, 3, 3, (2, 5, 11)), "#5b8877", "#6d9a85", 26)
    for _ in range(150):
        x = z.uniform(0, 1280)
        l = z.uniform(5, 16)
        e.linie([(x, BODEN), (x + z.uniform(-3, 3), BODEN - l)], c("#5b8877", z.uniform(.92, 1.08)))
    speichern(e.fertig(), ZIEL / "mitte.png")

    e = Ebene(1600)                                                  # nahe Bäume, dunkler, mit Lücken
    for x in (60, 210, 470, 560, 830, 1130, 1220, 1480):
        stelzbaum(e, z, x, BODEN + 4, z.uniform(176, 236), c("#33594f", z.uniform(.94, 1.06)), c("#4a7560"), 7, 1.0, 1.15)
    for _ in range(420):
        x = z.uniform(0, 1600)
        dicht = .5 + .5 * math.sin(2 * math.pi * x / 1600 * 5)
        if z.random() < dicht:
            l = z.uniform(8, 26)
            e.linie([(x, BODEN + 6), (x + z.uniform(-4, 4), BODEN + 6 - l)], c("#3d6a57", z.uniform(.9, 1.15)))
    speichern(e.fertig(), ZIEL / "nah.png")

    e = Ebene(1700)                                                  # ganz vorn: Moos von oben, Schilf von unten
    for x in range(0, 1700, 9):
        dicht = max(0, math.sin(2 * math.pi * x / 1700 * 4 + .7)) * (.6 + .4 * math.sin(2 * math.pi * x / 1700 * 13))
        if z.random() < dicht:
            moosbart(e, z, x, -4, 14 + 58 * dicht * z.uniform(.5, 1), (255,) * 4, 4)
    for _ in range(900):
        x = z.uniform(0, 1700)
        dicht = max(0, math.sin(2 * math.pi * x / 1700 * 3 + 2.2)) ** 1.6
        if z.random() < dicht:
            l, q = z.uniform(20, 46) * (.5 + .6 * dicht), z.uniform(-8, 8)
            pts = [(x + q * (t / 6) ** 2, BODEN + 80 - l * t / 6) for t in range(7)]
            e.linie(pts, (255,) * 4)
            e.linie([(px + 1, py) for px, py in pts[:4]], (255,) * 4)
    speichern(e.fertig(), ZIEL / "vorn.png")


def baeume():
    for i, (b, h, saat) in enumerate(((190, 214, 5), (230, 236, 17), (150, 178, 29))):
        z = random.Random(saat)
        e = Ebene(b, h)
        stelzbaum(e, z, b / 2, h - 3, h * .94, c("#4b5f4c"), c("#6c9460"), 8, .82, 1.25)
        im = np.asarray(e.im.crop((b, 0, 2 * b, h))).copy()
        for y in range(h):                                           # Rinde und Blätter lebendig, oben heller
            for x in range(b):
                if im[y, x, 3]:
                    k = 1.18 - .42 * y / h + .1 * math.sin(x * 1.7 + y * .23) + .06 * math.sin(y * .9 + x * .31)
                    zelle = hash((x // 3, (y + x // 5) // 2, saat)) % 100
                    stamm = abs(x - b / 2) < 5 + max(0, y - h * .8) * .5 or (y > h * .72)
                    gruen = c(MOOS[zelle % 4]) if (y < h * .7 and not stamm) or zelle < 14 else tuple(im[y, x])
                    im[y, x, :3] = c(gruen, k)[:3]
        lege(Image.fromarray(im, "RGBA"), f"baum{i + 1}")
    z = random.Random(8)
    bl = Blatt(260, 60)                                              # umgestürzter Baum als Brücke, Wurzelteller links
    holz = "#66705a"
    bl.flaeche([(34, 26), (60, 20), (200, 26), (256, 32), (256, 38), (200, 39), (60, 40), (34, 44)], c(holz))
    for _ in range(14):
        w = z.uniform(-1.9, 1.9)
        l = z.uniform(14, 30)
        bl.linie([(36, 33), (36 - abs(math.cos(w)) * l * .5, 33 + math.sin(w) * l * .5), (36 - abs(math.cos(w)) * l, 33 + math.sin(w) * l)], c(holz, z.uniform(.7, .95)), 3)
    for _ in range(70):
        x, y = z.uniform(42, 246), z.uniform(24, 38)
        bl.linie([(x, y), (x + z.uniform(6, 20), y + .6)], c(holz, z.choice((.78, .88, 1.12))))
    for x in range(40, 252):
        if z.random() < .62:
            bl.kasten(x, int(20 + max(0, x - 60) * .06 + z.uniform(-1, 1)), 1, z.randint(2, 4), c(z.choice(MOOS), z.uniform(.95, 1.12)))
        if z.random() < .06:
            bl.linie([(x, 38), (x, 38 + z.uniform(4, 13))], c(MOOS[1]))
    lege(schattieren(bl.im, 1.08, .8, 1), "stamm")


# ------------------------------------------------------------------ Steine. Die Tiere sehen genauso aus.

def buckel(b, h, saat, ton="#77867c", platt=.35):
    """Ein runder Stein mit Moos obenauf, als Bild und als Oberkante."""
    z = random.Random(saat)
    n = max(8, b // 7)
    ph = [z.uniform(0, 6.28) for _ in range(3)]
    kante = []
    for x in range(b):
        t = 2 * x / (b - 1) - 1
        k = max(0, 1 - abs(t) ** 2.6) ** platt
        wellig = .035 * math.sin(3.1 * t * 2 + ph[0]) + .03 * math.sin(7 * t + ph[1])
        kante.append(h - max(1, (h - 2) * min(1, k * (1 + wellig) * .97)))
    a = np.zeros((h, b, 4), np.uint8)
    kerne = [(z.uniform(0, b), z.uniform(0, h)) for _ in range(max(6, b * h // 150))]
    for x in range(b):
        for y in range(int(kante[x]), h):
            kx, ky = min(kerne, key=lambda q: (q[0] - x) ** 2 + (q[1] - y) ** 2 * 1.4)
            w = 1.14 - .22 * kx / b - .3 * (y / h) + .1 * math.sin(kx * 5.3 + ky * 2.1)
            a[y, x] = c(ton, w)
    for x in range(b):                                               # Moos oben, an manchen Stellen läuft es herunter
        o = int(kante[x])
        tief = int(2 + 2.5 * (1 + math.sin(x * .31 + ph[2])) + z.uniform(0, 2))
        for y in range(o, min(h, o + tief)):
            a[y, x] = c(MOOS[hash((x // 2, (y - o) // 2, saat)) % 4], 1.16 - .1 * (y - o))
    return a, kante


def steine():
    for i, (b, h, saat) in enumerate(((58, 21, 4), (44, 18, 9), (70, 24, 13), (34, 15, 21))):
        lege(Image.fromarray(buckel(b, h, saat)[0], "RGBA"), f"stein{i + 1}")
    for i, (b, h, saat) in enumerate(((62, 20, 31), (46, 17, 35), (90, 22, 39))):   # Grasbulte
        z = random.Random(saat)
        a, kante = buckel(b, h, saat, "#5c5a44", .5)
        bl = Blatt(b, h + 14)
        bl.im.paste(Image.fromarray(a, "RGBA"), (0, 14))
        for _ in range(int(b * 1.9)):
            x = z.uniform(2, b - 2)
            y = 14 + kante[int(x)] + 1
            l = z.uniform(4, 13)
            bl.linie([(x, y + 2), (x + z.uniform(-3, 3), y - l)], c(z.choice(("#7fae5d", "#6b9b54", "#8fb968", "#567f49")), z.uniform(.92, 1.08)))
        lege(bl, f"bult{i + 1}")


# ------------------------------------------------------------------ Das Tier. Groß wie eine Kuh, still wie ein Stein.

B, H = 192, 72
HAUT, HAUT_D, BAUCH = "#6f7f73", "#55645b", "#667568"
PANZER, _ = buckel(86, 30, 71)


def hals(l, rumpf, ziel):
    """Vorn unter dem Panzer kommt er heraus, schmaler als der Kopf, mit Falten, damit man ihn auch als Hals sieht."""
    d = ziel
    hoch = max(0, d[1] - rumpf - 9)
    oben = min(1, hoch / 24)                                         # trägt es den Kopf hoch, bleibt er dicht am Panzer
    a = (34 - oben, rumpf + 9 + 5 * oben)
    weit = max(6, d[0] - a[0])
    b = (a[0] + weit * (.62 - .16 * oben), a[1] + .3 * oben * hoch)
    c_ = (d[0] - weit * (.3 + .26 * oben), d[1] - 1 - .1 * hoch)
    pts = []
    for i in range(15):
        t = i / 14
        u = 1 - t
        pts.append(tuple(u ** 3 * a[k] + 3 * u * u * t * b[k] + 3 * u * t * t * c_[k] + t ** 3 * d[k] for k in (0, 1)))
    dick = [6.6 - 2.2 * math.sin(math.pi * min(1, .06 + .75 * i / 14)) for i in range(15)]
    for i in range(4, 14):
        l.linie([pts[i], pts[i + 1]], dick[i], HAUT_D)
    for i in range(14):                                              # oben fällt Licht darauf
        (x0, y0), (x1, y1) = pts[i], pts[i + 1]
        n = math.hypot(x1 - x0, y1 - y0) or 1
        nx, ny = -(y1 - y0) / n, (x1 - x0) / n
        l.linie([(x0 + nx * 1.1, y0 + ny * 1.1), (x1 + nx * 1.1, y1 + ny * 1.1)], dick[i] - 1.1, HAUT)
    for i in (4, 7, 10):                                             # Falten
        (x0, y0), (x1, y1) = pts[i], pts[i + 1]
        n = math.hypot(x1 - x0, y1 - y0) or 1
        nx, ny = -(y1 - y0) / n, (x1 - x0) / n
        w = dick[i] - 1.2
        l.linie([(x0 + nx * w * .5, y0 + ny * w * .5), (x0 - nx * w, y0 - ny * w)], .45, HAUT_D)


def tier(rumpf, beine, kopf, maul=0.0, auge=0.0, neig=0.0, schwanz=0.0):
    """rumpf: Höhe des Bauchs über dem Grund. beine: vier Füße (x, y). kopf: (x, y) der Mitte."""
    l = Leinwand(B, H)
    hx, vx = -25, 21
    for i in (2, 3):                                                 # hintere Beine zuerst
        x, y = beine[i]
        oben = (hx + 4 if i == 2 else vx + 4, rumpf + 5)
        l.linie([oben, ((oben[0] + x) / 2 + 2, (oben[1] + y) / 2 + 1), (x, y + 2)], 3.4, HAUT_D)
        l.oval(x + 1, y + 1.6, 4.4, 1.8, HAUT_D)
    l.linie([(-36, rumpf + 7), (-46, rumpf + 4 + schwanz * 3), (-53, rumpf + 5 + schwanz * 6)], 1.9, HAUT_D)
    l.oval(-2, rumpf + 7, 38, 8.5, BAUCH)
    l.oval(-2, rumpf + 10, 39, 8.5, HAUT)
    kx, ky = kopf
    ca, sa = math.cos(neig), math.sin(neig)
    hals(l, rumpf, (kx - 7 * ca - .5 * sa, ky - 7 * sa + .5 * ca))

    def k(x, y):
        return kx + x * ca - y * sa, ky + x * sa + y * ca
    auf = maul * .62

    def u(x, y):                                                     # der Unterkiefer klappt am hinteren Ende auf
        a = x + 6
        return k(-6 + a * math.cos(auf) + y * math.sin(auf), y * math.cos(auf) - a * math.sin(auf))
    l.flaeche([u(-6, -1.5), u(2, -5.5), u(17, -5), u(21, -2), u(17, -1), u(-4, 0)], HAUT_D)
    if maul > .15:
        l.flaeche([k(-3, 0), k(17, -1), u(17, -2), u(-2, -1)], "#3b3a34")
        for x in (8, 12, 16):
            l.flaeche([k(x - 1.2, -.6), k(x + 1.2, -.6), k(x, -3.6)], "#d9dcc8")
    l.flaeche([k(-8, 5.5), k(0, 7.5), k(10, 5.5), k(20, 3.5), k(22.5, 1), k(19, -1.2), k(-6, -1.6)], HAUT)
    l.oval(*k(-5, 2), 6, 5, HAUT)
    l.oval(*k(3, 6.8), 3.4, 2.2, HAUT)
    if auge > 0:
        l.pixel(*k(3.5, 7), "#e3d77b")
        l.pixel(*k(4.5, 7), "#1d211c")
        if auge > .5:
            l.pixel(*k(3.5, 8), "#e3d77b")
    l.pixel(*k(20, 2.4), "#3c4841")
    for i in (0, 1):
        x, y = beine[i]
        oben = (hx - 3 if i == 0 else vx - 3, rumpf + 6)
        l.linie([oben, ((oben[0] + x) / 2 + 2.5, (oben[1] + y) / 2 + 1), (x, y + 2.4)], 4.2, HAUT)
        l.oval(x + 1, y + 1.8, 5.2, 2, HAUT_D)
    return l, (kx, ky + 8), rumpf


class MitPanzer:
    """Der Rücken ist ein echter Stein, Pixel für Pixel."""

    def __init__(self, l, hoch):
        self.l, self.hoch = l, hoch

    def fertig(self):
        im = self.l.fertig()
        st = Image.fromarray(PANZER, "RGBA")
        im.alpha_composite(st, (B // 2 - 45, max(0, H - 2 - int(round(self.hoch)) - 30 - 8)))
        return im


def bild(*a, **k):
    l, kopf, rumpf = tier(*a, **k)
    return MitPanzer(l, rumpf), kopf


def tiere():
    w = lambda i, n: 2 * math.pi * i / n
    STEH = [(-28, 0), (19, 0), (-19, 0), (27, 0)]
    LIEGT = [(-34, -6), (12, -6), (-22, -6), (20, -6)]

    def nur_stein(i, n):
        """Er liegt im Schlamm. Nur der Rücken schaut heraus."""
        l = Leinwand(B, H)
        a = round(.5 + .5 * math.sin(w(i, n)))                       # er atmet, einen Pixel weit
        return MitPanzer(l, -8 + a), (30, 14)

    def blinzeln(i, n):
        l = Leinwand(B, H)
        l.linie([(38, -1), (48, 1)], 2.6, HAUT_D)
        l.linie([(38, 0), (48, 1.6)], 2, HAUT)
        l.oval(54, 1.5, 9, 3.6, HAUT)
        l.oval(52, 4.6, 3.2, 2.2, HAUT)
        auf = (0, 0, 1, 1, 1, 1)[i]
        if auf:
            l.pixel(53, 5, "#e3d77b")
            l.pixel(54, 5, "#1d211c")
        return MitPanzer(l, -8), (54, 8)

    def heben(i, n):
        t = (i + 1) / n
        t = t * t * (3 - 2 * t)
        beine = [(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for a, b in zip(LIEGT, STEH)]
        return bild(-8 + 22 * t, beine, (54 + 4 * t, 2 + 23 * t), 0, 1)

    def stehen(i, n):
        a = math.sin(w(i, n))
        return bild(14, STEH, (58, 25 + a * .8), 0, 1, .02 * a, .5 * a)

    def gehen(i, n):
        def fuss(p, x):
            t = (i / n + p) % 1
            if t < .66:
                return x + 9 * (1 - 2 * t / .66), 0
            u = (t - .66) / .34
            return x + 9 * (2 * u - 1), 6 * math.sin(math.pi * u)
        a = w(i, n)
        return bild(14 + .8 * math.sin(2 * a), [fuss(p, x) for p, (x, _) in zip((.0, .5, .75, .25), STEH)],
                    (59 + 1.3 * math.sin(a), 22 + 1.2 * math.sin(2 * a + 1)), 0, 1, -.05, math.sin(a))

    def waten(i, n):
        """Im tiefen Wasser hält es den Kopf hoch, so hoch, dass zwischen Kinn und Wasser Luft bleibt."""
        def fuss(p, x):
            t = (i / n + p) % 1
            return (x + 8 * (1 - 2 * t / .66), 0) if t < .66 else (x + 8 * (2 * (t - .66) / .34 - 1), 7 * math.sin(math.pi * (t - .66) / .34))
        a = w(i, n)
        return bild(14 + .8 * math.sin(2 * a), [fuss(p, x) for p, (x, _) in zip((.0, .5, .75, .25), STEH)],
                    (59 + 1.2 * math.sin(a), 50 + 1.1 * math.sin(2 * a + 1)), 0, 1, -.04, math.sin(a))

    def schauen(i, n):
        a = math.sin(w(i, n))
        return bild(14, STEH, (58, 54 + a * .8), 0, 1, .22 + .03 * a, .5 * a)

    def horchen(i, n):
        """Mit dem Kinn auf dem Wasser. So spürt es, wo sich etwas bewegt."""
        a = math.sin(w(i, n))
        return bild(13, STEH, (56, 8 + .4 * a), 0, 1, 0, .4 * a)

    def aufreissen(i, n):
        t = (i + 1) / n
        return bild(13 + 2 * t, STEH, (54 - 6 * t, 16 + 10 * t), t, 1, .28 * t, 1)

    def schnappen(i, n):
        m = (1, .45, 0, 0)[i]
        return bild(12, [(-31, 0), (22, 0), (-22, 0), (30, 0)], ((52, 60, 60, 54)[i], (15, 8, 7, 11)[i]), m, 1, (-.05, -.2, -.2, -.1)[i], -1)

    def weichen(i, n):
        a = math.sin(w(i, n))
        return bild(15, [(-25, 0), (22, 0), (-16, 0), (30, 0)], (49 + a * .6, 34 + a), .12, 1, .35, .8)
    blatt("brocken", B, H, {
        "liegen": (nur_stein, 6, 1.6, True), "blinzeln": (blinzeln, 6, 6, False), "heben": (heben, 7, 8, False),
        "stehen": (stehen, 6, 3, True), "gehen": (gehen, 12, 9, True), "horchen": (horchen, 6, 2.5, True),
        "aufreissen": (aufreissen, 4, 7, False), "schnappen": (schnappen, 4, 12, False), "weichen": (weichen, 6, 6, True),
        "waten": (waten, 12, 7, True), "schauen": (schauen, 6, 2.4, True)})


# ------------------------------------------------------------------ Vögel

class Klein:
    """Eine Leinwand, auf der alles um den Faktor k kleiner wird."""

    def __init__(self, b, h, k):
        self.k, self.lw = k, Leinwand(int(b * k), int(h * k))

    def p(self, pts):
        return [(x * self.k, y * self.k) for x, y in pts]

    def linie(self, pts, w, f):
        self.lw.linie(self.p(pts), w * self.k, f)

    def flaeche(self, pts, f):
        self.lw.flaeche(self.p(pts), f)

    def oval(self, x, y, rx, ry, f):
        self.lw.oval(*(v * self.k for v in (x, y, rx, ry)), f)

    def pixel(self, x, y, f):
        self.lw.pixel(x * self.k, y * self.k, f)

    def fertig(self):
        return self.lw.fertig()


def riese(name, k, saat, farben):
    """Die ganz alten. Auf ihren Rücken wachsen dieselben Bäume wie sonst überall, und von weitem sind es Bäume."""
    B, H, N = 270, 232, 10
    f, hell, tief, moos = farben
    z = random.Random(saat)
    b, h = int(B * k), int(H * k)
    wald = Ebene(b, h)
    for x, y, hoch, t in ((78, 104, 82, tief), (168, 106, 66, tief), (104, 97, 104, f), (140, 98, 88, f), (188, 110, 50, f)):
        stelzbaum(wald, z, x * k, y * k, hoch * k, t, moos, 3.6 * k, .95, .7)
    wald = wald.fertig()
    im = Image.new("RGBA", (b * N, h), (0, 0, 0, 0))
    bart = [(z.uniform(-70, 66), z.uniform(9, 30), z.uniform(0, 6.28)) for _ in range(46)]
    for i in range(N):
        a = 2 * math.pi * i / N
        hub = round(1.5 * math.sin(2 * a))
        neig = 1.2 * math.sin(a)

        def bein(e, x, p, farbe, dick):
            t = (i / N + p) % 1
            if t < .7:
                fx, fy = x + 15 * (1 - 2 * t / .7), 0
            else:
                fx, fy = x + 15 * (2 * (t - .7) / .3 - 1), 15 * math.sin(math.pi * (t - .7) / .3)
            knie = ((x + fx) / 2 + 5 + fy * .5, 44 + fy * .6)
            e.linie([(x, 96 + hub), knie], dick, farbe)
            e.linie([knie, (fx, fy + 5)], dick * .8, farbe)
            e.oval(knie[0], knie[1], dick * 1.15, dick * 1.2, farbe)
            e.flaeche([(fx - dick * 1.3, fy), (fx - dick * .8, fy + 9), (fx + dick * .8, fy + 9), (fx + dick * 1.6, fy)], farbe)
        hinten = Klein(B, H, k)
        for x, p in ((-46, .55), (46, .05)):
            bein(hinten, x, p, tief, 6.5)
        vorn = Klein(B, H, k)
        for x, p in ((-60, .3), (58, .8)):
            bein(vorn, x, p, f, 7.5)
        kopf = math.sin(a + .7)
        vorn.linie([(66, 104 + hub), (88, 100 + hub + kopf), (104, 88 + 2 * kopf)], 9, f)
        vorn.flaeche([(94, 98 + 2 * kopf), (112, 98 + 2 * kopf), (130, 86 + 3 * kopf), (131, 78 + 3 * kopf), (112, 75 + 2 * kopf), (96, 79 + 2 * kopf)], f)
        if k > .5:
            vorn.pixel(113, 92 + 2 * kopf, "#dfe9c4")
        vorn.linie([(-78, 104 + hub), (-100, 88 - kopf), (-108, 66 - 3 * kopf)], 3, f)
        vorn.oval(0, 104 + hub, 84, 21, f)
        vorn.flaeche([(-84, 106 + hub), (-70, 122 + hub + neig), (-34, 134 + hub), (6, 136 + hub), (44, 130 + hub), (74, 118 + hub), (86, 104 + hub)], f)
        for x, l, ph in bart:                                        # Moos am Bauch, es schwingt nach
            y = 104 + hub - 20 * math.sqrt(max(0, 1 - (x / 84) ** 2))
            vorn.linie([(x, y + 3), (x + 2.2 * math.sin(a + ph), y - l)], .55 / k ** .5, moos)
        bild = Image.new("RGBA", (b, h), (0, 0, 0, 0))
        bild.alpha_composite(hinten.fertig())
        bild.alpha_composite(wald, (0, max(0, round((1 - hub) * k))))
        bild.alpha_composite(vorn.fertig())
        q = np.asarray(bild).copy()
        rumpf = np.asarray(vorn.fertig())[..., 3] > 0
        for x in range(int(60 * k), int(214 * k)):                                     # Licht von oben auf dem Panzer
            ys = np.where(rumpf[:, x])[0]
            if len(ys):
                dick = 1 + (x * 7 % 5 == 0) + (x * 3 % 7 < 2)
                q[ys[0]:ys[0] + dick, x, :3] = c(hell)[:3]
        im.paste(Image.fromarray(q, "RGBA"), (i * b, 0))
    speichern(im, ZIEL / f"{name}.png")


def reiher():
    G, D, HELL, BEIN, SCHN = "#93a9ae", "#55686f", "#d5dedb", "#6d6a50", "#c2a94e"

    def koerper(l, x, y, kopf, hals, bein=True, schritt=0):
        if bein:
            l.linie([(x - 1, y), (x - 2 - schritt, y / 2), (x - 1 - schritt, 0)], .55, BEIN)
            l.linie([(x + 2, y), (x + 1 + schritt, y / 2), (x + 2 + schritt, 0)], .55, BEIN)
        l.oval(x, y + 3, 7, 3.6, G)
        l.flaeche([(x - 4, y + 5), (x - 13, y + .5), (x - 4, y)], D)
        l.linie([(x + 5, y + 4), *hals, kopf], 1.0, HELL)
        l.oval(kopf[0], kopf[1], 2.1, 1.5, HELL)
        l.linie([(kopf[0] - 1, kopf[1] + 1), (kopf[0] - 5, kopf[1] + 1.4)], .5, D)
        l.linie([(kopf[0] + 1.6, kopf[1]), (kopf[0] + 8, kopf[1] - .8)], .55, SCHN)
        l.pixel(kopf[0] + .6, kopf[1] + .4, "#20272a")

    def sitzen(i, n):
        l = Leinwand(48, 44)
        a = (0, 0, .5, .5)[i]
        koerper(l, -2, 14, (7, 31 + a), [(9, 21), (4, 26)])
        return l, (7, 33)

    def picken(i, n):
        l = Leinwand(48, 44)
        t = (.3, 1, 1, .4, 0)[i]
        koerper(l, -2, 14, (7 + 6 * t, 31 - 26 * t), [(9 + 3 * t, 21 - 3 * t), (4 + 9 * t, 26 - 14 * t)])
        return l, (7, 33)

    def fliegen(i, n):
        l = Leinwand(64, 44)
        a = math.sin(2 * math.pi * i / n)
        l.linie([(-6, 20), (-20, 18)], .6, BEIN)
        l.oval(0, 21, 8, 3, G)
        l.linie([(6, 22), (9, 26), (12, 23)], 1.0, HELL)
        l.oval(13, 23, 2, 1.4, HELL)
        l.linie([(14, 23), (21, 22)], .55, SCHN)
        l.flaeche([(4, 23), (-6, 23), (-12, 23 + 15 * a), (-2, 23 + 17 * a)], D)
        l.flaeche([(3, 23), (-3, 23), (-7, 23 + 12 * a), (0, 23 + 13 * a)], G)
        return l, (13, 25)
    # Der Vogel in vogel.rs kennt sitzen, picken und fliegen. Alle Bilder brauchen dieselbe Größe.
    gross = lambda f: (lambda i, n: (_auf64(f(i, n)[0]), f(i, n)[1]))
    blatt("reiher", 64, 44, {"sitzen": (gross(sitzen), 4, 1.5, True), "picken": (gross(picken), 5, 7, False), "fliegen": (fliegen, 6, 9, True)})


def _auf64(l):
    class Breit:
        def fertig(self):
            im = Image.new("RGBA", (64, 44), (0, 0, 0, 0))
            im.paste(l.fertig(), (8, 0))
            return im
    return Breit()


def ente():
    K, D, GR, SCH = "#7a6d52", "#5b5342", "#3f7a5c", "#c9a94a"

    def schwimmen(i, n):
        l = Leinwand(32, 24)
        a = round(.5 + .5 * math.sin(2 * math.pi * i / n))
        l.oval(-1, 3 + a * .6, 7, 3, K)
        l.flaeche([(-6, 5 + a * .6), (-10, 6.5), (-6, 2)], D)
        l.linie([(4, 5), (5, 8 + a * .6)], 1.2, "#cfd5cb")
        l.oval(5.4, 9.6 + a * .6, 2.3, 1.9, GR)
        l.linie([(7, 9.4 + a * .6), (10, 8.9 + a * .6)], .7, SCH)
        l.pixel(6, 10 + a * .6, "#1a2020")
        return l, (5, 12)

    def fliegen(i, n):
        l = Leinwand(32, 24)
        a = math.sin(2 * math.pi * i / n)
        l.oval(0, 9, 7, 2.6, K)
        l.linie([(5, 10), (9, 12)], 1.1, "#cfd5cb")
        l.oval(10, 12.6, 2, 1.7, GR)
        l.linie([(11, 12.4), (14, 12)], .6, SCH)
        l.flaeche([(3, 10), (-3, 10), (-5, 10 + 9 * a), (1, 10 + 9 * a)], D)
        return l, (10, 14)
    blatt("ente", 32, 24, {"schwimmen": (schwimmen, 6, 4, True), "fliegen": (fliegen, 4, 14, True)})


# ------------------------------------------------------------------ Gebautes

HOLZ, HOLZ_D = "#7d7a62", "#565745"


def bretter(name, b, h, saat, morsch=False):
    z = random.Random(saat)
    bl = Blatt(b, h)
    x = 0
    while x < b:
        w = z.randint(6, 9)
        t = z.uniform(.86, 1.12) * (.92 if morsch else 1)
        kurz = z.randint(0, 2) if morsch else 0
        bl.kasten(x, 2 + (z.randint(0, 1) if morsch else 0), min(w - 1, b - x), h - 5 - kurz, c(HOLZ, t))
        bl.kasten(x, 2, min(w - 1, b - x), 1, c(HOLZ, t * 1.16))
        if z.random() < .5:
            bl.kasten(x + 2, 4, 1, 1, c(HOLZ_D, .8))
        if morsch and z.random() < .5:
            bl.kasten(x + z.randint(0, 4), 1, 3, 2, c(z.choice(MOOS)))
        x += w
    bl.kasten(0, h - 3, b, 2, c(HOLZ_D))
    lege(bl, name)


def pfaehle():
    for i, (b, h, saat) in enumerate(((9, 74, 3), (8, 58, 6))):
        z = random.Random(saat)
        bl = Blatt(b, h)
        bl.kasten(1, 0, b - 2, h, c(HOLZ_D))
        bl.kasten(2, 0, 2, h, c(HOLZ, .95))
        for y in range(0, h, 1):
            if z.random() < .18:
                bl.kasten(z.randint(1, b - 3), y, 1, z.randint(2, 5), c(HOLZ_D, .8))
            if y > h * .45 and z.random() < .5:
                bl.kasten(z.randint(0, b - 3), y, 2, 1, c(z.choice(MOOS), .9))
        lege(bl, f"pfahl{i + 1}")


def boot():
    z = random.Random(12)
    bl = Blatt(96, 40)                                               # umgedreht auf zwei Böcken, darunter liegt Schilf
    bl.kasten(16, 20, 4, 20, c(HOLZ_D))
    bl.kasten(76, 20, 4, 20, c(HOLZ_D))
    f = "#5e8b8c"
    bl.flaeche([(0, 22), (6, 13), (22, 5), (48, 2), (74, 5), (90, 13), (95, 22)], c(f))
    for y, t in ((8, 1.08), (13, .92), (18, 1.04)):
        bl.linie([(4 + abs(y - 18) * 1.5, y + 1), (48, y - 2), (92 - abs(y - 18) * 1.5, y + 1)], c(f, t * .82))
    for _ in range(40):
        x, y = z.uniform(8, 88), z.uniform(6, 20)
        bl.kasten(int(x), int(y), z.randint(1, 3), 1, c(f, z.choice((.8, 1.18, .72))))
    bl.kasten(1, 21, 94, 2, c(HOLZ))
    lege(bl, "boot")

    z = random.Random(21)                                            # Bretter und eine Tür, an einen Stein gelehnt
    e = Ebene(104, 46)
    for i, (x0, f) in enumerate(((10, "#8c8060"), (22, "#7b7258"), (34, "#968a66"), (46, "#6f6a52"), (58, "#8c8060"))):
        e.linie([(x0, 42), (x0 + 34, 4 + i % 2)], c(f), 9)
        e.linie([(x0 - 3, 40), (x0 + 30, 3 + i % 2)], c(f, 1.18), 1)
    e.linie([(70, 40), (88, 5)], c("#4f8a92"), 12)                   # die Tür ist blau
    e.linie([(66, 38), (83, 5)], c("#6aa7ab"), 1)
    e.oval(82, 24, 1.6, 1.6, c("#d8c98a"))
    for _ in range(18):
        x = z.uniform(30, 92)
        moosbart(e, z, x, 5 + z.uniform(0, 3), z.uniform(4, 9), c(MOOS[z.randrange(4)]), 4)
    lege(e.fertig(), "unterstand")
    bl = Blatt(64, 9)
    for _ in range(150):
        x = z.uniform(0, 62)
        bl.linie([(x, 8 - z.uniform(0, 5)), (x + z.uniform(5, 14), 8 - z.uniform(0, 6))], c(z.choice(("#a9a56c", "#8f915d", "#bdb67c")), z.uniform(.9, 1.08)))
    lege(bl, "schilfbett")
    bl = Blatt(34, 30)                                               # geflochtene Matte als Tür
    for y in range(30):
        for x in range(34):
            bl.kasten(x, y, 1, 1, c("#8f8a5e", 1.12 if (x // 3 + y // 2) % 2 else .84))
    bl.kasten(0, 0, 34, 2, c(HOLZ_D))
    lege(bl, "matte")


def huette():
    """Die Pfahlhütte. Innen und die Wand davor, dieselbe Größe. Der Boden der Hütte liegt an der Unterkante."""
    z = random.Random(44)
    b, h = 176, 104
    innen = Blatt(b, h)
    innen.kasten(14, 34, b - 28, h - 34, c("#4a5244"))
    for x in range(14, b - 14, 9):
        innen.kasten(x, 34, 1, h - 34, c("#3b4238"))
        innen.kasten(x + 1, 34, 7, h - 34, c("#4d5647", z.uniform(.92, 1.08)))
    innen.kasten(14, 58, b - 28, 2, c("#363c33"))                    # Brett an der Wand mit Gläsern
    innen.kasten(96, 56, 46, 2, c(HOLZ))
    for x, f in ((99, "#7fa3a0"), (108, "#8fa765"), (116, "#b7a866"), (128, "#7fa3a0"), (134, "#93a9ae")):
        innen.kasten(x, 48, 6, 8, c(f))
        innen.kasten(x + 1, 47, 4, 1, c(HOLZ_D))
        innen.kasten(x + 1, 49, 1, 5, c(f, 1.25))
    for x in (30, 38, 47):                                           # Reusen hängen von der Decke
        innen.linie([(x, 34), (x, 44)], c("#2f352d"))
        for k in range(8):
            innen.linie([(x - 4 + k, 44), (x - 1 + k * .3, 58)], c("#9a9562", z.uniform(.8, 1.1)))
        innen.linie([(x - 4, 47), (x + 4, 47)], c("#6d6a48"))
    innen.kasten(62, 40, 22, 18, c("#a9c9c0"))                       # Fenster
    innen.kasten(72, 40, 2, 18, c(HOLZ_D))
    innen.kasten(62, 48, 22, 2, c(HOLZ_D))
    for r in ((60, 38, 26, 2), (60, 58, 26, 2), (60, 38, 2, 22), (84, 38, 2, 22)):
        innen.kasten(*r, c(HOLZ))
    innen.kasten(8, h - 3, b - 16, 3, c(HOLZ_D))
    lege(schattieren(innen.im, 1.02, .9, 1), "huette_innen")

    dach = Blatt(b, 46)
    dach.flaeche([(0, 40), (30, 6), (b - 34, 2), (b - 1, 38), (b - 4, 44), (4, 45)], c("#8d8a5b"))
    for _ in range(900):
        x = z.uniform(2, b - 4)
        y = z.uniform(4, 44)
        dach.linie([(x, y), (x + (x - b / 2) * .05, y + z.uniform(4, 9))], c("#8d8a5b", z.choice((.72, .84, 1.0, 1.14, 1.22))))
    a = np.asarray(dach.im).copy()
    maske = Image.new("L", (b, 46), 0)
    from PIL import ImageDraw
    ImageDraw.Draw(maske).polygon([(0, 41), (30, 6), (b - 34, 2), (b - 1, 39), (b - 4, 45), (4, 45)], fill=255)
    m = np.asarray(maske) > 0
    fransen = np.array([z.randint(0, 5) for _ in range(b)])
    for x in range(b):
        m[45 - fransen[x]:, x] = False
        if z.random() < .3:
            a[3:9, x][m[3:9, x]] = c(z.choice(MOOS))
    a[~m] = 0
    lege(Image.fromarray(a, "RGBA"), "huette_dach")

    for i, (bb, hh) in enumerate(((8, 66), (8, 66))):
        pass
    bl = Blatt(60, 30)                                               # Netze und ein Ruder an der Wand draußen
    bl.linie([(4, 28), (48, 3)], c(HOLZ), 2)
    bl.flaeche([(44, 1), (56, 0), (58, 6), (48, 8)], c(HOLZ, 1.1))
    for k in range(9):
        bl.linie([(8 + k * 4, 14), (4 + k * 4.6, 29)], c("#8fa39a", .9))
        bl.linie([(6, 14 + k * 1.8), (42, 14 + k * 1.8)], c("#8fa39a", .75))
    lege(bl, "netze")


def rohre():
    """Hohle Schilfrohre am Geländer. Pustet man hinein, klingt jedes anders."""
    laenge = (30, 26, 22, 19, 16)

    def eins(i):
        def malen(bl):
            l = laenge[i]
            bl.kasten(1, 1, 5, l, c("#a7a663"))
            bl.kasten(2, 1, 1, l, c("#c9c582"))
            bl.kasten(5, 1, 1, l, c("#7c7e4c"))
            bl.kasten(1, 0, 5, 1, c("#5d5f3d"))
            bl.kasten(1, 1 + l // 2, 5, 1, c("#7c7e4c"))
            bl.kasten(0, 15, 7, 2, c("#6d6a48"))
        return malen
    streifen("rohr", 7, 34, [eins(i) for i in range(5)])
    bl = Blatt(5, 5)
    bl.kasten(1, 0, 3, 1, (226, 243, 244, 235))
    bl.kasten(0, 1, 1, 3, (226, 243, 244, 235))
    bl.kasten(4, 1, 1, 3, (226, 243, 244, 150))
    bl.kasten(1, 4, 3, 1, (226, 243, 244, 150))
    bl.kasten(1, 1, 1, 1, (255, 255, 255, 255))
    lege(bl, "blase")
    bl = Blatt(26, 5)                                                # Blatt einer Seerose
    bl.oval(13, 2.5, 13, 2.4, c("#5c9468"))
    bl.kasten(3, 1, 18, 1, c("#77b07c"))
    bl.kasten(12, 0, 3, 3, (0, 0, 0, 0))
    lege(bl, "seerose")
    bl = Blatt(84, 40)
    bl.kasten(0, 22, 84, 3, c(HOLZ))
    bl.kasten(0, 25, 84, 1, c(HOLZ_D))
    for x in (2, 79):
        bl.kasten(x, 14, 4, 26, c(HOLZ_D))
    lege(bl, "gestell")


def laterne():
    """Eine Straßenlaterne, wie sie in der Stadt steht. Nur steht sie hier bis zum Bauch im Wasser."""
    bl = Blatt(26, 96)
    f = "#4c6663"
    bl.kasten(12, 22, 3, 74, c(f))
    bl.kasten(12, 22, 1, 74, c(f, 1.3))
    bl.kasten(10, 60, 7, 3, c(f))
    bl.kasten(6, 18, 15, 3, c(f))
    bl.flaeche([(7, 18), (5, 6), (21, 6), (19, 18)], c("#9fb8ae"))
    bl.linie([(13, 6), (13, 18)], c(f))
    bl.linie([(5, 6), (7, 18)], c(f))
    bl.linie([(21, 6), (19, 18)], c(f))
    bl.flaeche([(3, 6), (13, 0), (23, 6)], c(f))
    z = random.Random(3)
    for y in range(40, 96):
        if z.random() < .4 + .5 * (y > 72):
            bl.kasten(z.randint(11, 14), y, z.randint(1, 3), 1, c(z.choice(MOOS), .85))
    lege(bl, "laterne")
    bl = Blatt(150, 34)                                              # ein Dachfirst, der aus dem Wasser schaut
    bl.flaeche([(0, 34), (24, 3), (126, 3), (150, 34)], c("#54807f"))
    for y in range(4, 34, 5):
        for x in range(-4, 150, 7):
            if 0 < x < 146 and x > 24 - (y - 3) * .8 and x + 6 < 126 + (y - 3) * .8:
                bl.kasten(x + (y % 2) * 3, y, 6, 4, c("#54807f", z.uniform(.85, 1.15)))
    bl.kasten(22, 1, 106, 3, c("#41605f"))
    bl.kasten(98, 0, 0, 0, c(f))
    for x in range(20, 130):
        if z.random() < .4:
            bl.kasten(x, z.randint(0, 5), 1, 2, c(z.choice(MOOS)))
    lege(schattieren(bl.im, 1.05, .8, 1), "dachfirst")


# ------------------------------------------------------------------ Kleines

def kleines():
    M = {"g": "#7fa35a", "d": "#55793f", "h": "#b5c97a", "k": "#20241d", "w": "#dbe6d8", "b": "#7c7358", "r": "#b9a46b"}

    def schnecke(i):
        def malen(bl):
            x = 1 + i // 2
            if i in (0, 9):
                punkte(bl, ["......", ".rbb..", "rbrbb.", "rbbrb."], M, 3 if i == 0 else 7, 3)
            else:
                punkte(bl, ["......h", ".rbb.h.", "rbrbbh.", "rbbrbhh", "hhhhhh."], M, x, 2)
        return malen
    streifen("schnecke", 16, 8, [schnecke(i) for i in range(10)])

    def rose(i):
        def malen(bl):
            bl.kasten(1, 12, 20, 2, c("#5c9468"))
            bl.kasten(3, 14, 16, 1, c("#3f6e4d"))
            a = min(i, 6)
            for k in range(-a, a + 1):
                l = 4 + a * .4 - abs(k) * .3
                w = k * .24
                bl.linie([(11, 12), (11 + math.sin(w) * l * 1.3, 12 - math.cos(w) * l)], c("#eee9d8" if k % 2 else "#d8e0d0"))
            if a > 3:
                bl.kasten(10, 9, 3, 2, c("#e0c75c"))
        return malen
    streifen("rose", 22, 16, [rose(i) for i in range(8)])

    def pilz(i):
        def malen(bl):
            for x, h, r in ((5, 7, 4), (13, 10, 5), (20, 5, 3)):
                bl.kasten(x, 24 - h, 2, h, c("#cfd0b4"))
                bl.oval(x + .5, 24 - h, r, 2.4, c("#86a89a"))
                bl.kasten(int(x - r + 2), 22 - h, 2, 1, c("#cfe0d2"))
            z = random.Random(5)
            for _ in range(26):
                t0 = z.randint(0, 3)
                if t0 < i < t0 + 6:
                    q = i - t0
                    bl.kasten(int(12 + z.uniform(-6, 6) + q * z.uniform(-1.2, 1.4)), int(13 - q * z.uniform(1, 2.4)), 1, 1, c("#dbe6c8"))
        return malen
    streifen("pilze", 26, 26, [pilz(i) for i in range(10)])

    def laeufer(i):
        def malen(bl):
            x = [2, 2, 8, 14, 14, 14, 22, 30, 30, 38][i]
            for dx in (0, 3, 6):
                bl.kasten(x + dx, 4, 1, 1, c("#cfe0d8"))
            bl.kasten(x + 1, 2, 5, 1, c("#2c352f"))
            bl.linie([(x, 4), (x + 2, 2)], c("#2c352f"))
            bl.linie([(x + 6, 4), (x + 4, 2)], c("#2c352f"))
        return malen
    streifen("laeufer", 46, 6, [laeufer(i) for i in range(10)])

    def molch(i):
        def malen(bl):
            if i < 8:
                x = i * 3
                y = 5 + (i % 2)
                punkte(bl, ["d...........", ".ddddddddgg.", "..dhhhhhggkg", "..d....d...."], M, x, y)
        return malen
    streifen("molch", 38, 11, [molch(i) for i in range(9)])

    def netz(i):
        """Ein Spinnennetz mit Tau. Geht er durch, wackeln die Tropfen und fallen."""
        def malen(bl):
            sw = (0, 1, -1, 1, 0, 0, 0)[i]
            for k in range(8):
                w = k * math.pi / 4
                bl.linie([(15, 15), (15 + math.cos(w) * 14, 15 + math.sin(w) * 14)], c("#b9cbc4"))
            for r in (4, 8, 12):
                p = [(15 + sw * r * .1 + math.cos(k * math.pi / 4) * r, 15 + math.sin(k * math.pi / 4) * r) for k in range(9)]
                bl.linie(p, c("#a7bcb4"))
                for k, (x, y) in enumerate(p[:8]):
                    if i < 3 or (k + r) % 3 == 0:
                        bl.kasten(int(x), int(y), 1, 1, c("#eef4ea"))
        return malen
    streifen("netz", 30, 30, [netz(i) for i in range(7)])

    def quak(i):
        def malen(bl):
            G = {"g": "#7f9c46", "d": "#5c7638", "h": "#a9bd68", "k": "#23261f", "w": "#dfe7c4"}
            punkte(bl, ["...gk..", "..ggggg", ".ggghhh", "dggdhh.", "dd..dd."], G, 4, 7)
            if i:
                bl.oval(12, 11, 1 + i, 1 + i * .8, c(G["w"]))
        return malen
    streifen("quaker", 20, 14, [quak(i) for i in range(4)])

    bl = Blatt(7, 5)
    bl.oval(3, 2.6, 3.2, 2.2, c("#5d6a63"))
    bl.oval(2.6, 1.9, 1.8, 1, c("#8b988c"))
    lege(bl, "wurfstein")

    z = random.Random(8)                                             # eine lange Planke, von der Seite
    bl = Blatt(126, 6)
    for x in range(126):
        w = 1.0 + .06 * math.sin(x * .5) + .05 * math.sin(x * 1.7)
        bl.kasten(x, 0, 1, 1, c("#b3a37c", w))
        bl.kasten(x, 1, 1, 3, c("#8d7f5e", w))
        bl.kasten(x, 4, 1, 1, c("#5e553f", w))
    for x in (4, 5, 62, 120, 121):
        bl.kasten(x, 1, 1, 2, c("#4b4636"))
    for _ in range(16):
        bl.kasten(z.randint(2, 116), z.randint(1, 3), z.randint(3, 9), 1, c("#746849"))
    lege(bl, "planke")

    bl = Blatt(92, 13)                                               # das Floß: Stämme, von vorn sieht man die runden Enden
    bl.kasten(0, 1, 92, 3, c("#8c8060"))
    bl.kasten(0, 1, 92, 1, c("#b0a27a"))
    for i in range(11):
        x = 1 + i * 8.2
        bl.oval(x + 4, 7.5, 4.2, 4.2, c("#5f553d"))
        bl.oval(x + 3.7, 7, 3, 3, c("#a3946c", .92 + .06 * (i % 3)))
        bl.oval(x + 3.7, 7, 1.4, 1.4, c("#7d7050"))
    for x in (12, 13, 46, 47, 78, 79):                               # Seil
        bl.kasten(x, 0, 1, 5, c("#c9bb8c" if x % 2 else "#93875f"))
    lege(bl, "floss")

    for n in (1, 2):                                                 # ein umgestürzter Baum, der quer über dem Wasser hängt
        z = random.Random(40 + n)
        b, h = 150, 96
        e = Ebene(b, h)
        for i in range(4):
            y = 16 + i * 3.4
            e.linie([(-6, y + 6), (48, y + 1), (104, y - 2), (b + 6, y - 7)], [c("#5f6a4e"), c("#50583f"), c("#434a36"), c("#363d2e")][i], 5)
        for _ in range(26):
            x = z.uniform(4, b - 4)
            moosbart(e, z, x, 26 - x * .06, z.uniform(5, 15), c(MOOS[z.randrange(4)]), z.randint(3, 6))
        for _ in range(44):
            x = z.uniform(2, b - 2)
            e.oval(x, 15 - x * .07 + z.uniform(-2, 1), z.uniform(2, 5), z.uniform(1, 2.6), c(MOOS[z.randrange(4)], 1.1))
        lege(e.fertig(), f"querstamm{n}")
    bl = Blatt(16, 12)                                               # ein Stiefel, der im Schlamm steckt
    bl.flaeche([(3, 0), (9, 0), (9, 7), (15, 9), (15, 12), (3, 12)], c("#6c6a55"))
    bl.kasten(3, 0, 6, 1, c("#8d8a70"))
    lege(bl, "stiefel")


if __name__ == "__main__":
    ebenen()
    baeume()
    steine()
    tiere()
    riese("riese1", 1.0, 77, ("#4a786c", "#6e9c88", "#3b655c", "#5d8d6a"))
    riese("riese2", .62, 31, ("#6d9c8c", "#86b09c", "#608e80", "#7aa886"))
    riese("riese3", .36, 12, ("#8ab5a3", "#99c1ad", "#80ab9a", "#90bb9f"))
    reiher()
    ente()
    bretter("steg1", 64, 12, 1)
    bretter("steg2", 64, 12, 2)
    bretter("morsch1", 52, 11, 3, True)
    bretter("morsch2", 52, 11, 4, True)
    pfaehle()
    boot()
    huette()
    rohre()
    laterne()
    kleines()
