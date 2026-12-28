"""Zeichnet, was das Hunderudel-Viertel braucht: Hüttenreihen mit begehbaren Dächern, Stege, Schlafhütte, Graben,
Mantel, Futter und Steine. Dazu die Fassungen, in denen alles kalt ist.

Die Maße stehen in den Tabellen oben. Die Szene nimmt genau dieselben, damit man dort steht, wo man das Dach sieht.
"""
import math
import random

import numpy as np
from PIL import Image

from gebaeude import Blatt, bretter, c, schattieren, wellblech
from gemeinsam import GRAFIK, speichern

ZIEL = GRAFIK / "verfall"
# Je Abschnitt: von, bis, Dachhöhe links und rechts über dem Boden, Art, Farbe
REIHEN = {
    "reihe1": (156, 100, [(8, 70, 58, 60, "offen", "#6d7a66"), (70, 148, 82, 79, "tuer", "#7d7452")]),
    "reihe2": (160, 114, [(8, 82, 76, 78, "offen", "#59676a"), (82, 152, 97, 94, "tuer", "#8a7f5a")]),
    "reihe3": (168, 110, [(8, 82, 73, 71, "offen", "#736d57"), (82, 160, 92, 90, "fenster", "#66757a")]),
    "reihe4": (188, 100, [(8, 78, 62, 60, "fenster", "#6d7a66"), (78, 180, 85, 83, "offen", "#7d7452")]),
    "reihe5": (162, 114, [(8, 74, 74, 76, "offen", "#66757a"), (74, 154, 97, 95, "fenster", "#59676a")]),
    "schlafhuette": (128, 84, [(8, 120, 66, 70, "offen", "#7a735a")]),
}
UEBERSTAND = 6
# Stege: Breite, Höhe über dem Boden
STEGE = {"steg_a": (92, 91), "steg_b": (102, 89), "steg_c": (96, 81), "steg_d": (98, 82), "steg_e": (100, 90), "steg_f": (138, 86)}
GRAEBEN = {"graben1": 460, "graben2": 230}
TIEF = 25


def innen(bl, z, x, y, b, h, f):
    """Ein offener Verschlag: dunkle Rückwand, vorn zwei Pfosten."""
    bretter(bl, z, x, y, b, h, "#46463a")
    for k in range(7):
        bl.kasten(x, y + k * 2, b, 2, c("#22241f", .7 + k * .06))
    bl.kasten(x, y + h - 7, b, 7, c("#34332a"))
    for px in (x, x + b - 4):
        bl.kasten(px, y, 4, h, c(f, .72))
        bl.linie([(px, y), (px, y + h - 1)], c(f, .95))


def dach(bl, z, x0, y0, x1, y1):
    bl.flaeche([(x0, y0), (x1, y1), (x1, y1 + 5), (x0, y0 + 5)], c("#5b6468", z.uniform(.8, .95)))
    bl.linie([(x0, y0), (x1, y1)], c("#7d878a"))
    for k in range(1, x1 - x0, 3):
        yy = y0 + (y1 - y0) * k / (x1 - x0)
        bl.linie([(x0 + k, yy + 1), (x0 + k, yy + 5)], c("#3f474b"))


def reihe(name):
    b, h, teile = REIHEN[name]
    z = random.Random(name)
    bl = Blatt(b, h)
    for x0, x1, hl, hr, art, f in teile:
        y = h - min(hl, hr) + 3
        tb, th = x1 - x0, h - y
        if art == "offen":
            innen(bl, z, x0, y, tb, th, f)
        elif z.random() < .5:
            bretter(bl, z, x0, y, tb, th, f)
        else:
            wellblech(bl, z, x0, y, tb, th, f)
        if art == "tuer":
            dx = (x0 + x1) // 2 - 9
            bl.kasten(dx, h - 36, 18, 36, c("#101416"))
            bl.linie([(dx - 1, h - 37), (dx + 18, h - 37)], c("#8c835f"))
            bl.flaeche([(dx, h - 36), (dx + 5, h - 35), (dx + 4, h - 2), (dx, h)], c("#8a8357", .8))
        elif art == "fenster":
            fx, fy = (x0 + x1) // 2 - 7, y + 14
            bl.kasten(fx - 1, fy - 1, 16, 13, c("#3a3a30"))
            bl.kasten(fx, fy, 14, 11, c("#171c1f"))
            bl.linie([(fx - 3, fy + 9), (fx + 15, fy + 2)], c("#7f7752"), 2)
        dach(bl, z, x0 - UEBERSTAND, h - hl, x1 + UEBERSTAND, h - hr)
    im = bl.im
    if name == "schlafhuette":
        einrichten(bl)
    else:
        for x0, x1, hl, hr, art, f in teile:            # was drinnen herumsteht
            if art == "offen":
                kram(bl, z, x0, x1, h)
    speichern(schattieren(im, 1.04, .76), ZIEL / f"{name}.png")


