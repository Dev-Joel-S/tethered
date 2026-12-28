"""Zeichnet den Weg aus der Stadt in den Wald: Häuser, die weniger werden, Gärten, Zäune, Wiese, die ersten Bäume.
Ein heller Tag. Kein Rot, das gehört dem Faden.
"""
import math
import random

from PIL import Image

import landschaft
from gebaeude import Blatt, c
from gemeinsam import GRAFIK, speichern
from landschaft import BODEN, Ebene
from land import baumchen, linie_von, verlauf

ZIEL = GRAFIK / "aufbruch"


def tonen(bild, farbe, dunkel):
    """Färbt eine graue Silhouette ein, dunkle Stellen in einem eigenen Ton."""
    aus = Image.new("RGBA", bild.size)
    hell, tief = c(farbe), c(dunkel)
    for y in range(bild.height):
        for x in range(bild.width):
            v, _, _, a = bild.getpixel((x, y))
            if a:
                t = max(0, min(1, (v / 255 - .45) / .55))
                aus.putpixel((x, y), tuple(int(tief[i] + (hell[i] - tief[i]) * t) for i in range(3)) + (255,))
    return aus


def rand(e, z, von, bis, linie, dicht, r, f, hell):
    """Waldrand: zur rechten Seite hin immer dichter."""
    x = von
    while x < bis:
        t = (x - von) / (bis - von)
        q = r * z.uniform(.8, 1.25) * (1 + t * .5)
        baumchen(e, z, x, linie[int(min(x, len(linie) - 1))][1] + 3, q, f, hell)
        x += dicht * z.uniform(.5, 1.5) * (1.8 - 1.5 * t)


def ebenen():
    z = random.Random(61)
    b = 820                                                         # ganz fern: Türme und Dächer, dann Hügel
    e = Ebene(b)
    verlauf(e, linie_von(z, b, 26, 9, (2, 3, 5)), "#9cbfb4", "#b4cfbe", 40)
    linie = linie_von(z, b, 12, 5, (2, 5))
    verlauf(e, linie, "#8cb596", "#a4c6a4", 34)
    rand(e, z, 330, b - 6, linie, 11, 6, c("#79a587"), c("#8ab592"))
    bild = e.fertig()
    stadt = tonen(Image.open(GRAFIK / "stadt/fern.png").convert("RGBA").crop((190, 0, 640, 400)), "#a9c3d2", "#8fabbe")
    for x in range(450):                                            # nach rechts werden die Häuser niedriger
        t = max(0, (x - 210) / 240)
        spalte = stadt.crop((x, 0, x + 1, 400 - int(t * 120)))
        bild.alpha_composite(spalte, (x, int(t * 120)))
    speichern(bild, ZIEL / "fern.png")

    b = 1420                                                        # näher: die letzten Straßen, Wiesen, der Waldrand
    e = Ebene(b)
    linie = linie_von(z, b, 8, 6, (2, 3, 5))
    verlauf(e, linie, "#7fb06a", "#699c58", 44)
    for _ in range(260):
        x, t = z.randrange(b), z.uniform(3, 30)
        e.linie([(x, linie[x][1] + t), (x + z.uniform(4, 14), linie[x][1] + t)], c(z.choice(("#8cbc74", "#74a660", "#97c47e"))))
    rand(e, z, 640, 1000, linie, 46, 13, c("#5c8f55"), c("#73a664"))
    rand(e, z, 940, b - 14, linie, 12, 24, c("#4d8049"), c("#669a57"))
    rand(e, z, 1060, b - 18, [(x, y + 6) for x, y in linie], 16, 34, c("#427142"), c("#588c4c"))
    bild = e.fertig()
    stadt = tonen(Image.open(GRAFIK / "stadt/mitte.png").convert("RGBA"), "#93b3c4", "#6f94aa")
    for x0, b0, ab, dy in ((0, 432, 0, 6), (505, 110, 455, 34), (665, 90, 590, 52)):
        stueck = stadt.crop((x0, 0, x0 + b0, 400 - dy))
        bild.alpha_composite(stueck.crop((0, 0, b0, BODEN + 4 - dy)), (ab, dy))
    speichern(bild, ZIEL / "mitte.png")


