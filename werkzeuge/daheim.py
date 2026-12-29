"""Zeichnet sein Zimmer in der Stadt und was darin steht. Der Grundriss ist derselbe wie in der leeren Wohnung im
Neubau, siehe wohnung() in neubau.py: dieselben Maße, dasselbe Fenster, die Türen an denselben Stellen.
"""
import math

from PIL import Image

import neubau
from gebaeude import Blatt, c
from gemeinsam import GRAFIK, entroeten, speichern

ZIEL = GRAFIK / "daheim"
neubau.ZIEL = ZIEL
bild, streifen = neubau.bild, neubau.streifen
WAND, HOLZ, WEISS = "#8fa39a", "#7d6844", "#cfcdb8"


def zimmer(bl):
    bl.kasten(0, 0, 118, 74, c("#59655f"))
    bl.kasten(5, 4, 108, 64, c(WAND))
    for x in range(9, 113, 9):                                      # Tapete, die schon lange hängt
        bl.kasten(x, 4, 1, 55, c(WAND, .93))
        for y in range(9 + x % 2 * 4, 56, 9):
            bl.kasten(x + 4, y, 1, 2, c(WAND, 1.1))
    bl.kasten(5, 57, 108, 11, c(HOLZ, .95))
    bl.kasten(5, 57, 108, 1, c(HOLZ, 1.25))
    for x in range(12, 113, 11):
        bl.kasten(x, 59, 1, 9, c(HOLZ, .8))
    bl.kasten(0, 68, 118, 4, c("#6d5638"))
    bl.kasten(0, 68, 118, 1, c("#6d5638", 1.3))
    for x in range(7, 118, 16):
        bl.kasten(x, 69, 1, 3, c("#6d5638", .75))
    bl.kasten(0, 72, 118, 2, c("#59655f"))
    for x in (0, 111):                                              # Türen zu beiden Seiten
        bl.kasten(x, 32, 7, 36, c("#22303d"))
        bl.kasten(x, 30, 7, 2, c(WEISS))
    fenster(bl, False)
    bl.kasten(86, 4, 1, 7, c("#3a4442")), bl.flaeche([(83, 14), (90, 14), (88, 10), (85, 10)], c("#7f8c5a"))    # Lampe, die nie brennt
    # Haken mit einem Mantel, gleich neben der Tür
    bl.kasten(20, 32, 16, 2, c(HOLZ, 1.15))
    bl.flaeche([(24, 34), (30, 34), (32, 53), (22, 53)], c("#3e5064")), bl.kasten(27, 36, 1, 17, c("#3e5064", .75))
    bl.kasten(33, 34, 1, 2, c("#c9c3a6"))
    # Bild von der Katze über dem Bett
    bl.kasten(90, 27, 15, 13, c(HOLZ, 1.2)), bl.kasten(91, 28, 13, 11, c("#c9c3a6"))
    bl.oval(98, 35, 3, 2.4, c("#3a3d3b")), bl.oval(95, 32.5, 1.6, 1.6, c("#3a3d3b"))
    bl.kasten(94, 30, 1, 1, c("#3a3d3b")), bl.kasten(96, 30, 1, 1, c("#3a3d3b")), bl.linie([(101, 36), (102, 32)], c("#3a3d3b"))
    # Bett
    bl.kasten(81, 50, 3, 18, c(HOLZ, .9)), bl.kasten(110, 46, 3, 22, c(HOLZ, .9))
    bl.kasten(82, 60, 30, 4, c(HOLZ, .8)), bl.kasten(82, 56, 30, 5, c(WEISS))
    bl.kasten(82, 55, 21, 6, c("#4f7f86")), bl.kasten(82, 55, 21, 1, c("#4f7f86", 1.25))
    for x in (87, 93, 99):
        bl.kasten(x, 56, 1, 5, c("#4f7f86", .85))
    bl.kasten(103, 53, 8, 4, c("#dcdac6")), bl.kasten(103, 56, 8, 1, c("#dcdac6", .8))
    # Tisch unter dem Fenster und der Stuhl davor
    bl.kasten(58, 53, 30 - 6, 2, c(HOLZ, 1.2)), bl.kasten(59, 55, 22, 2, c(HOLZ, .8))
    for x in (60, 78):
        bl.kasten(x, 57, 2, 11, c(HOLZ, .85))
    bl.kasten(39, 59, 12, 2, c("#8c7a4e", 1.15)), bl.kasten(39, 48, 2, 11, c("#8c7a4e"))
    bl.kasten(40, 61, 1, 7, c("#8c7a4e", .8)), bl.kasten(49, 61, 1, 7, c("#8c7a4e", .8))


