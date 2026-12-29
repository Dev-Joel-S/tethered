"""Zeichnet das verlassene Lager im Wald: Feuerstelle mit Topf, Plane, Hochsitz, hohler Baum und was man sammeln kann.
Das Feuer ist gelb und nicht orange, denn Rot gehört dem Faden.
"""
import math
import random

from PIL import Image

from gebaeude import Blatt, c
from gemeinsam import GRAFIK, speichern

ZIEL = GRAFIK / "lager"
HOLZ, HOLZ_TIEF, STEIN, STEIN_TIEF, EISEN = "#4b4a3e", "#34352d", "#6d756f", "#474e4b", "#2b3134"


def streifen(bilder, name):
    b, h = bilder[0].size
    aus = Image.new("RGBA", (b * len(bilder), h))
    for i, bild in enumerate(bilder):
        aus.paste(bild, (i * b, 0))
    speichern(aus, ZIEL / f"{name}.png")


def feuerstelle():
    bl = Blatt(56, 60)                                              # Dreibein, dahinter und davor Steine
    for x, unten in ((8, 57), (48, 57), (31, 55)):
        bl.linie([(28, 3), (x, unten)], c(HOLZ if x != 31 else HOLZ_TIEF), 2)
    bl.linie([(25, 1), (32, 9)], c(HOLZ, 1.2), 1)
    bl.kasten(25, 6, 7, 3, c("#7d7a66"))
    bl.linie([(28, 9), (28, 27)], c(EISEN, 1.5))
    speichern(bl.im, ZIEL / "dreibein.png")

    bl = Blatt(24, 19)                                              # Topf mit Henkel, ohne Deckel
    bl.linie([(3, 7), (7, 1), (16, 1), (20, 7)], c(EISEN, 1.6))
    bl.flaeche([(2, 6), (21, 6), (22, 12), (19, 17), (4, 17), (1, 12)], c(EISEN, 1.25))
    bl.kasten(1, 5, 22, 2, c(EISEN, 1.9))
    bl.kasten(16, 8, 4, 7, c(EISEN))
    bl.kasten(4, 8, 1, 6, c(EISEN, 2.1))
    speichern(bl.im, ZIEL / "topf.png")

    bl = Blatt(20, 5)
    bl.flaeche([(0, 4), (4, 2), (15, 2), (19, 4)], c(EISEN, 1.7))
    bl.kasten(8, 0, 4, 2, c(EISEN, 2.2))
    speichern(bl.im, ZIEL / "deckel.png")

    bl = Blatt(46, 13)
    z = random.Random(5)
    for x in (3, 10, 18, 27, 35, 42):
        r = z.uniform(3.2, 4.6)
        bl.oval(x, 9, r, r * .8, c(STEIN, z.uniform(.8, 1.05)))
        bl.oval(x - 1, 8, r * .5, r * .3, c(STEIN, 1.25))
    bl.kasten(0, 12, 46, 1, c(STEIN_TIEF))
    speichern(bl.im, ZIEL / "steine.png")

    bilder = []                                                     # Holz mit Glut, Bild 0 aus bis 3 hell
    for stufe in range(4):
        bl = Blatt(34, 9)
        for p, f in (([(2, 7), (28, 4)], HOLZ_TIEF), ([(5, 3), (31, 7)], HOLZ), ([(10, 8), (24, 2)], HOLZ_TIEF)):
            bl.linie(p, c(f), 2)
        z = random.Random(8)
        for _ in range((5, 12, 22, 34)[stufe]):
            x, y = z.randrange(7, 27), z.randrange(3, 8)
            bl.kasten(x, y, z.choice((1, 1, 2)), 1, c(("#7f744a", "#a8975a", "#d6b95a", "#f3dc86")[z.randrange(max(0, stufe - 1), stufe + 1)]))
        bilder.append(bl.im)
    streifen(bilder, "glut")

    bilder = []                                                     # Flammen: drei Zungen, die sich wiegen
    for i in range(8):
        bl = Blatt(30, 26)
        w = 2 * math.pi * i / 8
        zungen = ((9, 4.2, 12 + 3 * math.sin(w + 1), 1.2), (21, 4, 11 + 3 * math.sin(w + 3.6), 1.1), (15, 5.4, 20 + 3 * math.sin(2 * w), 1.6))
        for kern, f in ((1.0, "#d8bb52"), (.74, "#f6df80"), (.44, "#fff7d2")):
            for mitte, breit, hoch, wiegen in zungen:
                h = hoch * (.35 + .65 * kern)
                for j in range(int(h)):
                    t = j / h
                    halb = breit * kern * math.sin(math.pi * min(1, .28 + .72 * t)) ** .8
                    x = mitte + wiegen * t * 2 * math.sin(w + mitte - t * 3.4)
                    bl.kasten(round(x - halb), 25 - j, max(1, round(2 * halb)), 1, c(f))
        z = random.Random(40 + i)
        bl.kasten(13 + z.randrange(5), 1 + (i * 3) % 6, 1, 1, c("#f6df80"))
        bilder.append(bl.im)
    streifen(bilder, "flammen")