def garten():
    z = random.Random(8)
    bl = Blatt(150, 24)                                             # Lattenzaun, gestrichen, nichts fehlt
    f = "#e9e7da"
    bl.kasten(0, 9, 150, 2, c(f, .84))
    bl.kasten(0, 17, 150, 2, c(f, .78))
    for i in range(25):
        x = i * 6
        bl.kasten(x, 4, 4, 20, c(f, z.uniform(.94, 1)))
        bl.kasten(x + 1, 3, 2, 1, c(f))
        bl.kasten(x + 3, 5, 1, 19, c(f, .8))
    speichern(bl.im, ZIEL / "zaun.png")

    bl = Blatt(120, 26)                                             # geschnittene Hecke
    for x in range(1, 119):
        for y in range(3, 26):
            if y > 4 or z.random() < .75:
                bl.kasten(x, y, 1, 1, c(z.choice(("#4f8440", "#5c944a", "#467a3b", "#69a253")), 1.05 - y * .012))
    speichern(bl.im, ZIEL / "hecke.png")

    bl = Blatt(70, 20)                                              # Beet mit Sonnenblumen und Ringelblumen
    for i in range(16):
        x, h = 3 + i * 4.2 + z.uniform(-1, 1), z.uniform(7, 17)
        bl.linie([(x, 20), (x + z.uniform(-1, 1), 20 - h)], c("#5b8f45"), 1)
        ton = z.choice(("#f2cf52", "#f0e6c8", "#e8c64a", "#b7a4dc"))
        bl.oval(x, 19 - h, 1.8, 1.6, c(ton))
        bl.kasten(int(x), int(19 - h), 1, 1, c("#8b6a35"))
    for x in range(0, 70, 2):
        bl.linie([(x, 20), (x + z.uniform(-2, 2), 20 - z.uniform(2, 6))], c(z.choice(("#5b8f45", "#6fa553"))), 1)
    speichern(bl.im, ZIEL / "beet.png")

    aus = Image.new("RGBA", (28 * 6, 40))                           # Pumpe am Ortsrand: Hebel hinunter, dann läuft sie
    m = "#5d7480"
    for i in range(6):
        bl = Blatt(28, 40)
        bl.kasten(12, 8, 5, 32, c(m))
        bl.kasten(12, 8, 1, 32, c(m, 1.25))
        bl.kasten(16, 8, 1, 32, c(m, .75))
        bl.kasten(10, 6, 9, 3, c(m, .9))
        bl.kasten(13, 3, 3, 3, c(m, 1.1))
        bl.linie([(17, 14), (24, 14), (24, 18)], c(m, .85), 2)
        tief = (0, 5, 10, 5, 0, 0)[i]
        bl.linie([(11, 10), (4, 13 + tief), (2, 23 + tief * .6)], c(m, .8), 2)
        bl.kasten(9, 37, 11, 3, c("#a7a396"))
        if i >= 1:
            for y in range(19, 19 + (0, 6, 20, 20, 20, 8)[i]):
                if i < 5 or y > 24:
                    bl.kasten(24 + (y + i) % 2, y, 1, 1, c("#cfe6ea" if (y + i) % 3 else "#9cc4cf"))
            bl.kasten(21, 38, 6, 1, c("#b6d6dc"))
        aus.paste(bl.im, (i * 28, 0))
    speichern(aus, ZIEL / "pumpe.png")


def waldrand():
    """Die ersten großen Bäume, in den Farben, mit denen der Wald anfängt."""
    farben = (("wald/fern", "#9ec59e", "#7fae83"), ("wald/laub_fern", "#93c55c", "#6fa24a"), ("wald/mitte", "#66825a", "#4d6a45"),
              ("wald/laub_mitte", "#8ac45c", "#5d9640"), ("wald/nah", "#3d4f33", "#2f3f29"), ("wald/laub_nah", "#7dbb4e", "#4a8033"))
    b, bild = 620, Image.new("RGBA", (620, 400))
    for i, (name, hell, tief) in enumerate(farben):
        lage = Image.open(GRAFIK / f"{name}.png").convert("RGBA").crop((90 - 90 * (i // 2 == 0), 0, 90 - 90 * (i // 2 == 0) + b, BODEN + 6))
        bild.alpha_composite(tonen(lage, hell, tief))
    # Links fängt der Wald an: Stämme erst ab hier, das Laub hängt in runden Büscheln darüber hinaus.
    z = random.Random(3)
    bueschel = [(196 + 26 * math.sin(i * 1.7) + z.uniform(-14, 10), 6 + i * 13, z.uniform(24, 40)) for i in range(14)]
    for x in range(230):
        for y in range(BODEN + 6):
            if y >= BODEN - 8:
                drin = x > 40 + z.uniform(-30, 30)
            elif y > 190:
                drin = x > 172
            else:
                drin = x > 214 or any((x - bx) ** 2 + (y - by) ** 2 < (r + z.uniform(-1.5, 1.5)) ** 2 for bx, by, r in bueschel)
            if not drin:
                bild.putpixel((x, y), (0, 0, 0, 0))
    speichern(bild.crop((0, 0, b, BODEN + 6)), ZIEL / "waldrand.png")


if __name__ == "__main__":
    ebenen()
    garten()
    waldrand()
