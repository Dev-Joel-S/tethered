"""Zeichnet das grüne Tal zwischen den Bergen: Hänge mit Wald und Wasserfall, Obstbäume, den großen Baum, Blumen, was am
Weg nach oben wächst. Hier gibt es alle Farben, die es vorher gab. Kein Rot, das gehört dem Faden.
"""
import math
import random

from PIL import Image

import land
from gebaeude import Blatt, c
from gemeinsam import GRAFIK, entroeten, speichern
from land import baum, baumchen, fels, linie_von, verlauf
from landschaft import BODEN, Ebene

ZIEL = GRAFIK / "tal"
land.ZIEL = ZIEL
FARBEN = ("#f0d24a", "#f4f1e2", "#7f8fe0", "#c79ae0", "#f2a63c", "#7fd0d8", "#e8b6d8")


def ab(im, name):
    speichern(entroeten(im), ZIEL / f"{name}.png")


def streifen(name, b, h, bilder):
    aus = Image.new("RGBA", (b * len(bilder), h), (0, 0, 0, 0))
    for i, malen in enumerate(bilder):
        bl = Blatt(b, h)
        malen(bl)
        aus.paste(bl.im, (i * b, 0))
    ab(aus, name)


def ebenen():
    z = random.Random(51)
    e = Ebene(1300)                                                 # Hänge ringsum, weit unten schon grün
    for hoehe, amp, oben, unten, wald in ((74, 26, "#86b5a8", "#a5cdb0", .5), (44, 17, "#69a884", "#93c795", .66)):
        pts = linie_von(z, 1300, hoehe, amp, (2, 3, 5, 9))
        verlauf(e, pts, oben, unten, 52)
        for x0 in ((300, 940) if hoehe == 74 else ()):              # Wasserfälle, nur ein heller Strich
            y0 = pts[x0][1] + 9
            for k in range(46):
                w = 1.4 + k * .05 + math.sin(k * .5) * .5
                e.linie([(x0 - w, y0 + k), (x0 + w, y0 + k)], c("#e2f3f2" if k % 5 else "#c4e2e6"))
        x = 0
        while x < 1290:
            if z.random() < wald:
                for _ in range(z.randint(8, 22)):
                    x += z.uniform(3, 7)
                    if x < 1298:
                        t = z.uniform(0, 26)
                        baumchen(e, z, x, pts[int(x)][1] + 3 + t, z.uniform(3.4, 6.4), c(oben, .82), c(oben, .97))
            x += z.uniform(16, 80)
    ab(e.fertig(), "haenge")

    e = Ebene(1500)                                                 # Wiesen mit Obstbäumen, dazwischen Blumenfelder
    pts = linie_von(z, 1500, 8, 9, (2, 3, 7))
    verlauf(e, pts, "#63ad53", "#4b9148", 44)
    for _ in range(420):
        x, t = z.randrange(1500), z.uniform(2, 38)
        e.linie([(x, pts[x][1] + t), (x + z.uniform(4, 18), pts[x][1] + t)], c(z.choice(("#7cc162", "#58a04d", "#8bcc6c"))))
    for _ in range(26):                                             # Felder von einer Farbe
        x0, f, breit = z.randrange(1500), z.choice(FARBEN), z.uniform(14, 46)
        for _ in range(int(breit * 3)):
            x, t = int(x0 + z.gauss(0, breit / 2)) % 1500, z.uniform(4, 30)
            e.kasten(x, int(pts[x][1] + t), 1, 1, c(f))
    for x in (90, 128, 170, 560, 604, 900, 936, 980, 1022, 1330):
        baumchen(e, z, x, pts[x][1] + 2, z.uniform(12, 19), c("#3f8a4b"), c("#74bd5f"))
        for _ in range(6):
            e.kasten(int(x + z.uniform(-10, 10)), int(pts[x][1] - z.uniform(9, 24)), 2, 2, c(z.choice(("#f0d24a", "#f2a63c", "#8f8fe0"))))
    ab(e.fertig(), "wiesen")


