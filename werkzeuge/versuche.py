"""Zeichnet, was zu den Versuchen auf der Straße und im Viertel gehört: der Ratekasten, der Automat mit seinem Futter,
der rauchende Mülleimer samt Eimer und das Schild am Amt. Die Leute in der Schlange stehen in figuren.py.
"""
import math
import random

import numpy as np
from PIL import Image

import neubau
from gebaeude import Blatt, c
from gemeinsam import GRAFIK, entroeten, speichern

ZIEL = GRAFIK / "versuche"
neubau.ZIEL = ZIEL
bild, streifen = neubau.bild, neubau.streifen
HOLZ, BLECH, MESSING = "#6b5537", "#6d7a7c", "#b79a4e"


def tonne(bl, brennt):
    """Ein Mülleimer aus Blech mit Schlitzen. Ist etwas darin angegangen, glimmt es dahinter."""
    bl.kasten(1, 4, 13, 18, c("#46605a")), bl.kasten(1, 4, 2, 18, c("#46605a", 1.25)), bl.kasten(12, 4, 2, 18, c("#46605a", .75))
    bl.kasten(0, 3, 15, 2, c("#5b7a72")), bl.kasten(0, 21, 15, 2, c("#33453f"))
    bl.kasten(2, 2, 11, 1, c("#1c2422"))
    for y in (8, 12, 16):
        for x in (4, 7, 10):
            bl.kasten(x, y, 1, 3, c("#e8c15a" if brennt and (x + y) % 3 else "#26332f"))
    if brennt:
        bl.kasten(4, 1, 2, 2, c("#e9d27a")), bl.kasten(9, 1, 2, 2, c("#d9b95c")), bl.kasten(6, 0, 3, 3, c("#efe2a0"))


def rauch(bl, r):
    z = random.Random(r)
    f = ["#8d9594", "#7f8887", "#9ba2a0", "#747d7c"][r]
    m = 8
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - m + .5, y - m + .5)
            if d < 3.4 + r * 1.3 and z.random() > (d / (3.4 + r * 1.3)) ** 3 * .8:
                bl.kasten(x, y, 1, 1, c(f, 1.08 if y < m - 1 else .92))


def eimer(bl, voll):
    bl.linie([(1, 4), (3, 1), (7, 1), (9, 4)], c("#3f4849"))
    bl.flaeche([(0, 4), (10, 4), (9, 12), (2, 12)], c(BLECH)), bl.kasten(0, 4, 11, 1, c(BLECH, 1.35)), bl.kasten(3, 6, 1, 5, c(BLECH, 1.25))
    bl.kasten(1, 9, 8, 1, c(BLECH, .8))
    if voll:
        bl.kasten(1, 4, 9, 1, c("#8fc0cc")), bl.kasten(4, 4, 3, 1, c("#d2ecef"))


def kugel(bl):
    """Aus Kaugummi, türkis."""
    bl.kasten(0, 0, 3, 3, c("#4fb0a4")), bl.kasten(0, 0, 1, 1, c("#bfe8df")), bl.kasten(2, 2, 1, 1, c("#2f7a73"))


def schild(bl):
    """Hängt neben der Tür vom Amt: eine Uhr, und darunter ein Mond und eine Sonne."""
    bl.kasten(0, 0, 13, 19, c("#c9c6b2")), bl.kasten(0, 0, 13, 1, c("#c9c6b2", 1.15)), bl.kasten(0, 18, 13, 1, c("#c9c6b2", .75))
    bl.oval(6, 6, 4, 4, c("#38433f")), bl.oval(6, 6, 3, 3, c("#e9e6d2"))
    bl.linie([(6, 6), (6, 4)], c("#38433f")), bl.linie([(6, 6), (8, 6)], c("#38433f"))
    bl.oval(3, 14, 2, 2, c("#51607a")), bl.kasten(4, 13, 2, 2, c("#c9c6b2"))
    bl.kasten(6, 14, 2, 1, c("#38433f"))
    bl.oval(10, 14, 1, 1, c("#d3a93f"))
    for x, y in ((10, 11), (10, 17), (12, 14), (8, 13)):
        bl.kasten(x, y, 1, 1, c("#d3a93f"))


def klein(bl, an):
    """Der Kasten, wie er in der offenen Bude steht."""
    bl.kasten(2, 4, 24, 34, c(HOLZ, .8)), bl.kasten(2, 4, 24, 1, c(HOLZ, 1.3)), bl.kasten(2, 4, 1, 34, c(HOLZ, 1.1))
    bl.kasten(0, 1, 28, 3, c(HOLZ, 1.15)), bl.kasten(0, 1, 28, 1, c(HOLZ, 1.4))
    bl.kasten(4, 38, 3, 4, c(HOLZ, .6)), bl.kasten(21, 38, 3, 4, c(HOLZ, .6))
    bl.kasten(5, 7, 18, 8, c("#22282a"))
    for i in range(6):
        bl.kasten(6 + i * 3, 9, 1, 1, c("#ecd27c" if an and i < 4 else "#55564a"))
        bl.kasten(6 + i * 3, 12, 1, 1, c("#8fd0c4" if an and i < 2 else "#47565a"))
    bl.kasten(10, 18, 8, 7, c(BLECH)), bl.kasten(10, 18, 8, 1, c(BLECH, 1.3)), bl.kasten(10, 21, 8, 1, c(BLECH, .7))
    for x in (5, 20):
        bl.kasten(x, 20, 3, 3, c(MESSING)), bl.kasten(x, 20, 3, 1, c(MESSING, 1.3))
    bl.kasten(7, 29, 14, 1, c("#1c2021")), bl.kasten(12, 30, 5, 5, c("#cfc8ab")), bl.kasten(13, 31, 1, 1, c("#5a5648")), bl.kasten(15, 33, 1, 1, c("#5a5648"))


