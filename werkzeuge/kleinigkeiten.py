"""Zeichnet, was es an der Straße zu entdecken gibt, und den Kanal am linken Ende.

Bild 0 zeigt die Sache in Ruhe, die Bilder rechts daneben zeigen, was dann passiert. Kein Rot, das gehört dem Faden.
"""
import math
import random

from PIL import Image

from gebaeude import Blatt, c, fenster, schattieren
from gemeinsam import GRAFIK, speichern
from stadtrand import mauerwerk

ZIEL = GRAFIK / "stadt" / "klein"
LEER = (0, 0, 0, 0)


def streifen(name, b, h, bilder):
    """Mehrere Bilder nebeneinander. bilder: Funktionen, die je ein Blatt bemalen, oder None für leer."""
    aus = Image.new("RGBA", (b * len(bilder), h), LEER)
    for i, malen in enumerate(bilder):
        bl = Blatt(b, h)
        if malen:
            malen(bl)
        aus.paste(bl.im, (i * b, 0))
    speichern(aus, ZIEL / f"{name}.png")


def punkte(bl, muster, farben, x0=0, y0=0):
    """Pixelbild aus Textzeilen, je Buchstabe eine Farbe."""
    for y, zeile in enumerate(muster):
        for x, z in enumerate(zeile):
            if z in farben:
                bl.kasten(x0 + x, y0 + y, 1, 1, c(farben[z]))


# ------------------------------------------------------------------ Kanal