def lagerplatz():
    z = random.Random(17)
    bl = Blatt(136, 74)                                             # Plane zwischen zwei Stangen, nach hinten abgespannt
    bl.kasten(10, 14, 3, 60, c(HOLZ_TIEF))
    bl.kasten(118, 6, 3, 68, c(HOLZ))
    bl.flaeche([(2, 22), (12, 13), (119, 5), (133, 16), (128, 20), (14, 27)], c("#5a6a60"))
    bl.flaeche([(12, 13), (119, 5), (126, 11), (12, 18)], c("#74857a"))
    for x in range(20, 124, 13):
        bl.linie([(x, 26 - (x - 14) * .06), (x + 4, 15 - x * .07)], c("#4c5a52"))
    bl.kasten(52, 11, 13, 9, c("#6b6f58"))                          # ein Flicken
    for x in range(16, 128, 5):
        bl.kasten(x, int(27 - (x - 14) * .06), 3, z.choice((1, 1, 2)), c("#4c5a52"))
    bl.linie([(133, 16), (135, 73)], c("#8b9084", .8))
    speichern(bl.im, ZIEL / "plane.png")

    bl = Blatt(38, 13)                                              # liegender Stamm zum Sitzen
    bl.kasten(2, 3, 34, 9, c(HOLZ))
    bl.kasten(2, 3, 34, 2, c(HOLZ, 1.35))
    bl.kasten(2, 10, 34, 2, c(HOLZ_TIEF))
    bl.oval(34, 7.5, 3, 4.5, c("#7d7a66"))
    bl.oval(34, 7.5, 1.5, 2.6, c("#625f4f"))
    for x in (9, 17, 26):
        bl.kasten(x, 7, 5, 1, c(HOLZ_TIEF))
    speichern(bl.im, ZIEL / "sitzstamm.png")

    bl = Blatt(56, 14)                                              # Stammstück am Seil
    bl.kasten(1, 1, 52, 11, c(HOLZ))
    bl.kasten(1, 1, 52, 2, c(HOLZ, 1.4))
    bl.kasten(1, 10, 52, 2, c(HOLZ_TIEF))
    bl.oval(52, 6.5, 3, 5.5, c("#7d7a66"))
    bl.oval(52, 6.5, 1.5, 3, c("#625f4f"))
    for x in (13, 40):
        bl.kasten(x, 0, 3, 13, c("#8b8a72"))
    for x, y in ((6, 5), (21, 7), (30, 4), (45, 7)):
        bl.kasten(x, y, 6, 1, c(HOLZ_TIEF))
    speichern(bl.im, ZIEL / "haengestamm.png")

    bl = Blatt(48, 20)                                              # Reisig
    for _ in range(34):
        x, y = z.uniform(2, 30), z.uniform(7, 18)
        bl.linie([(x, y), (x + z.uniform(8, 17), y + z.uniform(-5, 4))], c(z.choice((HOLZ, HOLZ_TIEF, "#5c5a4a"))))
    bl.kasten(20, 6, 2, 14, c("#7d7a66"))
    speichern(bl.im, ZIEL / "reisig.png")

    bl = Blatt(44, 10)                                              # zusammengerollte Decke
    bl.kasten(4, 2, 34, 7, c("#5d6672"))
    bl.kasten(4, 2, 34, 1, c("#7b8592"))
    bl.oval(38, 5.5, 4, 4, c("#6b7480"))
    bl.oval(38, 5.5, 2, 2, c("#4a525d"))
    for x in (11, 27):
        bl.kasten(x, 2, 2, 7, c("#3f4650"))
    speichern(bl.im, ZIEL / "decke.png")