def baeume():
    baum("obstbaum1", 118, 108, 14, .1, ("#5aa845", "#74c053", "#97d867", "#44883d"), 1.0, 1.05)
    baum("obstbaum2", 112, 112, 23, -.12, ("#3f8f6c", "#55ab7c", "#7cc794", "#33735c"), 1.0, 1.0)
    baum("obstbaum3", 122, 102, 37, .05, ("#6fa53a", "#8cbd48", "#b2d65e", "#567f33"), 1.0, 1.1)
    baum("riese", 380, 300, 8, .06, ("#4f9d49", "#69b656", "#92d068", "#3d7d42"), 1.15, 1.22)
    im = Image.open(ZIEL / "riese.png").convert("RGBA")             # einen richtigen Stamm bekommt er eigens
    z = random.Random(3)
    bl = Blatt(*im.size)
    b, h = im.size
    m, holz = b // 2 - 12, "#75664a"
    bl.flaeche([(m - 66, h), (m - 34, h - 12), (m - 25, h - 44), (m - 20, h - 104), (m - 19, h - 156), (m - 16, h - 214), (m - 8, h - 262), (m + 10, h - 262), (m + 18, h - 214), (m + 22, h - 152), (m + 25, h - 104), (m + 27, h - 46), (m + 40, h - 13), (m + 78, h)], c(holz))
    for _ in range(150):
        x, y = z.uniform(-22, 24), z.uniform(4, 176)
        l = z.uniform(7, 24)
        bl.linie([(m + x + (12 / (y + 4)) * x, h - y), (m + x, h - y - l)], c(holz, z.choice((.74, .84, 1.12, 1.2))))
    for x, y in ((-40, 6), (-30, 14), (34, 12), (52, 6), (62, 4)):
        bl.oval(m + x, h - y, 7, 2.4, c("#74b65c"))
    px, qx = im.load(), bl.im.load()
    for y in range(h):
        for x in range(b):
            r, g, bb, a = px[x, y]
            if a and g > r + 14 and not (abs(x - m) < 34 and qx[x, y][3]):
                qx[x, y] = (r, g, bb, a)
    for _ in range(70):                                             # ein paar Büschel davor
        x, y = z.gauss(0, 20), z.uniform(134, 268)
        for _ in range(5):
            bl.oval(m + x + z.uniform(-7, 7), h - y + z.uniform(-4, 4), z.uniform(2.5, 5), z.uniform(2, 4), c(z.choice(("#4f9d49", "#69b656", "#92d068", "#3d7d42"))))
    ab(bl.im, "riese")


def obst():
    """Vier Bilder: Birne, Pflaume, Orange, und eins angebissen gibt es nicht. Zuletzt das, was davon übrig bleibt."""
    def birne(bl):
        bl.oval(6, 8, 3.6, 3.4, c("#d9d043")), bl.oval(6, 5, 2, 2.4, c("#d9d043")), bl.kasten(4, 7, 1, 3, c("#f4f09a")), bl.kasten(6, 1, 1, 2, c("#6a5a35")), bl.kasten(7, 2, 2, 1, c("#5fa548")), bl.kasten(8, 9, 1, 2, c("#b0a030"))

    def pflaume(bl):
        bl.oval(6, 7, 3.6, 4, c("#6a62c4")), bl.kasten(4, 5, 1, 3, c("#a7a2ea")), bl.kasten(8, 8, 1, 2, c("#4d4798")), bl.kasten(6, 2, 1, 2, c("#6a5a35")), bl.kasten(7, 2, 2, 1, c("#5fa548"))

    def orange(bl):
        bl.oval(6, 7, 4, 4, c("#f0a432")), bl.kasten(4, 5, 2, 2, c("#fbd37e")), bl.kasten(8, 9, 1, 1, c("#c47f20")), bl.kasten(6, 2, 1, 2, c("#6a5a35")), bl.kasten(7, 2, 3, 1, c("#5fa548"))

    def rest(bl):
        bl.kasten(5, 9, 3, 2, c("#c9bf94")), bl.kasten(6, 7, 1, 2, c("#a99c6c"))
    streifen("obst", 13, 12, [birne, pflaume, orange, rest])


