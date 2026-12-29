"""Zeichnet den alten Spielkasten: wie er auf der Straße steht, seine Front aus der Nähe und alles, was darin läuft.
Darin ist alles aus Blech und Pappe. Rot gehört dem Faden, deshalb ist hier nichts rot.
"""
import math
import random

from PIL import Image

from gebaeude import Blatt, c
from gemeinsam import GRAFIK, entroeten, speichern

ZIEL = GRAFIK / "kasten"
HOLZ, HOLZ_TIEF, MESSING, EISEN = "#3f5a57", "#26393a", "#c9a24a", "#22292d"
BLECH, CREME, OCKER, PETROL = "#7f98a0", "#e6dcb8", "#d3a43c", "#2f7d86"


def streifen(bilder, name):
    b, h = bilder[0].size
    aus = Image.new("RGBA", (b * len(bilder), h))
    for i, bild in enumerate(bilder):
        aus.paste(bild, (i * b, 0))
    speichern(entroeten(aus), ZIEL / f"{name}.png")


def auf_der_strasse():
    """Bild 0 dunkel, 1 und 2 im Wechsel, solange die Lämpchen laufen."""
    bilder = []
    for an in range(3):
        bl = Blatt(34, 50)
        bl.kasten(5, 46, 4, 4, c(EISEN))
        bl.kasten(25, 46, 4, 4, c(EISEN))
        bl.kasten(3, 24, 28, 23, c(HOLZ))
        bl.kasten(3, 24, 28, 1, c(HOLZ, 1.4))
        bl.kasten(29, 25, 2, 22, c(HOLZ_TIEF))
        bl.kasten(8, 30, 18, 13, c(HOLZ_TIEF))
        bl.kasten(9, 31, 16, 11, c(HOLZ, .82))
        bl.kasten(2, 5, 30, 20, c(HOLZ, .9))
        bl.kasten(2, 5, 30, 1, c(MESSING))
        bl.kasten(2, 23, 30, 2, c(MESSING, .8))
        bl.kasten(6, 0, 22, 5, c(HOLZ, 1.15))
        bl.kasten(9, 1, 16, 3, c(OCKER if an else HOLZ_TIEF, 1.1))
        bl.kasten(5, 8, 24, 13, c("#e9d48a" if an else "#1b2428"))
        if an:
            bl.kasten(5, 17, 24, 4, c(PETROL))
            bl.kasten(8, 12, 5, 5, c(BLECH))
            bl.kasten(19, 10, 7, 7, c(BLECH, .85))
            bl.kasten(15, 13 - an % 2, 2, 5, c(EISEN))
        else:
            bl.kasten(5, 17, 24, 4, c("#141b1e"))
            bl.linie([(7, 19), (12, 9)], c("#33424a"), 1)
        for i in range(5):
            hell = an and (i + an) % 2 == 0
            bl.kasten(6 + i * 5, 6, 2, 1, c("#fff0b0" if hell else "#6f6442"))
        bl.kasten(10, 26, 2, 3, c(MESSING, 1.2))
        bl.kasten(22, 26, 2, 3, c(MESSING, 1.2))
        bilder.append(bl.im)
    streifen(bilder, "kasten")


