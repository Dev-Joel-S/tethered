"""Zeichnet Hintergrundebenen und Gegenstände.

Silhouetten sind grau und werden im Spiel mit der Palette des Gebiets eingefärbt.
Ebenen sind 400 hoch und waagerecht nahtlos; Zeile 300 liegt auf Bodenhöhe.
"""
import math
import random

import numpy as np
from PIL import Image, ImageDraw

from gemeinsam import GRAFIK, hexfarbe, speichern

H, BODEN = 400, 300


def g(w, a=255):
    v = int(max(0, min(1, w)) * 255)
    return (v, v, v, a)


class Ebene:
    """Leinwand, die am Rand umläuft."""

    def __init__(self, b, h=H):
        self.b, self.h = b, h
        self.im = Image.new("RGBA", (b * 3, h), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def flaeche(self, pts, f):
        self.d.polygon([(x + self.b, y) for x, y in pts], fill=f)

    def linie(self, pts, f, w=1):
        self.d.line([(x + self.b, y) for x, y in pts], fill=f, width=w)

    def kasten(self, x, y, b, h, f):
        self.d.rectangle([x + self.b, y, x + self.b + b - 1, y + h - 1], fill=f)

    def oval(self, x, y, rx, ry, f):
        self.d.ellipse([x + self.b - rx, y - ry, x + self.b + rx, y + ry], fill=f)

    def loesche(self, x, y, b, h):
        self.d.rectangle([x + self.b, y, x + self.b + b - 1, y + h - 1], fill=(0, 0, 0, 0))

    def fertig(self):
        a = np.asarray(self.im).reshape(self.h, 3, self.b, 4)
        aus = a[:, 1].copy()
        for t in (0, 2):
            leer = aus[..., 3] == 0
            aus[leer] = a[:, t][leer]
        return Image.fromarray(aus, "RGBA")


# ------------------------------------------------------------------ Wald

# Solange hier eine Liste steht, merkt sich ast() seine Enden. Daran hängt später das Laub.
SPITZEN = None


def ast(e, z, x, y, winkel, laenge, dicke, f, tiefe=0):
    """Verzweigter kahler Ast."""
    pts = [(x, y)]
    w = winkel
    n = max(2, int(laenge / 7))
    for _ in range(n):
        w += z.uniform(-.22, .22)
        x += math.cos(w) * laenge / n
        y += math.sin(w) * laenge / n
        pts.append((x, y))
    for i in range(n):
        e.linie(pts[i:i + 2], f, max(1, round(dicke * (1 - i / n * .75))))
    if SPITZEN is not None:
        SPITZEN.append((x, y))
        SPITZEN.append(pts[n // 2])
    if tiefe < 3 and laenge > 12:
        for _ in range(2 + (tiefe == 0)):
            i = z.randint(1, n)
            ast(e, z, *pts[i], w + z.choice((-1, 1)) * z.uniform(.35, .95), laenge * z.uniform(.4, .65), dicke * .55, f, tiefe + 1)


def baum(e, z, x, dicke, f, aeste=5, fuss=BODEN, kante=None, hoch=(-10, 190)):
    lehn = z.uniform(-.05, .05)
    ph = z.uniform(0, 6)
    links, rechts = [], []
    for y in range(-6, fuss + 12, 6):
        u = (fuss - y) / fuss
        d = dicke * (.62 + .38 * (1 - u)) / 2
        d += dicke * .9 * max(0, 1 - (fuss - y) / (dicke * 1.5 + 6)) ** 2.2
        m = x + lehn * (fuss - y) + math.sin(y * .021 + ph) * dicke * .22
        links.append((m - d + z.uniform(-.6, .6), y))
        rechts.append((m + d + z.uniform(-.6, .6), y))
    for _ in range(aeste):
        y = z.uniform(*hoch)
        i = int((y + 6) / 6)
        m = (links[i][0] + rechts[i][0]) / 2
        s = z.choice((-1, 1))
        ast(e, z, m, y, -math.pi / 2 + s * z.uniform(.75, 1.5), z.uniform(24, 46) * (1 + dicke / 22), max(1, dicke * .28), f)
    e.flaeche(links + rechts[::-1], f)
    if kante is not None:
        for i in range(len(rechts) - 1):
            e.linie([rechts[i], rechts[i + 1]], kante, 1)
        for _ in range(int(dicke * 1.6)):
            i = z.randint(1, len(links) - 3)
            t = z.uniform(.2, .9)
            px = links[i][0] + (rechts[i][0] - links[i][0]) * t
            e.linie([(px, links[i][1]), (px + z.uniform(-1, 1), links[i][1] + z.uniform(4, 13))], kante, 1)


def busch(e, z, x, b, h, f, y=BODEN):
    for _ in range(int(b * .9)):
        t = z.uniform(-1, 1)
        w = -math.pi / 2 + t * .9
        l = h * (1 - t * t * .5) * z.uniform(.5, 1)
        e.linie([(x + t * b * .4, y + 4), (x + t * b * .5 + math.cos(w) * l * .5, y - l * .6),
                 (x + t * b * .6 + math.cos(w) * l, y - l)], f, 1)
    e.oval(x, y + 4, b * .45, h * .35, f)


def farn(e, z, x, y, gr, f):
    for k in range(7):
        w = -math.pi / 2 + (k - 3) * .38 + z.uniform(-.1, .1)
        px, py = x, y
        for i in range(8):
            t = i / 8
            nx, ny = px + math.cos(w) * gr / 8, py + math.sin(w) * gr / 8
            e.linie([(px, py), (nx, ny)], f, 1)
            b = gr * .16 * (1 - t)
            for s in (-1, 1):
                e.linie([(nx, ny), (nx + math.cos(w + s * 1.1) * b, ny + math.sin(w + s * 1.1) * b)], f, 1)
            w += .16 * (1 if w > -math.pi / 2 else -1)
            px, py = nx, ny


def huegel(e, z, hoehe, amp, f, wellen=(2, 3, 5)):
    ph = [z.uniform(0, 6.28) for _ in wellen]
    pts = []
    for x in range(0, e.b + 1, 4):
        y = BODEN - hoehe + sum(amp / (i + 1) * math.sin(2 * math.pi * w * x / e.b + p) for i, (w, p) in enumerate(zip(wellen, ph)))
        pts.append((x, y))
    for s in (-e.b, 0, e.b):
        e.flaeche([(x + s, y) for x, y in pts] + [(e.b + s, e.h), (s, e.h)], f)
    return pts


def laub(name, b, r, hoch, dach, saat):
    """Blätter zu einer Baumebene, an denselben Ästen und oben als Dach. Im Spiel werden sie zur Klippe hin lichter."""
    z = random.Random(saat)
    e = Ebene(b)
    ballen = [(x, y, r * z.uniform(.7, 1.3)) for x, y in SPITZEN if y < hoch]
    for i in range(dach):
        x = b * i / dach + z.uniform(-r, r)
        ballen.append((x, 78 + 13 * math.sin(2 * math.pi * x / b * 3) + 9 * math.sin(2 * math.pi * x / b * 7 + 2) + z.uniform(-34, 8), r * z.uniform(1.1, 1.9)))
        ballen.append((x + z.uniform(-r, r), z.uniform(-6, 66), r * 2))
    for ton, dx, dy, k in ((.72, 1, 3, 1.05), (.86, 0, 0, .95), (1, -2, -3, .62)):
        for x, y, q in ballen:
            for _ in range(int(q * 2.6)):
                w, l = z.uniform(0, 6.28), math.sqrt(z.random()) * q * k
                s = z.uniform(1.1, 1.1 + r * .22)
                e.oval((x + dx + math.cos(w) * l * 1.25) % b, y + dy + math.sin(w) * l * .8, s * 1.3, s, g(ton * z.uniform(.94, 1.04)))
    speichern(e.fertig(), GRAFIK / f"wald/{name}.png")


def wald():
    global SPITZEN
    SPITZEN = []
    z = random.Random(11)
    e = Ebene(720)
    huegel(e, z, 14, 7, g(.92))
    for i in range(30):
        baum(e, z, i * 24 + z.uniform(-9, 9), z.uniform(2, 5), g(z.uniform(.88, 1)), 3, BODEN - z.randint(2, 14))
    speichern(e.fertig(), GRAFIK / "wald/fern.png")
    laub("laub_fern", 720, 6, 215, 46, 21)

    SPITZEN = []
    e = Ebene(960)
    huegel(e, z, 6, 5, g(.95))
    for i in range(13):
        baum(e, z, i * 74 + z.uniform(-24, 24), z.uniform(7, 13), g(z.uniform(.93, 1)), 5, BODEN - 2)
    for i in range(9):
        busch(e, z, z.uniform(0, 960), z.uniform(24, 60), z.uniform(10, 22), g(.95), BODEN - 3)
    speichern(e.fertig(), GRAFIK / "wald/mitte.png")
    laub("laub_mitte", 960, 8, 190, 40, 22)

    SPITZEN = []
    e = Ebene(1280)
    huegel(e, z, -2, 3, g(1))
    for i in range(7):
        baum(e, z, i * 183 + z.uniform(-50, 50), z.uniform(17, 30), g(.96), 5, BODEN + 2, g(1), (10, 170))
    for i in range(16):
        x = z.uniform(0, 1280)
        if z.random() < .5:
            busch(e, z, x, z.uniform(20, 50), z.uniform(9, 18), g(.98))
        else:
            farn(e, z, x, BODEN, z.uniform(14, 24), g(1))
    speichern(e.fertig(), GRAFIK / "wald/nah.png")
    laub("laub_nah", 1280, 11, 150, 26, 23)
    SPITZEN = None

    e = Ebene(1900)
    for x, d in ((310, 58), (1290, 74)):
        baum(e, z, x, d, g(1), 4, BODEN + 60, None, (-6, 60))
    for i in range(26):
        x = z.uniform(0, 1900)
        farn(e, z, x, BODEN + 62, z.uniform(26, 52), g(1))
    for i in range(14):
        busch(e, z, z.uniform(0, 1900), z.uniform(40, 90), z.uniform(16, 34), g(1), BODEN + 62)
    speichern(e.fertig(), GRAFIK / "wald/vorn.png")


def gegenstand(name, b, h, zeichner, boden=None):
    """Einzelbild mit Ursprung unten in der Mitte."""
    e = Ebene(b, h)
    zeichner(e)
    speichern(e.im.crop((b, 0, 2 * b, h)), GRAFIK / f"{name}.png")


def noppen(e, z, x0, x1, y, f, h=2.5):
    for x in range(int(x0), int(x1)):
        e.linie([(x, y), (x, y - z.uniform(0, h))], f)


def walddinge():
    z = random.Random(5)
    D, M, L = (17, 22, 28, 255), (27, 34, 42, 255), (52, 62, 72, 255)

    def wurzel(e):
        for x0, x1, h, w in ((2, 54, 15, 6), (14, 47, 10, 5), (0, 30, 8, 4)):
            pts = [(x0 + (x1 - x0) * t / 12, 22 - math.sin(math.pi * t / 12) ** .7 * h + z.uniform(-.5, .5)) for t in range(13)]
            e.linie(pts, D, w)
        pts = [(2 + 52 * t / 12, 19 - math.sin(math.pi * t / 12) ** .7 * 15) for t in range(13)]
        e.linie(pts, L, 1)
        noppen(e, z, 10, 44, 7, M, 2)
        e.flaeche([(4, 22), (10, 12), (46, 11), (52, 22)], D)
    gegenstand("wald/wurzel", 56, 22, wurzel)

    def stapel(e):
        for x, y, r in ((13, 15, 8), (31, 15, 8), (22, 4, 0)):
            if r:
                e.oval(x, y - 1, r, 7, D)
                e.oval(x, y - 1, r - 2, 5, M)
                e.oval(x, y - 1, r - 5, 2, L)
        e.linie([(5, 8), (39, 8)], L)
    gegenstand("wald/stapel", 44, 22, stapel)

    def stamm(e):        # umgestürzter Baum, unter dem man durchschlüpft
        # Findlinge, auf denen er ruht
        for x, r in ((44, 16), (138, 18)):
            pts = [(x + math.cos(w * .5) * r * z.uniform(.85, 1.1), 116 - max(0, math.sin(w * .5)) * 29 * z.uniform(.9, 1.05)) for w in range(0, 13)]
            e.flaeche(pts, M)
            e.linie(pts[2:6], L)
        for i in range(26):
            x = z.uniform(34, 128)
            ast(e, z, x, 66 + x * .05, -math.pi / 2 + z.uniform(-.9, .9), z.uniform(16, 44), 2.4, D if i % 3 else M)
        oben, unten = [], []
        for i in range(25):
            x = 18 + i * 6
            oben.append((x, 60 + i * .32 + z.uniform(-1, 1) - 3 * (i / 24) ** 2))
            unten.append((x, 88 + i * .34 + z.uniform(-1, .6)))
        bruch = [(18 + z.uniform(-13, 1), 62 + k * 3.2) for k in range(9)]
        e.flaeche(oben + unten[::-1] + bruch[::-1], D)
        e.linie(oben, L, 1)
        for _ in range(20):
            x, y = z.uniform(16, 146), z.uniform(68, 84)
            e.linie([(x, y), (x + z.uniform(5, 16), y + 1)], M)
        for _ in range(12):
            x = z.uniform(20, 150)
            e.linie([(x, 92), (x + z.uniform(-1, 1), 92 + z.uniform(0, 4))], D)
        noppen(e, z, 22, 90, 62, M, 3)
        for k in range(11):  # Wurzelteller
            w = -math.pi / 2 + (k - 4.5) * .27
            ast(e, z, 160, 78, w, z.uniform(16, 34), 5, D, 2)
        e.oval(160, 77, 9, 15, D)
        e.linie([(154, 66), (163, 63), (168, 72)], L, 1)
    gegenstand("wald/stamm", 200, 116, stamm)

    def klippenbaum(e):  # toter Baum an der Kante, sein Ast kommt extra
        baum(e, z, 86, 16, D, 6, 230, L, (12, 150))
        e.linie([(87, 218), (106, 212), (124, 213)], D, 7)
        e.linie([(90, 214), (106, 209), (124, 210)], L, 1)
        for x in (68, 78, 96, 106):
            e.linie([(86, 220), (x, 232), (x + (x - 86) * .4, 240)], D, 4)
    gegenstand("wald/klippenbaum", 190, 240, klippenbaum)

    def kliff_ast(e):    # Ursprung im Spiel links, am Baum
        e.linie([(0, 13), (24, 11), (46, 14), (72, 10)], D, 5)
        e.linie([(46, 14), (72, 10), (88, 13)], D, 3)
        e.linie([(0, 10), (24, 8), (46, 11), (70, 8)], L, 1)
        for x, y, w, l in ((30, 11, -1.1, 14), (52, 12, -.8, 15), (66, 11, .7, 11), (76, 11, -.7, 11), (40, 13, 1.1, 8)):
            ast(e, z, x, y, w, l, 1.6, D, 2)
    gegenstand("wald/ast", 92, 28, kliff_ast)

    def ast_bruch(e):
        e.linie([(0, 13), (14, 12)], D, 5)
        for y in range(8, 17, 2):
            e.linie([(12, y), (17 + z.uniform(0, 6), y + z.uniform(-1, 1))], (120, 126, 128, 255), 1)
        e.linie([(0, 10), (12, 9)], L, 1)
    gegenstand("wald/ast_bruch", 92, 28, ast_bruch)

    def fels(e):
        e.flaeche([(2, 40), (6, 18), (20, 5), (44, 2), (62, 14), (70, 40)], D)
        e.flaeche([(6, 18), (20, 5), (44, 2), (38, 8), (20, 14)], M)
        e.linie([(20, 5), (44, 2), (62, 14)], L)
        e.linie([(30, 14), (34, 26), (28, 38)], M)
    gegenstand("wald/fels", 72, 40, fels)
    gegenstand("wald/farn", 46, 30, lambda e: farn(e, z, 23, 30, 27, M))
    gegenstand("wald/busch", 60, 26, lambda e: busch(e, z, 30, 44, 20, M, 24))

    def pilze(e):
        for x, h, r in ((6, 6, 3), (12, 9, 4), (19, 5, 3)):
            e.linie([(x, 14), (x, 14 - h)], (150, 156, 158, 255), 1)
            e.d.pieslice([x + e.b - r, 14 - h - r, x + e.b + r, 14 - h + r], 180, 360, fill=(158, 150, 112, 255))
    gegenstand("wald/pilze", 26, 14, pilze)

    # Felswand der Klippe: schräge Brocken, oben heller, in den Fugen dunkel
    e = Ebene(240, 420)
    kerne = [(x * 30 + (y % 2) * 15 + z.uniform(-9, 9), y * 19 + z.uniform(-6, 6), z.random()) for y in range(-1, 24) for x in range(-1, 10)]
    nah = []
    for y in range(420):
        zeile = []
        for x in range(240):
            u, v = x + math.sin(y * .05) * 5, y + x * .16        # leicht geneigte Schichten
            abst = sorted((((u - kx) * .62) ** 2 + (v - 19 - ky) ** 2, i) for i, (kx, ky, _) in enumerate(kerne)
                          if abs(v - 19 - ky) < 40 and abs(u - kx) < 60)[:2]
            zeile.append((abst[0][1], math.sqrt(abst[1][0]) - math.sqrt(abst[0][0])))
        nah.append(zeile)
    for y in range(420):
        for x in range(240):
            kern, fuge = nah[y][x]
            drueber = nah[y - 2][x][0] if y > 1 else kern
            if fuge < 1.3:
                continue                                          # Fuge: der dunkle Boden scheint durch
            if drueber != kern:
                e.d.point((x + 240, y), fill=L)                   # Oberkante im Licht
            elif kerne[kern][2] > .45 or (kerne[kern][2] > .2 and (x + y) % 2):
                e.d.point((x + 240, y), fill=M)
    speichern(e.im.crop((240, 0, 480, 420)), GRAFIK / "wald/felswand.png")

    # Tiefe hinter der Klippe: ferne Felsnadeln
    e = Ebene(640, 520)
    for i in range(9):
        x, w, top = i * 71 + z.uniform(-20, 20), z.uniform(16, 40), z.uniform(120, 330)
        pts = [(x - w, 520)]
        for k in range(9):
            t = k / 8
            pts.append((x - w * (1 - t * .75) + z.uniform(-3, 3), 520 - (520 - top) * t))
        for k in range(9):
            t = 1 - k / 8
            pts.append((x + w * (1 - t * .75) + z.uniform(-3, 3), 520 - (520 - top) * t))
        pts.append((x + w, 520))
        e.flaeche(pts, g(z.uniform(.9, 1)))
    speichern(e.fertig(), GRAFIK / "wald/tiefe.png")


# ------------------------------------------------------------------ Leere

def leere():
    z = random.Random(2)
    e = Ebene(1200)
    huegel(e, z, 9, 4, g(1), (1, 2))
    speichern(e.fertig(), GRAFIK / "leere/fern.png")
    e = Ebene(1500)
    huegel(e, z, 2, 2, g(1), (1, 3))
    speichern(e.fertig(), GRAFIK / "leere/mitte.png")


# ------------------------------------------------------------------ Allgemeines

def rauschen():
    """Nahtloses weiches Rauschen für den Nebel."""
    r = np.random.default_rng(3)
    b, h = 256, 128
    fx = np.fft.fftfreq(b) * b
    fy = np.fft.fftfreq(h) * h
    k = np.sqrt((fx[None, :] * .55) ** 2 + (fy[:, None] * 1.1) ** 2)
    a = 1 / np.maximum(k, 1) ** 1.9
    a[k < .5] = 0
    a[k > 26] = 0
    x = np.real(np.fft.ifft2(np.fft.fft2(r.standard_normal((h, b))) * a))
    x = np.argsort(np.argsort(x, axis=None)).reshape(h, b) / (b * h)   # gleichmäßig verteilt
    speichern(Image.fromarray((x * 255).astype(np.uint8), "L"), GRAFIK / "rauschen.png")

    n = 96
    y, x = np.mgrid[0:n, 0:n]
    d = np.hypot(x - n / 2 + .5, y - n / 2 + .5) / (n / 2)
    a = np.clip(1 - d, 0, 1) ** 1.8
    a = np.floor(a * 9 + (((x * 3 + y * 5) % 8) / 8)) / 9
    im = np.zeros((n, n, 4), np.uint8)
    im[..., :3] = 255
    im[..., 3] = np.clip(a * 255, 0, 255)
    speichern(Image.fromarray(im, "RGBA"), GRAFIK / "schein.png")

    b, h = 80, 120                # Lichtkegel nach unten
    im = np.zeros((h, b, 4), np.uint8)
    y, x = np.mgrid[0:h, 0:b]
    halb = 4 + (b / 2 - 4) * y / h
    q = np.clip(1 - np.abs(x - b / 2 + .5) / halb, 0, 1) ** .8 * (1 - y / h) ** .8
    q = np.floor(q * 7 + (((x * 3 + y * 5) % 8) / 8)) / 7
    im[..., :3] = 255
    im[..., 3] = np.clip(q * 200, 0, 255)
    speichern(Image.fromarray(im, "RGBA"), GRAFIK / "lichtkegel.png")


if __name__ == "__main__":
    rauschen()
    wald()
    walddinge()
    leere()