def fenster(bl, mond):
    """Dasselbe Fenster an derselben Stelle wie in der leeren Wohnung."""
    bl.kasten(48, 14, 22, 26, c(WEISS))
    bl.kasten(50, 16, 18, 22, c("#2c4159"))
    if mond:
        bl.oval(62, 21, 3, 3, c("#e6e4c4")), bl.kasten(61, 20, 1, 1, c("#e6e4c4", .88))
        for p in (((50, 34), (55, 30), (60, 29)), ((55, 30), (56, 24)), ((60, 29), (64, 31)), ((64, 38), (65, 33), (67, 29)), ((53, 32), (52, 27))):
            bl.linie(p, c("#16202a"))
        for x, y in ((56, 23), (57, 25), (52, 26), (61, 28), (66, 29), (64, 30), (59, 28)):
            bl.kasten(x, y, 2, 1, c("#1d2c2c"))
    bl.kasten(58, 16, 2, 22, c(WEISS)), bl.kasten(50, 26, 18, 1, c(WEISS))
    bl.kasten(46, 40, 26, 2, c(WEISS, .8))


def dunkel(bl):
    """Liegt über dem Zimmer, wenn die Lampe aus ist. Dann sieht man den Mond, und sein Licht fällt schräg herein."""
    bl.kasten(5, 4, 108, 64, c("#0c1622")[:3] + (165,))
    bl.kasten(5, 68, 108, 4, c("#0c1622")[:3] + (150,))
    im = Image.new("RGBA", (118, 74), (0, 0, 0, 0))
    licht = Blatt(118, 74)
    licht.flaeche([(50, 40), (68, 40), (54, 71), (28, 71)], (0, 0, 0, 255))
    ziel = bl.im.load()
    for y in range(40, 72):
        for x in range(118):
            if licht.im.getpixel((x, y))[3]:
                ziel[x, y] = (12, 22, 34, 70) if y < 67 else (120, 142, 150, 90)
    del im
    fenster(bl, True)


def wecker(bild_nr):
    """Ein Bild je Stellung der Zeiger. Das erste ist zehn nach sechs, das zweite zuckt nur."""
    def malen(bl):
        bl.oval(6, 7, 5, 5, c("#5f7d6a")), bl.oval(6, 7, 3.6, 3.6, c("#dcdac6"))
        bl.kasten(2, 1, 3, 2, c("#a89a5a")), bl.kasten(8, 1, 3, 2, c("#a89a5a")), bl.kasten(6, 0, 1, 2, c("#5f7d6a", .8))
        bl.kasten(2, 12, 2, 1, c("#5f7d6a", .7)), bl.kasten(9, 12, 2, 1, c("#5f7d6a", .7))
        minute = [2, 2.35, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0][bild_nr]
        stunde = 6.17 + max(0, bild_nr - 1) / 12
        for wert, lang in ((minute, 3), (stunde, 2)):
            w = wert / 12 * 2 * math.pi
            bl.linie([(6, 7), (round(6 + lang * math.sin(w)), round(7 - lang * math.cos(w)))], c("#26302c"))
    return malen


def tasse(bl):
    bl.kasten(0, 1, 6, 6, c("#4f7f86")), bl.kasten(0, 1, 6, 1, c("#4f7f86", 1.3)), bl.kasten(1, 1, 4, 1, c("#3a2f22"))
    bl.kasten(6, 3, 2, 1, c("#4f7f86")), bl.kasten(7, 4, 1, 1, c("#4f7f86")), bl.kasten(6, 5, 2, 1, c("#4f7f86"))


def decke(bl):
    bl.kasten(0, 3, 14, 4, c("#a8914a")), bl.kasten(1, 0, 13, 3, c("#a8914a", 1.18)), bl.kasten(0, 5, 14, 1, c("#a8914a", .8))
    for x in (3, 8, 12):
        bl.kasten(x, 0, 1, 7, c("#4f7f86", 1.05))


def decke_flach(bl):
    """Ausgebreitet am Boden."""
    bl.kasten(0, 3, 32, 4, c("#a8914a", 1.1)), bl.kasten(1, 2, 29, 2, c("#a8914a", 1.4)), bl.kasten(0, 6, 32, 1, c("#a8914a", .7))
    for x in (4, 10, 16, 21):
        bl.kasten(x, 2, 2, 5, c("#4f7f86", 1.15))
    # Am Kopfende ist sie eingerollt.
    bl.oval(28, 3, 3.4, 3, c("#a8914a", 1.5)), bl.kasten(27, 3, 2, 1, c("#a8914a", .8))


