"""Zeichnet, was er nachts träumt, und das Heft, in das er schreibt, was ihm auffällt. Jeder Traum hat seine eigenen
Farben, Rot kommt in keinem vor. Alles ist 480x270 groß oder passt hinein, gemalt wird es von rust/src/traeume/.
"""
import math
import random

import numpy as np
from PIL import Image, ImageDraw

from gebaeude import Blatt, c
from gemeinsam import GRAFIK, entroeten, hexfarbe, speichern
from tiere import Leinwand

ZIEL = GRAFIK / "traum"
B, H = 480, 270
BAYER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + .5) / 16


def ab(im, name):
    speichern(entroeten(im), ZIEL / f"{name}.png")


def streifen(bilder, name):
    b, h = bilder[0].size
    aus = Image.new("RGBA", (b * len(bilder), h))
    for i, bild in enumerate(bilder):
        aus.paste(bild, (i * b, 0))
    ab(aus, name)


def verlauf(stellen, b=B, h=H, stufen=22):
    """Himmel von oben nach unten, in gerasterten Stufen."""
    y = np.linspace(0, 1, h)[:, None] + np.zeros((1, b))
    m = np.tile(BAYER, (h // 4 + 1, b // 4 + 1))[:h, :b]
    t = np.clip(np.floor(y * stufen + m) / stufen, 0, 1)
    orte = [s[0] for s in stellen]
    aus = np.zeros((h, b, 4), np.uint8)
    for i in range(3):
        aus[..., i] = np.interp(t, orte, [hexfarbe(s[1])[i] for s in stellen])
    aus[..., 3] = 255
    return Image.fromarray(aus, "RGBA")


def scheibe(im, x, y, r, farbe, hof=0, kraft=.35):
    a = np.asarray(im).astype(float).copy()
    yy, xx = np.mgrid[0:a.shape[0], 0:a.shape[1]]
    d = np.hypot(xx - x, yy - y)
    m = np.tile(BAYER, (a.shape[0] // 4 + 1, a.shape[1] // 4 + 1))[:a.shape[0], :a.shape[1]]
    f = np.array(hexfarbe(farbe), float)
    if hof:
        k = np.clip(1 - (d - r) / hof, 0, 1) ** 2 * kraft
        k = np.floor(k * 12 + m) / 12
        a[..., :3] += (f - a[..., :3]) * k[..., None]
    a[d <= r, :3] = f
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")


def gerastert(im, maske, farbe):
    """Färbt um, wo die Maske (0 bis 1) heller ist als das Raster."""
    a = np.asarray(im).copy()
    h, b = a.shape[:2]
    m = np.tile(BAYER, (h // 4 + 1, b // 4 + 1))[:h, :b]
    a[(maske > m) & (a[..., 3] > 0), :3] = hexfarbe(farbe)
    return Image.fromarray(a, "RGBA")


def maserung(bl, z, x, y, b, h, f, viele, lang=(6, 30)):
    for _ in range(viele):
        w = z.randrange(*lang)
        px, py = z.randrange(x, max(x + 1, x + b - w)), z.randrange(y, y + h)
        bl.kasten(px, py, w, 1, c(f, z.choice([.88, .93, 1.08])))


# ------------------------------------------------------------------ Von oben: lauter Schirme

SCHIRME = ["#c08a3c", "#5f8f8a", "#8b76a8", "#6f8f57", "#5a7fa8", "#b9a878", "#9a7f8e", "#7f9aa0"]


def schirme():
    z = random.Random(4)
    im = Image.new("RGBA", (B, H), c("#26333b"))
    d = ImageDraw.Draw(im)
    for y in range(-6, H, 11):                                     # nasses Pflaster, schräg von oben
        for x in range(-20, B, 19):
            v = x + (y // 11 % 2) * 9 + z.randrange(-1, 2)
            t = z.choice([.92, 1, 1.05, 1.12, 1.2])
            d.rectangle([v, y, v + 17, y + 9], fill=c("#2d3c45", t)), d.line([(v + 1, y), (v + 16, y)], fill=c("#3b4d57", t))
    for _ in range(7):                                             # Pfützen
        x, y, r = z.randrange(20, B - 60), z.randrange(20, H - 30), z.randrange(12, 30)
        d.ellipse([x, y, x + 2 * r, y + r], fill=c("#35505c")), d.ellipse([x + 4, y + 3, x + 2 * r - 6, y + r - 4], fill=c("#3d5c69"))
    ab(im, "schirme_welt")
    bilder = []
    for f in SCHIRME:                                              # je drei Drehungen
        for k in range(3):
            bl = Blatt(30, 30)
            for i in range(8):
                a0, a1 = (i + k / 3) * math.pi / 4, (i + 1 + k / 3) * math.pi / 4
                hell = 1.12 if i % 2 else .94
                hell *= 1 + .16 * -math.sin((a0 + a1) / 2)
                bl.flaeche([(15, 15), (15 + 13 * math.cos(a0), 15 + 13 * math.sin(a0)), (15 + 13 * math.cos(a1), 15 + 13 * math.sin(a1))], c(f, hell))
            for i in range(8):
                a = (i + k / 3) * math.pi / 4
                bl.linie([(15, 15), (15 + 12 * math.cos(a), 15 + 12 * math.sin(a))], c(f, .74))
            bl.kasten(14, 14, 2, 2, c("#e8e2cc"))
            bilder.append(bl.im)
    streifen(bilder, "schirm")
    bl = Blatt(16, 14)                                             # wer darunter war
    bl.oval(8, 7, 7, 4, c("#2b3a4e")), bl.oval(8, 6, 3, 3, c("#1b2028")), bl.kasten(7, 4, 2, 1, c("#2f3742"))
    ab(bl.im, "von_oben")
    bilder = []
    for f in SCHIRME:                                              # die Schirme, zugeklappt
        bl = Blatt(34, 10)
        bl.flaeche([(2, 5), (24, 1), (26, 5), (24, 9)], c(f)), bl.linie([(3, 5), (24, 4)], c(f, .74)), bl.linie([(26, 5), (32, 5)], c("#d9cfae"))
        bl.linie([(32, 5), (33, 8)], c("#d9cfae"))
        bilder.append(bl.im)
    streifen(bilder, "schirm_zu")


# ------------------------------------------------------------------ Die letzte Bahn

def bahn():
    z = random.Random(12)
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#3d5350"))
    bl.kasten(0, 0, B, 34, c("#5f7770")), bl.kasten(0, 32, B, 2, c("#80988c")), bl.kasten(0, 34, B, 2, c("#2c3d3b"))
    for x in range(12, B, 96):                                     # Lampen in der Decke
        bl.kasten(x, 14, 72, 6, c("#f0e6b8")), bl.kasten(x, 20, 72, 1, c("#c9bd8c"))
    bl.kasten(0, 52, B, 3, c("#8fa69a")), bl.kasten(0, 55, B, 1, c("#2c3d3b"))         # Haltestange
    for x in range(30, B, 48):                                     # Schlaufen
        bl.kasten(x, 55, 1, 13, c("#c9b98a")), bl.oval(x, 72, 4, 4, c("#d9cfa8")), bl.oval(x, 72, 2, 2, c("#3d5350"))
    for x in range(22, B, 116):                                    # Fenster: ausgeschnitten
        bl.kasten(x - 4, 82, 100, 74, c("#6f887e")), bl.kasten(x - 4, 82, 100, 1, c("#9db4a6")), bl.kasten(x - 2, 84, 96, 70, c("#2c3d3b"))
        bl.d.rectangle([x, 86, x + 91, 151], fill=(0, 0, 0, 0))
    bl.kasten(0, 168, B, 6, c("#8a6a3f")), bl.kasten(0, 168, B, 1, c("#b18c56"))       # die Lehne und die Bank, Holz
    for y in range(174, 214, 8):
        bl.kasten(0, y, B, 7, c("#7a5c37", 1 - (y - 174) * .004)), bl.kasten(0, y, B, 1, c("#97754a"))
    maserung(bl, z, 0, 170, B, 42, "#7a5c37", 160)
    bl.kasten(0, 212, B, 12, c("#94713f")), bl.kasten(0, 212, B, 2, c("#bd975c")), bl.kasten(0, 224, B, 5, c("#4a3722"))
    bl.kasten(0, 229, B, 41, c("#26312f"))
    for x in range(0, B, 8):
        bl.kasten(x, 246, 5, 24, c("#2f3c39"))
    ab(bl.im, "bahn_wagen")
    bl = Blatt(960, 74)                                            # was draußen vorbeizieht
    bl.kasten(0, 0, 960, 74, c("#131d2b"))
    x = 0
    while x < 950:
        w, h = z.randrange(24, 60), z.randrange(18, 58)
        bl.kasten(x, 74 - h, w, h, c("#1b2838", z.choice([.9, 1, 1.1])))
        for fy in range(74 - h + 5, 70, 9):
            for fx in range(x + 4, x + w - 5, 8):
                if z.random() < .24:
                    bl.kasten(fx, fy, 3, 4, c(z.choice(["#d9b968", "#c9a657", "#a9c0b0"]), z.uniform(.7, 1)))
        x += w + z.choice([0, 0, 6, 14])
    ab(bl.im, "bahn_draussen")
    leute = (("frau", dict(mantel="#8a7a4a", hell="#a3925b", haar="#4b3b2c", rock="#3c4a4e", tasche="#5c4a35")),
             ("alter", dict(mantel="#5d6a58", hell="#73816c", haar="#c3c4bd", rock="#3a3f42", hut="#4b5648")),
             ("junge", dict(mantel="#6a7f9c", hell="#8096b2", haar="#7c6238", rock="#3f4552")),
             ("er", dict(mantel="#2b3a4e", hell="#3c4d66", haar="#1b2028", rock="#1f2732")))
    for name, f in leute:
        streifen([sitzt(f, art) for art in range(7)], f"bahn_{name}")
    bl = Blatt(22, 18)                                             # ihre Tasche
    bl.kasten(1, 6, 20, 12, c("#5c4a35")), bl.kasten(1, 6, 20, 2, c("#7b6447")), bl.linie([(5, 6), (7, 1), (15, 1), (17, 6)], c("#7b6447")), bl.kasten(10, 9, 3, 3, c("#c9b06a"))
    ab(bl.im, "bahn_tasche")


def sitzt(f, art):
    """Von vorn auf der Bank. 0 und 1 atmet, 2 rückt nach links weg, 3 schaut herüber, 4 nickt ein, 5 lehnt sich nach rechts an,
    6 zieht die Schultern hoch."""
    l = Leinwand(56, 76)
    haut, schatten = "#c4bfb2", "#98958c"
    dy = {1: .8, 4: -1, 5: -2, 6: 1.5}.get(art, 0)
    neigt = {2: -5, 3: 1, 5: 7}.get(art, 0)
    # Beine und Schuhe hängen vor der Bank
    for s in (-1, 1):
        l.linie([(s * 5, 26), (s * 5.4, 8)], 3.4, f["rock"]), l.oval(s * 6, 3.4, 4.4, 2.6, "#15191d")
    l.flaeche([(-12, 21), (12, 21), (11 + neigt * .3, 33), (-11 + neigt * .3, 33)], f["mantel"])                       # Schoß
    l.oval(neigt * .2, 27, 12.6, 6.4, f["mantel"])
    breit = 9.5 if art == 6 else 10.5
    l.flaeche([(-11.5, 27), (11.5, 27), (breit + neigt, 50 + dy), (-breit + neigt, 50 + dy)], f["mantel"])
    l.oval(neigt, 49.5 + dy, breit, 4.6, f["mantel"])
    l.flaeche([(-3 + neigt * .5, 28), (0 + neigt * .5, 28), (2.4 + neigt, 50 + dy), (-1.6 + neigt, 50 + dy)], f["hell"])     # Knopfleiste
    for s in (-1, 1):                                              # Arme, Hände im Schoß
        l.linie([(s * (breit - .6) + neigt, 47 + dy), (s * 12 + neigt * .5, 36), (s * 4, 29)], 2.7, f["hell"] if s < 0 else f["mantel"])
    l.oval(-2.6, 28.4, 2.6, 2.1, haut), l.oval(2.4, 28.2, 2.6, 2.1, schatten)
    kx, ky = {0: (0, 58), 1: (0, 58.8), 2: (-7, 57), 3: (3, 58), 4: (1, 54), 5: (14, 54), 6: (0, 57)}[art]
    if art != 6:
        l.linie([(neigt, 51 + dy), (kx, ky - 3)], 2.2, schatten)
    if "hut" not in f:
        l.oval(kx, ky + 1.4, 7, 7, f["haar"])
    l.oval(kx, ky, 5.6, 6.4, haut)
    schaut = 2 if art == 3 else -1.5 if art == 2 else 0
    if art in (4, 5):
        l.linie([(kx - 3.4, ky - .6), (kx - 1.4, ky - 1)], .4, "#4a443c"), l.linie([(kx + 1.4, ky - 1), (kx + 3.4, ky - .6)], .4, "#4a443c")
    else:
        for s in (-1, 1):
            l.pixel(kx + s * 2.2 + schaut, ky + .5, "#23262a")
    l.oval(kx + schaut * .7, ky - 1.8, .8, 1, schatten)
    if "hut" in f:
        l.oval(kx, ky + 4.4, 9.6, 1.8, f["hut"]), l.flaeche([(kx - 6, ky + 4.5), (kx + 6, ky + 4.5), (kx + 5, ky + 11), (kx - 5, ky + 11)], f["hut"])
        l.linie([(kx - 5.6, ky + 5.6), (kx + 5.6, ky + 5.6)], .5, "#2f382e")
    else:
        l.flaeche([(kx - 6.4, ky + 1.6), (kx - 5.6, ky + 7), (kx + 5.6, ky + 7), (kx + 6.4, ky + 1.6), (kx + 2, ky + 4.4), (kx - 2.4, ky + 4)], f["haar"])
        if f.get("tasche"):                                        # lange Haare
            l.linie([(kx - 6.2, ky + 2), (kx - 6.6, ky - 6)], 1.5, f["haar"]), l.linie([(kx + 6.2, ky + 2), (kx + 6.6, ky - 6)], 1.5, f["haar"])
    if art == 6:                                                   # Kragen hoch
        l.flaeche([(-7, 47), (7, 47), (7.4, 55), (3, 51.5), (-3, 51.5), (-7.4, 55)], f["hell"])
    return l.fertig()


# ------------------------------------------------------------------ Das Fließband

HAEUSCHEN = ["#c9a24a", "#5f9a8c", "#8478a8", "#c0b48c"]


def band():
    z = random.Random(31)
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#8a8f84"))
    for y in range(0, 204, 12):                                    # Kacheln
        for x in range(-12, B, 24):
            v = x + (y // 12 % 2) * 12
            bl.kasten(v, y, 23, 11, c("#969b8f", z.choice([.95, .98, 1, 1.03]))), bl.kasten(v, y, 23, 1, c("#a7ac9f"))
    bl.kasten(0, 116, B, 88, c("#5f7a78"))
    for y in range(116, 204, 12):
        for x in range(-12, B, 24):
            v = x + (y // 12 % 2) * 12
            bl.kasten(v, y, 23, 11, c("#658280", z.choice([.95, .98, 1, 1.04]))), bl.kasten(v, y, 23, 1, c("#749491"))
    bl.kasten(0, 113, B, 3, c("#4a5f5e"))
    bl.kasten(18, 84, 104, 84, c("#4c5552")), bl.kasten(18, 84, 104, 1, c("#b9bdb0")), bl.d.rectangle([22, 88, 117, 163], fill=(0, 0, 0, 0))    # Fenster
    bl.kasten(68, 88, 3, 76, c("#4c5552"))
    bl.kasten(10, 168, 122, 7, c("#b5a276")), bl.kasten(10, 168, 122, 2, c("#d3c295")), bl.kasten(10, 175, 122, 2, c("#6f6243"))   # die Fensterbank
    bl.kasten(0, 40, B, 8, c("#474f50")), bl.kasten(0, 40, B, 2, c("#6e7878"))          # das Band oben, wieder zurück
    for x in range(6, B, 22):
        bl.oval(x, 51, 4, 4, c("#353c3d")), bl.oval(x, 51, 1, 1, c("#8b9494"))
    bl.flaeche([(146, 36), (188, 36), (180, 60), (180, 156), (154, 156), (154, 60)], c("#7d8683")), bl.kasten(154, 60, 2, 96, c("#a3aca8"))      # die Rutsche
    bl.kasten(178, 60, 2, 96, c("#59615f")), bl.kasten(157, 128, 20, 28, c("#262c2d"))
    bl.kasten(144, 184, 46, 5, c("#6b756f")), bl.kasten(144, 184, 46, 1, c("#93a098")), bl.kasten(144, 177, 3, 7, c("#6b756f")), bl.kasten(187, 177, 3, 7, c("#6b756f"))    # Mulde
    for x in (152, 178):
        bl.kasten(x, 189, 4, 15, c("#565f5b"))
    bl.kasten(226, 184, 176, 6, c("#3b4243")), bl.kasten(226, 184, 176, 1, c("#616b6b"))                                  # das Band
    for x in range(236, 402, 18):
        bl.oval(x, 193, 4, 4, c("#2f3536")), bl.oval(x, 193, 1, 1, c("#7b8584"))
    for x in (228, 310, 388):
        bl.kasten(x, 190, 4, 14, c("#565f5b"))
    bl.kasten(396, 60, 84, 144, c("#4a5352")), bl.kasten(396, 60, 84, 2, c("#77827f")), bl.kasten(396, 60, 2, 144, c("#6a7572"))                  # die Kammer
    bl.kasten(406, 92, 68, 98, c("#1d2325")), bl.kasten(396, 146, 10, 44, c("#1d2325")), bl.kasten(406, 184, 68, 6, c("#3b4243"))
    for y in range(66, 88, 5):
        bl.kasten(410, y, 60, 2, c("#39403f"))
    bl.kasten(0, 204, B, 66, c("#3f4744")), bl.kasten(0, 204, B, 2, c("#59635f"))
    for x in range(0, B, 40):
        bl.kasten(x, 206, 1, 64, c("#363d3b"))
    for y in (222, 244):
        bl.kasten(0, y, B, 1, c("#363d3b"))
    ab(bl.im, "band_halle")
    im = verlauf([(0, "#22344a"), (.6, "#3c5068"), (1, "#6a7a86")], 96, 76, 9)       # was hinter dem Fenster ist, nachts und morgens
    morgen = verlauf([(0, "#7fa6b8"), (.6, "#c9cfae"), (1, "#eed79a")], 96, 76, 9)
    for i, (him, haus, an) in enumerate(((im, "#2a3646", "#46566a"), (im, "#2a3646", "#efd07a"), (morgen, "#6f7f7c", "#f2dc94"))):
        d = ImageDraw.Draw(him)
        d.polygon([(8, 76), (8, 34), (22, 22), (36, 34), (36, 76)], fill=c(haus)), d.rectangle([44, 28, 88, 76], fill=c(haus, .92)), d.polygon([(42, 28), (66, 14), (90, 28)], fill=c(haus, .8))
        for x, y in ((14, 42), (25, 42), (14, 56), (25, 56), (50, 36), (63, 36), (76, 36), (50, 52), (76, 52)):
            d.rectangle([x, y, x + 5, y + 7], fill=c(haus, .7))
        d.rectangle([63, 52, 68, 59], fill=c(an))
        if i:
            d.rectangle([65, 54, 66, 59], fill=c("#3a3a3c"))       # da steht jemand
        im = verlauf([(0, "#22344a"), (.6, "#3c5068"), (1, "#6a7a86")], 96, 76, 9)
        ab(him, f"band_fenster{i}")
    for i, f in enumerate(HAEUSCHEN):                              # Sockel, Wände, Dach, und das ganze Haus mit und ohne Licht
        teile = []
        for art in range(5):
            bl = Blatt(26, 30)
            if art in (0, 3, 4):
                bl.kasten(2, 25, 22, 5, c("#6c6a60")), bl.kasten(2, 25, 22, 1, c("#8d8a7c")), bl.kasten(10, 25, 6, 1, c("#b3ad97"))
            if art in (1, 3, 4):
                u = 30 if art == 1 else 25
                bl.kasten(4, u - 14, 18, 14, c(f)), bl.kasten(4, u - 14, 2, 14, c(f, 1.15)), bl.kasten(20, u - 14, 2, 14, c(f, .8))
                licht = "#f6dc88" if art == 4 else "#39434a"
                bl.kasten(7, u - 11, 4, 5, c(licht)), bl.kasten(15, u - 11, 4, 5, c(licht)), bl.kasten(11, u - 5, 4, 5, c("#4e3f2e"))
            if art in (2, 3, 4):
                u = 30 if art == 2 else 11
                bl.flaeche([(1, u - 1), (8, u - 10), (17, u - 10), (24, u - 1)], c("#4d5a66")), bl.linie([(8, u - 10), (17, u - 10)], c("#6d7c89")), bl.kasten(18, u - 11, 3, 6, c("#6a5d50"))
                for x in range(4, 22, 4):
                    bl.kasten(x, u - 4, 3, 1, c("#3d4853"))
            teile.append(bl.im)
        streifen(teile, f"band_haus{i}")
    bl = Blatt(10, 52)                                             # der Greifer in der Kammer
    bl.kasten(4, 0, 2, 42, c("#9aa4a0")), bl.kasten(1, 42, 8, 3, c("#c1a552")), bl.kasten(0, 45, 2, 6, c("#9aa4a0")), bl.kasten(8, 45, 2, 6, c("#9aa4a0"))
    ab(bl.im, "band_greifer")


# ------------------------------------------------------------------ Auf dem Amt

def nummer():
    z = random.Random(77)
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#8d8a6c"))
    for x in range(0, B, 6):
        bl.kasten(x, 0, 3, 150, c("#918e70"))
    bl.kasten(0, 150, B, 60, c("#5d6b52")), bl.kasten(0, 148, B, 3, c("#4a5641")), bl.kasten(0, 148, B, 1, c("#7b8a6c"))
    for x in range(0, B, 40):
        bl.kasten(x, 154, 36, 50, c("#64735a")), bl.kasten(x, 154, 36, 1, c("#75866a")), bl.kasten(x, 203, 36, 1, c("#4a5641"))
    bl.kasten(0, 210, B, 60, c("#4b4a3f")), bl.kasten(0, 210, B, 2, c("#64624f"))
    for y in range(214, H, 14):
        for x in range(-10, B, 28):
            if (x // 28 + y // 14) % 2:
                bl.kasten(x + (y - 210) // 3, y, 28, 14, c("#545345"))
    for x in (60, 190, 330, 440):                                  # Lampen
        bl.kasten(x, 0, 1, 18, c("#3b3a30")), bl.flaeche([(x - 12, 28), (x - 5, 18), (x + 5, 18), (x + 12, 28)], c("#4f6e63")), bl.kasten(x - 6, 28, 13, 2, c("#f4e7ae"))
    # der Schalter mit heruntergelassener Lade
    bl.kasten(282, 88, 84, 122, c("#6b5637")), bl.kasten(282, 88, 84, 2, c("#94784c")), bl.kasten(292, 100, 64, 62, c("#25231d"))
    for y in range(102, 160, 6):
        bl.kasten(293, y, 62, 5, c("#8c8f7f")), bl.kasten(293, y, 62, 1, c("#aab09d"))
    bl.kasten(276, 162, 96, 6, c("#9b7d4e")), bl.kasten(276, 162, 96, 1, c("#c09f68"))
    maserung(bl, z, 284, 170, 80, 38, "#6b5637", 40, (5, 20))
    # Türrahmen, das Türblatt kommt eigens
    bl.kasten(394, 104, 50, 106, c("#54452f")), bl.kasten(394, 104, 50, 2, c("#7c6846")), bl.kasten(399, 109, 40, 101, c("#f3e6b4"))
    bl.oval(419, 95, 5, 5, c("#2c2b24")), bl.oval(419, 95, 3, 3, c("#5b6b4c"))
    # wo man eine Nummer zieht
    bl.kasten(34, 158, 14, 52, c("#7f8a80")), bl.kasten(34, 158, 2, 52, c("#a3aea2")), bl.kasten(30, 142, 22, 18, c("#c08e3e")), bl.kasten(30, 142, 22, 2, c("#dcac5c")), bl.kasten(35, 152, 12, 2, c("#2b261b"))
    bl.kasten(38, 154, 6, 4, c("#e9e2c4"))
    # Papierkorb
    bl.flaeche([(222, 190), (242, 190), (239, 210), (225, 210)], c("#5f6a60")), bl.kasten(221, 189, 22, 2, c("#8a968a"))
    for x in range(225, 240, 3):
        bl.linie([(x, 192), (x + (232 - x) // 6, 208)], c("#465047"))
    for x, y in ((214, 207), (247, 208), (253, 206)):
        bl.kasten(x, y, 4, 3, c("#d9d2b6"))
    # die Anzeige
    bl.kasten(98, 40, 176, 40, c("#2b2b26")), bl.kasten(98, 40, 176, 1, c("#5b5a4e")), bl.kasten(102, 44, 168, 32, c("#15160f")), bl.kasten(130, 26, 2, 14, c("#3b3a30")), bl.kasten(240, 26, 2, 14, c("#3b3a30"))
    ab(bl.im, "nummer_halle")
    muster = ["111101101101111", "010110010010111", "111001111100111", "111001111001111", "101101111001001", "111100111001111", "111100111101111", "111001001010010", "111101111101111", "111101111001111", "000000000000010"]
    bilder = []
    for m in muster:                                               # Fallblättchen
        bl = Blatt(14, 24)
        bl.kasten(0, 0, 13, 24, c("#2c2d25")), bl.kasten(0, 0, 13, 11, c("#33342b"))
        for i, a in enumerate(m):
            if a == "1":
                bl.kasten(2 + i % 3 * 3, 4 + i // 3 * 3, 3, 3, c("#eadf9e"))
        bl.kasten(0, 11, 13, 1, c("#15160f"))
        bilder.append(bl.im)
    streifen(bilder, "nummer_ziffer")
    dunkel = []
    for m in muster[:10]:                                          # so steht sie auf seinem Abschnitt
        bl = Blatt(10, 15)
        for i, a in enumerate(m):
            if a == "1":
                bl.kasten(i % 3 * 3, i // 3 * 3, 3, 3, c("#3a3a34"))
        dunkel.append(bl.im)
    streifen(dunkel, "nummer_dunkel")
    bl = Blatt(40, 101)
    bl.kasten(0, 0, 40, 101, c("#74603f")), bl.kasten(0, 0, 40, 1, c("#97804f")), bl.kasten(0, 0, 1, 101, c("#8b744a"))
    for y in (8, 56):
        bl.kasten(7, y, 26, 38, c("#67553a")), bl.kasten(7, y, 26, 1, c("#4f4029")), bl.kasten(7, y + 37, 26, 1, c("#8b744a"))
    bl.oval(34, 52, 2, 2, c("#c8a951"))
    ab(bl.im, "nummer_tuer")
    leute = [sitzt(dict(mantel="#74804f", hell="#8a9662", haar="#b9bab2", rock="#40453c", hut="#565f3c"), 4), sitzt(dict(mantel="#7d6f8e", hell="#9586a6", haar="#5b4a38", rock="#42404e", tasche="#5c4a35"), 0),
             sitzt(dict(mantel="#7d6f8e", hell="#9586a6", haar="#5b4a38", rock="#42404e", tasche="#5c4a35"), 1), sitzt(dict(mantel="#5f8791", hell="#7ba0a9", haar="#8f8d85", rock="#3b464a"), 4)]
    streifen(leute, "nummer_leute")
    bl = Blatt(196, 26)                                            # die Bank, auf der sie sitzen
    bl.kasten(0, 0, 196, 5, c("#8c7246")), bl.kasten(0, 0, 196, 1, c("#b39459")), bl.kasten(0, 5, 196, 2, c("#594828"))
    for x in (10, 96, 182):
        bl.kasten(x, 7, 4, 19, c("#3b3a30"))
    ab(bl.im, "nummer_bank")


# ------------------------------------------------------------------ Sein Zimmer, wie er es im Kopf hat

def zimmer():
    z = random.Random(5)
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#141a1e")), bl.kasten(50, 34, 380, 196, c("#5c7a72"))
    for x in range(50, 420, 14):                                   # Tapete
        bl.kasten(x, 34, 1, 162, c("#66867d"))
        for y in range(42 + (x // 14 % 2) * 9, 190, 18):
            bl.kasten(x + 6, y, 2, 3, c("#6f9187")), bl.kasten(x + 5, y + 1, 4, 1, c("#6f9187"))
    bl.kasten(50, 34, 380, 5, c("#8c9f8e")), bl.kasten(50, 192, 380, 6, c("#4a3b2a")), bl.kasten(50, 192, 380, 1, c("#6f5a40"))
    bl.kasten(50, 198, 380, 32, c("#7d6242"))
    for y in range(198, 230, 8):
        bl.kasten(50, y, 380, 1, c("#5f4a31"))
    maserung(bl, z, 52, 199, 374, 30, "#7d6242", 90)
    bl.kasten(44, 28, 6, 208, c("#22292c")), bl.kasten(430, 28, 6, 208, c("#22292c")), bl.kasten(44, 28, 392, 6, c("#22292c")), bl.kasten(44, 230, 392, 6, c("#22292c"))
    ab(bl.im, "zimmer_wand")
    # Sechs Plätze, jeder in vier Fassungen. Die erste ist die von heute.
    f = {}
    f["fenster"] = (64, 74, [_fenster(i) for i in range(4)])
    f["bild"] = (40, 40, [_bild(i) for i in range(4)])
    f["bett"] = (96, 52, [_bett(i) for i in range(4)])
    f["tisch"] = (62, 50, [_tisch(i) for i in range(4)])
    f["stuhl"] = (34, 56, [_stuhl(i) for i in range(4)])
    f["ecke"] = (36, 84, [_ecke(i) for i in range(4)])
    for name, (_, _, bilder) in f.items():
        streifen(bilder, f"zimmer_{name}")


def ding(i, bunt=True):
    """Acht Dinge, 24 mal 26. Wer sie nicht in der Hand hat, sieht nur Grau."""
    bl = Blatt(24, 26)

    def f(farbe, k=1.0):
        r, g, b = hexfarbe(farbe)
        if not bunt:
            m = (r * .3 + g * .55 + b * .15) * .62 + 34
            r, g, b = m, m + 1, m + 4
        return tuple(int(max(0, min(255, q * k))) for q in (r, g, b)) + (255,)
    if i == 0:                                                     # Schuhe
        for x in (3, 12):
            bl.flaeche([(x, 25), (x, 17), (x + 4, 17), (x + 5, 21), (x + 9, 23), (x + 9, 25)], f("#c9963e")), bl.kasten(x, 24, 10, 2, f("#5a4326")), bl.kasten(x, 17, 4, 1, f("#eac07a"))
    elif i == 1:                                                   # Lampe
        bl.kasten(11, 12, 2, 12, f("#9a8a5e")), bl.kasten(7, 24, 10, 2, f("#7d6e48")), bl.flaeche([(3, 13), (8, 2), (16, 2), (21, 13)], f("#62b0a2")), bl.kasten(4, 12, 16, 2, f("#f4e2a0")), bl.linie([(8, 3), (5, 11)], f("#9fd8cc"))
    elif i == 2:                                                   # Radio
        bl.kasten(2, 12, 20, 14, f("#4f8f8a")), bl.kasten(2, 12, 20, 1, f("#86c4bc")), bl.kasten(4, 15, 9, 8, f("#d9cfa6")), bl.oval(17, 18, 3, 3, f("#e6c65c")), bl.linie([(18, 12), (22, 2)], f("#b8c0c0"))
        for y in (16, 18, 20):
            bl.kasten(5, y, 7, 1, f("#8b8464"))
    elif i == 3:                                                   # Hut
        bl.kasten(1, 21, 22, 3, f("#7c6aa8")), bl.flaeche([(5, 21), (6, 11), (12, 9), (18, 11), (19, 21)], f("#8f7cc0")), bl.kasten(5, 18, 14, 3, f("#e3c66a")), bl.kasten(1, 21, 22, 1, f("#ab9ad4"))
    elif i == 4:                                                   # Tasse
        bl.kasten(5, 14, 12, 10, f("#7fb6d8")), bl.kasten(6, 24, 10, 2, f("#5f94b6")), bl.kasten(5, 14, 12, 1, f("#c9e6f4")), bl.kasten(17, 16, 3, 2, f("#7fb6d8")), bl.kasten(19, 17, 2, 4, f("#7fb6d8")), bl.kasten(17, 20, 3, 2, f("#7fb6d8")), bl.kasten(8, 17, 2, 4, f("#f2ead0"))
    elif i == 5:                                                   # Buch
        bl.kasten(3, 21, 18, 5, f("#5f9a55")), bl.kasten(4, 22, 17, 2, f("#efe6c6")), bl.kasten(5, 16, 16, 5, f("#d8a848")), bl.kasten(6, 17, 15, 2, f("#efe6c6"))
    elif i == 6:                                                   # Wecker
        bl.oval(12, 17, 8, 8, f("#d9a03c")), bl.oval(12, 17, 6, 6, f("#f4eed2")), bl.linie([(12, 17), (12, 12)], f("#3b3a34")), bl.linie([(12, 17), (15, 18)], f("#3b3a34")), bl.oval(7, 8, 3, 2, f("#b98630")), bl.oval(17, 8, 3, 2, f("#b98630")), bl.kasten(5, 24, 3, 2, f("#8a6424")), bl.kasten(16, 24, 3, 2, f("#8a6424"))
    else:                                                          # Topfpflanze
        bl.flaeche([(7, 17), (17, 17), (15, 25), (9, 25)], f("#c08a56")), bl.kasten(6, 16, 12, 2, f("#dca972"))
        for x, y in ((12, 3), (6, 6), (18, 6), (3, 11), (21, 11)):
            bl.linie([(12, 16), (x, y)], f("#4f9a56")), bl.oval(x, y, 2, 3, f("#74c070"))
    return bl.im


def kaufhaus():
    """Die Treppe geht von links unten nach rechts oben. Unten ist es dasselbe, nur mit Türen und einer Bank."""
    streifen([ding(i) for i in range(8)], "dinge"), streifen([ding(i, False) for i in range(8)], "dinge_grau")
    for unten in (0, 1):
        z = random.Random(5)
        bl = Blatt(B, H)
        bl.kasten(0, 0, B, H, c("#d8c79a"))
        for x in range(0, B, 48):
            bl.kasten(x, 0, 2, H, c("#c9b684")), bl.kasten(x + 2, 0, 1, H, c("#e8dab4"))
        for x in range(26, B, 96):                                 # Lichter unter der Decke
            bl.kasten(x, 14, 44, 5, c("#fbf3d0")), bl.kasten(x, 13, 44, 1, c("#a89a70")), bl.flaeche([(x, 19), (x + 44, 19), (x + 58, 46), (x - 14, 46)], c("#e3d5aa"))
        bl.kasten(0, 0, B, 8, c("#7d8f86")), bl.kasten(0, 7, B, 2, c("#a9bab0"))
        for x in (150, 196, 242):                                  # Regale hinter der Treppe
            bl.kasten(x, 52, 36, 78, c("#8ea89c")), bl.kasten(x, 52, 36, 2, c("#b9cec4"))
            for y in range(60, 128, 17):
                bl.kasten(x + 2, y + 13, 32, 2, c("#6f887d"))
                for k in range(4):
                    if z.random() < .8:
                        w, hh = z.randrange(4, 8), z.randrange(5, 12)
                        bl.kasten(x + 3 + k * 8, y + 13 - hh, w, hh, c(z.choice(["#c2a35c", "#7aa6b8", "#a48cc0", "#8db377", "#d6caa4", "#9a8f78"])))
        # oben rechts der Absatz, unten links der Boden
        bl.kasten(352, 106, 128, 14, c("#4d6a6a")), bl.kasten(352, 106, 128, 2, c("#a9c6c0")), bl.kasten(352, 118, 128, 3, c("#354b4d"))
        bl.kasten(0, 226, B, 44, c("#4d6a6a")), bl.kasten(0, 226, B, 2, c("#a9c6c0"))
        for x in range(0, B, 30):
            bl.kasten(x, 228, 29, 8, c("#587878" if (x // 30) % 2 else "#4a6464"))
        bl.kasten(0, 236, B, 3, c("#354b4d")), bl.kasten(0, 239, B, 31, c("#7d8f86"))
        bl.flaeche([(132, 226), (352, 106), (352, 126), (164, 230), (132, 230)], c("#2c3c40"))
        bl.flaeche([(150, 230), (352, 122), (352, 134), (176, 230)], c("#5f7c7c"))
        bl.linie([(150, 230), (352, 122)], c("#8fb0aa"))
        bl.kasten(426, 84, 24, 22, c("#efe6c8")), bl.kasten(424, 82, 28, 3, c("#fbf6e0")), bl.kasten(426, 102, 24, 4, c("#c9bb92"))     # Sockel für das Ding
        if unten:
            bl.kasten(8, 128, 104, 98, c("#5d7672")), bl.kasten(12, 132, 46, 94, c("#f6dc98")), bl.kasten(62, 132, 46, 94, c("#f6dc98"))
            for x in (12, 62):
                bl.flaeche([(x, 200), (x + 46, 184), (x + 46, 226), (x, 226)], c("#eec676")), bl.kasten(x + 21, 132, 2, 94, c("#5d7672")), bl.kasten(x + 17, 178, 2, 16, c("#c8d8d0")), bl.kasten(x + 26, 178, 2, 16, c("#c8d8d0"))
            bl.kasten(40, 211, 44, 4, c("#a9824a")), bl.kasten(40, 211, 44, 1, c("#d0a866")), bl.kasten(44, 215, 3, 11, c("#5b4628")), bl.kasten(77, 215, 3, 11, c("#5b4628"))
        else:
            for x, k in ((22, 0), (64, 1)):                        # Schaufensterpuppen ohne Gesicht
                bl.oval(x + 8, 172, 4, 5, c("#efe4c6")), bl.kasten(x + 7, 177, 3, 4, c("#dccfa8")), bl.flaeche([(x, 182), (x + 17, 182), (x + 14, 208), (x + 3, 208)], c("#7aa6b8" if k else "#c2a35c")), bl.kasten(x + 7, 208, 3, 16, c("#8f8566")), bl.kasten(x + 2, 223, 13, 3, c("#6f6750"))
        ab(bl.im, "treppe_unten" if unten else "treppe_halle")
    bl = Blatt(B, H)
    glas = (190, 226, 222, 62)
    bl.flaeche([(120, 226), (120, 202), (134, 202), (354, 82), (364, 82), (364, 106), (352, 106), (132, 226)], glas)
    for k in (0, 1, 2):
        bl.linie([(120, 201 + k), (134, 201 + k), (354, 81 + k), (364, 81 + k)], c("#2b3638" if k else "#5d6f70"))
    ab(bl.im, "treppe_vorn")


def koffer():
    z = random.Random(9)
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#5f7f8c"))
    for x in range(0, B, 14):
        bl.kasten(x, 0, 6, 212, c("#587684"))
        for y in range(6 + x % 28 // 2, 210, 26):
            bl.kasten(x + 8, y, 2, 2, c("#86a4ac")), bl.kasten(x + 7, y + 2, 4, 1, c("#7796a0"))
    bl.kasten(0, 206, B, 6, c("#d9c79a")), bl.kasten(0, 206, B, 1, c("#f0e2ba"))
    bl.kasten(0, 212, B, 58, c("#8d6b43"))
    for y in range(212, H, 9):
        bl.kasten(0, y, B, 1, c("#755734"))
    maserung(bl, z, 0, 213, B, 56, "#8d6b43", 160, (6, 40))
    # das Regal
    bl.kasten(28, 96, 232, 110, c("#7a5a36")), bl.kasten(28, 96, 232, 3, c("#a98454")), bl.kasten(32, 100, 224, 46, c("#4d3a26")), bl.kasten(32, 150, 224, 21, c("#3f3020")), bl.kasten(32, 171, 224, 3, c("#a98454")), bl.kasten(32, 176, 224, 28, c("#4d3a26"))
    for k in range(26):                                            # was sonst noch dasteht, bleibt grau
        x = 34 + k * 8.4
        hh = z.randrange(14, 34)
        bl.kasten(x, 146 - hh, 7, hh, c(z.choice(["#6f7072", "#7d7d7c", "#5d6064", "#8a8884"])))
    for k in range(9):
        x = 36 + k * 24
        bl.kasten(x, 184 + k % 2 * 3, 19, 19 - k % 2 * 3, c(z.choice(["#6f7072", "#7d7d7c", "#5d6064"])))
    # das Bett
    bl.kasten(280, 196, 82, 12, c("#c6d6cf")), bl.kasten(280, 194, 82, 3, c("#e6efe6")), bl.kasten(280, 208, 82, 8, c("#9db4ae")), bl.kasten(278, 176, 4, 46, c("#6d5030")), bl.kasten(360, 186, 4, 36, c("#6d5030")), bl.kasten(284, 188, 18, 7, c("#f4f4e6"))
    # die Tür, draußen ist es grün
    bl.kasten(404, 118, 58, 100, c("#d9c79a")), bl.kasten(408, 122, 50, 96, c("#bfe6d8")), bl.flaeche([(408, 176), (424, 166), (440, 172), (458, 160), (458, 218), (408, 218)], c("#7fbf6e")), bl.flaeche([(408, 192), (430, 186), (458, 194), (458, 218), (408, 218)], c("#5fa35a"))
    bl.flaeche([(404, 122), (396, 114), (396, 226), (404, 218)], c("#8f6e42")), bl.kasten(398, 170, 2, 4, c("#e6c65c"))
    ab(bl.im, "koffer_zimmer")
    leder, hell, dunkel = "#a8743c", "#cf9c5e", "#6f4a24"
    bilder = []
    for i in range(3):
        bl = Blatt(64, 44)
        if i == 0:
            bl.flaeche([(6, 22), (10, 2), (56, 2), (60, 22)], c(leder)), bl.flaeche([(10, 20), (13, 5), (53, 5), (56, 20)], c("#d8c9a0")), bl.kasten(6, 21, 54, 8, c("#5a452c"))
        else:
            o = 14 if i == 1 else 20
            bl.kasten(6, o, 54, 30 - o + 2, c(leder)), bl.kasten(6, o, 54, 2, c(hell)), bl.kasten(6, 26, 54, 2, c(dunkel))
        bl.kasten(6, 28, 54, 16, c(leder)), bl.kasten(6, 28, 54, 2, c(hell)), bl.kasten(6, 42, 54, 2, c(dunkel))
        for x in (16, 48):
            bl.kasten(x, 28 if i < 2 else 22, 4, 8, c("#e0c878"))
        bilder.append(bl.im)
    streifen(bilder, "koffer")
    bl = Blatt(64, 44)
    bl.kasten(6, 28, 54, 16, c(leder)), bl.kasten(6, 28, 54, 2, c(hell)), bl.kasten(6, 42, 54, 2, c(dunkel)), bl.kasten(16, 28, 4, 8, c("#e0c878")), bl.kasten(48, 28, 4, 8, c("#e0c878"))
    ab(bl.im, "koffer_rand")
    bl = Blatt(30, 26)
    bl.kasten(1, 8, 28, 17, c(leder)), bl.kasten(1, 8, 28, 2, c(hell)), bl.kasten(1, 23, 28, 2, c(dunkel)), bl.kasten(1, 15, 28, 1, c(dunkel)), bl.kasten(11, 4, 8, 1, c(dunkel)), bl.kasten(11, 4, 1, 4, c(dunkel)), bl.kasten(18, 4, 1, 4, c(dunkel)), bl.kasten(6, 14, 3, 4, c("#e0c878")), bl.kasten(21, 14, 3, 4, c("#e0c878"))
    ab(bl.im, "koffer_klein")


def _fenster(i):
    bl = Blatt(64, 74)
    himmel = ("#27405c", "#7fa7b5", "#d6b271", "#38505a")[i]
    rahmen = ("#d6ceb2", "#8a6a44", "#d6ceb2", "#6f8f86")[i]
    bl.kasten(4, 2, 56, 68, c(rahmen)), bl.kasten(8, 6, 48, 60, c(himmel))
    if i == 0:
        for x, y in ((14, 14), (30, 10), (44, 20), (22, 28), (50, 12)):
            bl.kasten(x, y, 1, 1, c("#e9e6cf"))
        bl.kasten(8, 46, 20, 20, c("#1d2f42")), bl.kasten(30, 38, 26, 28, c("#1a2a3b")), bl.kasten(36, 44, 4, 5, c("#e3c268")), bl.kasten(14, 52, 3, 4, c("#e3c268"))
    elif i == 1:
        bl.oval(34, 58, 26, 14, c("#5c8259")), bl.kasten(24, 36, 3, 18, c("#5a4631")), bl.oval(25, 32, 11, 10, c("#4f7a50"))
    elif i == 2:
        bl.oval(42, 44, 8, 8, c("#f3e2a4")), bl.kasten(8, 52, 48, 14, c("#8d6f4f")), bl.kasten(14, 40, 10, 14, c("#7a5f46"))
    else:
        for y in range(8, 64, 5):
            for x in range(10 + y % 7, 54, 9):
                bl.linie([(x, y), (x - 1, y + 3)], c("#8fb0b4"))
        bl.kasten(8, 50, 48, 16, c("#2b3e46"))
    if i in (0, 1, 3):
        bl.kasten(31, 6, 2, 60, c(rahmen))
    if i in (0, 2):
        bl.kasten(8, 34, 48, 2, c(rahmen))
    bl.kasten(1, 69, 62, 4, c(rahmen, .85)), bl.kasten(1, 69, 62, 1, c(rahmen, 1.15))
    if i == 1:
        for x in (4, 52):
            bl.flaeche([(x, 2), (x + 8, 2), (x + 6, 60), (x, 66)], c("#b58f4e"))
    return bl.im


def _bild(i):
    bl = Blatt(40, 40)
    if i == 3:                                                     # nur noch der Fleck, wo es hing
        bl.kasten(8, 6, 24, 28, c("#6d8d84"))
        bl.kasten(19, 3, 2, 2, c("#3c4a46"))
        return bl.im
    if i == 2:
        bl.oval(20, 20, 15, 18, c("#a8853f")), bl.oval(20, 20, 12, 15, c("#cfc7a8")), bl.oval(20, 17, 4, 5, c("#55483a")), bl.flaeche([(12, 33), (15, 24), (25, 24), (28, 33)], c("#4a5a63"))
        return bl.im
    b, h = ((34, 26), (26, 34))[i]
    x, y = 20 - b // 2, 20 - h // 2
    bl.kasten(x, y, b, h, c(("#a8853f", "#4c3d2c")[i])), bl.kasten(x + 2, y + 2, b - 4, h - 4, c(("#a9c3bd", "#d9cda6")[i]))
    if i == 0:
        bl.flaeche([(x + 2, y + h - 3), (x + 12, y + 9), (x + 20, y + 17), (x + 26, y + 12), (x + b - 3, y + h - 3)], c("#5f8066")), bl.oval(x + 26, y + 7, 2, 2, c("#ecd68c"))
    else:
        bl.kasten(x + 12, y + 14, 2, 16, c("#56704f")), bl.oval(x + 13, y + 11, 5, 5, c("#c08a3c")), bl.oval(x + 13, y + 11, 2, 2, c("#5a4022"))
    return bl.im


def _bett(i):
    bl = Blatt(96, 52)
    decke = ("#46697f", "#a8894a", "#71875a", "#8a7aa0")[i]
    holz = ("#6b4f33", "#6b4f33", "#8d9794", "#4b3a2a")[i]
    hoch = (22, 34, 26, 14)[i]
    bl.kasten(2, 50 - hoch - 8, 4, hoch + 9, c(holz)), bl.kasten(90, 30, 4, 21, c(holz)), bl.kasten(2, 38, 92, 5, c(holz, .85))
    if i == 2:                                                     # Eisen
        for x in range(2, 6):
            bl.kasten(x, 50 - hoch - 8, 1, 2, c("#c9b45e"))
    bl.kasten(6, 26, 84, 13, c("#d8d2bd")), bl.flaeche([(28, 24), (90, 24), (91, 42), (26, 42)], c(decke)), bl.kasten(28, 24, 62, 2, c(decke, 1.18))
    if i in (1, 3):
        for x in range(32, 88, 8):
            bl.kasten(x, 27, 4, 14, c(decke, 1.12 if i == 1 else .88))
    bl.oval(16, 23, 10, 5, c("#e6e1cd")), bl.oval(17, 25, 9, 3, c("#cbc5b0"))
    return bl.im


def _tisch(i):
    bl = Blatt(62, 50)
    if i == 1:                                                     # rund
        bl.oval(31, 14, 28, 5, c("#8a693f")), bl.oval(31, 13, 28, 4, c("#a88453")), bl.kasten(28, 16, 6, 28, c("#6f5432")), bl.flaeche([(16, 49), (28, 42), (34, 42), (46, 49)], c("#6f5432"))
    else:
        f = ("#8a693f", "", "#7d8f8a", "#5a452e")[i]
        x, b = ((2, 58), (0, 0), (8, 46), (2, 58))[i]
        bl.kasten(x, 12, b, 5, c(f)), bl.kasten(x, 12, b, 1, c(f, 1.25)), bl.kasten(x + 3, 17, 4, 32, c(f, .82)), bl.kasten(x + b - 7, 17, 4, 32, c(f, .82))
        if i in (0, 3):
            bl.kasten(x + 18, 18, 22, 8, c(f, .9)), bl.kasten(x + 28, 21, 2, 2, c("#c9b45e"))
    if i == 0:
        bl.kasten(12, 5, 7, 7, c("#d9d2b8")), bl.kasten(19, 7, 2, 3, c("#d9d2b8")), bl.kasten(36, 9, 14, 3, c("#5f8d88"))
    elif i == 1:
        bl.kasten(28, 1, 6, 9, c("#6f9a90")), bl.oval(31, 1, 5, 2, c("#c9a24a"))
    elif i == 2:
        bl.kasten(16, 8, 20, 4, c("#c9b07a"))
    else:
        bl.oval(42, 9, 7, 3, c("#c7c2a8")), bl.kasten(14, 6, 4, 6, c("#3f5a68"))
    return bl.im


def _stuhl(i):
    bl = Blatt(34, 56)
    if i == 2:                                                     # ein Sessel
        bl.kasten(2, 14, 28, 30, c("#7f6f9a")), bl.oval(16, 16, 14, 8, c("#7f6f9a")), bl.kasten(0, 30, 6, 20, c("#6d5e88")), bl.kasten(27, 30, 6, 20, c("#6d5e88")), bl.kasten(5, 36, 23, 8, c("#95858f"))
        bl.kasten(3, 50, 3, 5, c("#3d3024")), bl.kasten(27, 50, 3, 5, c("#3d3024"))
        return bl.im
    if i == 3:                                                     # ein Hocker
        bl.kasten(4, 34, 26, 4, c("#a88453")), bl.kasten(4, 34, 26, 1, c("#c7a26c")), bl.linie([(8, 38), (5, 55)], c("#7a5c37"), 3), bl.linie([(25, 38), (28, 55)], c("#7a5c37"), 3)
        return bl.im
    f = ("#8a693f", "#4f6f7c")[i]
    bl.kasten(24, 4, 4, 51, c(f)), bl.kasten(5, 34, 23, 4, c(f, 1.1)), bl.kasten(6, 38, 3, 17, c(f, .85))
    if i == 0:
        for y in (8, 15, 22):
            bl.kasten(20, y, 5, 3, c(f, .9))
    else:
        bl.kasten(19, 6, 6, 22, c(f, .85))
    return bl.im


def _ecke(i):
    bl = Blatt(36, 84)
    if i == 0:                                                     # Stehlampe
        bl.kasten(17, 22, 2, 58, c("#8d7a45")), bl.kasten(9, 80, 18, 3, c("#6e5f36")), bl.flaeche([(6, 24), (12, 4), (24, 4), (30, 24)], c("#e6cf86")), bl.kasten(6, 23, 25, 1, c("#b99f56"))
    elif i == 1:                                                   # Garderobe mit Mantel
        bl.kasten(17, 4, 2, 78, c("#6b4f33")), bl.kasten(8, 82, 20, 2, c("#6b4f33")), bl.kasten(9, 8, 18, 2, c("#6b4f33")), bl.flaeche([(9, 10), (24, 10), (28, 58), (6, 58)], c("#56707c")), bl.kasten(16, 14, 1, 42, c("#435963"))
    elif i == 2:                                                   # ein großes Blatt im Topf
        bl.flaeche([(10, 66), (26, 66), (24, 83), (12, 83)], c("#b07a45"))
        for p in ([(18, 66), (8, 40), (2, 36), (10, 52)], [(18, 66), (16, 24), (20, 16), (22, 30)], [(18, 66), (28, 42), (34, 40), (27, 54)]):
            bl.flaeche(p, c("#5b8658")), bl.linie([p[0], p[1]], c("#7ba575"))
    else:                                                          # Standuhr
        bl.kasten(8, 8, 20, 74, c("#5e4730")), bl.flaeche([(7, 8), (18, 1), (29, 8)], c("#6d543a")), bl.oval(18, 20, 7, 7, c("#ddd3ae")), bl.linie([(18, 20), (18, 15)], c("#3a3328")), bl.linie([(18, 20), (22, 22)], c("#3a3328"))
        bl.kasten(12, 32, 12, 38, c("#2f261b")), bl.kasten(17, 34, 1, 24, c("#c9a951")), bl.oval(17, 60, 3, 3, c("#c9a951"))
    return bl.im


# ------------------------------------------------------------------ Das Buch

TINTE, PAPIER = "#3a3a3c", "#e4dabb"


def buch():
    bl = Blatt(B, H)
    bl.kasten(0, 0, B, H, c("#1a1713"))
    for y in range(0, H, 26):                                      # die Tischplatte
        bl.kasten(0, y, B, 25, c("#4b3b28", .9 + .1 * (y // 26 % 3)))
        for x in range((y * 37) % 60, B, 97):
            bl.kasten(x, y + 9, 44, 1, c("#3d3021"))
    bl.kasten(66, 30, 350, 220, c("#120f0c"))                      # Schatten, Einband, Seiten
    bl.kasten(62, 24, 356, 220, c("#2f5560")), bl.kasten(62, 24, 356, 2, c("#477683"))
    for i in range(4):
        bl.kasten(68 + i, 28 + i, 344 - 2 * i, 210, c(PAPIER, .74 + .06 * i))
    bl.kasten(72, 30, 336, 206, c(PAPIER))
    a = np.asarray(bl.im).astype(float).copy()
    z = np.random.default_rng(3)
    xx = np.arange(72, 408)
    falz = np.clip(np.abs(xx - 240) / 46, 0, 1)                    # zur Mitte hin wird es dunkler
    a[30:236, 72:408, :3] *= (.72 + .28 * falz ** .6)[None, :, None]
    a[30:236, 72:408, :3] *= 1 - .05 * (z.random((206, 336)) < .06)[..., None]
    im = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")
    ab(im, "buch")
    lese = Blatt(9, 60)                                            # das Lesezeichen
    lese.kasten(0, 0, 9, 56, c("#3f7f86")), lese.flaeche([(0, 56), (4, 51), (8, 56), (8, 59), (0, 59)], c("#3f7f86")), lese.kasten(1, 0, 1, 56, c("#6fb0b5"))
    ab(lese.im, "lesezeichen")
    for name, malen in (("bahn", bild_bahn), ("schirme", bild_schirme), ("band", bild_band), ("nummer", bild_nummer),
                        ("zimmer", bild_zimmer), ("knopf", bild_knopf), ("wahl", bild_wahl), ("treppe", bild_treppe), ("koffer", bild_koffer)):
        s = 4
        g = Image.new("RGBA", (136 * s, 104 * s), (0, 0, 0, 0))
        malen(Tinte(ImageDraw.Draw(g), s))
        k = np.asarray(g.resize((136, 104), Image.BOX)).astype(float)
        m = np.tile(BAYER, (27, 35))[:104, :136]
        aus = np.zeros((104, 136, 4), np.uint8)
        aus[..., :3] = hexfarbe(TINTE)
        aus[..., 3] = np.where(k[..., 3] / 255 > .22 + .5 * m, 235, 0)
        ab(Image.fromarray(aus, "RGBA"), f"seite_{name}")


class Tinte:
    """Federzeichnung: Striche und Schraffur."""

    def __init__(self, d, s):
        self.d, self.s, self.z = d, s, random.Random(2)

    def strich(self, p, w=1.0):
        q = [(x * self.s, y * self.s) for x, y in p]
        self.d.line(q, fill=(0, 0, 0, 255), width=max(1, int(w * self.s)), joint="curve")

    def voll(self, p):
        self.d.polygon([(x * self.s, y * self.s) for x, y in p], fill=(0, 0, 0, 255))

    def rund(self, x, y, rx, ry, w=None):
        k = [(x - rx) * self.s, (y - ry) * self.s, (x + rx) * self.s, (y + ry) * self.s]
        if w is None:
            self.d.ellipse(k, fill=(0, 0, 0, 255))
        else:
            self.d.ellipse(k, outline=(0, 0, 0, 255), width=int(w * self.s))

    def schraffur(self, x, y, b, h, weit=3.0, schraeg=.6, w=.55):
        t = 0.0
        while t < b:
            self.strich([(x + t, y + h), (x + t + h * schraeg, y)], w)
            t += weit

    def boden(self, y, x0=6, x1=130):
        self.strich([(x0, y), ((x0 + x1) / 2, y - .8), (x1, y + .4)], .9)
        for x in range(int(x0) + 4, int(x1) - 8, 9):
            self.strich([(x, y + 3 + x % 3), (x + 6, y + 3 + x % 3)], .5)


def mann(t, x, y, h=30, lehnt=0.0):
    """Ein Mensch, mit der Feder: Kopf, Mantel, zwei Beine."""
    t.rund(x + lehnt * h, y - h * .9, h * .085, h * .1)
    t.voll([(x + lehnt * h * .85 - h * .1, y - h * .78), (x + lehnt * h * .85 + h * .1, y - h * .78), (x + h * .14, y - h * .3), (x - h * .16, y - h * .3)])
    t.strich([(x - h * .05, y - h * .32), (x - h * .16, y)], 1.6), t.strich([(x + h * .05, y - h * .32), (x + h * .12, y)], 1.6)


def menuebuch():
    """Das Zeichen oben rechts im Menü, matt und angewählt."""
    bilder = []
    for an in (0, 1):
        bl = Blatt(26, 20)
        einband, papier, schrift = ("#3f6a72", "#e6dcc0", "#8d826b") if an else ("#46525a", "#98a0a2", "#667075")
        bl.kasten(1, 3, 24, 15, c(einband)), bl.kasten(1, 17, 24, 1, c(einband, .7)), bl.kasten(12, 17, 2, 2, c(einband))
        for x, r in ((2, -1), (13, 1)):
            bl.kasten(x, 2, 11, 14, c(papier)), bl.kasten(x, 15, 11, 1, c(papier, .82))
            bl.kasten(12 if r < 0 else 13, 2, 1, 14, c(papier, .72)), bl.kasten(11 if r < 0 else 14, 2, 1, 14, c(papier, .88))
            for j, w in enumerate((6, 7, 5, 7, 4)):
                bl.kasten(x + (1 if r < 0 else 3), 4 + j * 2, w, 1, c(schrift))
        if an:
            bl.kasten(20, 15, 2, 5, c("#d9b04a"))
        bilder.append(bl.im)
    streifen(bilder, "menue_buch")


def bild_bahn(t):
    t.strich([(8, 20), (128, 20)], 1.2), t.strich([(8, 60), (128, 60)], 1.2), t.strich([(8, 82), (128, 82)], 1.8), t.strich([(8, 86), (128, 86)], .7)
    for x in (12, 72):
        t.strich([(x, 26), (x + 50, 26), (x + 50, 52), (x, 52), (x, 26)], .9), t.schraffur(x + 6, 32, 26, 14, 4)
    for x in (44, 90):                                             # zwei auf einer Bank
        t.rund(x, 50, 5, 6), t.voll([(x - 8, 60), (x + 8, 60), (x + 10, 80), (x - 10, 80)])
        t.strich([(x - 5, 82), (x - 5, 96)], 2), t.strich([(x + 5, 82), (x + 5, 96)], 2)
    t.voll([(60, 72), (74, 72), (74, 81), (60, 81)]), t.strich([(63, 72), (65, 67), (69, 67), (71, 72)], .9)


def bild_schirme(t):
    z = random.Random(3)
    for x, y, r in ((24, 24, 13), (62, 18, 12), (104, 28, 14), (40, 58, 13), (82, 60, 12), (118, 74, 12), (18, 88, 11), (66, 90, 13)):
        ecken = [(x + r * math.cos(i * math.pi / 4), y + r * math.sin(i * math.pi / 4)) for i in range(9)]
        t.strich(ecken, 1.1)
        for p in ecken[:8]:
            t.strich([(x, y), p], .5)
        if (x, y) == (82, 60):
            t.schraffur(x - 9, y - 7, 12, 14, 2.4)
    for _ in range(34):
        x, y = z.uniform(4, 130), z.uniform(4, 98)
        t.strich([(x, y), (x - 1.4, y + 4)], .45)


def bild_band(t):
    t.boden(94)
    for i, x in enumerate((26, 62, 98)):                           # Tassen auf einem Brett, eine steht weiter hinten
        t.strich([(x - 9, 46), (x - 7, 62), (x + 7, 62), (x + 9, 46), (x - 9, 46)], 1.2), t.strich([(x + 9, 49), (x + 14, 52), (x + 8, 58)], 1)
        if i != 1:
            t.schraffur(x - 7, 50, 8, 11, 2.6)
    t.strich([(8, 63), (128, 63)], 1.8), t.strich([(14, 63), (14, 80)], 1), t.strich([(122, 63), (122, 80)], 1)
    t.strich([(56, 32), (58, 42), (66, 42), (68, 32)], .6), t.strich([(62, 20), (60, 26)], .5), t.strich([(66, 18), (64, 25)], .5)


def bild_nummer(t):
    t.strich([(34, 20), (102, 20), (102, 60), (34, 60), (34, 20)], 1.6)
    for x, m in ((44, ((0, 0), (0, 12), (12, 12), None, (12, 0), (12, 24))), (74, ((0, 0), (12, 0), (4, 24)))):       # 47
        p = []
        for q in m:
            if q is None:
                t.strich(p, 2.2)
                p = []
            else:
                p.append((x + q[0], 28 + q[1]))
        t.strich(p, 2.2)
    t.strich([(50, 6), (50, 20)], .8), t.strich([(86, 6), (86, 20)], .8)
    t.strich([(56, 74), (80, 71), (82, 90), (58, 93), (56, 74)], 1), t.strich([(62, 78), (62, 83), (67, 83)], .9), t.strich([(67, 77), (67, 88)], .9), t.rund(74, 80, 3, 2.6, .9), t.rund(74, 85, 3.4, 2.8, .9)


def bild_zimmer(t):
    t.strich([(20, 14), (116, 14), (116, 90), (20, 90), (20, 14)], 1.6)       # ein Grundriss, mehrmals verbessert
    t.strich([(20, 34), (20, 58)], 3.2), t.strich([(116, 30), (116, 52)], .7), t.strich([(113, 30), (119, 34)], .6), t.strich([(113, 40), (119, 44)], .6)
    t.strich([(50, 38), (84, 38), (84, 62), (50, 62), (50, 38)], .6), t.rund(67, 50, 16, 14, 1.3)
    t.schraffur(52, 40, 30, 20, 5, .8, .4)
    t.strich([(92, 90), (92, 76)], 1.2), t.strich([(92, 76), (102, 79), (106, 90)], .6)
    t.strich([(28, 72), (42, 72), (42, 84), (28, 84), (28, 72)], .9), t.strich([(28, 72), (42, 84)], .8), t.strich([(42, 72), (28, 84)], .8)


def bild_knopf(t):
    t.boden(96)
    t.strich([(66, 96), (66, 30)], 2.6), t.strich([(56, 8), (76, 8), (76, 40), (56, 40), (56, 8)], 1.4), t.rund(66, 17, 5, 5, 1), t.rund(66, 31, 5, 5)
    t.strich([(58, 56), (74, 56), (74, 76), (58, 76), (58, 56)], 1.3), t.rund(66, 66, 4.5, 4.5, 1.2)
    for x, y in ((92, 62), (98, 72)):                              # zwei Hände, die drücken wollen
        t.strich([(x, y), (x + 14, y + 2)], 2.6), t.strich([(x + 14, y + 2), (x + 30, y + 10)], 4), t.strich([(x - 6, y + .5), (x, y)], 1.4)
    t.strich([(40, 60), (30, 58)], .6), t.strich([(41, 66), (29, 67)], .6), t.strich([(40, 72), (31, 76)], .6)


def bild_wahl(t):
    t.rund(68, 46, 26, 13, 1.4), t.rund(68, 44, 18, 8, .8), t.strich([(68, 44), (68, 20)], 2), t.rund(68, 18, 6, 2.6, 1)
    for s in (-1, 1):
        t.strich([(68 + s * 4, 20), (68 + s * 12, 24), (68 + s * 14, 40)], .6)
    for i in range(9):                                             # links herum, mit Fußstapfen
        a = math.pi / 2 + i * .32
        t.rund(68 + 44 * math.cos(a) + (i % 2) * 2, 50 + 30 * math.sin(a), 2.6, 1.5)
    for i in range(6):
        a = math.pi / 2 - .5 - i * .42
        t.strich([(68 + 44 * math.cos(a), 50 + 30 * math.sin(a)), (68 + 44 * math.cos(a - .16), 50 + 30 * math.sin(a - .16))], .6)
    t.strich([(60, 94), (52, 97)], .8), t.strich([(76, 94), (84, 97)], .8)


def bild_treppe(t):
    t.boden(94)
    stufen = []
    for i in range(9):                                             # Stufen, und oben steht etwas
        stufen += [(20 + i * 9, 92 - i * 7), (20 + i * 9, 85 - i * 7)]
    t.strich(stufen + [(101, 29), (128, 29)], 1.6), t.strich([(24, 66), (96, 10), (110, 10)], 1)
    t.schraffur(30, 72, 60, 20, 6, .5, .4)
    t.strich([(108, 28), (108, 20), (124, 20), (124, 28)], 1), t.rund(116, 14, 5, 4.4, 1)
    for a in range(0, 360, 45):
        t.strich([(116 + 8 * math.cos(math.radians(a)), 14 + 7.6 * math.sin(math.radians(a))), (116 + 11 * math.cos(math.radians(a)), 14 + 10 * math.sin(math.radians(a)))], .5)
    mann(t, 58, 57, 26, .12)
    t.strich([(120, 48), (104, 60)], 1.2), t.strich([(110, 60), (104, 60), (106, 54)], 1.2)


def bild_koffer(t):
    t.boden(92)
    t.strich([(30, 62), (100, 62), (100, 88), (30, 88), (30, 62)], 1.6), t.strich([(30, 62), (36, 34), (94, 34), (100, 62)], 1.2)
    t.strich([(56, 75), (74, 75), (74, 80), (56, 80), (56, 75)], 1), t.schraffur(33, 65, 60, 20, 7, .6, .4)
    t.strich([(42, 61), (42, 50), (56, 50), (56, 61)], 1), t.rund(66, 54, 6, 6, 1), t.strich([(66, 54), (66, 50)], .7), t.strich([(66, 54), (69, 55)], .7)
    t.strich([(78, 61), (80, 48), (90, 48), (92, 61)], 1)
    for x in (10, 112):                                            # was nicht mehr hineinpasst
        t.strich([(x, 80), (x + 2, 90), (x + 12, 90), (x + 14, 80), (x, 80)], .9), t.strich([(x + 14, 82), (x + 18, 85), (x + 13, 88)], .7)


if __name__ == "__main__":
    schirme()
    bahn()
    band()
    nummer()
    zimmer()
    kaufhaus()
    koffer()
    buch()
    menuebuch()