def kram(bl, z, x0, x1, h):
    m = z.randint(0, 2)
    if m == 0:                                          # Regal, fast leer
        for y in (h - 40, h - 27):
            bl.kasten(x0 + 10, y, 24, 2, c("#6f6849"))
        bl.kasten(x0 + 14, h - 45, 4, 5, c("#6f8a90"))
        bl.kasten(x0 + 26, h - 31, 5, 4, c("#a29a70"))
    elif m == 1:                                        # ein Bettgestell ohne Bett
        bl.linie([(x0 + 12, h - 14), (x0 + 48, h - 14)], c("#5d6869"), 2)
        for x in (12, 48):
            bl.linie([(x0 + x, h - 22), (x0 + x, h - 4)], c("#5d6869"), 2)
    else:                                               # Säcke
        for x, r in ((16, 7), (28, 8), (22, 5)):
            bl.oval(x0 + x, h - 4 - r + (5 if r == 8 else 0) - (7 if r == 5 else 0), r, r * .8, c("#6e6750", z.uniform(.8, 1.05)))
    bl.linie([(x1 - 22, h - 50), (x1 - 22, h - 34)], c("#2b2d27"))
    bl.flaeche([(x1 - 25, h - 34), (x1 - 18, h - 34), (x1 - 17, h - 20), (x1 - 26, h - 20)], c("#55605c"))


def einrichten(bl):
    """Eine Matratze, eine Decke, eine Kerze, die schon lange aus ist."""
    h = bl.h
    bl.kasten(30, h - 9, 54, 6, c("#a9a690"))
    bl.linie([(30, h - 4), (83, h - 4)], c("#7d7a67"))
    bl.oval(36, h - 10, 6, 3, c("#c4c2ac"))
    bl.flaeche([(50, h - 11), (84, h - 11), (87, h - 3), (52, h - 4)], c("#5f7480"))
    for x in (58, 66, 74):
        bl.linie([(x, h - 11), (x + 1, h - 4)], c("#74899a"))
    bl.kasten(94, h - 17, 15, 14, c("#6f6849"))
    bl.linie([(94, h - 17), (108, h - 17)], c("#8d8560"))
    bl.kasten(100, h - 22, 3, 5, c("#c8c5ad"))
    bl.kasten(24, h - 46, 26, 2, c("#6f6849"))
    for x, hh, f in ((26, 7, "#7d9096"), (32, 5, "#a89a5e"), (40, 8, "#6d7a66")):
        bl.kasten(x, h - 46 - hh, 4, hh, c(f))


def schlaftuer():
    """Ein Stück Wellblech auf Rollen. Zu sieht man nichts mehr von drinnen."""
    z = random.Random(3)
    bl = Blatt(100, 60)
    wellblech(bl, z, 0, 3, 100, 57, "#64716f")
    bl.kasten(0, 3, 100, 2, c("#8a948f"))
    bl.linie([(3, 8), (96, 56)], c("#4d5856"), 2)
    for x in (12, 86):
        bl.oval(x, 2, 2, 2, c("#2f3638"))
    bl.kasten(6, 30, 2, 9, c("#a5a894"))
    speichern(schattieren(bl.im, 1.04, .8), ZIEL / "schlaftuer.png")