def front():
    """480x270, das Fenster in der Mitte bleibt offen: x 84 bis 396, y 40 bis 184."""
    bl = Blatt(480, 270)
    z = random.Random(3)
    bl.kasten(52, 0, 376, 270, c(HOLZ))
    for x in range(52, 428, 47):
        bl.kasten(x, 0, 1, 270, c(HOLZ, .8))
        bl.kasten(x + 1, 0, 1, 270, c(HOLZ, 1.12))
    for _ in range(150):
        x, y = z.randrange(54, 424), z.randrange(270)
        bl.kasten(x, y, 1, z.randrange(6, 30), c(HOLZ, z.uniform(.88, 1.06)))
    bl.kasten(48, 0, 4, 270, c(HOLZ_TIEF, .8))
    bl.kasten(428, 0, 4, 270, c(HOLZ_TIEF, .6))
    for i, (r, f) in enumerate(((8, .62), (7, 1.0), (5, 1.3), (3, .8), (1, .45))):     # Messingrahmen
        bl.kasten(84 - r, 40 - r, 312 + 2 * r, 144 + 2 * r, c(MESSING, f))
    for x in (80, 399):
        for y in (36, 187):
            bl.kasten(x - 1, y - 1, 3, 3, c(MESSING, 1.6))
            bl.kasten(x, y, 1, 1, c(MESSING, .4))
    bl.kasten(112, 14, 256, 14, c(HOLZ_TIEF))                       # Schlitz, in dem oben das Zeichen wandert
    bl.kasten(114, 20, 252, 2, c("#10171a"))
    bl.kasten(112, 14, 256, 1, c(MESSING, .8))
    bl.kasten(112, 27, 256, 1, c(MESSING, .8))
    bl.kasten(196, 204, 88, 30, c(HOLZ_TIEF))                       # Zählwerk
    bl.kasten(196, 204, 88, 1, c(MESSING))
    bl.kasten(196, 233, 88, 1, c(MESSING, .7))
    for x in (110, 338):                                            # zwei Schlitze für die Hebel
        bl.oval(x + 16, 222, 20, 16, c(MESSING, .7))
        bl.oval(x + 16, 221, 19, 15, c(MESSING, 1.05))
        bl.kasten(x + 13, 209, 6, 26, c("#10171a"))
    bl.kasten(200, 246, 80, 14, c("#10171a"))                       # Ausgabe
    bl.kasten(200, 246, 80, 1, c(MESSING, .8))
    im = bl.im
    im.paste((0, 0, 0, 0), (84, 40, 396, 184))
    speichern(entroeten(im), ZIEL / "front.png")


def hebel():
    bilder = []
    for weg in (-7, 0, 7):
        bl = Blatt(20, 40)
        bl.kasten(8, 18 + min(weg, 0), 4, 4 + abs(weg), c(BLECH, .7))
        bl.oval(9.5, 20 + weg, 7, 7, c(EISEN, 1.5))
        bl.oval(9.5, 19.5 + weg, 6, 6, c(OCKER, .95))
        bl.oval(7.5, 17.5 + weg, 2, 2, c(OCKER, 1.4))
        bilder.append(bl.im)
    streifen(bilder, "hebel")


def mann(vor, zur, arm, dy=0, neig=0, kniet=0, hut=0):
    """Ein Blechmann, 30x40, Füße auf y 36. Er steckt auf einem Stab."""
    bl = Blatt(30, 40)
    m, f = 14, 36 + dy
    huefte = f - 12 + kniet
    for weit, hell in ((zur, .7), (vor, 1.0)):
        knie = m + weit * .55 + 1.5
        bl.linie([(m, huefte), (knie, huefte + (f - huefte) * .5), (m + weit, f - 1)], c(PETROL, hell), 3)
        bl.kasten(round(m + weit) - 1, f - 2, 5, 2, c(EISEN, 1.2))
    s = huefte - 11
    kopf = m + neig
    bl.flaeche([(kopf - 4, s), (kopf + 4, s), (m + 4, huefte + 1), (m - 4, huefte + 1)], c(OCKER))
    bl.linie([(kopf + 3, s + 1), (m + 3, huefte)], c(OCKER, .75), 1)
    bl.kasten(round((kopf + m) / 2), s + 4, 1, 1, c(CREME))
    bl.kasten(round((kopf + m) / 2), s + 7, 1, 1, c(CREME))
    bl.linie([(kopf, s + 2), (kopf + arm * .6, s + 6), (kopf + arm, s + 9 - abs(arm) * .3)], c(OCKER, 1.25), 2)
    bl.kasten(round(kopf + arm), round(s + 9 - abs(arm) * .3), 2, 2, c(CREME))
    bl.kasten(kopf - 3, s - 7, 7, 7, c(CREME))
    bl.kasten(kopf - 3, s - 7, 2, 7, c(CREME, .82))
    bl.kasten(kopf + 2, s - 5, 1, 2, c(EISEN))
    bl.kasten(kopf - 5, s - 8 - hut, 11, 2, c(PETROL, .75))
    bl.kasten(kopf - 3, s - 12 - hut, 7, 4, c(PETROL, .9))
    return bl.im


