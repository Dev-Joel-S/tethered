"""Zeichnet das Viertel hinter der Terrasse. Alles ist fertig und noch nie benutzt, deshalb sind die Farben hier
kräftiger als in der Stadt. Kein Rot, das gehört dem Faden.
"""
import math
import random

import numpy as np
from PIL import Image

from gebaeude import Blatt, c, haus, schattieren
from gemeinsam import GRAFIK, entroeten, speichern
from landschaft import BODEN, Ebene, busch, g, huegel

ZIEL = GRAFIK / "neubau"
FOLIE, FOLIE_HELL = "#a9bcc0", "#d3dfdd"
HOLZ, HOLZ_DUNKEL = "#b89f62", "#94804e"
STAHL = "#6b7d88"
SEIL = "#b8b08a"


def streifen(name, b, h, bilder, schatten=False):
    aus = Image.new("RGBA", (b * len(bilder), h), (0, 0, 0, 0))
    for i, malen in enumerate(bilder):
        bl = Blatt(b, h)
        malen(bl)
        aus.paste(schattieren(bl.im, 1.04, .86) if schatten else bl.im, (i * b, 0))
    speichern(entroeten(aus), ZIEL / f"{name}.png")


def bild(name, b, h, malen, schatten=True):
    streifen(name, b, h, [malen], schatten)


# ------------------------------------------------------------------ Ebenen

def kran(e, x, hoch, arm, ton):
    e.kasten(x, BODEN - hoch, 4, hoch, g(ton))
    for y in range(BODEN - hoch, BODEN, 8):
        e.linie([(x, y), (x + 3, y + 7)], g(ton * 1.12))
    e.kasten(x - arm * .3, BODEN - hoch - 4, arm * 1.3, 3, g(ton))
    e.linie([(x + 2, BODEN - hoch - 16), (x - arm * .3, BODEN - hoch - 4)], g(ton))
    e.linie([(x + 2, BODEN - hoch - 16), (x + arm * .9, BODEN - hoch - 4)], g(ton))
    e.kasten(x, BODEN - hoch - 16, 4, 13, g(ton))
    e.kasten(x - arm * .3, BODEN - hoch - 2, 9, 9, g(ton * .95))
    haken = x + arm * .7
    e.linie([(haken, BODEN - hoch - 3), (haken, BODEN - hoch * .42)], g(ton * 1.05))
    e.kasten(haken - 1, BODEN - hoch * .42, 3, 4, g(ton))


def rohbau_fern(e, z, x, b, h, ton):
    """Stockwerke ohne Wände."""
    for y in range(BODEN - h, BODEN, 20):
        e.kasten(x, y, b, 4, g(ton))
        for k in range(0, b, 17):
            if z.random() < .86:
                e.kasten(x + k, y + 3, 3, 18, g(ton * .97))