def blumen():
    """Gehen auf, wenn er vorbeikommt. Acht Bilder, geschlossen bis offen."""
    for n, (blatt, mitte, hoch, viele) in enumerate((("#f0d24a", "#c98a2a", 13, 7), ("#8f8fe8", "#f4eeb0", 16, 5), ("#f4f1e2", "#f0c93c", 11, 9), ("#c79ae0", "#f6e3a0", 18, 6), ("#f2a63c", "#7a5528", 14, 8))):
        def eins(i, blatt=blatt, mitte=mitte, hoch=hoch, viele=viele, n=n):
            def malen(bl):
                z = random.Random(n)
                for s, l in ((-6, .72), (0, 1), (6, .84)):
                    x, y = 13 + s, 23 - hoch * l
                    bl.linie([(13 + s * .4, 24), (13 + s * .8, 24 - hoch * l * .5), (x, y)], c("#57964a"))
                    bl.linie([(13 + s * .5, 21), (13 + s * .5 + (3 if s >= 0 else -3), 18)], c("#74b65c"))
                    t = max(0, min(1, i / 7 * 1.3 - z.uniform(0, .3)))
                    r = .8 + 2.8 * t
                    for k in range(viele):
                        w = 2 * math.pi * k / viele + s
                        bl.linie([(x, y), (x + math.cos(w) * r, y + math.sin(w) * r * .72 - (1 - t) * 1.5)], c(blatt, .9 + .2 * (k % 2)))
                    if t > .5:
                        bl.kasten(round(x) - 1, round(y), 2, 1, c(mitte))
            return malen
        streifen(f"blume{n + 1}", 27, 25, [eins(i) for i in range(8)])


def ranken():
    """Wächst jede Nacht ein Stück weiter über den Weg nach oben. Sechs Bilder."""
    for n, (b, h) in enumerate(((74, 58), (96, 44), (58, 72))):
        def eins(i, n=n, b=b, h=h):
            def malen(bl):
                z = random.Random(60 + n)
                t = (i + 1) / 6
                for k in range(13):
                    x0, hoch, krumm = z.uniform(6, b - 6), z.uniform(.45, 1) * (h - 8), z.uniform(-15, 15)
                    ab_ = z.uniform(0, .5)
                    s = max(0, min(1, (t - ab_ * .7) / .6))
                    if s <= 0:
                        for _ in range(4):
                            z.random()
                        continue
                    p = [(x0 + krumm * (q / 6) ** 2 * s, h - 1 - hoch * s * q / 6) for q in range(7)]
                    bl.linie(p, c("#3f8145" if k % 2 else "#539a4c"), 1 + (k % 3 == 0))
                    for q in range(1, 7):
                        for seite in (-1, 1):
                            bl.oval(p[q][0] + seite * 2.6, p[q][1], 2.6 * s, 1.5, c("#6cb858" if (q + k) % 3 else "#8fd06c"))
                    f = z.choice(FARBEN)
                    if t > .6:
                        bl.oval(p[6][0], p[6][1], 2.2, 2, c(f)), bl.kasten(round(p[6][0]), round(p[6][1]), 1, 1, c("#fff6c8"))
                    for _ in range(3):
                        z.random()
            return malen
        streifen(f"ranke{n + 1}", b, h, [eins(i) for i in range(6)])