def hochsitz():
    b = Blatt(84, 134)                                              # Der Boden liegt 80 über der Erde
    for x0, x1 in ((22, 10), (66, 78)):
        b.linie([(x0, 52), (x1, 133)], c(HOLZ), 3)
    b.linie([(20, 72), (72, 112)], c(HOLZ_TIEF), 2)
    b.linie([(70, 72), (14, 112)], c(HOLZ_TIEF), 2)
    for x in (18, 68):
        b.kasten(x, 14, 3, 40, c(HOLZ))
    b.kasten(18, 39, 53, 2, c(HOLZ, 1.15))
    b.flaeche([(10, 17), (16, 8), (74, 3), (80, 11)], c("#575f55"))
    b.flaeche([(16, 8), (74, 3), (76, 6), (13, 12)], c("#717a6e"))
    b.kasten(12, 54, 66, 4, c(HOLZ, 1.3))
    b.kasten(12, 57, 66, 2, c(HOLZ_TIEF))
    for x in range(16, 76, 8):
        b.kasten(x, 54, 1, 3, c(HOLZ_TIEF))
    speichern(b.im, ZIEL / "hochsitz.png")


def hohler_baum():
    z = random.Random(23)
    b = Blatt(110, 270)
    for y in range(270):
        t = y / 270
        halb = 21 + 24 * max(0, (t - .8) / .2) ** 2 + 2 * math.sin(y * .06)
        mitte = 55 + 5 * math.sin(y * .017 + 1)
        for x in range(int(mitte - halb), int(mitte + halb)):
            q = (x - mitte + halb) / (2 * halb)
            f = HOLZ_TIEF if q < .3 or q > .82 else HOLZ
            if (math.sin(x * 1.3 + 2 * math.sin(y * .05)) > .55 and z.random() < .8):
                f = "#2a2c26"
            if 0 <= x < 110:
                b.kasten(x, y, 1, 1, c(f))
    b.flaeche([(43, 268), (43, 240), (47, 229), (54, 225), (61, 229), (66, 241), (67, 268)], c("#0d1112"))
    b.linie([(42, 268), (42, 240), (46, 228), (54, 223), (62, 228), (67, 241), (68, 268)], c("#5c5a4a"), 2)
    speichern(b.im, ZIEL / "hohler_baum.png")


def essbares():
    def pilze(da):
        bl = Blatt(20, 13)
        for x, h, r in ((5, 6, 3), (11, 9, 4), (16, 5, 2.4)):
            hoch = h if da or x == 16 else 2
            bl.kasten(x - 1, 12 - hoch, 2, hoch + 1, c("#c9c7b4"))
            if da or x == 16:
                bl.flaeche([(x - r, 13 - h), (x - r * .6, 11 - h), (x + r * .6, 11 - h), (x + r, 13 - h)], c("#a59a7b"))
                bl.kasten(int(x - r * .5), 10 - int(h), int(r), 1, c("#bfb496"))
        return bl.im
    streifen([pilze(True), pilze(False)], "pilze")

    bl = Blatt(14, 14)                                              # ein Beutel, oben zugebunden
    bl.oval(6.5, 9, 5.5, 4.5, c("#8b8a72"))
    bl.kasten(5, 2, 4, 4, c("#8b8a72", .85))
    bl.kasten(4, 5, 6, 1, c("#c9c7b4"))
    bl.kasten(3, 7, 2, 4, c("#a6a58a"))
    streifen([bl.im, Image.new("RGBA", (14, 14))], "beutel")

    def kraut(da):
        bl = Blatt(20, 16)
        z = random.Random(3)
        for x in range(3, 18, 2):
            h = z.randrange(7, 14) if da else 3
            bl.linie([(x, 15), (x + z.choice((-1, 0, 1)), 15 - h)], c(z.choice(("#6f8d54", "#86a663", "#5a7547"))))
            if da:
                bl.kasten(x - 1, 14 - h, 3, 2, c("#9ab876"))
        return bl.im
    streifen([kraut(True), kraut(False)], "kraut")


def scheit():
    for n, (b, saat) in enumerate(((22, 3), (18, 7))):
        z = random.Random(saat)
        bl = Blatt(b, 6)
        bl.kasten(1, 1, b - 2, 4, c("#6a5c40"))
        bl.kasten(1, 1, b - 2, 1, c("#6a5c40", 1.35))
        bl.kasten(1, 4, b - 2, 1, c("#6a5c40", .65))
        bl.kasten(0, 1, 2, 4, c("#a8976a"))
        for _ in range(4):
            bl.kasten(z.randrange(3, b - 5), z.randrange(2, 4), z.randrange(2, 5), 1, c("#6a5c40", .8))
        bl.kasten(z.randrange(6, b - 5), 0, 1, 1, c("#6a5c40", 1.1))
        speichern(bl.im, ZIEL / f"scheit{n + 1}.png")


if __name__ == "__main__":
    feuerstelle()
    lagerplatz()
    hochsitz()
    hohler_baum()
    essbares()
    scheit()
