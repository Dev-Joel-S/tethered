"""Schriftzug und Icon. Jeder Buchstabe ist von Hand gesetzt und hängt an einem Faden, nur das zweite e nicht mehr.

python3 schriftzug.py --neu            schreibt Titel, Icon und die SVG-Dateien in logo/
"""
import json
import math

import numpy as np
from PIL import Image

from gemeinsam import GRAFIK, WURZEL, darf, speichern, speichern_json

HOCH, MITTEL = 33, 17        # Oberlänge und Mittelhöhe
ABSTAND = 7
LOSE = 4                     # dieser Buchstabe hängt an nichts
SCHIEF = -15                 # und liegt so schräg da
ROT = (201, 36, 36)
HELL = (226, 231, 228)
DUNKEL = (24, 30, 38)


def zeilen(*z):
    """Zeilen aus # und . Eine Zahl davor wiederholt die Zeile."""
    aus = []
    for s in z:
        mal, _, muster = s.rpartition("*")
        aus += [muster] * int(mal or 1)
    return np.array([[c == "#" for c in r] for r in aus])


BUCHSTABEN = {
    "T": zeilen("3*#################", "30*.......###......."),
    "e": zeilen("....#####....", "..#########..", ".####...####.", ".###.....###.", "3*###.......###", "2*#############",
                "3*###..........", ".###.........", ".####.....#..", "..#########..", "....#####...."),
    "t": zeilen(".....#.....", "....##.....", "7*...###.....", "2*###########", "11*...###.....", "...####....", "...########",
                "....######.", ".....####.."),
    "h": zeilen("16*###..........", "###..#####...", "###.########.", "######...####", "#####.....###", "####......###",
                "12*###.......###"),
    "r": zeilen("###..####", "###.#####", "######...", "#####....", "####.....", "12*###......"),
    "d": zeilen("16*..........###", "...#####..###", ".########.###", "####...######", "###.....#####", "###......####",
                "7*###.......###", "###......####", "###.....#####", "####...######", ".########.###", "...#####..###"),
}
# Wo der Faden ansetzt, von links gezählt.
HAKEN = {"T": 8, "e": 6, "t": 5, "h": 1, "r": 1, "d": 11}


def doppelt(b):
    """Verdoppelt ein Pixelbild und rundet dabei die Treppen (Scale2x)."""
    r = np.pad(b, 1)
    m, o, u, l, n = r[1:-1, 1:-1], r[:-2, 1:-1], r[2:, 1:-1], r[1:-1, :-2], r[1:-1, 2:]
    ecke = (o != u) & (l != n)
    aus = np.zeros((b.shape[0] * 2, b.shape[1] * 2), bool)
    for y, x, senkrecht, quer in ((0, 0, o, l), (0, 1, o, n), (1, 0, u, l), (1, 1, u, n)):
        aus[y::2, x::2] = np.where(ecke & (senkrecht == quer), quer, m)
    return aus