def kleines():
    bl = Blatt(78, 14)                                              # ein Ast, über den ein Zicklein gehen kann
    bl.flaeche([(1, 7), (6, 4), (72, 3), (77, 5), (76, 9), (8, 11)], c("#8a7450"))
    bl.linie([(6, 4), (72, 3)], c("#b39a6c")), bl.linie([(8, 11), (76, 9)], c("#5f4f36"))
    for x in (14, 25, 37, 48, 61):
        bl.linie([(x, 6), (x + 6, 6)], c("#6f5d40"))
    bl.linie([(30, 4), (35, 0)], c("#8a7450"), 2), bl.oval(37, 1, 3, 1.6, c("#74b65c"))
    ab(bl.im, "ast")
    bl = Blatt(64, 15)                                              # ein Lager aus Moos zwischen den Wurzeln
    z = random.Random(4)
    for _ in range(260):
        x = z.uniform(2, 62)
        y = 14 - z.random() * 8 * (1 - abs(2 * x / 64 - 1) ** 3)
        bl.oval(x, y, z.uniform(1, 2.6), z.uniform(.8, 1.4), c(z.choice(("#6fae4c", "#87c25b", "#569247", "#a3d36f"))))
    for _ in range(9):
        bl.kasten(z.randrange(6, 58), z.randrange(7, 11), 1, 1, c(z.choice(FARBEN)))
    ab(bl.im, "moosbett")
    fels("stein1", 88, 54, 71, "#8f9a94", "#74ad54")
    fels("stein2", 52, 32, 72, "#8a968f", "#7fb85c")
    for i, (b, h) in enumerate(((34, 20), (30, 18), (38, 21))):
        fels(f"klangstein{i + 1}", b, h, 80 + i, "#8fa3a8", "#9ed0c4", True)
    bl = Blatt(82, 66)                                              # die Rückwand der Kuhle, Erde und Wurzeln
    z = random.Random(31)
    bl.kasten(0, 0, 82, 66, c("#39463a"))
    for _ in range(90):
        bl.oval(z.uniform(0, 82), z.uniform(4, 66), z.uniform(1, 5), z.uniform(1, 2.4), c("#39463a", z.choice((.86, .92, 1.1, 1.18))))
    for _ in range(11):
        x, l = z.uniform(4, 78), z.uniform(8, 30)
        bl.linie([(x, 0), (x + z.uniform(-4, 4), l * .5), (x + z.uniform(-6, 6), l)], c("#6f6a4c"))
    for x in range(0, 82, 2):
        bl.kasten(x, 0, 2, z.randrange(2, 7), c(z.choice(("#5f9a4a", "#4f8542", "#76b356"))))
    ab(bl.im, "kuhle")
    for name, lang in (("zweig1", 78), ("zweig2", 112), ("ausguck", 150)):   # Äste, auf denen er stehen kann, Stamm links
        z = random.Random(lang)
        bl = Blatt(lang, 40)
        holz = "#6d6045"
        flach = lang * (.42 if name != "ausguck" else .1)
        unten = [(lang * k / 12, 12 + max(3, 9 * (1 - k / 12)) + (22 * (1 - min(1, lang * k / 12 / flach)) ** 2 if name != "ausguck" else 0)) for k in range(12, -1, -1)]
        bl.flaeche([(0, 12), (lang - 4, 12), (lang, 14)] + unten, c(holz))
        bl.linie([(x, y - 1) for x, y in unten], c(holz, .76))
        for _ in range(9):
            x = z.uniform(2, lang * .8)
            bl.linie([(x, 15), (x + z.uniform(6, 16), 14)], c(holz, z.choice((.84, 1.14))))
        laub = ("#4f9d49", "#69b656", "#5caa4e", "#3d7d42")
        for _ in range(60 if lang > 100 else 36):                   # hängt darunter, oben schaut nur wenig über die Kante
            x = lang * (1 - z.random() ** 1.5 * (.7 if name != "ausguck" else 1))
            y = 15 + abs(z.gauss(0, 7)) * min(1, (lang - x) / 26 + .15)
            if x > lang - 7:
                continue
            bl.oval(max(4, x), min(35, y), z.uniform(2, 5), z.uniform(1.6, 3.6), c(z.choice(laub + (("#92d068",) if y < 22 else ()))))
        for x in range(0, lang, 2):
            if z.random() < .75:
                bl.kasten(x, 12 - z.randrange(0, 3), 2, 3, c(z.choice(laub + ("#92d068", "#7cc45c"))))
        ab(bl.im, name)
        ab(bl.im.transpose(Image.Transpose.FLIP_LEFT_RIGHT), name + "l")
    b, h = 1232, 230                                                # die Rückwand des Sees
    z = random.Random(41)
    bl = Blatt(b, h)
    for y in range(h):
        bl.kasten(0, y, b, 1, c("#9fd8c0", 1 - .5 * y / h))
    for hoch, k in ((70, .84), (44, .7)):
        x = -20
        while x < b:
            r = z.uniform(24, 90)
            bl.oval(x, h - hoch * .3, r, hoch * z.uniform(.5, 1.2), c("#6fae9c", k))
            x += r * z.uniform(.8, 1.7)
    ab(bl.im, "seewand")
    b, h = 300, 284                                                 # der Felsbogen im See, darunter muss er durch
    z = random.Random(77)
    bl = Blatt(b, h)
    for x0 in (26, 214):                                            # die Stützen stehen weiter hinten
        bl.flaeche([(x0, 150), (x0 + 60, 150), (x0 + 52, h), (x0 + 4, h)], c("#4f6a6a"))
        for _ in range(12):
            y = z.uniform(180, h)
            bl.linie([(x0 + 8, y), (x0 + 50, y + z.uniform(-9, 9))], c("#4f6a6a", z.choice((.86, 1.12))))
    oben = [(8, 186), (0, 130), (12, 84), (30, 52), (62, 26), (104, 8), (150, 0), (206, 10), (246, 34), (272, 62), (290, 100), (300, 140), (292, 186), (206, 186), (198, 158), (176, 148), (128, 148), (104, 158), (96, 186)]
    maske = Blatt(b, h)
    maske.flaeche(oben, c("#ffffff"))
    kerne = [(z.uniform(0, b), z.uniform(0, 190)) for _ in range(80)]
    px, mx = bl.im.load(), maske.im.load()
    for y in range(190):
        for x in range(b):
            if mx[x, y][3]:
                kx, ky = min(kerne, key=lambda k: (k[0] - x) ** 2 + ((k[1] - y) * 1.3 + (k[0] - x) * .3) ** 2)
                px[x, y] = c("#87968f", 1.08 - .0016 * y + .12 * math.sin(kx * 5.3 + ky * 1.9))
                if y < 84 and not (y >= 5 and mx[x, y - 5][3]) and z.random() < .85:
                    px[x, y] = c("#7dbb58", z.uniform(.88, 1.15))
    hinten = Blatt(b, h)                                            # die Höhle darin hat eine Rückwand
    hinten.kasten(94, 140, 116, 48, c("#3d5350"))
    for _ in range(26):
        hinten.oval(z.uniform(98, 204), z.uniform(146, 184), z.uniform(3, 11), z.uniform(1.5, 4), c("#3d5350", z.choice((.85, 1.15, 1.3))))
    hinten.im.alpha_composite(bl.im)
    bl.im = hinten.im
    ab(bl.im, "felsbogen")
    b, h = 720, 190                                                 # Wolken, von oben gesehen
    z = random.Random(5)
    bl = Blatt(b, h)
    bl.kasten(0, 74, b, h, c("#eef3f4"))
    for reihe, (y0, farbe) in enumerate(((66, "#dfe9ee"), (84, "#e9f0f2"), (112, "#f5f8f6"))):
        for i in range(34):
            x, r = z.uniform(0, b), z.uniform(16, 46)
            for dx in (-b, 0, b):
                bl.oval(x + dx, y0 + r * .34, r, r * .36, c(farbe))
                if reihe < 2:
                    bl.linie([(x + dx - r * .7, y0 + r * .1), (x + dx + r * .2, y0 + r * .1)], c("#fbfcf8"))
    ab(bl.im, "wolkenmeer")
    # Der Durchgang im Fels, durch den er kommt
    b, h = 190, 230
    z = random.Random(9)
    bl = Blatt(b, h)
    rand = [(0, 0)] + [(70 + 62 * (y / h) ** 1.4 + z.uniform(-9, 9), y) for y in range(0, h, 13)] + [(128, h), (0, h)]
    bl.flaeche(rand, c("#7e8a88"))
    kerne = [(z.uniform(0, b), z.uniform(0, h)) for _ in range(90)]
    px = bl.im.load()
    for y in range(h):
        for x in range(b):
            if px[x, y][3]:
                kx, ky = min(kerne, key=lambda k: (k[0] - x) ** 2 + ((k[1] - y) * 1.2 + (k[0] - x) * .4) ** 2)
                px[x, y] = c("#7e8a88", 1.05 - .22 * (1 - kx / b) + .13 * math.sin(kx * 7.1 + ky * 2.3))
                if x + 5 < b and not px[x + 5, y][3] and z.random() < .5:
                    px[x, y] = c("#77b257", z.uniform(.9, 1.15))
    ab(bl.im, "felstor")


if __name__ == "__main__":
    ebenen()
    baeume()
    obst()
    blumen()
    ranken()
    kleines()