def steg(name):
    b, h = STEGE[name]
    z = random.Random(name)
    bl = Blatt(b, h)
    for x in (9, b - 13):
        bl.kasten(x, 4, 4, h - 4, c("#504e3b"))
        bl.linie([(x, 4), (x, h)], c("#67644b"))
    bl.linie([(11, h - 12), (b - 11, 22)], c("#454435"), 2)
    x = 0
    while x < b:
        bb = min(z.randint(9, 17), b - x)
        bl.kasten(x, z.randint(0, 1), bb - 1, 5, c("#857c5b", z.uniform(.85, 1.1)))
        x += bb
    bl.kasten(0, 5, b, 2, c("#3b3a2d"))
    speichern(schattieren(bl.im, 1.05, .74), ZIEL / f"{name}.png")


def graben(name):
    """Der Graben unter den Brettern: Rückwand und Deckel getrennt."""
    b = GRAEBEN[name]
    z = random.Random(name)
    ganz = b + 64
    bl = Blatt(ganz, TIEF + 2)
    bl.kasten(0, 0, ganz, TIEF + 2, c("#262720"))
    for _ in range(ganz // 5):
        x, y = z.randint(0, ganz - 9), z.randint(4, TIEF - 2)
        bl.kasten(x, y, z.randint(2, 8), 1, c("#34352b", z.uniform(.85, 1.2)))
    bl.linie([(0, 15), (ganz, 16)], c("#4c5759"), 2)    # ein altes Rohr
    for x in range(20, ganz, 71):
        bl.kasten(x, 13, 4, 6, c("#58656a"))
    for x in range(44, ganz - 40, 93):                  # Licht fällt durch die Ritzen
        for y in range(5, TIEF):
            if (y + x) % 2:
                bl.kasten(x + 32 - y // 3, y, 3, 1, c("#55564a"))
    speichern(bl.im, ZIEL / f"{name}.png")
    bl = Blatt(b, 8)
    x = 0
    while x < b:
        bb = min(z.randint(13, 26), b - x)
        bl.kasten(x, z.randint(0, 1), bb - 1, 7, c("#7a7254", z.uniform(.8, 1.08)))
        bl.linie([(x, 7), (x + bb - 2, 7)], c("#33322a"))
        if z.random() < .4:
            bl.kasten(x + bb // 2, 2, 1, 1, c("#2b2a22"))
        x += bb
    speichern(bl.im, ZIEL / f"{name}_deckel.png")


def mantel():
    """Hängt, richtet sich auf, geht. Bild 0 hängt, 1 und 2 richten sich auf, 3 bis 6 gehen."""
    f, hell, tief = "#5d6656", "#76806c", "#454c41"
    b, h = 30, 46
    im = Image.new("RGBA", (b * 7, h), (0, 0, 0, 0))
    for n in range(7):
        bl = Blatt(b, h)
        m = 15
        if n == 0:
            schulter, saum, hang = 7, 8, 1.0
        else:
            schulter, saum, hang = (8, 9, .4) if n == 1 else (9, 10, 0)
        t = (n - 3) / 4 * 2 * math.pi if n >= 3 else 0
        weht = 2.6 * math.sin(t) if n >= 3 else 0
        oben = 5 if n else 7
        bl.flaeche([(m - schulter, oben + 3), (m - 3, oben), (m + 3, oben), (m + schulter, oben + 3), (m + saum + weht, h - 4 - hang * 2),
                    (m + weht * .4, h - 3 + hang), (m - saum + weht * .8, h - 5)], c(f))
        bl.linie([(m, oben + 2), (m + weht * .3, h - 5)], c(tief))
        bl.flaeche([(m - 3, oben), (m + 3, oben), (m, oben + 8)], c(tief))
        for y in (18, 25, 32):
            bl.kasten(m + 2, y, 1, 1, c(hell))
        weit = (1 - hang) * 3
        for s in (-1, 1):                               # die leeren Ärmel
            schwung = (3 * math.sin(t + (0 if s > 0 else math.pi))) if n >= 3 else 0
            a = (m + s * (schulter - 1), oben + 4)
            e = (m + s * (schulter + 1 + weit * .5) + schwung, oben + 21 - weit)
            bl.linie([a, e], c(tief if s < 0 else hell), 3)
        im.alpha_composite(bl.im, (n * b, 0))
    speichern(im, ZIEL / "mantel.png")


def kleinkram():
    bl = Blatt(11, 7)                                   # ein Stück Fleisch am Knochen, trocken
    bl.oval(4, 3, 4, 3, c("#8c6f4c"))
    bl.oval(3, 2, 2, 1, c("#a88a60"))
    bl.linie([(7, 4), (9, 5)], c("#d6d2bd"), 1)
    bl.kasten(9, 4, 2, 2, c("#e2dfcc"))
    speichern(bl.im, ZIEL / "futter.png")
    for name, p in (("stein1", [(0, 4), (2, 1), (5, 0), (7, 2), (7, 5), (4, 6), (1, 6)]), ("stein2", [(0, 3), (2, 0), (5, 1), (6, 4), (3, 5), (1, 5)])):
        bl = Blatt(8, 7)
        bl.flaeche(p, c("#84897f"))
        bl.linie([p[1], p[2]], c("#a8ada0"))
        bl.linie([p[-1], p[-2]], c("#5f645c"))
        speichern(bl.im.crop(bl.im.getbbox()), ZIEL / f"{name}.png")
    z = random.Random(12)                               # was die Hunde zusammengetragen haben
    bl = Blatt(54, 16)
    for _ in range(26):
        x = z.gauss(27, 10)
        y = 15 - abs(z.gauss(0, 1)) * 7 * max(.1, 1 - abs(x - 27) / 27)
        l, w = z.uniform(2, 5), z.uniform(-.6, .6)
        bl.linie([(x - l, y + w * l), (x + l, y - w * l)], c(z.choice(("#8d7a55", "#6b6a5a", "#c9c5ae", "#7a7f78", "#56594e")), z.uniform(.85, 1.1)), 2)
    speichern(bl.im, ZIEL / "abfall.png")
    bl = Blatt(150, 64)                                 # zweite Leine: große Laken, und in der Mitte Platz
    for x in (3, 145):
        bl.kasten(x, 2, 2, 62, c("#57543f"))
    leine = lambda x: 4 + math.sin(math.pi * x / 150) * 5
    bl.linie([(x, leine(x)) for x in range(4, 148, 4)], c("#3a4144"))
    for x, b, h, f in ((9, 30, 46, "#aeb1a2"), (41, 22, 34, "#8c9a8d"), (112, 28, 47, "#b7b7a2")):
        y = leine(x + b / 2)
        bl.flaeche([(x, y), (x + b, y), (x + b - 1, y + h), (x + b * .5, y + h - 2), (x + 1, y + h + 1)], c(f))
        for k in (.22, .5, .78):
            bl.linie([(x + b * k, y + 3), (x + b * k, y + h - 3)], c(f, .87))
        for k in (1, b - 2):
            bl.kasten(int(x + k), int(y) - 2, 1, 4, c("#c9b98a"))
    speichern(bl.im, ZIEL / "leine2.png")


def kalt():
    """Dieselben Bilder nach der ersten Nacht. Es brennt nichts mehr."""
    def aus(name, neu, wo=None):
        im = Image.open(ZIEL / f"{name}.png").convert("RGBA")
        a = np.asarray(im).copy()
        r, gr, b = (a[..., i].astype(int) for i in range(3))
        m = (r - b > 62) & (r > 145) & (gr > 120) & (a[..., 3] > 0)
        if wo:
            y, x = np.mgrid[0:a.shape[0], 0:a.shape[1]]
            m &= (x >= wo[0]) & (x < wo[2]) & (y >= wo[1]) & (y < wo[3])
        a[m, :3] = neu
        speichern(Image.fromarray(a, "RGBA"), ZIEL / f"{name}_aus.png")
    aus("huette2", (26, 32, 35))
    aus("tonne", (44, 46, 42))
    aus("radio", (84, 82, 64))
    aus("stube", (104, 101, 78), (80, 36, 93, 42))


if __name__ == "__main__":
    for n in REIHEN:
        reihe(n)
    schlaftuer()
    for n in STEGE:
        steg(n)
    for n in GRAEBEN:
        graben(n)
    mantel()
    kleinkram()
    kalt()