def kippen(b, grad):
    """Dreht einen Buchstaben im Uhrzeigersinn. Achtfach geglättet gedreht, danach wieder harte Pixel."""
    b = np.pad(b, 5)
    gross = doppelt(doppelt(doppelt(b)))
    im = Image.fromarray(gross.astype(np.uint8) * 255).rotate(-grad, Image.BICUBIC)
    b = np.asarray(im.resize((b.shape[1], b.shape[0]), Image.BOX)) > 122
    ys, xs = np.where(b)
    return b[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def plaetze():
    """Zeichen, x und y (Oberkante) im Schriftzug."""
    x, aus = 0, []
    for c in "Tethered":
        aus.append((c, x, HOCH - BUCHSTABEN[c].shape[0]))
        x += BUCHSTABEN[c].shape[1] + ABSTAND
    return aus, x - ABSTAND


def schriftzug(faden=24, sinkt=7):
    """Der fertige Schriftzug als zwei Masken: Schrift und Faden."""
    orte, breit = plaetze()
    schrift = np.zeros((faden + HOCH + sinkt + 5, breit), bool)
    rot = np.zeros_like(schrift)
    for i, (c, x, y) in enumerate(orte):
        b = BUCHSTABEN[c]
        haken = x + HAKEN[c]
        if i == LOSE:
            k = kippen(b, SCHIEF)
            y0, x0 = faden + y + sinkt - 1, x - (k.shape[1] - b.shape[1]) // 2
            schrift[y0:y0 + k.shape[0], x0:x0 + k.shape[1]] |= k
            rot[:faden - 5, haken] = True             # der Rest des Fadens, unten ausgefranst
            rot[faden - 6:faden - 3, haken + 1] = True
        else:
            schrift[faden + y:faden + y + b.shape[0], x:x + b.shape[1]] |= b
            rot[:faden + y, haken] = True
    return schrift, rot & ~schrift


def als_bild(masken, grund=None):
    h, b = masken[0][0].shape
    im = np.zeros((h, b, 4), np.uint8)
    if grund:
        im[:] = (*grund, 255)
    for maske, farbe in masken:
        im[maske] = (*farbe, 255)
    return Image.fromarray(im, "RGBA")


def als_svg(masken, pfad, grund=None, rand=0):
    """Pixel als Rechtecke, waagerecht zusammengefasst. Bleibt in jeder Größe scharf."""
    if not darf(pfad):
        return
    h, b = masken[0][0].shape
    t = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{-rand} {-rand} {b + 2 * rand} {h + 2 * rand}" shape-rendering="crispEdges">']
    if grund:
        t.append(f'<rect x="{-rand}" y="{-rand}" width="{b + 2 * rand}" height="{h + 2 * rand}" fill="#%02x%02x%02x"/>' % grund)
    for maske, farbe in masken:
        d = []
        for y in range(h):
            x = 0
            while x < b:
                if maske[y, x]:
                    von = x
                    while x < b and maske[y, x]:
                        x += 1
                    d.append(f"M{von} {y}h{x - von}v1h{von - x}z")
                x += 1
        t.append('<path fill="#%02x%02x%02x" d="%s"/>' % (*farbe, "".join(d)))
    pfad.write_text("\n".join(t + ["</svg>", ""]), encoding="utf-8")
    print("erzeugt:", pfad.relative_to(WURZEL))


# Das kleine t noch einmal für 32 mal 32 Punkte: ein Buchstabe, der auch ein Mensch mit ausgebreiteten Armen ist.
T_KLEIN = zeilen("..####......", "..####......", "3*..####......", "3*############", "7*..####......", "..#####.....", "..##########", "...########.", "....######..")


def icon():
    """32 mal 32. Der Faden läuft oben aus dem Bild."""
    n = 32
    im = np.zeros((n, n, 4), np.uint8)
    for y in range(n):
        t = round(y / (n - 1) * 5) / 5
        im[y, :, :3] = [round(a + (b - a) * t) for a, b in zip((62, 76, 90), (20, 25, 33))]
    im[..., 3] = 255
    b = T_KLEIN
    x0, y0 = 11, 9
    im[:y0, x0 + 3:x0 + 5, :3] = ROT
    im[y0:y0 + b.shape[0], x0:x0 + b.shape[1]][b] = (*HELL, 255)
    im[[0, 0, 0, 1, 1, 2, 0, 0, 0, 1, 1, 2, -1, -1, -1, -2, -2, -3, -1, -1, -1, -2, -2, -3],
       [0, 1, 2, 0, 1, 0, -1, -2, -3, -1, -2, -1, 0, 1, 2, 0, 1, 0, -1, -2, -3, -1, -2, -1]] = 0    # runde Ecken
    return Image.fromarray(im, "RGBA")


if __name__ == "__main__":
    orte, breit = plaetze()
    schief = kippen(BUCHSTABEN["e"], SCHIEF)
    blatt = np.zeros((HOCH, breit + 4 + schief.shape[1]), bool)
    daten = []
    for c, x, y in orte:
        blatt[y:, x:x + BUCHSTABEN[c].shape[1]] = BUCHSTABEN[c]
        daten.append({"x": x, "breite": BUCHSTABEN[c].shape[1], "oben": y, "haken": HAKEN[c]})
    blatt[HOCH - schief.shape[0]:, breit + 4:] = schief          # ganz rechts noch einmal das lose e, wie es daliegt
    daten.append({"x": breit + 4, "breite": schief.shape[1], "oben": HOCH - schief.shape[0], "haken": 0})
    speichern(als_bild([(blatt, (255, 255, 255))]), GRAFIK / "titel.png")
    speichern_json(daten, GRAFIK / "titel.json")
    speichern(icon().resize((256, 256), 0), GRAFIK / "icon.png")
    schrift, rot = schriftzug()
    als_svg([(schrift, HELL), (rot, ROT)], WURZEL / "logo/tethered_hell.svg")
    als_svg([(schrift, DUNKEL), (rot, ROT)], WURZEL / "logo/tethered_dunkel.svg")
