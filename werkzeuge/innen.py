"""Zeichnet die verlassenen Häuser, in die man hineingeht: innen aufgeschnitten, und davor die Fassade mit Löchern, wo
einmal Fenster waren. Dazu Stock, Fackel, Scherben und was sonst in den Räumen steht. Rot kommt nirgends vor."""
import math
import random

from PIL import Image

from gebaeude import Blatt, c, schattieren
from gemeinsam import GRAFIK, speichern

OBEN = 24                      # So viele Pixel liegt der Dachfirst über der Nullhöhe
BODEN, OG1, OG2, DACH = 200, 138, 76, 14
LEER = (0, 0, 0, 0)
HOLZ, STEIN, RAHMEN = "#4a4536", "#3b4243", "#8b8f80"


class Haus:
    def __init__(self, breite, oben, saat):
        self.b, self.o = breite, oben
        self.bl = Blatt(breite, BODEN + 2 - oben)
        self.z = random.Random(saat)

    def y(self, y):
        return y - self.o

    def kasten(self, x, y, b, h, f):
        self.bl.kasten(x, self.y(y), b, h, f)

    def linie(self, p, f, w=1):
        self.bl.linie([(x, self.y(y)) for x, y in p], f, w)

    def flaeche(self, p, f):
        self.bl.flaeche([(x, self.y(y)) for x, y in p], f)

    # ------------------------------------------------ Räume

    def raum(self, x0, x1, unten, oben, tapete, streifen=True):
        z = self.z
        self.kasten(x0, oben, x1 - x0, unten - oben, c(tapete, .62))
        if streifen:
            for x in range(x0 + 3, x1, 7):
                self.linie([(x, oben), (x, unten - 9)], c(tapete, .57))
        # Wo die Tapete ab ist, sieht man den Putz
        for _ in range(max(1, (x1 - x0) // 34)):
            x, y = z.randint(x0 + 4, max(x0 + 5, x1 - 14)), z.randint(oben + 2, unten - 26)
            r = z.randint(5, 13)
            p = [(max(x0, min(x1 - 1, x + math.cos(w * .8) * r * z.uniform(.6, 1.2))), max(oben, y + math.sin(w * .8) * r * z.uniform(.6, 1.3))) for w in range(8)]
            self.flaeche(p, c("#6b6d61", z.uniform(.72, .86)))
        self.kasten(x0, unten - 8, x1 - x0, 8, c(tapete, .44))
        self.linie([(x0, unten - 9), (x1 - 1, unten - 9)], c(tapete, .74))
        self.kasten(x0, oben, x1 - x0, 5, c(tapete, .45))
        # Risse
        for _ in range((x1 - x0) // 70 + 1):
            x, y = z.randint(x0 + 4, x1 - 5), oben + 4
            for _ in range(z.randint(3, 6)):
                nx, ny = max(x0, min(x1 - 1, x + z.randint(-4, 4))), y + z.randint(3, 7)
                self.linie([(x, y), (nx, ny)], c(tapete, .42))
                x, y = nx, ny

    def fenster(self, x, unten, b=20, h=28, hoch=16, art="leer"):
        """Hinten hinaus. Man sieht den Himmel und die Häuser dahinter."""
        y = unten - hoch - h
        self.kasten(x - 2, y - 2, b + 4, h + 4, c(RAHMEN, .62))
        self.kasten(x, y, b, h, LEER)
        if art != "raus":
            self.linie([(x + b // 2, y), (x + b // 2, y + h - 1)], c(RAHMEN, .5))
            self.linie([(x, y + h // 3), (x + b - 1, y + h // 3)], c(RAHMEN, .5))
        if art == "scherben":
            self.flaeche([(x, y + h - 1), (x + 6, y + h - 1), (x + 1, y + h - 11)], (196, 210, 204, 90))
            self.flaeche([(x + b - 1, y), (x + b - 1, y + 9), (x + b - 8, y)], (196, 210, 204, 90))
        if art == "bretter":
            self.linie([(x - 3, y + 6), (x + b + 2, y + 10)], c("#6e674c", .8), 4)
            self.linie([(x - 3, y + 20), (x + b + 2, y + 15)], c("#6e674c", .66), 4)
        if art == "vorhang":
            for k, bb in ((x - 3, 7), (x + b - 4, 7)):
                self.flaeche([(k, y - 2), (k + bb, y - 2), (k + bb - 2, y + h - 3), (k + 1, y + h + 3)], c("#8f9484", .7))
                self.linie([(k + 3, y), (k + 3, y + h - 2)], c("#8f9484", .54))
        self.kasten(x - 3, y + h + 1, b + 6, 2, c(RAHMEN, .78))

    def decke(self, x0, x1, y, dick=6, links=False, rechts=False):
        """Ein Stück Zwischenboden, die Bruchkanten sind ausgefranst."""
        z = self.z
        self.kasten(x0, y, x1 - x0, dick, c(HOLZ, .72))
        self.linie([(x0, y), (x1 - 1, y)], c("#7a7258", 1.05))
        self.linie([(x0, y + 1), (x1 - 1, y + 1)], c("#5d563f"))
        for x in range(x0 + 6, x1 - 4, 14):
            self.kasten(x, y + dick - 2, 5, 3, c(HOLZ, .5))
        for x in range(x0 + z.randint(4, 14), x1, z.randint(15, 23)):
            self.linie([(x, y + 1), (x, y + 2)], c(HOLZ, .5))
        for an, x, d in ((links, x0, -1), (rechts, x1 - 1, 1)):
            if an:
                for i in range(dick):
                    self.linie([(x, y + i), (x + d * z.randint(0, 5), y + i)], c(HOLZ, z.uniform(.6, .9)))
                self.linie([(x, y + dick), (x + d * 4, y + dick + 7)], c(HOLZ, .6))

    def wand(self, x, oben, unten, dick=8, tuer=None):
        """Außenwand im Schnitt. tuer: Höhe des Durchgangs vom Boden aus."""
        if tuer:
            self.kasten(x, oben, dick, unten - tuer - oben, c(STEIN))
            self.kasten(x - 1, unten - tuer - 3, dick + 2, 3, c(RAHMEN, .7))
        else:
            self.kasten(x, oben, dick, unten - oben, c(STEIN))
        ende = unten - (tuer or 0)
        for y in range(oben + 3, ende - 2, 6):
            self.linie([(x, y), (x + dick - 1, y)], c(STEIN, .8))
            self.linie([(x + (3 if y % 12 < 6 else 6), y), (x + (3 if y % 12 < 6 else 6), min(ende - 1, y + 5))], c(STEIN, .8))
        self.linie([(x, oben), (x, ende - 1)], c(STEIN, 1.25))

    # ------------------------------------------------ Was noch da steht

    def schrank(self, x, unten, b=26, h=44, f="#4f4a3c", offen=False):
        self.kasten(x, unten - h, b, h - 2, c(f, .8))
        self.kasten(x - 1, unten - h - 2, b + 2, 3, c(f, 1.1))
        self.linie([(x + b // 2, unten - h + 2), (x + b // 2, unten - 4)], c(f, .5))
        self.linie([(x, unten - h), (x, unten - 3)], c(f, 1.2))
        if offen:
            self.kasten(x + b // 2 + 1, unten - h + 3, b // 2 - 2, h - 8, c("#15191a"))
            self.flaeche([(x + b, unten - h + 2), (x + b + 7, unten - h + 6), (x + b + 7, unten - 2), (x + b, unten - 4)], c(f, .95))
        for k in (x + 1, x + b - 4):
            self.kasten(k, unten - 2, 3, 2, c(f, .5))

    def tisch(self, x, unten, b=34, f="#565141"):
        self.kasten(x, unten - 17, b, 3, c(f, 1.05))
        self.kasten(x + 2, unten - 14, 2, 14, c(f, .7))
        self.kasten(x + b - 4, unten - 14, 2, 14, c(f, .7))

    def stuhl(self, x, unten, d=1, f="#5a5442"):
        self.kasten(x, unten - 10, 10, 2, c(f))
        self.kasten(x, unten - 8, 1, 8, c(f, .7)); self.kasten(x + 9, unten - 8, 1, 8, c(f, .7))
        self.kasten(x if d > 0 else x + 8, unten - 22, 2, 13, c(f, .85))

    def bild(self, x, y, b=12, h=15, schief=0):
        self.flaeche([(x, y + schief), (x + b, y), (x + b, y + h), (x, y + h + schief)], c("#7f7a5c", .8))
        self.flaeche([(x + 2, y + 2 + schief), (x + b - 2, y + 2), (x + b - 2, y + h - 2), (x + 2, y + h - 2 + schief)], c("#39423f"))

    def lampe(self, x, oben, lang=12):
        self.linie([(x, oben), (x, oben + lang)], c("#20262a"))
        self.flaeche([(x - 5, oben + lang + 4), (x + 5, oben + lang + 4), (x + 2, oben + lang), (x - 2, oben + lang)], c("#59604f", .9))

    def tuerblatt(self, x, unten, b=17, h=36, offen=True):
        self.kasten(x - 2, unten - h - 2, b + 4, h + 2, c(RAHMEN, .6))
        self.kasten(x, unten - h, b, h, c("#101416") if offen else c("#5a5c4c", .8))
        if not offen:
            self.kasten(x + 3, unten - h + 4, b - 6, 11, c("#5a5c4c", .66))
            self.kasten(x + 3, unten - h + 19, b - 6, 12, c("#5a5c4c", .66))

    def schutt(self, x, unten, b, h):
        z = self.z
        for _ in range(b * h // 26):
            t = z.random()
            px = x + t * b
            hoch = h * (1 - abs(2 * t - 1) ** 1.6)
            y = unten - z.random() * hoch
            s = z.randint(3, 8)
            self.flaeche([(px, y), (px + s, y - 2), (px + s + 1, min(unten, y + s * .6)), (px - 1, min(unten, y + s * .7))], c(z.choice(("#5a5e58", "#6a6b5e", "#4a4a3e", "#777868")), z.uniform(.7, 1)))

    def dach(self, f, unten=DACH, hoch=30, ueber=7):
        b = self.b
        self.flaeche([(26, unten - hoch), (b - 27, unten - hoch), (b - 1, unten + 4), (0, unten + 4)], c(f))
        for y in range(unten - hoch + 4, unten + 3, 4):
            t = (y - (unten - hoch)) / (hoch + 4)
            l, r = 26 * (1 - t), b - 1 - 26 * (1 - t)
            self.linie([(l, y), (r, y)], c(f, .8))
            for x in range(int(l) + (y % 8), int(r), 8):
                self.linie([(x, y - 3), (x, y)], c(f, .87))
        self.linie([(26, unten - hoch), (b - 27, unten - hoch)], c(f, 1.3))

    def fertig(self, name, **schatten):
        im = schattieren(self.bl.im, **schatten) if schatten else self.bl.im
        speichern(im, GRAFIK / f"innen/{name}.png")


def fassade(name, b, oben, wand, dachfarbe, saat, spalten, stockwerke, dachunten, tueren=()):
    """Vor den Räumen. Die Fenster sind leer, man sieht hindurch. tueren: Mitten von zugenagelten Türen im Erdgeschoss."""
    h = Haus(b, oben, saat)
    z = h.z
    h.dach(dachfarbe, dachunten)
    h.kasten(4, dachunten + 4, b - 8, BODEN + 2 - dachunten - 4, c(wand))
    h.kasten(2, dachunten + 3, b - 4, 4, c("#a4a898", .9))
    for _ in range(b * 190 // 260):
        x, y = z.randint(5, b - 10), z.randint(dachunten + 8, BODEN - 12)
        h.linie([(x, y), (x + z.randint(1, 5), y)], c(wand, z.choice((.92, 1.05))))
    for _ in range(b // 26):
        x, y, r = z.randint(16, b - 18), z.randint(dachunten + 18, BODEN - 22), z.randint(5, 15)
        p = [(max(4, min(b - 5, x + math.cos(w * .8) * r * z.uniform(.6, 1.3))), y + math.sin(w * .8) * r * z.uniform(.5, 1)) for w in range(8)]
        h.flaeche(p, c("#74756a", z.uniform(.8, .98)))
        for q in range(int(min(k[1] for k in p)) + 2, int(max(k[1] for k in p)), 4):
            h.linie([(x - r * .5, q), (x + r * .5, q)], c("#5c5d55"))
    for _ in range(b // 40):
        x, y = z.randint(10, b - 12), dachunten + 8
        for _ in range(z.randint(5, 12)):
            nx, ny = x + z.randint(-3, 3), y + z.randint(4, 9)
            h.linie([(x, y), (nx, ny)], c(wand, .62))
            x, y = nx, ny
    h.kasten(4, BODEN - 8, b - 8, 10, c("#565d5a"))
    h.linie([(4, BODEN - 8), (b - 5, BODEN - 8)], c("#565d5a", 1.25))
    sb = (b - 24) / spalten
    for unten in stockwerke:
        h.kasten(4, unten - 1, b - 8, 2, c(wand, .84))
        for s in range(spalten):
            m = int(12 + sb * (s + .5))
            if unten == BODEN and any(abs(m - t) < 16 for t in tueren):
                h.tuerblatt(m - 10, BODEN + 2, 20, 40, False)
                h.linie([(m - 13, BODEN - 30), (m + 13, BODEN - 22)], c("#6e674c", .9), 4)
                h.linie([(m - 13, BODEN - 12), (m + 13, BODEN - 17)], c("#6e674c", .8), 4)
                continue
            x, y, bb, hh = m - 13, unten - 47, 26, 33
            h.kasten(x - 3, y - 3, bb + 6, hh + 6, c("#a4a898", .92))
            h.kasten(x, y, bb, hh, LEER)
            # Noch ein Rest vom Rahmen, manchmal ein Brett
            h.linie([(x, y + 11), (x + bb - 1, y + 11)], c("#7e8274", .8))
            if z.random() < .6:
                h.linie([(m, y), (m, y + (hh - 1 if z.random() < .5 else 11))], c("#7e8274", .8))
            if z.random() < .3:
                h.linie([(x - 3, y + 24), (x + bb + 2, y + 19)], c("#6e674c", .85), 4)
            h.kasten(x - 4, y + hh + 2, bb + 8, 3, c("#a4a898", 1.06))
            if z.random() < .55:
                h.kasten(x - 11, y - 1, 7, hh + 2, c("#54685f", .9))
                for q in range(y + 1, y + hh, 3):
                    h.linie([(x - 11, q), (x - 5, q)], c("#54685f", .72))
    h.fertig(name, oben=1.04, unten=.84, seite=.94)


def haus_klein():
    """Das kleine Haus: ein Zimmer, ein Bett, ein Ofen, in dem noch Glut ist."""
    h = Haus(190, 96, 5)
    h.dach("#4a5457", OG1 - 4, 30)
    h.raum(8, 182, BODEN, OG1, "#8d9478")
    h.decke(4, 186, OG1 - 4, 6)
    h.fenster(124, BODEN, 18, 26, 18, "vorhang")
    h.bild(98, BODEN - 48, 13, 16, 2)
    # Bettgestell links
    h.kasten(20, BODEN - 8, 52, 5, c("#6d7466", .9)); h.kasten(20, BODEN - 11, 50, 4, c("#a9ac98", .82))
    h.kasten(22, BODEN - 14, 13, 4, c("#c3c5b2", .82)); h.kasten(18, BODEN - 20, 3, 20, c("#454a44")); h.kasten(71, BODEN - 13, 3, 13, c("#454a44"))
    # Ofen mit Rohr
    h.kasten(152, BODEN - 26, 22, 24, c("#262c2e")); h.kasten(150, BODEN - 28, 26, 3, c("#3a4244"))
    h.kasten(161, BODEN - 62, 5, 35, c("#30383a")); h.linie([(161, BODEN - 62), (161, BODEN - 29)], c("#475254"))
    h.kasten(156, BODEN - 18, 14, 10, c("#0d1012")); h.kasten(157, BODEN - 10, 12, 2, c("#c9a552"))
    h.kasten(154, BODEN - 2, 3, 2, c("#1b2022")); h.kasten(169, BODEN - 2, 3, 2, c("#1b2022"))
    h.tisch(112, BODEN, 28)
    h.wand(0, OG1, BODEN, 8, 38)
    h.wand(182, OG1, BODEN, 8, 38)
    h.fertig("klein_innen", oben=1.05, unten=.88, seite=.96)
    fassade("klein_vorn", 190, 96, "#7e8f7c", "#4a5457", 21, 3, (BODEN,), OG1 - 4)


def haus_gross():
    """Drei Stockwerke. Unten liegt alles voller Scherben, oben hat etwas sein Lager."""
    h = Haus(460, -OBEN, 9)
    h.dach("#454f56")
    # Erdgeschoss
    h.raum(8, 164, BODEN, OG1, "#7f8f93"); h.raum(164, 300, BODEN, OG1, "#97906c"); h.raum(300, 452, BODEN, OG1, "#7b8c7a")
    # erster Stock
    h.raum(8, 176, OG1, OG2, "#9a9576"); h.raum(176, 452, OG1, OG2, "#76898f")
    # zweiter Stock
    h.raum(8, 230, OG2, DACH, "#7e8b78", False); h.raum(230, 452, OG2, DACH, "#878268", False)
    for x, u, art in ((40, BODEN, "scherben"), (108, BODEN, "scherben"), (196, BODEN, "bretter"), (340, BODEN, "scherben"), (404, BODEN, "leer"),
                      (30, OG1, "vorhang"), (120, OG1, "leer"), (330, OG1, "vorhang"), (396, OG1, "scherben"), (196, OG1, "bretter"),
                      (28, OG2, "raus"), (168, OG2, "scherben"), (262, OG2, "bretter"), (408, OG2, "raus")):
        h.fenster(x, u, 20, 26 if u != OG2 else 24, 17, art)
    h.tuerblatt(155, BODEN); h.tuerblatt(292, BODEN); h.tuerblatt(168, OG1); h.tuerblatt(222, OG2)
    h.schrank(74, BODEN, 24, 40); h.tisch(318, BODEN, 40); h.stuhl(362, BODEN, -1); h.bild(74 - 14, BODEN - 52); h.bild(372, BODEN - 50, 14, 12, 2)
    h.schrank(66, OG1, 30, 46, offen=True); h.stuhl(110, OG1); h.schrank(354, OG1, 28, 40, "#4a4c44"); h.tisch(420, OG1, 26); h.bild(234, OG1 - 48, 16, 13, -2)
    # Das Lager: zusammengetragene Stoffe und Polster
    for x, b, f in ((300, 46, "#6b6e5c"), (292, 34, "#575c50"), (322, 40, "#7a7762")):
        h.bl.oval(x + b // 2, h.y(OG2 - 1), b // 2, 6, c(f, .8))
    h.kasten(286, OG2, 80, 6, c(HOLZ, .72))
    h.lampe(100, OG1 + 6, 10); h.lampe(376, OG1 + 6, 14); h.lampe(214, OG2 + 6, 12)
        # Decken: im ersten Stock fehlt ein Stück über der Diele, im zweiten zwei
    h.decke(0, 246, OG1, rechts=True); h.decke(284, 460, OG1, links=True)
    h.decke(0, 96, OG2, rechts=True); h.decke(134, 460, OG2, links=True)
    h.kasten(246, OG1, 38, 6, c("#7f8f93", .4)); h.kasten(96, OG2, 38, 6, c("#76898f", .42))
    h.decke(0, 460, DACH, 6)
    h.wand(0, OG1 + 6, BODEN, 8, 38); h.wand(0, OG2 + 6, OG1, 8, 40); h.wand(0, DACH + 6, OG2, 8)
    h.wand(452, OG1 + 6, BODEN, 8, 38); h.wand(452, OG2 + 6, OG1, 8, 40); h.wand(452, DACH + 6, OG2, 8, 40)
    h.schutt(226, BODEN, 24, 5)
    h.fertig("gross_innen", oben=1.05, unten=.82, seite=.96)
    fassade("gross_vorn", 460, -OBEN, "#7f93a0", "#454f56", 33, 9, (BODEN, OG1, OG2), DACH, (233,))


def haus_nass():
    """Hier läuft Wasser durch die Decken, und das Erdgeschoss ist in der Mitte zusammengefallen."""
    h = Haus(460, -OBEN, 14)
    h.dach("#4e5553")
    h.raum(8, 210, BODEN, OG1, "#6d8a86"); h.raum(210, 452, BODEN, OG1, "#8b8a70")
    h.raum(8, 250, OG1, OG2, "#8a9180"); h.raum(250, 452, OG1, OG2, "#9a9170")
    h.raum(8, 190, OG2, DACH, "#7a8784", False); h.raum(190, 452, OG2, DACH, "#7f8a74", False)
    for x, u, art in ((30, BODEN, "leer"), (178, BODEN, "scherben"), (352, BODEN, "bretter"), (412, BODEN, "leer"),
                      (28, OG1, "vorhang"), (150, OG1, "leer"), (214, OG1, "scherben"), (300, OG1, "leer"), (410, OG1, "vorhang"),
                      (36, OG2, "scherben"), (116, OG2, "bretter"), (270, OG2, "leer"), (340, OG2, "raus"), (404, OG2, "scherben")):
        h.fenster(x, u, 20, 26 if u != OG2 else 24, 17, art)
    h.tuerblatt(202, BODEN); h.tuerblatt(242, OG1); h.tuerblatt(158, OG2)
    # Wasserflecken unter der undichten Stelle
    for y0, y1 in ((DACH + 6, OG2), (OG2 + 6, OG1), (OG1 + 6, BODEN)):
        for k in range(16):
            x = 132 + k + h.z.randint(0, 1)
            h.linie([(x, y0), (x, y0 + h.z.randint(20, y1 - y0 - 1))], c("#44605c", h.z.uniform(.7, .95)))
    h.schrank(64, BODEN, 28, 42, "#46504a"); h.stuhl(380, BODEN); h.tisch(60, OG1, 40); h.stuhl(104, OG1, -1); h.schrank(338, OG1, 30, 44)
    h.bild(190, OG1 - 50, 12, 15); h.bild(366, OG1 - 46, 15, 12, 3); h.schrank(230, OG2, 26, 38, offen=True); h.stuhl(300, OG2, -1)
    h.lampe(180, OG1 + 6, 12); h.lampe(320, OG2 + 6, 10)
    h.decke(0, 376, OG1, rechts=True); h.decke(414, 460, OG1, links=True)
    h.decke(0, 186, OG2, rechts=True); h.decke(224, 460, OG2, links=True)
    h.kasten(376, OG1, 38, 6, c("#9a9170", .42)); h.kasten(186, OG2, 38, 6, c("#8a9180", .42))
    h.decke(0, 460, DACH, 6)
    h.wand(0, OG1 + 6, BODEN, 8, 38); h.wand(0, OG2 + 6, OG1, 8, 40); h.wand(0, DACH + 6, OG2, 8, 40)
    h.wand(452, OG1 + 6, BODEN, 8, 38); h.wand(452, OG2 + 6, OG1, 8); h.wand(452, DACH + 6, OG2, 8, 40)
    h.fertig("nass_innen", oben=1.05, unten=.82, seite=.96)
    fassade("nass_vorn", 460, -OBEN, "#a39a72", "#4e5553", 52, 9, (BODEN, OG1, OG2), DACH, (110,))


def dinge():
    z = random.Random(3)
    # Der Schutt, unter dem man nur geduckt durchkommt: 84 breit, unten sind 21 Pixel frei
    h = Haus(96, OG1, 8)
    h.schutt(0, BODEN - 21, 96, 40)
    for a, b in (((4, 176), (52, 150)), ((92, 178), (40, 146)), ((20, 178), (88, 168))):
        h.linie([a, b], c("#5d563f", .9), 5); h.linie([(a[0], a[1] - 2), (b[0], b[1] - 2)], c("#7a7258"), 1)
    h.kasten(6, BODEN - 25, 84, 4, c("#4a4d47"))
    h.linie([(6, BODEN - 21), (89, BODEN - 21)], c("#2a2f30"))
    for x in (8, 84):
        h.kasten(x, BODEN - 21, 4, 21, c("#3c4040"))
    h.fertig("engstelle")
    # Balkon am großen Haus
    bl = Blatt(44, 34)
    bl.kasten(0, 24, 44, 5, c("#6a6f68")); bl.linie([(0, 24), (43, 24)], c("#9aa094"))
    for x in range(2, 44, 6):
        bl.linie([(x, 6), (x, 23)], c("#2a3134"))
    bl.linie([(0, 5), (30, 5)], c("#3c4649"), 2); bl.linie([(0, 5), (0, 23)], c("#3c4649"), 2)
    bl.flaeche([(43, 29), (43, 34), (32, 29)], c("#4a504c"))
    speichern(bl.im, GRAFIK / "innen/balkon.png")
    # Bretter zwischen den Häusern, in der Mitte hängen sie durch
    bl = Blatt(166, 14)
    for k, (y, f) in enumerate(((2, "#7a7258"), (5, "#5d563f"))):
        for x in range(0, 166, 41):
            yy = y + round(3 * math.sin(math.pi * min(1, (x + 20) / 166)))
            bl.kasten(x, yy, 42, 4, c(f, z.uniform(.85, 1.08))); bl.linie([(x, yy), (x + 41, yy)], c(f, 1.3))
            bl.kasten(x + 3, yy + 1, 1, 1, c("#23282a")); bl.kasten(x + 36, yy + 1, 1, 1, c("#23282a"))
    speichern(bl.im, GRAFIK / "innen/bretter.png")
    # Der Schornstein ist umgefallen und liegt jetzt quer
    bl = Blatt(168, 22)
    bl.flaeche([(0, 6), (167, 4), (167, 17), (0, 19)], c("#5f6560"))
    for x in range(0, 168, 9):
        for r in range(3):
            xx = x + (4 if r % 2 else 0)
            y = 6 + r * 4
            bl.kasten(xx, y, 8, 3, c(z.choice(("#77796c", "#6a6d63", "#828272")), z.uniform(.85, 1.05)))
    bl.linie([(0, 5), (167, 4)], c("#9a9c8a")); bl.kasten(150, 1, 18, 20, c("#565c58")); bl.linie([(150, 1), (167, 1)], c("#8a8f82"))
    speichern(schattieren(bl.im, 1.05, .72), GRAFIK / "innen/schornstein.png")
    # Stehlampe, die noch geht
    bl = Blatt(18, 40)
    bl.kasten(8, 12, 2, 26, c("#2a3032")); bl.kasten(4, 37, 10, 3, c("#3a4143"))
    bl.flaeche([(5, 1), (12, 1), (17, 13), (0, 13)], c("#d9c684")); bl.linie([(0, 13), (17, 13)], c("#8f8357"))
    speichern(bl.im, GRAFIK / "innen/stehlampe.png")
    # Scherben: 64 breit
    bl = Blatt(72, 7)
    for _ in range(46):
        x, s = z.randint(1, 67), z.randint(1, 4)
        f = z.choice(((206, 220, 212, 235), (160, 182, 178, 230), (118, 140, 138, 230)))
        bl.flaeche([(x, 6), (x + s, 6), (x + z.randint(0, s), 6 - z.randint(1, 4))], f)
    speichern(bl.im, GRAFIK / "innen/scherben.png")
    # Pfütze unter dem Tropfen
    bl = Blatt(66, 5)
    bl.oval(33, 2, 32, 2, c("#3f5c5e")); bl.linie([(14, 1), (30, 1)], c("#8fb0aa")); bl.linie([(38, 2), (47, 2)], c("#7a9c98"))
    speichern(bl.im, GRAFIK / "innen/pfuetze.png")
    # Die Tür vom kleinen Haus, nachts lehnt er sie vor das Bett
    bl = Blatt(50, 58)
    for x in range(0, 50, 7):
        bl.kasten(x, z.randint(0, 2), 6, 58, c("#5f6353", z.uniform(.8, 1.02)))
    for y in (8, 44):
        bl.kasten(0, y, 50, 4, c("#484b3f")); bl.linie([(0, y), (49, y)], c("#7a7d68"))
    bl.linie([(2, 43), (46, 12)], c("#484b3f"), 3)
    speichern(schattieren(bl.im, 1.03, .8), GRAFIK / "innen/tuer.png")
    # Stock und Flamme
    bl = Blatt(27, 5)
    bl.linie([(0, 2), (26, 2)], c("#5f5840"), 2); bl.linie([(0, 1), (25, 1)], c("#8a8160")); bl.kasten(9, 0, 2, 1, c("#8a8160")); bl.kasten(17, 4, 3, 1, c("#5f5840"))
    speichern(bl.im, GRAFIK / "innen/stock.png")
    bl = Blatt(4 * 12, 18)
    for i in range(4):
        x = i * 12 + 6
        w = (0, 1.4, -.6, -1.5)[i]
        hoch = (15, 13, 16, 14)[i]
        bl.flaeche([(x - 4, 14), (x + 4, 14), (x + 3, 9), (x + w, 17 - hoch), (x - 3, 10)], c("#c9a846"))
        bl.flaeche([(x - 3, 15), (x + 3, 15), (x + 2, 10), (x + w * .6, 20 - hoch), (x - 2, 11)], c("#e8cf72"))
        bl.flaeche([(x - 1, 15), (x + 2, 15), (x + 1, 10), (x, 9)], c("#fbf3c4"))
    speichern(bl.im, GRAFIK / "innen/flamme.png")


if __name__ == "__main__":
    haus_klein()
    haus_gross()
    haus_nass()
    dinge()