def lampe(an):
    def malen(bl):
        f = c("#e4c878") if an else c("#77805f")
        bl.flaeche([(3, 0), (10, 0), (13, 9), (0, 9)], f)
        bl.kasten(1, 8, 12, 1, c("#e4c878" if an else "#77805f", .8))
        bl.kasten(6, 9, 1, 24, c("#55483a")), bl.kasten(3, 32, 8, 2, c("#55483a", .8))
        bl.kasten(9, 10, 1, 5, c("#b8ae8a"))                            # die Schnur
    return malen


def spinne(bild_nr):
    def malen(bl):
        k = (0, 1)[bild_nr]
        bl.kasten(3, 2, 2, 3, c("#1b2320"))
        for y, w in ((1, 0), (2, k), (4, 1 - k), (5, 0)):
            bl.kasten(1 - w % 2, y, 2 + w % 2, 1, c("#1b2320")), bl.kasten(5, y, 2 + w % 2, 1, c("#1b2320"))
    return malen


def scherben(bl):
    """Was vom Blumentopf übrig ist."""
    for x, y, b, h in ((0, 5, 5, 3), (7, 4, 4, 4), (14, 6, 4, 2), (19, 5, 3, 3)):
        bl.kasten(x, y, b, h, c("#a97f4c")), bl.kasten(x, y, b, 1, c("#a97f4c", 1.25))
    bl.kasten(4, 6, 13, 2, c("#4a3c2a")), bl.kasten(6, 5, 6, 1, c("#4a3c2a", 1.2))
    bl.linie([(10, 5), (15, 2), (19, 3)], c("#5a8a4e")), bl.kasten(18, 1, 3, 2, c("#e0c95a"))


def topf(bl):
    """Der Blumentopf vom Fensterbrett, wenn er ganz geblieben ist."""
    bl.flaeche([(1, 7), (10, 7), (9, 14), (2, 14)], c("#a97f4c")), bl.kasten(0, 6, 12, 2, c("#a97f4c", 1.2))
    for x1, y1 in ((2, 1), (6, 0), (10, 2)):
        bl.linie([(6, 6), (x1, y1 + 1)], c("#5a8a4e")), bl.kasten(x1 - 1, y1, 2, 2, c("#e0c95a"))
    bl.linie([(6, 6), (1, 4)], c("#5a8a4e", .85)), bl.linie([(6, 6), (11, 5)], c("#5a8a4e", .85))


def stoeckchen(bl):
    bl.linie([(0, 2), (6, 1), (13, 2)], c("#8a6f45"), 1), bl.linie([(1, 3), (12, 3)], c("#8a6f45", .7)), bl.kasten(8, 0, 1, 1, c("#8a6f45"))


def buch(bl):
    """Ein Hocker neben dem Stuhl, darauf ein Buch mit Lesezeichen."""
    bl.kasten(0, 7, 13, 2, c(HOLZ, 1.25)), bl.kasten(1, 9, 11, 1, c(HOLZ, .8))
    for x in (1, 10):
        bl.kasten(x, 10, 2, 8, c(HOLZ, .85))
    bl.kasten(3, 14, 7, 1, c(HOLZ, .75))
    bl.kasten(2, 3, 10, 4, c("#3f6655")), bl.kasten(2, 3, 10, 1, c("#3f6655", 1.3))
    bl.kasten(3, 5, 9, 1, c("#ddd6b8")), bl.kasten(9, 5, 1, 4, c("#d8b94e"))


def wurfball(bl):
    """Der Ball der beiden Kinder, halb gelb und halb grün."""
    bl.oval(3, 3, 3.6, 3.6, c("#d8b94e")), bl.kasten(1, 4, 5, 2, c("#4f8f6a")), bl.kasten(2, 6, 3, 1, c("#4f8f6a", .8))
    bl.kasten(2, 1, 2, 1, c("#d8b94e", 1.3))


if __name__ == "__main__":
    bild("zimmer", 118, 74, zimmer, False)
    bl = Blatt(118, 74)
    dunkel(bl)
    speichern(entroeten(bl.im), ZIEL / "dunkel.png")
    streifen("wecker", 13, 13, [wecker(i) for i in range(12)])
    streifen("lampe", 14, 34, [lampe(True), lampe(False)])
    streifen("spinne", 8, 7, [spinne(0), spinne(1)])
    for name, b, h, malen in (("tasse", 8, 7, tasse), ("decke", 14, 7, decke), ("decke_flach", 32, 7, decke_flach),
                              ("buch", 13, 18, buch), ("scherben", 22, 8, scherben), ("topf", 12, 14, topf), ("stoeckchen", 14, 4, stoeckchen), ("wurfball", 7, 7, wurfball)):
        bild(name, b, h, malen, name == "topf")