def maenner():
    bilder = []
    for i in range(8):
        p = i / 8 * 2 * math.pi
        bilder.append(mann(8 * math.sin(p), -8 * math.sin(p), -7 * math.sin(p), dy=-round(abs(math.cos(p)) * 1.4)))
    bilder.append(mann(6, -7, 9, hut=2))                            # 8 springt
    bilder.append(mann(5, -5, 6, kniet=11, neig=6))                  # 9 duckt sich
    bilder.append(mann(1, -1, 1))                                   # 10 steht
    bilder.append(mann(2, -4, 5, kniet=3, neig=7))                  # 11 beugt sich vor
    liegt = mann(4, -4, 8).rotate(90, center=(14, 26), resample=Image.NEAREST)
    bilder.append(liegt)                                            # 12 umgekippt
    streifen(bilder, "mann")


def hindernisse():
    bilder = []                                                     # Fass
    for i in range(4):
        bl = Blatt(20, 20)
        bl.oval(9.5, 9.5, 9, 9, c("#6b5a34"))
        bl.oval(9.5, 9.5, 7, 7, c("#8c7748"))
        w = i / 4 * math.pi
        for d in (0, math.pi / 2):
            x, y = 6 * math.cos(w + d), 6 * math.sin(w + d)
            bl.linie([(9.5 - x, 9.5 - y), (9.5 + x, 9.5 + y)], c("#6b5a34"), 1)
        bl.oval(9.5, 9.5, 2, 2, c(EISEN))
        bilder.append(bl.im)
    streifen(bilder, "fass")
    bilder = []                                                     # Blechhund
    for i in range(4):
        w = i / 4 * 2 * math.pi
        bl = Blatt(30, 20)
        for x, d in ((7, 0), (10, math.pi), (20, math.pi), (23, 0)):
            bl.linie([(x, 11), (x + 4 * math.sin(w + d), 18)], c(EISEN, 1.4 if d else 1.8), 2)
        bl.kasten(6, 6, 19, 7, c(BLECH, .8))
        bl.kasten(6, 6, 19, 2, c(BLECH, 1.1))
        bl.kasten(1, 2, 9, 7, c(BLECH, .9))
        bl.kasten(0, 6, 4, 3, c(BLECH, .7))
        bl.kasten(7, 0, 2, 4, c(EISEN, 1.6))
        bl.kasten(3, 4, 1, 1, c(EISEN))
        bl.linie([(24, 7), (28, 2 + i % 2)], c(BLECH, .8), 2)
        bilder.append(bl.im)
    streifen(bilder, "blechhund")
    bl = Blatt(30, 84)                                              # Schild an zwei Ketten, darunter muss man durch
    for x in (5, 24):
        for y in range(0, 60, 4):
            bl.kasten(x, y, 1, 2, c(BLECH, .7))
    bl.kasten(1, 60, 28, 17, c(HOLZ_TIEF))
    bl.kasten(2, 61, 26, 15, c(PETROL))
    bl.oval(14.5, 68, 5, 5, c(CREME))
    bl.oval(14.5, 68, 3, 3, c(PETROL))
    speichern(entroeten(bl.im), ZIEL / "schild.png")
    bilder = []                                                     # Münze
    for b in (9, 6, 2, 6):
        bl = Blatt(12, 12)
        bl.oval(5.5, 5.5, b / 2, 4.5, c(MESSING, 1.15))
        if b > 4:
            bl.oval(5.5, 5.5, b / 2 - 1.5, 3, c(MESSING, 1.45))
        bilder.append(bl.im)
    streifen(bilder, "muenze")
    bl = Blatt(46, 82)                                              # Das Haus am Ende, Bild 1 mit Licht
    bilder = []
    for an in range(2):
        bl = Blatt(56, 90)
        bl.kasten(6, 28, 44, 62, c(CREME, .86))
        bl.kasten(46, 28, 4, 62, c(CREME, .7))
        bl.flaeche([(1, 29), (28, 4), (54, 29)], c(PETROL, .85))
        for x, y in ((12, 38), (33, 38)):
            bl.kasten(x, y, 10, 12, c(EISEN))
            bl.kasten(x + 1, y + 1, 8, 10, c("#ffe08a" if an else "#3c4d55"))
            bl.kasten(x + 4, y + 1, 1, 10, c(EISEN))
        bl.kasten(20, 58, 16, 32, c(HOLZ_TIEF))
        bl.kasten(22, 60, 12, 30, c("#ffd772" if an else HOLZ))
        bilder.append(bl.im)
    streifen(bilder, "haus")
    klein = Image.open(ZIEL / "kasten.png").crop((34, 0, 68, 50)).resize((20, 29), Image.NEAREST)
    speichern(entroeten(klein), ZIEL / "klein.png")