# ------------------------------------------------------------------ Von Nahem

def vorn():
    B, H = 480, 270
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#16171a"))
    for x in range(0, B, 22):
        bl.kasten(x, 0, 21, H, c("#25241f", .85 + .1 * (x // 22 % 3)))
    bl.kasten(62, 14, 356, 256, c(HOLZ, .5)), bl.kasten(66, 18, 348, 252, c(HOLZ)), bl.kasten(66, 18, 348, 2, c(HOLZ, 1.4)), bl.kasten(66, 18, 2, 252, c(HOLZ, 1.25))
    z = random.Random(5)
    for _ in range(150):                                           # Maserung
        x, y = z.randrange(70, 400), z.randrange(22, 266)
        bl.kasten(x, y, min(z.randrange(6, 34), 412 - x), 1, c(HOLZ, z.choice([.88, .93, 1.07])))
    bl.kasten(90, 34, 300, 62, c("#2b2519")), bl.kasten(92, 36, 296, 58, c("#1d2224"))
    for i in range(12):
        for y in (50, 80):
            bl.oval(134 + i * 21, y, 8, 8, c(MESSING, .7)), bl.oval(134 + i * 21, y, 6, 6, c("#14181a"))
    # vor den Reihen: ein Zahnrad und eine Hand
    for a in range(8):
        bl.oval(107 + round(6 * math.cos(a * math.pi / 4)), 50 + round(6 * math.sin(a * math.pi / 4)), 1, 1, c("#d8bd68"))
    bl.oval(107, 50, 5, 5, c("#d8bd68")), bl.oval(107, 50, 2, 2, c("#1d2224"))
    bl.kasten(103, 79, 9, 7, c("#7fbfb2"))
    for i, h in enumerate((5, 7, 6, 4)):
        bl.kasten(103 + i * 2 + (i > 0), 79 - h, 2 - (i == 1), h, c("#7fbfb2"))
    bl.kasten(100, 80, 3, 3, c("#7fbfb2"))
    bl.kasten(196, 112, 88, 68, c("#2b2519")), bl.kasten(198, 114, 84, 64, c(BLECH, .8)), bl.kasten(198, 114, 84, 1, c(BLECH, 1.3))
    for x, y in ((201, 117), (278, 117), (201, 174), (278, 174)):
        bl.kasten(x, y, 2, 2, c(BLECH, 1.4))
    bl.kasten(208, 122, 64, 48, c("#101416"))
    for x in (134, 346):
        bl.oval(x, 146, 27, 27, c(MESSING, .6)), bl.oval(x, 145, 25, 25, c(MESSING, .85))
    bl.kasten(120, 214, 240, 34, c("#2b2519")), bl.kasten(122, 216, 236, 30, c("#15191a"))
    speichern(entroeten(bl.im), ZIEL / "raten.png")


def knopf(bl, tief):
    d = 2 if tief else 0
    bl.oval(20, 21, 18, 18, c("#2b2519"))
    bl.oval(20, 20 + d, 16, 16, c("#57828a" if not tief else "#3f6067")), bl.oval(20, 18 + d, 14, 13, c("#6f9ea6" if not tief else "#4b7078"))
    bl.flaeche([(11, 18 + d), (24, 9 + d), (24, 27 + d)], c("#e8e3c8" if not tief else "#b8b49c"))


def pfeil(bl):
    """Was hinter der Klappe steht: links oder rechts, hier links."""
    bl.kasten(0, 0, 64, 48, c("#d9d0ad")), bl.kasten(0, 0, 64, 2, c("#d9d0ad", .8))
    bl.flaeche([(10, 24), (32, 8), (32, 18), (54, 18), (54, 30), (32, 30), (32, 40)], c("#2f4d57"))


def klappe(bl):
    bl.kasten(0, 0, 64, 48, c(BLECH)), bl.kasten(0, 0, 64, 1, c(BLECH, 1.4)), bl.kasten(0, 47, 64, 1, c(BLECH, .6))
    for y in range(6, 46, 7):
        bl.kasten(3, y, 58, 1, c(BLECH, .82)), bl.kasten(3, y + 1, 58, 1, c(BLECH, 1.14))
    bl.kasten(26, 20, 12, 8, c(MESSING, .9)), bl.kasten(26, 20, 12, 1, c(MESSING, 1.3))


def lampe(bl, art):
    f = {0: "#2d3230", 1: "#f0d680", 2: "#8fd6c8"}[art]
    bl.oval(6, 6, 5, 5, c(f)), bl.oval(6, 6, 3, 3, c(f, 1.0 if not art else 1.12)), bl.kasten(4, 3, 2, 2, c("#5a625e" if not art else "#fbf6dc"))


if __name__ == "__main__":
    ZIEL.mkdir(exist_ok=True)
    streifen("tonne", 15, 24, [lambda b: tonne(b, False), lambda b: tonne(b, True)])
    streifen("rauch", 16, 16, [lambda b, r=r: rauch(b, r) for r in range(4)])
    streifen("eimer", 11, 13, [lambda b: eimer(b, False), lambda b: eimer(b, True)])
    streifen("raten_klein", 28, 42, [lambda b: klein(b, False), lambda b: klein(b, True)])
    streifen("raten_knopf", 41, 42, [lambda b: knopf(b, False), lambda b: knopf(b, True)])
    streifen("raten_lampe", 13, 13, [lambda b, a=a: lampe(b, a) for a in range(3)])
    for name, b, h, malen in (("kugel", 3, 3, kugel), ("schild", 13, 19, schild), ("raten_pfeil", 64, 48, pfeil), ("raten_klappe", 64, 48, klappe)):
        bild(name, b, h, malen, False)
    vorn()