def kanal():
    z = random.Random(3)
    b, h = 262, 140
    bl = Blatt(b, h)
    bl.kasten(0, 0, b - 10, 3, c("#5b6b6d"))                      # Ufermauer gegenüber
    bl.kasten(0, 0, b - 10, 1, c("#7c8b89"))
    for y in range(3, h):
        t = (y - 3) / (h - 3)
        bl.kasten(0, y, b - 10, 1, c("#41657a", 1.0 - .62 * t))
    for _ in range(26):                                           # Fenster vom anderen Ufer im Wasser
        x, y = z.randint(6, b - 24), 5
        for k in range(z.randint(3, 8)):
            bl.kasten(x + z.randint(-1, 1), y + k * 4, z.randint(3, 6), 1, c("#c9b26a", 1.0 - .09 * k))
    for _ in range(120):
        y = 4 + int(z.random() ** 1.6 * 80)
        bl.kasten(z.randint(0, b - 26), y, z.randint(3, 6 + y // 6), 1, c("#6f97a8", max(.42, 1 - y / 110)))
    w = Blatt(b, h)
    mauerwerk(w, z, b - 12, 2, 12, h - 2, moos=.12)
    bl.im.alpha_composite(schattieren(w.im, 1.0, .4))
    speichern(bl.im, ZIEL / "kanal.png")

    bl = Blatt(16, 30)                                            # Pfosten mit Rettungsring
    bl.kasten(10, 2, 3, 28, c("#3f5557"))
    bl.kasten(9, 0, 5, 3, c("#5f7072"))
    bl.oval(6.5, 13, 6, 6, c("#d9d3b4"))
    bl.oval(6.5, 13, 2.6, 2.6, LEER)
    for x, y, bb, hh in ((5, 7, 4, 3), (5, 17, 4, 3), (0, 12, 3, 3), (10, 12, 3, 3)):
        bl.kasten(x, y, bb, hh, c("#c9a93a"))
    speichern(bl.im, ZIEL / "pfosten.png")

    bl = Blatt(16, 9)                                             # Kiste, auf der der Angler sitzt
    bl.kasten(0, 0, 16, 9, c("#7f7648"))
    for y in (2, 5):
        bl.kasten(0, y, 16, 1, c("#625a36"))
    bl.kasten(0, 0, 16, 1, c("#9c9159"))
    speichern(bl.im, ZIEL / "sitzkiste.png")

    bl = Blatt(5, 52)                                             # Angelschnur mit Schwimmer
    bl.kasten(2, 0, 1, 46, c("#9fb0b0", .9))
    bl.kasten(1, 46, 3, 2, c("#d9d3b4"))
    bl.kasten(1, 48, 3, 2, c("#c9a93a"))
    speichern(bl.im, ZIEL / "schnur.png")

    fisch = ["..aa...", ".aaaab.", "aaeaabb", ".aaaab."]

    def sprung(i):
        def malen(bl):
            x, y = 4 + i * 6, 26 - int(math.sin(math.pi * (i + .5) / 6) * 22)
            f = Blatt(7, 4)
            punkte(f, fisch, {"a": "#8fb0b4", "b": "#6b8d96", "e": "#1c2a33"})
            dreh = f.im.transpose(Image.FLIP_LEFT_RIGHT).rotate((40, 28, 10, -12, -30, -45)[i], Image.NEAREST, expand=True)
            bl.im.alpha_composite(dreh, (x, max(0, y - 2)))
            if i in (0, 5):
                for dx, hh in ((-3, 3), (0, 6), (4, 5), (8, 3)):
                    bl.kasten(x + dx if x + dx > 0 else 0, 30 - hh, 1, hh, c("#a9ccd6"))
        return malen
    def ringe(r):
        def malen(bl):
            bl.kasten(38 - r, 30, 2 * r - 4, 1, c("#a9ccd6"))
            bl.kasten(40 - r // 2, 31, r, 1, c("#86acba"))
        return malen
    streifen("fisch", 48, 32, [None] + [sprung(i) for i in range(6)] + [ringe(6), ringe(10)])


# ------------------------------------------------------------------ An den Häusern

def nistkasten():
    def bild(raus):
        def malen(bl):
            bl.flaeche([(0, 4), (7, 0), (14, 4)], c("#5a5236"))
            bl.kasten(2, 4, 11, 13, c("#8d8152"))
            bl.kasten(2, 4, 1, 13, c("#a39764"))
            bl.kasten(11, 4, 2, 13, c("#6f663f"))
            bl.oval(7, 9, 2.4, 2.4, c("#1d2322"))
            if raus:
                bl.kasten(7 - 2, 10 - raus, 5, raus, c("#d2b64a"))
                bl.kasten(7 - 2, 10 - raus, 5, 1, c("#4d6b7a"))
                if raus > 3:
                    bl.kasten(8, 11 - raus, 1, 1, c("#141a22"))
                    bl.kasten(10, 12 - raus, 1, 1, c("#5f5a42"))
        return malen
    streifen("nistkasten", 15, 18, [bild(r) for r in (0, 2, 4)])


def winkekatze():
    arm = [(8, 1), (9, 2), (10, 4), (9, 2), (8, 1), (8, 0)]
    def bild(i):
        def malen(bl):
            w, s, g = "#e2ddc6", "#b7b196", "#c9a93e"
            bl.oval(5, 11, 4, 4, c(w))
            bl.kasten(1, 13, 9, 2, c(s))
            bl.oval(5, 5, 3.4, 3, c(w))
            bl.kasten(1, 1, 2, 2, c(w)), bl.kasten(7, 1, 2, 2, c(w))
            bl.kasten(3, 5, 1, 1, c("#2a2f33")), bl.kasten(6, 5, 1, 1, c("#2a2f33"))
            bl.kasten(3, 8, 5, 1, c(g))
            bl.kasten(4, 11, 3, 3, c(g))
            x, y = arm[i]
            bl.linie([(8, 9), (x, y + 3)], c(w), 2)
            bl.kasten(x, y + 2, 2, 2, c(s))
        return malen
    streifen("winkekatze", 13, 15, [bild(i) for i in range(6)])


def gardine():
    """Liegt über einem Fenster: Licht, jemand schiebt den Vorhang zur Seite, schaut und ist wieder weg."""
    def bild(spalt, kopf):
        def malen(bl):
            bl.kasten(0, 0, 14, 19, c("#d0d4cf"))
            bl.kasten(1, 1, 12, 17, c("#c2a655"))
            for x in (3, 6, 9, 11):
                bl.kasten(x, 1, 1, 17, c("#ad9348"))
            if spalt:
                bl.kasten(7 - spalt, 1, spalt * 2, 17, c("#e8cf78"))
            if kopf:
                bl.oval(7, 11, 2.4, 2.6, c("#2c343c"))
                bl.kasten(4, 14, 7, 4, c("#2c343c"))
        return malen
    zu, halb, auf = bild(0, False), bild(2, False), bild(4, True)
    streifen("gardine", 14, 19, [None, zu, zu, halb, auf, auf, auf, auf, auf, halb, zu, zu])


def klingel():
    def malen(bl):
        bl.kasten(0, 0, 4, 7, c("#8f9a98"))
        bl.kasten(0, 0, 4, 1, c("#b9c2be"))
        for y in (2, 4):
            bl.kasten(1, y, 2, 1, c("#d9c67a"))
    streifen("klingel", 4, 7, [malen])


def grammophon():
    def malen(bl):
        fenster(bl, random.Random(1), 1, 1, 12, 17, "licht", "#d8d6c0")
        bl.kasten(1, 1, 12, 17, c("#e3c86c"))
        bl.kasten(2, 13, 7, 5, c("#6a5a37"))
        bl.kasten(2, 13, 7, 1, c("#8a7848"))
        bl.linie([(7, 13), (7, 9)], c("#4c4630"))
        bl.flaeche([(7, 9), (10, 3), (13, 8), (8, 10)], c("#4d6f7c"))
        bl.linie([(10, 3), (12, 8)], c("#6f97a3"))
    streifen("grammophon", 14, 20, [malen])


def brief():
    def bild(lang):
        def malen(bl):
            bl.kasten(0, 1, 8, 2, c("#c9b46a"))
            bl.kasten(1, 2, 6, 1, c("#2a3336"))
            if lang:
                bl.kasten(1, 2, 6, lang, c("#dcd9c8"))
                bl.linie([(1, 1 + lang), (6, 1 + lang)], c("#b4b09c"))
        return malen
    streifen("brief", 8, 8, [bild(6), bild(3), bild(1), bild(0)])


def blumentopf():
    def malen(bl):
        for x, y, f in ((3, 3, "#d9c04c"), (6, 1, "#7f9fc0"), (9, 4, "#d9c04c")):
            bl.linie([(6, 9), (x, y)], c("#5f8456"))
            bl.kasten(x - 1, y - 1, 3, 3, c(f))
            bl.kasten(x, y, 1, 1, c("#f0e6b4"))
        bl.flaeche([(2, 8), (10, 8), (9, 13), (3, 13)], c("#9a8a58"))
        bl.kasten(2, 8, 9, 1, c("#b7a66e"))
    streifen("blumentopf", 13, 14, [malen])


def falter():
    def bild(auf):
        def malen(bl):
            if auf:
                punkte(bl, ["aa...aa", "aba.aba", ".abkba.", "..aka..", "..a.a.."], {"a": "#e2d9a8", "b": "#b99b48", "k": "#3b3c36"})
            else:
                punkte(bl, ["..aa...", "..aba..", "..abk..", "...ak..", "...a..."], {"a": "#e2d9a8", "b": "#b99b48", "k": "#3b3c36"})
        return malen
    streifen("falter", 7, 5, [bild(False)] + [bild(i % 2 == 0) for i in range(12)] + [None])


def automat():
    kugeln = ("#c9b13c", "#5f8fa8", "#7f9a4a", "#d2c27a", "#4f8a7d")
    def bild(i):
        def malen(bl):
            z = random.Random(4 + i % 2)
            bl.kasten(1, 0, 11, 3, c("#3f6a72"))
            bl.kasten(1, 3, 11, 9, c("#c4d0cc"))
            for y in range(5 if i else 4, 12, 3):
                for x in range(1, 12, 3):
                    bl.kasten(x + z.randint(0, 1), y - z.randint(0, 1), 2, 2, c(z.choice(kugeln)))
            bl.kasten(0, 12, 13, 9, c("#4a7d86"))
            bl.kasten(0, 12, 13, 1, c("#6b9ca3"))
            bl.kasten(3, 14, 3, 3, c("#c9b46a"))
            if i in (1, 2):
                bl.kasten(4, 14, 1, 3, c("#8a7848"))
            bl.kasten(7, 15, 4, 5, c("#24333a"))
            if i >= 3:
                bl.kasten(8, {3: 15, 4: 18}.get(i, 18), 2, 2, c("#c9b13c"))
        return malen
    streifen("automat", 13, 22, [bild(i) for i in range(5)])


def zug():
    """Fährt im Schaufenster vorbei. Vorn und hinten ist der Tunnel, da ist er nicht zu sehen."""
    def bild(i):
        def malen(bl):
            bl.kasten(16, 2, 7, 5, c("#3f6a72")), bl.kasten(16, 0, 3, 3, c("#3f6a72")), bl.kasten(21, 0, 1, 2, c("#2c4a50"))
            bl.kasten(8, 3, 7, 4, c("#8a7a3c")), bl.kasten(0, 3, 7, 4, c("#6f7d86"))
            for x in (1, 5, 9, 13, 17, 21):
                bl.kasten(x, 7 - (i + x) % 2 * 0, 1, 1, c("#24333a"))
            if i % 3 == 0:
                bl.kasten(18, 0, 1, 1, c("#d9d3b4"))
        return malen
    streifen("zug", 24, 8, [None] + [bild(i) for i in range(12)] + [None])
    bl = Blatt(98, 6)
    bl.kasten(0, 0, 98, 1, c("#5f563a"))
    for x in range(3, 98, 9):
        bl.kasten(x, 1, 1, 2, c("#5f563a"))
    speichern(bl.im, ZIEL / "schiene.png")


def uhren():
    """Drei Wanduhren. Alle Pendel schwingen gleich."""
    def bild(i):
        w = math.sin(math.tau * i / 8) * .55 if i else 0
        def malen(bl):
            for k, (x, f) in enumerate(((7, "#7b6b42"), (24, "#5b6b50"), (41, "#6a5f7a"))):
                y = 5 + (k == 1)
                bl.kasten(x - 5, y - 5, 11, 19, c(f, .72))
                bl.oval(x, y, 4, 4, c("#e9e2c4"))
                bl.linie([(x, y), (x, y - 3)], c("#2a2f33"))
                bl.linie([(x, y), (x + 2, y + 1)], c("#2a2f33"))
                px, py = x + math.sin(w) * 7, y + 5 + math.cos(w) * 6
                bl.linie([(x, y + 5), (px, py)], c("#c9b46a"))
                bl.kasten(round(px) - 1, round(py) - 1, 3, 2, c("#e0cc8c"))
        return malen
    streifen("uhren", 49, 21, [bild(i) for i in range(8)])


# ------------------------------------------------------------------ Auf der Straße

def platten():
    def bild(links, rechts):
        def malen(bl):
            bl.flaeche([(0, 2 - links), (13, 2 - rechts), (13, 5 - rechts), (0, 5 - links)], c("#71807f"))
            bl.linie([(0, 2 - links), (13, 2 - rechts)], c("#97a39c"))
        return malen
    streifen("platte", 14, 6, [bild(1, 1), bild(0, 2), bild(2, 0), bild(0, 1)])
    ziffern = {1: [".#.", "##.", ".#.", ".#.", "###"], 2: ["##.", "..#", ".#.", "#..", "###"], 3: ["##.", "..#", ".#.", "..#", "##."],
               4: ["#.#", "#.#", "###", "..#", "..#"], 5: ["###", "#..", "##.", "..#", "##."], 6: [".##", "#..", "###", "#.#", "###"]}
    bl = Blatt(14 * 6, 14)
    z = random.Random(8)
    for n in range(6):
        x = n * 14
        for y, zeile in enumerate(ziffern[n + 1]):
            for q, p in enumerate(zeile):
                if p == "#":
                    bl.kasten(x + 5 + q, 4 + y, 1, 1, c("#aab3a6", z.uniform(.8, 1.05)))
        for y in range(1, 13):
            if z.random() < .8:
                bl.kasten(x, y, 1, 1, c("#8f998f", z.uniform(.7, 1)))
        for q in range(x, x + 14):
            if z.random() < .8:
                bl.kasten(q, 12, 1, 1, c("#8f998f", z.uniform(.7, 1)))
    for y in range(1, 13):
        if z.random() < .8:
            bl.kasten(83, y, 1, 1, c("#8f998f", z.uniform(.7, 1)))
    speichern(bl.im, ZIEL / "kreidezahlen.png")


def schach():
    def bild(i):
        def malen(bl):
            for x in (1, 37):
                bl.kasten(x, 13, 9, 2, c("#8a8455")), bl.kasten(x + 1, 15, 1, 7, c("#5f5a3a")), bl.kasten(x + 7, 15, 1, 7, c("#5f5a3a"))
            bl.kasten(12, 9, 23, 3, c("#8f9b98"))
            for x in range(12, 35, 2):
                bl.kasten(x, 9, 1, 1, c("#46565c"))
            bl.kasten(22, 12, 3, 8, c("#6d7a7a")), bl.kasten(18, 20, 11, 2, c("#5f6b6d"))
            for x, h, f in ((13, 3, "#d9d3b4"), (16, 2, "#d9d3b4"), (19, 4, "#d9d3b4"), (30, 3, "#2f3a42"), (33, 4, "#2f3a42"), (28, 2, "#2f3a42")):
                bl.kasten(x, 9 - h, 1, h, c(f)), bl.kasten(x - (x % 2), 8, 2, 1, c(f))
            w = "#d9d3b4"
            if i == 0:
                bl.kasten(22, 8, 5, 1, c(w)), bl.kasten(26, 7, 1, 2, c(w))
            elif i == 1:
                bl.linie([(23, 8), (26, 5)], c(w))
            else:
                bl.kasten(24, 4, 1, 5, c(w)), bl.kasten(23, 5, 3, 1, c(w)), bl.kasten(23, 8, 3, 1, c(w))
        return malen
    streifen("schach", 47, 22, [bild(i) for i in range(3)])


def schnecke():
    def bild(raus):
        def malen(bl):
            bl.oval(6, 3, 3, 2.6, c("#a08d52"))
            bl.kasten(5, 2, 2, 2, c("#776737"))
            bl.kasten(6, 3, 1, 1, c("#c4b27a"))
            if raus:
                bl.kasten(3 - raus, 5, 7 + raus, 1, c("#8f9a76"))
                bl.kasten(3 - raus, 4, 2, 1, c("#8f9a76"))
                if raus > 1:
                    bl.kasten(3 - raus, 2, 1, 2, c("#8f9a76"))
        return malen
    streifen("schnecke", 11, 6, [bild(3), bild(2), bild(1), bild(0)])


def gully():
    def bild(l, r):
        def malen(bl):
            bl.flaeche([(0, 2 - l), (17, 2 - r), (17, 4 - r), (0, 4 - l)], c("#4d5a60"))
            bl.linie([(0, 2 - l), (17, 2 - r)], c("#7b8a8f"))
            for x in range(3, 16, 4):
                bl.kasten(x, 2 - (l + r) // 2, 2, 1, c("#2b353a"))
        return malen
    streifen("gully", 18, 5, [bild(0, 0), bild(0, 2), bild(1, 0), bild(0, 0)])


def fahrrad():
    def bild(i):
        def malen(bl):
            for x in (8, 31):
                bl.oval(x, 18, 7, 7, c("#38444c"))
                bl.oval(x, 18, 5.6, 5.6, LEER)
                for w in range(6):
                    a = w * math.pi / 6 + .3
                    bl.linie([(x - math.cos(a) * 5, 18 - math.sin(a) * 5), (x + math.cos(a) * 5, 18 + math.sin(a) * 5)], c("#7d8a8a", .8))
                bl.kasten(x - 1, 17, 2, 2, c("#38444c"))
            r = c("#3f8f8a")
            for p in ([(8, 18), (15, 8), (28, 8)], [(15, 8), (19, 18), (28, 8)], [(8, 18), (19, 18)], [(31, 18), (27, 4)]):
                bl.linie(p, r)
            bl.kasten(12, 5, 6, 2, c("#6a5a37")), bl.linie([(14, 7), (15, 9)], c("#38444c"))
            bl.linie([(27, 4), (24, 3)], c("#38444c")), bl.kasten(23, 2, 3, 2, c("#6a5a37"))
            bl.kasten(27, 2 if i in (1, 3) else 1, 3, 2, c("#e0cc8c" if i else "#b99f55"))
            if i in (1, 2):
                bl.kasten(31, 0, 1, 1, c("#f0e6b4"))
        return malen
    streifen("fahrrad", 40, 26, [bild(i) for i in range(5)])


def laub():
    z = random.Random(12)
    blaetter = [(z.gauss(0, 7), abs(z.gauss(0, 2.4)), z.choice(("#b99b48", "#8f8a4a", "#a5853a", "#6f8450", "#c9b061")),
                 z.uniform(4, 34), z.uniform(8, 26), z.random() * 6) for _ in range(46)]
    def bild(t):
        def malen(bl):
            for x0, h0, f, vx, vy, ph in blaetter:
                h = max(0, h0 * (1 - min(1, t * 1.6)) + vy * 4 * t * (1 - t) * (1 if t < 1 else 0))
                x = 24 + x0 + vx * t + math.sin(ph + t * 7) * 2 * t
                y = 27 - h
                bl.kasten(round(x), round(y), 2, 1, c(f))
                if int(ph * 3) % 2 and 0 < t < 1:
                    bl.kasten(round(x), round(y) - 1, 1, 1, c(f, 1.1))
        return malen
    streifen("laub", 74, 28, [bild(t) for t in (0, .12, .26, .42, .58, .74, .88, 1)])


def maus():
    def bild(i):
        def malen(bl):
            bl.oval(5, 2.6, 3, 1.8, c("#7d7a72"))
            bl.kasten(1, 3, 2, 1, c("#8d8a80")), bl.kasten(2, 1, 1, 1, c("#a5a196")), bl.kasten(2, 2, 1, 1, c("#1c2228"))
            bl.linie([(8, 3), (11, 2 + i % 2)], c("#97938a"))
            for x in ((3, 6) if i % 2 else (4, 7)):
                bl.kasten(x, 4, 1, 1, c("#5f5c55"))
        return malen
    streifen("maus", 12, 5, [bild(i) for i in range(7)] + [None])
    def loch(bl):
        bl.oval(4, 4, 3.6, 4, c("#1a2126"))
        bl.kasten(0, 5, 9, 2, c("#1a2126"))
    streifen("mauseloch", 9, 7, [loch])


def apfel():
    def bild(i):
        def malen(bl):
            bl.oval(3, 3, 2.6, 2.6, c("#a9b04a"))
            x, y = ((3, 0), (5, 2), (3, 5), (0, 3))[i % 4]
            bl.kasten(x, y, 1, 1, c("#5f5a3a"))
            bl.kasten(2, 2, 1, 1, c("#dcdc8a"))
        return malen
    streifen("apfel", 7, 7, [bild(i) for i in range(6)])


def boot():
    def bild(i):
        def malen(bl):
            y = i % 2
            bl.flaeche([(0, 5 + y), (11, 5 + y), (9, 8 + y), (2, 8 + y)], c("#dcd9c8"))
            bl.flaeche([(5, 0 + y), (9, 5 + y), (2, 5 + y)], c("#eceadb"))
            bl.linie([(5, 0 + y), (5, 5 + y)], c("#b4b09c"))
        return malen
    streifen("boot", 12, 10, [bild(i) for i in range(6)])


def pfuetze():
    def bild(i):
        def malen(bl):
            bl.kasten(8, 11, 26, 2, c("#5f8296")), bl.kasten(5, 12, 32, 1, c("#527286"))
            bl.kasten(13, 11, 7, 1, c("#c3b87a")), bl.kasten(24, 11, 4, 1, c("#9dbcc6"))
            if i:
                for dx, hoch in ((-9, 4), (-5, 8), (-1, 5), (3, 9), (8, 6), (11, 3)):
                    y = 11 - int(hoch * math.sin(math.pi * i / 5))
                    bl.kasten(21 + dx + (dx * i) // 5, y, 1, 2 if i < 3 else 1, c("#a9ccd6"))
        return malen
    streifen("pfuetze", 42, 13, [bild(i) for i in range(5)])


def napf():
    def bild(k):
        def malen(bl):
            bl.flaeche([(1, 2 - k % 2), (12, 2 - (k == 2)), (13, 6), (0, 6)], c("#5b86a0"))
            bl.kasten(1, 2 - k % 2, 12, 1, c("#dcdcd0"))
            bl.kasten(3, 2 - k % 2, 8, 1, c("#a9ccd6"))
        return malen
    streifen("napf", 14, 7, [bild(k) for k in (0, 1, 2, 1, 0)])


def dinge():
    """Was die Leute in der Hand haben, einzeln. Die Farben sind die aus figuren.py."""
    from gemeinsam import GRAFIK, speichern
    from gebaeude import Blatt

    def ding(name, b, h, malen):
        bl = Blatt(b, h)
        malen(bl)
        speichern(bl.im, GRAFIK / "stadt" / "ding" / f"{name}.png")

    def besen(bl):
        bl.kasten(0, 2, 24, 1, c("#8a7a55"))
        bl.flaeche([(24, 1), (29, 0), (29, 5), (24, 4)], c("#a8955a"))
        bl.kasten(24, 1, 1, 4, c("#a8955a", .75))

    def beutel(farbe):
        def malen(bl):
            bl.linie([(1, 3), (3, 0), (4, 0), (6, 3)], c(farbe, .8), 1)
            bl.kasten(0, 3, 8, 6, c(farbe))
            bl.kasten(0, 8, 8, 1, c(farbe, .75))
        return malen

    def koffer(bl):
        bl.kasten(3, 0, 4, 1, c("#6d5f42", .7)), bl.kasten(0, 1, 10, 7, c("#6d5f42"))
        bl.kasten(0, 7, 10, 1, c("#6d5f42", .7)), bl.kasten(2, 1, 1, 6, c("#6d5f42", 1.3)), bl.kasten(7, 1, 1, 6, c("#6d5f42", 1.3))

    def zeitung(bl):
        bl.kasten(0, 0, 11, 8, c("#cfd3cc")), bl.kasten(5, 0, 1, 8, c("#9aa29c"))
        for y in (2, 4, 6):
            bl.kasten(1, y, 3, 1, c("#9aa29c")), bl.kasten(7, y, 3, 1, c("#9aa29c"))

    def kiste(bl):
        for x in (1, 4, 7):
            bl.kasten(x, 0, 3, 3, c("#c9b13c")), bl.kasten(x, 0, 1, 1, c("#c9b13c", 1.3))
        bl.kasten(0, 2, 11, 6, c("#8f7a4e")), bl.kasten(0, 4, 11, 1, c("#8f7a4e", .75))

    def stock(bl):
        bl.kasten(1, 1, 20, 1, c("#7d6d4a")), bl.kasten(0, 0, 3, 2, c("#7d6d4a", 1.2))

    def ballon(bl):
        bl.oval(4, 5, 3.6, 4.4, c("#d9b63f")), bl.kasten(2, 2, 2, 2, c("#efd987")), bl.kasten(4, 10, 1, 13, c("#aab2b4"))

    ding("besen", 30, 6, besen), ding("tasche", 8, 9, beutel("#9a8450")), ding("korb", 8, 9, beutel("#8a7a4a"))
    ding("koffer", 10, 8, koffer), ding("zeitung", 11, 8, zeitung), ding("kiste", 11, 8, kiste)
    ding("stock", 21, 2, stock), ding("ballon", 9, 23, ballon)


if __name__ == "__main__":
    for malen in (kanal, nistkasten, winkekatze, gardine, klingel, grammophon, brief, blumentopf, falter, automat, zug,
                  uhren, platten, schach, schnecke, gully, fahrrad, laub, maus, apfel, boot, pfuetze, napf, dinge):
        malen()