ZIFFERN = ("01110 10001 10011 10101 11001 10001 01110", "00100 01100 00100 00100 00100 00100 01110",
           "01110 10001 00001 00110 01000 10000 11111", "11111 00010 00100 00010 00001 10001 01110",
           "00010 00110 01010 10010 11111 00010 00010", "11111 10000 11110 00001 00001 10001 01110",
           "00110 01000 10000 11110 10001 10001 01110", "11111 00001 00010 00100 01000 01000 01000",
           "01110 10001 10001 01110 10001 10001 01110", "01110 10001 10001 01111 00001 00010 01100")


def ziffern():
    bilder = []
    for z in ZIFFERN:
        bl = Blatt(16, 22)
        bl.kasten(0, 0, 16, 22, c(CREME, .95))
        bl.kasten(0, 0, 16, 3, c(CREME, .7))
        bl.kasten(0, 19, 16, 3, c(CREME, .7))
        for y, zeile in enumerate(z.split()):
            for x, an in enumerate(zeile):
                if an == "1":
                    bl.kasten(3 + x * 2, 4 + y * 2, 2, 2, c(EISEN))
        bilder.append(bl.im)
    streifen(bilder, "ziffern")
    figur = mann(1, -1, 1).crop((7, 0, 23, 37))
    speichern(entroeten(figur.resize((10, 23), Image.NEAREST)), ZIEL / "blechmann.png")


def kulissen():
    """Drei Pappstreifen hintereinander, je 400 breit und nahtlos. Der Himmel dahinter ist eine Fläche."""
    for name, hoch, farbe, saat, luecke in (("kulisse_fern", 74, "#9fb4b0", 4, 0), ("kulisse_nah", 96, "#5f8583", 9, 26)):
        z = random.Random(saat)
        bl = Blatt(400, 110)
        x = 0
        while x < 396:
            b = min(z.randrange(34, 62), 400 - x)
            h = z.randrange(hoch // 2, hoch)
            f = c(farbe, z.uniform(.92, 1.08))
            bl.kasten(x, 110 - h, b, h, f)
            if z.random() < .6:
                bl.flaeche([(x - 2, 111 - h), (x + b // 2, 96 - h), (x + b + 1, 111 - h)], c(farbe, .85))
            else:
                bl.kasten(x - 1, 109 - h, b + 2, 3, c(farbe, .8))
            for fx in range(x + 6, x + b - 8, 12):
                for fy in range(118 - h, 98, 17):
                    bl.kasten(fx, fy, 5, 8, c(farbe, 1.35 if z.random() < .5 else .72))
            x += b + (z.randrange(0, luecke) if luecke else 0)
        speichern(entroeten(bl.im), ZIEL / f"{name}.png")
    bl = Blatt(48, 26)                                              # Straße aus Blechplatten
    bl.kasten(0, 0, 48, 26, c("#46585c"))
    bl.kasten(0, 0, 48, 2, c("#8ba0a2"))
    for x in (0, 24):
        bl.kasten(x, 2, 1, 24, c("#35444a"))
        bl.kasten(x + 3, 5, 1, 1, c("#8ba0a2"))
        bl.kasten(x + 21, 5, 1, 1, c("#8ba0a2"))
    bl.kasten(0, 13, 48, 3, c("#141b1e"))
    speichern(entroeten(bl.im), ZIEL / "strasse.png")


if __name__ == "__main__":
    auf_der_strasse()
    front()
    hebel()
    maenner()
    hindernisse()
    kulissen()
    ziffern()