def ebenen():
    z = random.Random(88)
    e = Ebene(1100)
    huegel(e, z, 10, 6, g(1), (1, 2, 3))
    for x, h, arm in ((190, 120, 74), (640, 92, 58), (905, 138, 84)):
        kran(e, x, h, arm, .93)
    for x, b, h in ((270, 70, 58), (700, 88, 42), (990, 60, 70)):
        rohbau_fern(e, z, x, b, h, .95)
    speichern(e.fertig(), ZIEL / "fern.png")
    e = Ebene(1480)
    huegel(e, z, 2, 2, g(1))
    x = 20
    while x < 1400:
        b, h = z.randint(56, 88), z.randint(76, 132)
        if z.random() < .34:
            rohbau_fern(e, z, x, b, h // 20 * 20, .92)
        else:
            e.kasten(x, BODEN - h, b, h + 40, g(1))
            e.flaeche([(x - 2, BODEN - h + 1), (x + b / 2, BODEN - h - b * .36), (x + b + 2, BODEN - h + 1)], g(.95))
            for wy in range(BODEN - h + 9, BODEN - 12, 19):
                for wx in range(x + 8, x + b - 9, 15):
                    e.kasten(wx, wy, 6, 9, g(.84))
        x += b + z.choice((4, 10, 36, 60))
    speichern(e.fertig(), ZIEL / "mitte.png")
    e = Ebene(1900)
    for x in (210, 980, 1500):                                     # Absperrung mit Latten, ganz vorn
        for k in (0, 74):
            e.kasten(x + k, BODEN + 22, 6, 90, g(1))
        e.kasten(x - 8, BODEN + 28, 96, 9, g(1))
    for x in (560, 1290):
        for k in range(5):                                         # Säcke, übereinander geworfen
            e.oval(x + 20 + k % 2 * 14 + k * 5, BODEN + 66 - k * 7, 34 - k * 3, 9, g(1))
        e.kasten(x - 13, BODEN + 66, 66, 60, g(1))
    speichern(e.fertig(), ZIEL / "vorn.png")
    e = Ebene(700)                                                 # offenes Land dahinter
    huegel(e, z, 26, 9, g(1), (1, 2, 4))
    speichern(e.fertig(), ZIEL / "weite.png")
    e = Ebene(520)
    huegel(e, z, 6, 5, g(1), (1, 3, 5))
    for _ in range(26):
        busch(e, z, z.uniform(0, 520), z.uniform(12, 34), z.uniform(5, 12), g(z.uniform(.94, 1)), BODEN - 3)
    a = np.asarray(e.fertig()).astype(float)
    a[..., :3] *= (.38, .52, .38)
    speichern(Image.fromarray(a.astype("uint8"), "RGBA"), ZIEL / "wiese.png")


# ------------------------------------------------------------------ Häuser und was davor steht

def haeuser():
    n = ("neu",)
    weiss = "#eef0e4"
    haus("neubau/haus1", 142, 188, "#d9c03e", "#3f6f8a", 102, 3, 3, n, "walm", None, (0, "#2f8f86"), rahmen=weiss, sockel="#8d9896")
    haus("neubau/haus2", 116, 196, "#4a8fd0", "#3f5f7d", 105, 2, 3, n, "giebel", "#e6e2c8", (1, "#d2b63a"), rahmen=weiss, sockel="#8d9896")
    haus("neubau/haus3", 168, 182, "#6cb356", "#4b6f7f", 109, 4, 3, n, "walm", None, (3, "#3a68a8"), 0, ("#3a86c0", False), rahmen=weiss, sockel="#8d9896")
    haus("neubau/haus4", 124, 200, "#3fada2", "#46617f", 113, 2, 3, n, "giebel", "#e0dc9c", (0, "#6a62b4"), rahmen=weiss, sockel="#8d9896")
    haus("neubau/haus5", 132, 178, "#8577c9", "#3f5876", 123, 3, 2, n, "walm", "#cfe0b0", (1, "#d2b63a"), rahmen=weiss, sockel="#8d9896")


def moebel():
    z = random.Random(12)

    def lampe(stand):
        def malen(bl):
            bl.kasten(10, 20, 3, 92, c("#4d6a7c"))
            bl.kasten(8, 102, 7, 10, c("#3d5768"))
            bl.kasten(6, 20, 12, 2, c("#3d5768"))
            bl.kasten(8, 5, 7, 2, c("#3d5768"))
            if stand == 2:
                bl.linie([(6, 19), (8, 11), (10, 19)], c("#8ea6b0"))
                bl.linie([(15, 19), (17, 13)], c("#8ea6b0"))
                return
            bl.oval(11.5, 14, 6, 7, c("#f3e2a4" if stand else "#8fa9b4"))
            bl.oval(11.5, 14, 3, 4, c("#fdf6d2" if stand else "#abc1c8"))
        return malen
    streifen("lampe", 24, 112, [lampe(0), lampe(1), lampe(2)])

    def bank(bl):                                                  # noch in Folie
        bl.kasten(3, 6, 42, 12, c(FOLIE, .92))
        for y in (7, 12):
            bl.kasten(4, y, 40, 2, c("#a9a566", .95))
        for x in range(6, 44, 7):
            bl.linie([(x, 6), (x - 4, 17)], c(FOLIE_HELL))
        bl.kasten(1, 16, 46, 3, c(FOLIE_HELL, .95))
        for x in (5, 40):
            bl.kasten(x, 18, 2, 7, c("#4d6a7c"))
        bl.kasten(20, 5, 8, 14, c("#e2dfc4"))
        bl.linie([(22, 9), (26, 9)], c("#9aa39a"))
    bild("bank", 48, 25, bank)

    def baum(bl):                                                  # frisch gepflanzt, mit Stützen
        for x0, x1 in ((14, 28), (56, 42)):
            bl.linie([(x0, 107), (x1, 62)], c(HOLZ), 2)
        bl.kasten(24, 66, 22, 3, c("#d9d2a6"))
        bl.linie([(35, 108), (35, 46)], c("#6e7a58"), 3)
        bl.kasten(33, 74, 5, 28, c("#c9bd8c"))
        for k in range(75, 101, 4):
            bl.linie([(33, k), (37, k + 2)], c("#a89c6e"))
        for _ in range(9):
            bl.oval(35 + z.gauss(0, 8), 34 + z.gauss(0, 9), z.uniform(6, 10), z.uniform(6, 9), c("#6fb858", z.uniform(.8, 1.1)))
        for _ in range(26):
            bl.linie([(q := 35 + z.gauss(0, 9), w := 32 + z.gauss(0, 9)), (q + 2, w)], c("#a4d47e"))
    bild("baum", 70, 108, baum, False)

    def blatt(k):
        def malen(bl):
            if k < 0:
                return
            x, y = 9 + 7 * math.sin(k * 1.1), 3 + k * 8
            y = min(y, 75)
            bl.linie([(x, y), (x + 2, y + (1 if k % 2 else 0))], c("#a4d47e"))
            bl.linie([(x, y + 1), (x + 1, y + 1)], c("#6fb858"))
        return malen
    streifen("blatt", 20, 78, [blatt(k - 1) for k in range(11)])

    def brunnen(stand):
        def malen(bl):
            bl.flaeche([(4, 48), (106, 48), (98, 66), (12, 66)], c("#aab9ba"))
            bl.kasten(0, 44, 110, 5, c("#cbd8d5"))
            bl.kasten(6, 46, 98, 2, c("#4f9cc4") if stand >= 4 else c("#83918f"))
            bl.kasten(50, 14, 10, 32, c("#aab9ba"))
            bl.flaeche([(32, 18), (78, 18), (66, 27), (44, 27)], c("#bccac8"))
            bl.oval(55, 9, 6, 6, c("#cbd8d5"))
            bl.oval(101, 57, 4, 4, c("#c9b454"))                   # das Rad am Ventil
            bl.linie([(98, 57), (104, 57)] if stand % 2 == 0 else [(101, 54), (101, 60)], c("#8f7f38"))
            if stand >= 1:
                bl.linie([(55, 9), (55, 4 if stand > 1 else 6)], c("#9fd2e6"), 2)
            if stand >= 3:
                bl.kasten(33, 17, 44, 1, c("#7fbcd8"))
                for x in (34, 40, 70, 76):
                    ende = 45 if stand >= 4 else 30
                    w = (-3 if x < 55 else 3) * (ende - 20) / 25
                    bl.linie([(x, 20), (x + w, ende)], c("#9fd2e6"))
                    if stand >= 4:
                        yy = 24 + (stand * 6 + x) % 18
                        bl.kasten(int(x + (-3 if x < 55 else 3) * (yy - 20) / 25), yy, 1, 3, c("#e2f4f8"))
        return malen
    streifen("brunnen", 110, 66, [brunnen(k) for k in range(7)], True)

    def kasten(stand):
        def malen(bl):
            bl.kasten(1, 3, 20, 31, c("#5d8794"))
            bl.kasten(0, 1, 22, 3, c("#719eac"))
            bl.kasten(2, 34, 18, 3, c("#46646e"))
            if stand == 0:
                bl.kasten(10, 4, 1, 29, c("#46646e"))
                bl.kasten(12, 17, 2, 3, c("#d5cf9a"))
                bl.flaeche([(5, 11), (8, 11), (6, 15), (9, 15), (4, 22), (6, 16), (3, 16)], c("#e0cc58"))
                return
            bl.kasten(3, 5, 16, 27, c("#22333b"))
            bl.kasten(5, 9, 12, 9, c("#3d5560"))
            hebel = {1: 21, 2: 16, 3: 10}[stand]
            bl.linie([(11, 22), (11, hebel)], c("#d8d6c4"), 2)
            bl.kasten(9, hebel - 1, 5, 3, c("#dcc23c"))
            for k in range(3):
                bl.kasten(6 + k * 4, 27, 2, 2, c("#8fd48a" if stand == 3 else "#46646e"))
        return malen
    streifen("schaltkasten", 22, 37, [kasten(k) for k in range(4)])

    def klingel(gedrueckt):
        def malen(bl):
            bl.kasten(0, 0, 9, 12, c("#c9d2cf"))
            for y in (2, 5, 8):
                bl.kasten(1, y, 4, 2, c("#f4f4ea"))                # Namensschilder, alle leer
                bl.kasten(6, y, 2, 2, c("#8a979a" if not (gedrueckt and y == 5) else "#e6cf66"))
        return malen
    streifen("klingel", 9, 12, [klingel(0), klingel(1), klingel(1)])

    def briefkasten(offen):
        def malen(bl):
            bl.kasten(6, 14, 2, 22, c("#4d6a7c"))
            bl.kasten(1, 3, 12, 12, c("#e0c84a"))
            bl.kasten(1, 1, 12, 3, c("#c6ae38"))
            if offen:
                bl.kasten(3, 6, 8, 3, c("#22333b"))
                bl.linie([(2, 5), (11, 5)], c("#f0dc78"))
            else:
                bl.linie([(3, 7), (10, 7)], c("#8f7f38"))
        return malen
    streifen("briefkasten", 14, 36, [briefkasten(0), briefkasten(1), briefkasten(1)])

    def tonne(bl):
        bl.kasten(2, 5, 16, 22, c("#4a9a8c"))
        bl.kasten(0, 3, 20, 4, c("#3b8276"))
        bl.kasten(7, 0, 6, 3, c("#3b8276"))
        for x in (6, 10, 14):
            bl.linie([(x, 9), (x, 24)], c("#3b8276"))
        bl.kasten(5, 11, 9, 7, c("#eef0e4"))
    bild("tonne", 20, 28, tonne)

    def schild(bl):                                                # Straßenschild ohne Namen
        bl.kasten(20, 10, 3, 72, c("#4d6a7c"))
        bl.kasten(0, 4, 44, 13, c("#3a78b4"))
        bl.kasten(1, 5, 42, 11, c("#eef0e4"))
        bl.kasten(2, 6, 40, 9, c("#4a8fd0"))
    bild("schild", 44, 82, schild)

    def schaufenster(k):
        def malen(bl):                                             # leeres Preisschild an einem Faden Garn
            weg = (0, 2, -2, 1)[k]
            bl.linie([(9, 0), (9 + weg / 2, 8)], c("#d9dccb"))
            bl.kasten(4 + weg, 8, 11, 8, c("#f4f4ea"))
            bl.kasten(4 + weg, 15, 11, 1, c("#b9c0b4"))
        return malen
    streifen("preisschild", 19, 16, [schaufenster(k) for k in (0, 1, 2, 3)])

    def schaukel(bl):
        for x0, x1 in ((4, 14), (24, 14), (46, 56), (66, 56)):
            bl.linie([(x0, 77), (x1, 3)], c("#4a8fd0"), 2)
        bl.linie([(10, 3), (60, 3)], c("#dcc23c"), 3)
    bild("schaukel", 70, 78, schaukel, False)

    def schaukelbrett(k):
        def malen(bl):
            if k == 0:                                             # hochgebunden, noch nie benutzt
                bl.linie([(16, 0), (16, 26)], c("#8ea6b0"))
                bl.linie([(28, 0), (28, 26)], c("#8ea6b0"))
                bl.kasten(13, 25, 18, 3, c("#d9c06a"))
                bl.linie([(16, 20), (28, 20)], c("#eef0e4"), 2)
                return
            w = (0, .32, .5, .32, 0, -.3, -.42, -.28, 0, .2, .28, .16, 0, -.12, -.16, -.08, 0)[min(k, 16)]
            l = 50
            dx, dy = math.sin(w) * l, math.cos(w) * l
            for x in (16, 28):
                bl.linie([(x, 0), (x + dx, dy)], c("#8ea6b0"))
            bl.linie([(13 + dx, dy + 1 - w * 6), (30 + dx, dy + 1 + w * 6 * -1)], c("#d9c06a"), 3)
        return malen
    streifen("schaukelbrett", 58, 56, [schaukelbrett(k) for k in range(18)])


# ------------------------------------------------------------------ Baustelle

def baustelle():
    z = random.Random(31)

    def stein(bl):
        bl.kasten(0, 0, 10, 8, c("#c8c2a4"))
        bl.kasten(0, 0, 10, 1, c("#e2ddc2"))
        bl.kasten(0, 7, 10, 1, c("#a39d82"))
        bl.kasten(3, 3, 4, 2, c("#a39d82"))
    bild("stein", 10, 8, stein, False)

    def korb(bl):
        bl.flaeche([(0, 0), (23, 0), (20, 17), (3, 17)], c(STAHL))
        bl.kasten(0, 0, 24, 2, c("#8fa3ae"))
        for y in (6, 11):
            bl.linie([(2, y), (21, y)], c("#50616b"))
        for x in (7, 12, 17):
            bl.linie([(x, 3), (x, 16)], c("#50616b"))
    bild("korb", 24, 18, korb, False)

    def buehne(bl):
        bl.kasten(0, 0, 44, 4, c(HOLZ))
        for x in range(0, 44, 9):
            bl.kasten(x, 0, 1, 4, c(HOLZ_DUNKEL))
        bl.kasten(0, 4, 44, 2, c(STAHL))
        bl.linie([(20, 6), (20, 9), (23, 9)], c("#8fa3ae"))
    bild("buehne", 44, 10, buehne, False)

    def turm(bl):                                                  # Gerüst um den Aufzug, oben die Rolle
        for x in (2, 60):
            bl.kasten(x, 6, 2, 194, c(STAHL))
        for y in range(12, 196, 46):
            bl.kasten(2, y, 60, 1, c("#50616b"))
            bl.linie([(3, y), (60, y + 45)], c("#50616b"))
        bl.kasten(-2, 4, 100, 3, c("#8fa3ae"))
        bl.oval(32, 8, 4, 4, c("#dcc23c"))
        bl.oval(32, 8, 1.5, 1.5, c("#50616b"))
    bild("turm", 64, 200, turm, False)

    def galgen(bl):                                                # Ausleger mit der zweiten Rolle
        bl.kasten(0, 4, 48, 3, c("#8fa3ae"))
        bl.linie([(46, 26), (24, 6)], c(STAHL), 2)
        bl.oval(5, 8, 4, 4, c("#dcc23c"))
        bl.oval(5, 8, 1.5, 1.5, c("#50616b"))
    bild("galgen", 48, 28, galgen, False)

    def rampe(bl):
        bl.flaeche([(0, 44), (66, 0), (130, 0), (130, 6), (68, 6), (8, 46), (0, 46)], c(HOLZ))
        bl.linie([(0, 44), (66, 0), (130, 0)], c("#d6bf80"))
        for k in range(1, 8):
            x = k * 8.5
            bl.linie([(x, 44 - x * .66), (x + 3, 47 - x * .66)], c(HOLZ_DUNKEL))
        for x in (40, 70, 98, 126):
            oben = 7 if x > 66 else 44 - x * .66 + 6
            bl.kasten(x, oben, 2, 46 - oben, c(STAHL))
        for x in (70, 98):
            bl.linie([(x, 8), (x + 28, 45)], c("#50616b"))
            bl.linie([(x + 28, 8), (x, 45)], c("#50616b"))
    bild("rampe", 130, 46, rampe, False)

    def rohbau(bl):
        """Mauer mit leeren Fensteröffnungen, obendrauf stehen erst ein paar Reihen."""
        b, h = 388, 190
        oben = 62
        for y in range(oben, h, 8):
            ver = (y // 8 % 2) * 8
            for x in range(-ver, b, 16):
                l, r = max(0, x), min(b, x + 15)
                if r > l:
                    bl.kasten(l, y, r - l, 7, c("#c3bd9e", z.uniform(.9, 1.05)))
        bl.kasten(0, oben, b, 5, c("#d8d6c4"))
        for x in range(34, b - 40, 62):
            bl.kasten(x, oben + 30, 28, 40, c("#1f2c36"))
            bl.kasten(x - 3, oben + 26, 34, 4, c("#d8d6c4"))
            bl.kasten(x, oben + 70, 28, 2, c("#d8d6c4"))
            if z.random() < .5:
                bl.linie([(x + 2, oben + 69), (x + 24, oben + 31)], c(HOLZ, .7), 2)
        for x0, x1, reihen in ((26, 88, 2), (300, 372, 3)):        # angefangene Wände auf dem Dach, hinten
            for k in range(reihen):
                for x in range(x0 + (k % 2) * 8, x1 - k * 7, 16):
                    bl.kasten(x, oben - 8 - k * 8, 15, 7, c("#aaa587", z.uniform(.9, 1.05)))
        for x in (168, 236):                                       # ein Türrahmen, noch ohne Wand
            bl.kasten(x, oben - 52, 4, 52, c(HOLZ))
        bl.kasten(166, oben - 55, 76, 4, c(HOLZ))
        bl.linie([(172, oben - 30), (186, oben - 51)], c(HOLZ_DUNKEL), 2)
        bl.linie([(235, oben - 30), (221, oben - 51)], c(HOLZ_DUNKEL), 2)
    bild("rohbau", 388, 190, rohbau, False)

    def stufen(bl):
        """Steinpaletten, über die es wieder hinuntergeht."""
        for x, y, b in ((0, 0, 52), (52, 44, 52)):
            for yy in range(y, 128, 9):
                for xx in range(x + 1, x + b - 1, 10):
                    bl.kasten(xx, yy + 1, 9, 8, c("#c8c2a4", z.uniform(.88, 1.05)))
            bl.kasten(x, y, b, 1, c("#e2ddc2"))
            for yy in range(y + 40, 126, 44):
                bl.kasten(x, yy, b, 4, c(HOLZ))
        bl.kasten(0, 124, 104, 4, c(HOLZ_DUNKEL))
    bild("stufen", 104, 128, stufen, True)

    def pflaster(bl):
        for k in range(4):
            for x in range(0, 44 - k * 5, 9):
                bl.kasten(2 + k * 2 + x, 24 - k * 6, 8, 5, c("#a9b4b4", z.uniform(.88, 1.06)))
        bl.kasten(0, 30, 48, 3, c(HOLZ))
        bl.kasten(4, 33, 5, 3, c(HOLZ_DUNKEL))
        bl.kasten(38, 33, 5, 3, c(HOLZ_DUNKEL))
    bild("pflaster", 48, 36, pflaster)

    def sand(bl):
        bl.flaeche([(0, 30), (14, 15), (30, 3), (38, 1), (50, 8), (66, 20), (78, 30)], c("#d9cc94"))
        for _ in range(60):
            x = z.uniform(6, 70)
            bl.linie([(x, z.uniform(18, 29)), (x + 2, z.uniform(18, 29))], c("#c2b47c"))
        bl.linie([(48, 9), (62, -16)], c(HOLZ), 2)
    bild("sand", 78, 30, sand)

    def karre(bl):
        bl.flaeche([(6, 6), (34, 6), (29, 18), (13, 18)], c("#4a9a8c"))
        bl.linie([(28, 16), (48, 11)], c(STAHL), 2)
        bl.linie([(28, 18), (32, 26)], c(STAHL), 2)
        bl.oval(11, 22, 4, 4, c("#33444c"))
        bl.oval(11, 22, 1.5, 1.5, c("#c9d2cf"))
    bild("karre", 50, 27, karre)

    def eimer(k):
        def malen(bl):
            bl.linie([(3, 5), (7, 0), (11, 5)], c("#8ea6b0"))
            bl.flaeche([(2, 5), (12, 5), (11, 15), (3, 15)], c("#3a86c0"))
            bl.kasten(1, 4, 13, 2, c("#6fb0dc"))
            if k:
                bl.kasten(6, 2 - (k == 2), 3, 3, c("#7fbcd8"))
        return malen
    streifen("eimer", 15, 16, [eimer(0), eimer(1), eimer(2)])

    def pflock(bl):
        bl.kasten(1, 0, 2, 18, c(HOLZ))
        bl.kasten(0, 0, 4, 3, c("#eef0e4"))
    bild("pflock", 4, 18, pflock, False)

    def bord(bl):                                                  # hier hört das Pflaster auf
        for x in range(0, 60, 14):
            bl.kasten(x, 0, 13 if x < 42 else 9, 5, c("#b4bfbe", 1 - x / 400))
        bl.kasten(64, 2, 9, 5, c("#a9b4b4"))
        bl.kasten(80, 4, 9, 4, c("#a0abab"))
    bild("bord", 92, 8, bord, False)

    def gras(bl):
        for x in range(0, 46):
            h = 2 + abs(math.sin(x * .7) * 3) + z.random() * 4
            bl.linie([(x, 16), (x + z.choice((-1, 0, 1)), 16 - h)], c("#7fbf5c", z.uniform(.75, 1.1)))
        for x, y in ((8, 5), (21, 3), (36, 6)):
            bl.linie([(x, 15), (x, y)], c("#5f9a4a"))
            bl.kasten(x - 1, y - 1, 3, 2, c("#e6dc6a"))
    bild("gras", 46, 17, gras, False)


def wohnung():
    """Das Zimmer hinter der gelben Tür, und was man hineinstellen kann."""
    def zimmer(bl):
        bl.kasten(0, 0, 118, 74, c("#8d9896"))
        bl.kasten(5, 4, 108, 64, c("#c9c3a6"))
        for x in range(9, 113, 9):
            bl.kasten(x, 4, 1, 55, c("#c9c3a6", .95))
        bl.kasten(5, 59, 108, 9, c("#e2ddc6"))
        bl.kasten(5, 58, 108, 1, c("#a59f84"))
        bl.kasten(0, 68, 118, 4, c("#a5814d"))
        bl.kasten(0, 68, 118, 1, c("#a5814d", 1.3))
        for x in range(7, 118, 16):
            bl.kasten(x, 69, 1, 3, c("#a5814d", .75))
        bl.kasten(0, 72, 118, 2, c("#59655f"))
        for x in (0, 111):                                          # Türen zu beiden Seiten
            bl.kasten(x, 32, 7, 36, c("#2b3440"))
            bl.kasten(x, 30, 7, 2, c("#e2ddc6"))
        bl.kasten(48, 14, 22, 26, c("#e2ddc6"))                     # Fenster nach hinten
        bl.kasten(50, 16, 18, 22, c("#31455f"))
        bl.kasten(58, 16, 2, 22, c("#e2ddc6")), bl.kasten(50, 26, 18, 1, c("#e2ddc6"))
        bl.kasten(46, 40, 26, 2, c("#a59f84"))
        for x, y in ((52, 19), (63, 22), (54, 33)):
            bl.kasten(x, y, 1, 1, c("#c8d6d8"))
        bl.kasten(86, 4, 1, 9, c("#4a4f4c")), bl.kasten(85, 13, 3, 3, c("#e9e4c8"))      # Fassung ohne Schirm
        bl.kasten(26, 50, 4, 5, c("#e2ddc6")), bl.kasten(27, 52, 1, 1, c("#59655f"))        # Steckdose

    def stuhl(bl):
        bl.kasten(1, 0, 2, 21, c("#c08f45")), bl.kasten(1, 2, 3, 6, c("#c08f45", 1.15))
        bl.kasten(1, 11, 12, 2, c("#c08f45", 1.2)), bl.kasten(11, 13, 2, 8, c("#c08f45", .85)), bl.kasten(5, 13, 1, 8, c("#c08f45", .7))

    def tisch(bl):
        bl.kasten(0, 0, 28, 2, c("#b8934f", 1.15)), bl.kasten(1, 2, 26, 2, c("#b8934f", .75))
        for x in (2, 24):
            bl.kasten(x, 4, 2, 11, c("#b8934f", .9))

    def lampe(bl):
        bl.flaeche([(3, 0), (10, 0), (13, 9), (0, 9)], c("#e4d08a"))
        bl.kasten(1, 8, 12, 1, c("#e4d08a", .8)), bl.kasten(6, 9, 1, 24, c("#5d6a70")), bl.kasten(3, 32, 8, 2, c("#5d6a70", .8))

    def pflanze(bl):
        bl.flaeche([(4, 13), (12, 13), (11, 20), (5, 20)], c("#5f8ea4")), bl.kasten(3, 12, 10, 2, c("#5f8ea4", 1.2))
        for x1, y1, h in ((2, 4, 1), (5, 0, 1.2), (9, 1, .9), (14, 5, 1.05), (12, 8, .8), (1, 9, .85)):
            bl.linie([(8, 12), ((8 + x1) // 2, min(11, y1 + 2)), (x1, y1)], c("#4f9a56", h), 2)

    def radio(bl):
        bl.kasten(0, 3, 15, 8, c("#3f8a86")), bl.kasten(0, 3, 15, 1, c("#3f8a86", 1.3)), bl.kasten(1, 5, 6, 5, c("#d9d3b4"))
        for y in (6, 8):
            bl.kasten(1, y, 6, 1, c("#8f8b74"))
        bl.kasten(9, 5, 5, 2, c("#ecd27c")), bl.kasten(9, 8, 2, 2, c("#26343a")), bl.kasten(12, 8, 2, 2, c("#26343a"))
        bl.linie([(12, 3), (14, 0)], c("#a9b7b8"), 1)

    def gemaelde(bl):
        """Ein Weg, der irgendwohin führt."""
        bl.kasten(0, 0, 20, 15, c("#8a6d3a")), bl.kasten(1, 1, 18, 13, c("#a9cfe0")), bl.kasten(1, 8, 18, 6, c("#6fa65a"))
        bl.flaeche([(8, 13), (13, 13), (11, 8), (10, 8)], c("#e2d6a4")), bl.kasten(14, 3, 3, 3, c("#f4e6a0"))

    for name, b, h, malen in (("zimmer", 118, 74, zimmer), ("stuhl", 14, 21, stuhl), ("tisch", 28, 15, tisch), ("stehlampe", 14, 34, lampe),
                              ("pflanze", 16, 20, pflanze), ("radio", 15, 11, radio), ("gemaelde", 20, 15, gemaelde)):
        bild(name, b, h, malen, name != "zimmer")


if __name__ == "__main__":
    wohnung()
    ebenen()
    haeuser()
    moebel()
    baustelle()
