"""Zeichnet die versunkene Stadt: Dächer über dem Wasser, darunter dieselben Fassaden wie in seiner Straße, nur viel
älter und voller Algen. Farben: helles Blau, Kalk und Türkis, das Licht kommt vom Sandboden herauf. Kein Rot.
"""
import math
import random

import numpy as np
from PIL import Image

import gebaeude
from gebaeude import BAYER, Blatt, c, schattieren
from gemeinsam import GRAFIK, entroeten, speichern
from innen import Haus, LEER
from landschaft import BODEN, Ebene

ZIEL = GRAFIK / "versunken"
ALGE = ("#5d9a7c", "#4b8a72", "#79b48c", "#3c7468")
MUSCHEL = ("#dfe6dc", "#c3d0c8", "#9fb4b0")


def lege(bl, name):
    speichern(bl.im if isinstance(bl, Blatt) else bl, ZIEL / f"{name}.png")


def decke():
    """Eine alte Decke, zusammengeschoben am Fußende. Zum Schlafen zieht er sie hoch."""
    bl = Blatt(30, 8)
    bl.flaeche([(0, 8), (2, 4), (7, 2), (13, 3), (19, 1), (25, 2), (29, 5), (30, 8)], c("#6f8f97"))
    bl.linie([(2, 4), (7, 2), (13, 3), (19, 1), (25, 2)], c("#97b3b4"))
    for x in (6, 12, 18, 24):
        bl.linie([(x, 3), (x + 2, 7)], c("#4f6f7a"))
    bl.kasten(0, 7, 30, 1, c("#46636e"))
    lege(bl, "decke")


def streifen(name, b, h, bilder):
    aus = Image.new("RGBA", (b * len(bilder), h), LEER)
    for i, malen in enumerate(bilder):
        bl = Blatt(b, h)
        malen(bl)
        aus.paste(bl.im, (i * b, 0))
    speichern(entroeten(aus), ZIEL / f"{name}.png")


def farbe(h):
    return np.array(c(h)[:3], float)


def altern(im, linie, saat, staerke=1.0, sockel=0):
    """Macht ein Bild alt. `linie` ist die Zeile, in der das Wasser steht: darüber ausgeblichen, darunter bewachsen.
    `sockel` ist, wie hoch der Sand unten daran liegt."""
    z = random.Random(saat)
    a = np.asarray(im.convert("RGBA")).astype(float)
    h, b = a.shape[:2]
    y, x = np.mgrid[0:h, 0:b]
    voll = a[..., 3] > 0
    grau = a[..., :3].mean(axis=2, keepdims=True)
    # Oben hat die Sonne alles ausgebleicht.
    bleich = a[..., :3] * .55 + grau * .2 + farbe("#e9ebdd") * .27
    unten = a[..., :3] * .62 + farbe("#7fb9bd") * .3 + grau * .06
    t = np.clip((y - linie) / 5 + .5, 0, 1)[..., None]
    a[..., :3] = np.where(voll[..., None], bleich * (1 - t) + unten * t, 0)
    # Der Rand, bis zu dem das Wasser manchmal steigt.
    for k, (dy, f, s) in enumerate(((-7, "#c9d2b4", .3), (-3, "#8fae8a", .5), (0, "#5d8a78", .62), (4, "#4b7f74", .4))):
        welle = linie + dy + np.round(1.6 * np.sin(x * .11 + saat + k) + 1.2 * np.sin(x * .037 + k * 2))
        band = voll & (np.abs(y - welle) < 2)
        a[band, :3] = a[band, :3] * (1 - s * staerke) + farbe(f) * s * staerke
    aus = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")
    bl = Blatt(b, h)
    bl.im, bl.d = aus, __import__("PIL.ImageDraw", fromlist=["x"]).Draw(aus)
    dicht = lambda px, py: 0 <= px < b and 0 <= py < h and voll[int(py), int(px)]
    # Algen hängen in Büscheln, nach unten hin mehr.
    def wuchs(px, py):
        return math.sin(px * .043 + saat * 1.7) + math.sin(py * .061 + saat) + math.sin((px + py) * .029 + saat * .6)
    for _ in range(int(b * max(0, h - linie) / 105 * staerke)):
        px, py = z.randint(0, b - 1), linie + (h - linie) * z.random() ** .7
        if not dicht(px, py) or wuchs(px, py) < .95 + z.uniform(-.25, .25):
            continue
        f = c(z.choice(ALGE), z.uniform(.85, 1.1))
        for i in range(z.randint(2, 5)):
            lang = z.randint(3, 9)
            qx = px + i * 2 - 4
            for q in range(lang):
                if dicht(qx, py + q):
                    aus.putpixel((int(qx + (q // 4) * z.choice((0, 1))) % b, int(py + q)), f)
    for _ in range(int(b * max(0, h - linie) / 420 * staerke)):
        px, py = z.randint(1, b - 3), z.randint(int(max(0, linie)), h - 2)
        if dicht(px, py) and dicht(px + 1, py + 1):
            aus.putpixel((px, py), c(z.choice(MUSCHEL)))
            aus.putpixel((px + 1, py), c(MUSCHEL[2], .8))
    # Oben etwas Moos auf den Kanten
    if linie > 6:
        for px in range(b):
            zeilen = np.nonzero(voll[:, px])[0]
            if len(zeilen) and zeilen[0] < linie - 2 and math.sin(px * .19 + saat) + math.sin(px * .067) > .5:
                aus.putpixel((px, int(zeilen[0])), c("#8fa56c", z.uniform(.85, 1.1)))
                if z.random() < .4 and voll[min(h - 1, zeilen[0] + 1), px]:
                    aus.putpixel((px, int(zeilen[0]) + 1), c("#768d5b", z.uniform(.85, 1.1)))
    for px in range(b) if sockel else ():
        hoch = sockel * (.55 + .3 * math.sin(px * .05 + saat) + .2 * math.sin(px * .13))
        for q in range(int(hoch)):
            if voll[h - 1 - q, px]:
                aus.putpixel((px, h - 1 - q), c("#d8d2ac", .92 + .1 * (q / max(1, hoch)) + z.uniform(-.03, .03)))
    return aus


# ------------------------------------------------------------------ Hintergrund

HORIZONT = BODEN - 16


def dachreihe(e, z, y, breit, hoch, f, dicht, tuerme=0):
    """Dächer, die aus dem Wasser ragen, dazu ein paar Türme."""
    x = 0
    while x < e.b:
        b = z.randint(*breit)
        if z.random() < dicht:
            h = z.uniform(*hoch)
            t = c(f, z.uniform(.95, 1.05))
            art = z.random()
            if art < .5:
                e.flaeche([(x, y + 2), (x + b / 2, y - h), (x + b, y + 2)], t)
                e.flaeche([(x + b / 2, y - h), (x + b, y + 2), (x + b * .56, y + 2)], c(f, .9))
            elif art < .85:
                e.flaeche([(x, y + 2), (x + b * .14, y - h * .8), (x + b * .86, y - h * .8), (x + b, y + 2)], t)
                for gx in (.3, .62):
                    e.kasten(int(x + b * gx), int(y - h * .5), max(2, int(b * .07)), max(3, int(h * .26)), c(f, .72))
            else:
                e.kasten(int(x), int(y - h * .55), b, int(h * .55) + 3, t)
                e.kasten(int(x), int(y - h * .55) - 2, b, 2, c(f, 1.12))
            if z.random() < .6:
                kx = x + b * z.uniform(.2, .75)
                e.kasten(int(kx), int(y - h * .95), max(2, int(b * .06)), int(h * .5), c(f, .86))
        x += b + z.randint(4, 40)
    for x, art, gross in tuerme:
        turm(e, z, x, y, int((z.uniform(.4, .55) * breit[0] + 5) * (.7 + .3 * gross)), gross * 2.4 * hoch[1], f, art)


def turm(e, z, x, y, b, h, f, art):
    """Kein Turm sieht aus wie der nächste: spitz, mit Kuppel, abgebrochen oder schief."""
    o = y - h
    if art == "kuppel":
        e.oval(x + b / 2, o, b / 2 + 1, b * .62, c(f, .84))
        e.kasten(int(x + b / 2) - 1, int(o - b * .62 - 7), 2, 8, c(f, .8))
    e.kasten(x, int(o), b, int(h) + 3, c(f, .97))
    e.kasten(x + b - max(2, b // 4), int(o), max(2, b // 4), int(h) + 3, c(f, .9))
    if art == "spitz":
        e.flaeche([(x - 3, o), (x + b / 2, o - b * 1.7), (x + b + 3, o)], c(f, .84))
    elif art == "kuppel":
        e.kasten(x - 2, int(o), b + 4, 3, c(f, 1.06))
    elif art == "stumpf":
        zacken = [(x, o + 1)]
        for k in range(1, 6):
            zacken.append((x + b * k / 6, o - (7, 1, 11, 4, 9)[k - 1] * b / 24))
        e.flaeche(zacken + [(x + b - 1, o + 1)], c(f, .97))
    elif art == "schief":
        e.flaeche([(x - 3, o), (x + b * .95, o - b * 1.35), (x + b + 3, o)], c(f, .84))
        e.linie([(x + b * .95, o - b * 1.35), (x + b * 1.12, o - b * 1.7)], c(f, .8))
    elif art == "krone":
        for k in range(3):
            e.kasten(int(x - 2 + k * (b + 4) / 3), int(o) - 6, max(3, b // 4), 7, c(f, .9))
        e.kasten(x - 2, int(o), b + 4, 4, c(f, .86))
    for q in range(z.randint(1, 3)):
        e.kasten(int(x + b / 2 - 1), int(y - h * (.86 - .26 * q)), 3, 5, c(f, .7))


def spiegelt(im, linie, staerke, saum=True):
    """Was im Wasser steht, spiegelt sich darin, in Streifen und nach unten schwächer. Am Rand liegt ein heller Saum."""
    a = np.asarray(im).astype(float)
    oben = a[:linie][::-1]
    for y in range(min(a.shape[0] - linie, 74)):
        q = int(y * 1.25)
        if q >= oben.shape[0]:
            break
        w = int(round(math.sin(y * 1.9) * (y / 22)))
        reihe = np.roll(oben[q], w, axis=0)
        da = reihe[..., 3:] / 255
        t = da * staerke * max(0, 1 - y / 74) * (.55 if y % 5 == 4 else 1)
        a[linie + y, :, :3] = a[linie + y, :, :3] * (1 - t) + reihe[..., :3] * .92 * t
    da = a[linie - 1, :, 3] > 0
    da = da | np.roll(da, 3) | np.roll(da, -3)
    if saum:
        a[linie, da, :3] = a[linie, da, :3] * .45 + farbe("#e9f8f4") * .55
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")


def meer(e, von, oben, unten, z, striche):
    a = c(oben), c(unten)
    for y in range(von, e.h):
        t = min(1, (y - von) / 46)
        t = math.floor(t * 9 + .5) / 9
        f = tuple(int(p + (q - p) * t) for p, q in zip(a[0], a[1]))
        e.linie([(0, y), (e.b, y)], f)
    for _ in range(striche):
        y = von + 1 + int(44 * z.random() ** 1.6)
        l = 3 + (y - von) * z.uniform(.2, .8)
        x = z.uniform(0, e.b)
        e.linie([(x, y), (x + l, y)], c("#eefaf6") if z.random() < .6 else c(unten, .92))


def hinten():
    z = random.Random(811)
    e = Ebene(1300)
    # Die weißen Berge, ganz weit weg
    for k, (f, hoch, schritt) in enumerate((("#cfe3ea", 62, 74), ("#c0d9e3", 42, 58))):
        x, p = -40, [(-60, HORIZONT + 2)]
        while x < e.b + 60:
            h = hoch * z.uniform(.55, 1)
            p += [(x + schritt * .5, HORIZONT - h), (x + schritt * z.uniform(.85, 1.1), HORIZONT - h * z.uniform(.3, .6))]
            x += schritt * z.uniform(.9, 1.25)
        p[-1] = (e.b + 60, p[1][1])
        e.flaeche(p + [(e.b + 60, HORIZONT + 2)], c(f))
        for (x1, y1) in p[1::2] if k == 0 else ():
            e.flaeche([(x1, y1), (x1 + 9, y1 + 9), (x1 + 4, y1 + 8), (x1 + 6, y1 + 17), (x1 - 2, y1 + 9), (x1 - 8, y1 + 12)], c("#f4fbfa"))
    dachreihe(e, z, HORIZONT, (12, 30), (5, 12), "#a9cbd4", .55,
              ((90, "spitz", .9), (122, "stumpf", .55), (430, "kuppel", 1.1), (795, "spitz", 1.25), (812, "krone", .7), (1090, "schief", .8)))
    meer(e, HORIZONT, "#b6dfe2", "#74bccb", z, 130)
    speichern(spiegelt(e.fertig(), HORIZONT, .4, False), ZIEL / "fern.png")
    e = Ebene(2300)
    linie = BODEN - 4
    dachreihe(e, z, linie, (40, 84), (18, 34), "#8fb4b8", .42,
              ((150, "spitz", 1.15), (505, "stumpf", .75), (548, "krone", 1.0), (1040, "kuppel", 1.3), (1590, "schief", .9), (1985, "spitz", .7), (2015, "stumpf", 1.05)))
    meer(e, linie, "#8fcdd6", "#5fadbf", z, 170)
    speichern(spiegelt(e.fertig(), linie, .5), ZIEL / "mitte.png")


def ertrunken(name, breit, saat, f, boden, hoehen, breiten, dichte, tuerme):
    """Die Stadt unter Wasser, weit hinten. Unten ist sie heller, weil der Sand das Licht zurückwirft."""
    z = random.Random(saat)
    h = 700
    e = Ebene(breit, h)
    x = 0
    while x < breit:
        b, hh = z.randint(*breiten), z.randint(*hoehen)
        y = boden - hh
        t = c(f, z.uniform(.95, 1.04))
        if z.random() < dichte:
            e.kasten(x, y, b, h - y, t)
            if z.random() < .55:
                e.flaeche([(x - 3, y + 1), (x + b / 2, y - b * .32), (x + b + 3, y + 1)], c(f, .93))
            else:
                e.flaeche([(x - 3, y + 1), (x + 5, y - 12), (x + b - 6, y - 12), (x + b + 3, y + 1)], c(f, .93))
            for wy in range(y + 9, boden - 8, 19):
                for wx in range(x + 7, x + b - 8, 15):
                    if z.random() < .82:
                        e.kasten(wx, wy, 6, 9, c(f, .8))
        x += b + z.choice((0, 0, z.randint(8, 34), z.randint(20, 60)))
    for _ in range(tuerme):
        x, b, hh = z.uniform(0, breit), z.randint(20, 30), z.randint(int(hoehen[1] * 1.0), int(hoehen[1] * 1.25))
        e.kasten(int(x), boden - hh, b, h, c(f, .97))
        e.flaeche([(x - 3, boden - hh), (x + b / 2, boden - hh - 26), (x + b + 3, boden - hh)], c(f, .88))
    for _ in range(breit // 26):                       # Tang
        x, hh = z.uniform(0, breit), z.uniform(20, 90)
        for k in range(3):
            p = [(x + k * 3 + math.sin(q * .9 + k + x) * 3 * q / 6, boden - hh * q / 6 * (1 - .15 * k)) for q in range(7)]
            e.linie(p, c(f, .86), 2)
    e.kasten(0, boden, breit, h - boden, c(f, 1.05))
    im = e.fertig()
    a = np.asarray(im).astype(float)
    y = np.arange(h)[:, None]
    m = np.tile(BAYER, (h // 4 + 1, breit // 4 + 1))[:h, :breit]
    t = np.clip((y - BODEN) / (boden - BODEN), 0, 1) * .55
    t = np.floor(t * 12 + m) / 12
    a[..., :3] = a[..., :3] * (1 - t[..., None]) + farbe("#c5eee6") * t[..., None]
    a[:BODEN + 3] = 0                                  # über Wasser ist davon nichts zu sehen
    speichern(Image.fromarray(a.astype(np.uint8), "RGBA"), ZIEL / f"{name}.png")


def ebenen():
    hinten()
    ertrunken("tiefe_fern", 1180, 821, "#5fb2c6", BODEN + 170, (90, 150), (44, 92), .8, 3)
    ertrunken("tiefe_mitte", 1460, 822, "#4299b4", BODEN + 196, (70, 138), (64, 126), .6, 1)
    z = random.Random(823)                                    # ganz vorn, Tang und ein Fensterkreuz
    e = Ebene(1700, 700)
    for x in (160, 700, 1190, 1480):
        for k in range(z.randint(5, 9)):
            xx, hh = x + z.uniform(-34, 34), z.uniform(80, 170)
            w, f = z.uniform(0, 6), z.choice(("#175a72", "#1c6679", "#134f69"))
            weg = lambda t: xx + math.sin(t * 5.5 + w) * 9 * t
            n = int(hh)
            for q in range(n):                                  # ein breites Band, das nach oben schmal wird und sich wellt
                t = q / n
                b = (3.4 + 1.6 * math.sin(t * 21 + w)) * (1 - t) ** .45 + .6
                e.linie([(weg(t) - b, BODEN + 300 - q), (weg(t) + b, BODEN + 300 - q)], c(f))
                if q % 3 == 0 and t < .9:
                    e.linie([(weg(t), BODEN + 300 - q), (weg(t), BODEN + 299 - q)], c(f, 1.22))
    speichern(e.fertig(), ZIEL / "vorn.png")


# ------------------------------------------------------------------ Häuser

FUSS = 2                     # so viele Pixel steckt ein Haus im Sand


def fange(pfad, *a, **k):
    """Lässt ein Haus der Stadt zeichnen, ohne dass es dort gespeichert wird."""
    fang = {}
    echt, gebaeude.speichern = gebaeude.speichern, lambda im, p: fang.setdefault(p.stem, im)
    try:
        gebaeude.haus(pfad, *a, **k)
    finally:
        gebaeude.speichern = echt
    return next(iter(fang.values()))


# Dieselben Häuser wie in seiner Straße, nur leer. Die Höhe ist so gewählt, dass die Traufe knapp über dem Wasser liegt.
HAEUSER = (
    ("haus1", 142, 194, "#c2a552", "#4c5f6a", 2, 3, 3, "walm", None, (0, "#3f6f6c"), None, "#d3cfb8"),
    ("haus2", 116, 194, "#5f8fa8", "#4a5a52", 5, 2, 3, "giebel", "#3d6076", (1, "#c0a24a"), None, "#d0d4cf"),
    ("haus3", 168, 194, "#8fa872", "#54625f", 9, 4, 3, "walm", None, (3, "#4a5f7d"), ("#c2a446", False), "#d6d6c2"),
    ("haus4", 124, 194, "#cfc49a", "#56656f", 13, 2, 3, "giebel", "#6b8a63", (0, "#5b7a52"), None, "#a7a88f"),
    ("haus5", 156, 194, "#7c86a8", "#474f63", 19, 3, 3, "walm", None, (2, "#c2a552"), ("#3f8f8a", False), "#d2d4d2"),
    ("haus6", 132, 194, "#6fa396", "#4b5a5e", 23, 3, 2, "walm", "#c4b06a", (1, "#46557a"), None, "#d8d6c0"),
    ("heim", 120, 194, "#a9b4b0", "#465562", 29, 2, 2, "giebel", "#4f6f86", (0, "#34506b"), None, "#dcdcd0"),
)
WASSER = 194 - 142 - FUSS    # die Zeile, in der bei einem Haus das Wasser steht (Boden 342, Wasser 200)


def haeuser():
    for name, b, h, wand, dach, saat, spalten, reihen, form, laden, tuer, unten, rahmen in HAEUSER:
        im = fange(f"x/{name}", b, h, wand, dach, saat, spalten, reihen, ("loch", "loch", "dunkel", "bretter") if name != "heim" else ("dunkel",),
                   form, laden, tuer, .45 if name != "heim" else .0, unten, rahmen=rahmen)
        speichern(altern(im, WASSER, saat, 1.0 if name != "heim" else .6, 7), ZIEL / f"{name}.png")
    treppe()
    for name, linie, sockel in (("brunnen", -20, 9), ("laterne", -20, 0), ("bank", -20, 3), ("stand", -20, 5), ("bank_oben", None, 0)):
        im = Image.open(GRAFIK / f"stadt/{name}.png").convert("RGBA")
        if name == "laterne":                          # Hier brennt schon lange nichts mehr
            a = np.asarray(im).astype(float)
            hell = a[..., :3].sum(axis=2) > 480
            a[hell, :3] = farbe("#8fb0a8")
            im = Image.fromarray(a.astype(np.uint8), "RGBA")
        l = im.height if linie is None else linie
        speichern(altern(im, l, len(name), .8, sockel), ZIEL / f"{name}.png")


def treppe():
    """Dieselbe Treppe wie bei ihm, nur mit elf Stufen mehr, denn sie fängt unten auf dem Grund an."""
    alt = Image.open(GRAFIK / "stadt/treppe.png").convert("RGBA")
    b, h = 11 * 6, 11 * 4
    im = Image.new("RGBA", (alt.width + b, alt.height + h))
    for ort in ((b, h), (0, h), (b, 0)):
        im.alpha_composite(alt, ort)
    speichern(altern(im, h + 164 - 142, 6, .9, 6), ZIEL / "treppe.png")
    alt = Image.open(GRAFIK / "stadt/terrasse.png").convert("RGBA")
    wand = alt.crop((363, 52, 820, 172))
    im = Image.new("RGBA", (820, 216))
    for x in (0, 363):
        for y in (52, 52 + 80, 52 + 96):
            im.paste(wand, (x, y))
    im.alpha_composite(alt.crop((0, 0, 820, 52)))
    im = Image.fromarray(np.asarray(im).copy(), "RGBA")
    speichern(altern(im, 70, 9, .9, 6), ZIEL / "terrasse.png")


def bogen():
    """Ein Pfeiler der alten Brücke. Unten ist er offen."""
    from stadtrand import mauerwerk
    b, hh, tuer = 60, 262, 54
    z = random.Random(67)
    bl = Blatt(b, hh)
    mauerwerk(bl, z, 6, 14, 48, hh - 14, "#a9ab95", "#8c8f7c", 10, .25)
    bl.kasten(0, 8, b, 8, c("#c9cbb0")); bl.kasten(0, 16, b, 2, c("#7d7f6c"))
    bl.flaeche([(0, 8), (0, 0), (9, 3), (14, 1), (22, 5), (31, 2), (40, 6), (47, 4), (59, 8)], c("#a7a98f"))   # hier ging sie weiter
    mauerwerk(bl, z, 6, hh - tuer, 48, tuer, "#4f6a70", "#3f575d", 9, .1)
    bl.kasten(4, hh - tuer - 3, 52, 4, c("#c9cbb0", .9)); bl.kasten(6, hh - tuer + 1, 48, 3, c("#2f454c"))
    speichern(altern(schattieren(bl.im, 1.05, .82, .95), 200 - (406 - hh), 67, 1, 5), ZIEL / "bogen.png")


# ------------------------------------------------------------------ Häuser, in die man hineinkommt

# Feste Stellen, gemessen von der linken oberen Ecke des Bildes: x, y, Breite, Höhe. Die Szene nimmt dieselben
# Zahlen, siehe szenen/versunken.py. "ort" ist die Ecke in der Welt, das Wasser steht bei 200.
PLAN = {
    "dachboden": dict(ort=(1526, 98), gross=(150, 246), fest=[
        (0, 74, 138, 7), (14, 6, 40, 6), (94, 6, 44, 6), (0, 6, 14, 75), (136, 6, 14, 28), (136, 81, 14, 14), (0, 81, 14, 14)]),
    "amt": dict(ort=(2690, 96), gross=(460, 248), fest=[
        (26, 0, 408, 6),                                                                  # First
        (0, 60, 326, 6), (386, 60, 74, 6),                                                # Boden vom Dach
        (0, 130, 30, 6), (66, 130, 166, 6), (268, 130, 192, 6), (372, 94, 40, 36),        # zweiter Stock, Aktenschrank
        (0, 190, 96, 6), (134, 190, 250, 6), (420, 190, 40, 6),                           # erster Stock
        (0, 60, 8, 148), (452, 60, 8, 24), (452, 130, 8, 118), (200, 196, 8, 12), (210, 136, 8, 54), (204, 66, 8, 64)]),
    "kino": dict(ort=(4500, 130), gross=(560, 272), fest=[
        (0, 0, 560, 6), (0, 0, 10, 232), (150, 86, 10, 32), (150, 126, 10, 106), (0, 86, 160, 6), (160, 80, 320, 6),
        (0, 160, 60, 6), (100, 160, 50, 6), (470, 80, 10, 146), (550, 0, 10, 96), (550, 140, 10, 132), (480, 80, 70, 6)]),
    "werk": dict(ort=(5300, 20), gross=(464, 324), fest=[
        (0, 0, 464, 6), (0, 0, 14, 120), (0, 168, 60, 7), (0, 168, 14, 156), (150, 0, 14, 280), (300, 0, 14, 280),
        (254, 88, 46, 13), (404, 64, 96, 13), (450, 0, 14, 16), (450, 64, 14, 260)]),
    "halle": dict(ort=(6800, 172), gross=(1240, 262), luft=(96, 620, 1144), fest=[
        (0, 46, 1240, 14), (0, 60, 12, 138), (1228, 60, 12, 138)]
        + [(l + s, 60, 6, 34) for l in (96, 620, 1144) for s in (-54, 48)]),
}


class Schnitt(Haus):
    """Ein Haus im Aufriss, mit eigenen Maßen: y = 0 ist der obere Bildrand."""

    def __init__(self, breite, hoehe, saat):
        self.b, self.o = breite, 0
        self.bl = Blatt(breite, hoehe)
        self.z = random.Random(saat)

    def nass(self, linie, saat, name, staerke=.8, sockel=0):
        im = schattieren(self.bl.im, 1.04, .9, .97)
        speichern(altern(im, linie, saat, staerke, sockel), ZIEL / f"{name}.png")

    def treibt(self, x, y, was="stuhl"):
        """Holz schwimmt oben. Unter den Decken hängen die Möbel kopfüber im Wasser."""
        klein = Schnitt(44, 30, 1)
        getattr(klein, was)(4, 29)
        im = klein.bl.im.rotate(166, resample=Image.NEAREST)
        self.bl.im.alpha_composite(im, (int(x), int(y)))


def loecher(im, *kaesten):
    for x, y, b, h in kaesten:
        im.paste((0, 0, 0, 0), (x, y, x + b, y + h))


def dachflaeche(h, x0, x1, oben, unten, f, schraeg=26):
    h.flaeche([(x0 + schraeg, oben), (x1 - schraeg - 1, oben), (x1 - 1, unten), (x0, unten)], c(f))
    for y in range(oben + 4, unten, 4):
        t = (y - oben) / (unten - oben)
        l, r = x0 + schraeg * (1 - t), x1 - 1 - schraeg * (1 - t)
        h.linie([(l, y), (r, y)], c(f, .82))
        for x in range(int(l) + (y % 8), int(r), 8):
            h.linie([(x, y - 3), (x, y)], c(f, .88))
    h.linie([(x0 + schraeg, oben), (x1 - schraeg - 1, oben)], c(f, 1.3))


def dachboden():
    """Der trockene Dachboden. Er steht höher als die Häuser daneben."""
    p = PLAN["dachboden"]
    b, hh = p["gross"]
    linie = 200 - p["ort"][1]
    im = fange("x/hoch", b, hh, "#b7a987", "#5a6468", 71, 3, 3, ("loch", "dunkel", "bretter"), "walm", None, (1, "#4a5f7d"), .4, rahmen="#cfcdb8", dachhoehe=81)
    h = Schnitt(b, hh, 5)
    h.kasten(8, 6, b - 16, 70, c("#6d6656", .62))
    for x in range(12, b - 12, 17):                             # Sparren
        h.linie([(x, 8), (x, 73)], c("#5d563f", .8), 3)
        h.linie([(x - 1, 8), (x - 1, 73)], c("#7a7258", .9))
    for y in (22, 44):
        h.linie([(10, y), (b - 11, y)], c("#4a4536", .9), 2)
    h.kasten(52, 6, 42, 3, LEER)
    h.decke(0, b, 74, 7)
    h.kasten(0, 6, 14, 76, c("#5f665f")); h.linie([(13, 8), (13, 73)], c("#7b8379"))
    h.kasten(136, 6, 14, 30, c("#5f665f"))
    h.kasten(136, 36, 14, 38, LEER); h.kasten(134, 34, 16, 3, c("#8b8f80")); h.kasten(134, 73, 16, 8, c("#7a7258"))
    h.schrank(18, 74, 22, 34, "#5d5a48", offen=True)
    for x, y, bb, hb in ((58, 62, 16, 12), (60, 52, 12, 10), (112, 60, 18, 14)):
        h.kasten(x, y, bb, hb, c("#7d7456")); h.kasten(x, y, bb, 2, c("#9a9068")); h.linie([(x + bb // 2, y), (x + bb // 2, y + hb)], c("#5f583f"))
    speichern(schattieren(h.bl.im, 1.05, .9), ZIEL / "dachboden_innen.png")
    loecher(im, (52, 0, 42, 12), (136, 37, 14, 37))
    aus = altern(im, linie, 71, 1, 7)
    aus = Image.fromarray(np.asarray(aus).copy(), "RGBA")
    loecher(aus, (136, 37, 14, 37))
    speichern(aus, ZIEL / "dachboden_vorn.png")
    bl = Blatt(46, 9)                                           # das Stück Dach, das nachgibt
    for x in range(0, 46, 6):
        for y in range(3):
            bl.kasten(x + (y % 2) * 3 - 1, y * 3, 5, 3, c("#5a6468", .82 + .1 * ((x // 6 + y) % 3)))
    bl.linie([(0, 0), (45, 0)], c("#a8a58c"))
    lege(bl, "ziegel_morsch")


def amt():
    p = PLAN["amt"]
    b, hh = p["gross"]
    linie = 200 - p["ort"][1]
    h = Schnitt(b, hh, 19)
    h.raum(20, 440, 60, 8, "#7f7a62", False)
    h.raum(8, 204, 130, 66, "#8fa39a"); h.raum(212, 452, 130, 66, "#a59f7c")
    h.raum(8, 210, 190, 136, "#a39c79"); h.raum(218, 452, 190, 136, "#86a0a6")
    h.raum(8, 200, 246, 196, "#7f9aa0"); h.raum(208, 452, 246, 196, "#a0997a")
    for x, u, art in ((40, 128, "vorhang"), (150, 128, "leer"), (292, 128, "leer"), (424, 128, "vorhang"),
                      (20, 190, "leer"), (150, 190, "scherben"), (250, 190, "leer"), (330, 190, "vorhang"), (428, 190, "leer"),
                      (50, 246, "scherben"), (150, 246, "leer"), (240, 246, "leer"), (330, 246, "bretter"), (404, 246, "leer")):
        h.fenster(x, u, 20, 24, 14, art)
    for x in (90, 180, 290, 392):                               # Dachgauben von innen
        h.kasten(x, 22, 20, 18, LEER); h.linie([(x - 1, 21), (x + 20, 21), (x + 20, 40), (x - 1, 40), (x - 1, 21)], c("#8b8f80", .8)); h.linie([(x + 10, 22), (x + 10, 39)], c("#8b8f80", .7))
    # Schalter, Aktenschränke, eine lange Theke: ein Amt
    h.kasten(248, 222, 92, 24, c("#6d6447")); h.kasten(246, 220, 96, 3, c("#8f8560"))
    for x in range(252, 338, 14):
        h.linie([(x, 224), (x, 245)], c("#544d37"))
    for x in (264, 296, 320):
        h.kasten(x, 206, 2, 14, c("#4d5552")); h.kasten(x - 8, 204, 18, 2, c("#6f7974"))
    for x in (14, 34, 164):
        h.schrank(x, 246 if x < 160 else 190, 18, 36, "#6a7669")
        for y in (12, 22):
            h.kasten(x + 3, (246 if x < 160 else 190) - 36 + y, 12, 1, c("#4b554c"))
    h.schrank(300, 190, 20, 38, "#66705f", offen=True); h.tisch(340, 190, 40); h.stuhl(226, 130); h.tisch(290, 130, 44); h.stuhl(340, 130, -1)
    h.schrank(373, 130, 19, 34, "#6a7669"); h.schrank(393, 130, 19, 34, "#5f6b60")
    for y in (104, 114, 122):
        h.kasten(376, y, 13, 1, c("#46504a")); h.kasten(396, y, 13, 1, c("#46504a"))
    h.bild(238, 140, 14, 12, 2); h.bild(110, 84, 12, 15, -2); h.bild(420, 208, 15, 12, 1)
    h.schrank(60, 60, 26, 30, "#5d5a48"); h.tisch(230, 60, 30)
    for q in (222, 272, 392):
        h.treibt(q, 194, "stuhl")
    h.decke(0, 326, 60, 6, rechts=True); h.decke(386, 460, 60, 6, links=True)
    h.decke(0, 30, 130, 6, rechts=True); h.decke(66, 232, 130, 6, True, True); h.decke(268, 460, 130, 6, links=True)
    h.decke(0, 96, 190, 6, rechts=True); h.decke(134, 384, 190, 6, True, True); h.decke(420, 460, 190, 6, links=True)
    h.kasten(0, 246, b, 2, c("#c9c39c"))
    h.wand(0, 66, 246, 8, 38); h.wand(452, 66, 130, 8, 46); h.wand(452, 136, 246, 8)
    h.wand(200, 196, 246, 8, 38); h.wand(210, 136, 190, 8); h.wand(204, 66, 130, 8)
    h.schutt(120, 246, 40, 7); h.schutt(376, 246, 50, 9)
    dachflaeche_maske = Blatt(b, 64)
    dachflaeche_maske.flaeche([(20, 0), (b - 21, 0), (b - 1, 60), (0, 60)], (255, 255, 255, 255))
    a, m = np.asarray(h.bl.im).copy(), np.asarray(dachflaeche_maske.im)[..., 3]
    a[:60][m[:60] == 0] = 0
    h.bl.im = Image.fromarray(a, "RGBA")
    h.nass(linie, 19, "amt_innen", .7, 5)

    im = fange("x/amt", b, hh, "#b9b4a0", "#54646b", 77, 11, 3, ("loch", "dunkel", "bretter", "loch"), "walm", None, None, .5, rahmen="#dcdac8", dachhoehe=60)
    bl = Blatt(b, hh)
    bl.im.alpha_composite(im); bl.d = __import__("PIL.ImageDraw", fromlist=["x"]).Draw(bl.im)
    for x in (112, 226, 340):                                   # Pfeiler machen es wichtig
        bl.kasten(x, 66, 7, hh - 75, c("#cfcbb8", .95)); bl.kasten(x - 2, 64, 11, 4, c("#e2dfcd")); bl.kasten(x - 2, hh - 12, 11, 4, c("#b4b09c"))
    bl.flaeche([(150, 66), (309, 66), (229, 26)], c("#c4c0ab")); bl.linie([(150, 66), (229, 26), (309, 66)], c("#e2dfcd"), 3)
    bl.oval(229, 52, 10, 10, c("#8f9a94")); bl.oval(229, 52, 8, 8, c("#d9dccb")); bl.linie([(229, 52), (229, 46)], c("#39444a")); bl.linie([(229, 52), (233, 55)], c("#39444a"))
    loecher(bl.im, (0, 208, 8, 38), (452, 84, 8, 46))
    speichern(altern(bl.im, linie, 77, 1, 7), ZIEL / "amt_vorn.png")


def kino():
    p = PLAN["kino"]
    b, hh = p["gross"]
    linie = 200 - p["ort"][1]
    h = Schnitt(b, hh, 23)
    z = h.z
    h.kasten(0, 0, b, 86, c("#6c7472")); h.kasten(0, 74, b, 12, c("#59625f"))
    h.raum(10, 150, 160, 92, "#8a7f66", False)                  # Vorführraum
    h.raum(10, 150, 270, 166, "#93906f")                        # Vorraum
    h.kasten(160, 86, 310, 184, c("#33505f"))                   # der Saal, dunkel gestrichen
    for x in range(166, 470, 22):
        h.kasten(x, 88, 11, 180, c("#2e4958")); h.linie([(x, 88), (x, 267)], c("#3f6070"))
    h.kasten(160, 86, 310, 9, c("#8a7d50", .8)); h.linie([(160, 95), (469, 95)], c("#b3a56e", .8))
    h.kasten(480, 86, 70, 184, c("#7c8c8a", .7))
    for y in range(96, 268, 16):
        h.linie([(480, y), (549, y)], c("#7c8c8a", .6))
    h.kasten(326, 114, 138, 126, c("#8a7d50", .75))             # Rahmen und Leinwand
    h.kasten(330, 118, 130, 118, c("#c9d6cd", .92))
    for _ in range(9):
        x, y, r = z.randint(334, 446), z.randint(122, 226), z.randint(3, 9)
        h.bl.oval(x, y, r, r * .6, c("#b2c4bb", z.uniform(.9, 1.0)))
    h.flaeche([(459, 236), (438, 236), (459, 206)], c("#33505f"))   # unten hängt sie herunter
    for k, x in enumerate((318, 466)):                          # Vorhang
        s = 1 if k == 0 else -1
        h.flaeche([(x - s * 14, 100), (x + s * 10, 100), (x + s * 3, 250), (x - s * 12, 262)], c("#54786f"))
        for q in range(-10, 9, 5):
            h.linie([(x + q, 102), (x + q * .7, 250)], c("#466660"))
    for i, x in enumerate(range(184, 318, 21)):                 # Stuhlreihen
        for q in (0,):
            h.kasten(x, 252, 13, 4, c("#6f8a72")); h.kasten(x - 2, 238, 4, 18, c("#5f7a66")); h.kasten(x + 4, 256, 3, 14, c("#3c4a48"))
    h.kasten(20, 208, 34, 62, c("#6d6447")); h.kasten(18, 206, 38, 3, c("#8f8560")); h.kasten(26, 214, 22, 20, c("#3b5560")); h.linie([(26, 226), (47, 226)], c("#8f8560"))
    h.bild(68, 198, 18, 24, 1); h.bild(118, 198, 18, 24, -1)
    # Oben steht noch der Apparat
    h.kasten(116, 128, 22, 14, c("#4a5557")); h.kasten(137, 119, 13, 8, c("#5d696a")); h.bl.oval(122, 118, 9, 9, c("#5d696a")); h.bl.oval(122, 118, 3, 3, c("#2f393b"))
    h.bl.oval(138, 111, 7, 7, c("#55615f")); h.kasten(122, 142, 3, 18, c("#3c4648")); h.kasten(132, 142, 3, 18, c("#3c4648"))
    h.kasten(12, 118, 26, 3, c("#7a7258")); h.kasten(12, 138, 26, 3, c("#7a7258"))
    for x in (13, 20, 28):
        h.bl.oval(x + 3, 114, 3, 3, c("#6b7674")); h.kasten(x, 129, 6, 9, c("#8c8a70"))
    h.kasten(2, 104, 8, 26, LEER)                               # Fenster nach draußen, da kommt das Licht herein
    h.decke(0, 60, 160, 6, rechts=True); h.decke(100, 160, 160, 6, links=True)
    h.wand(0, 6, 270, 10, 38); h.kasten(0, 104, 10, 26, LEER); h.kasten(0, 102, 10, 2, c("#8b8f80")); h.kasten(0, 130, 10, 2, c("#8b8f80"))
    h.wand(150, 86, 270, 10, 38); h.kasten(150, 118, 10, 8, LEER)
    h.kasten(470, 86, 10, 140, c("#3b4243")); h.kasten(469, 224, 12, 3, c("#8b8f80", .7))
    for y in range(90, 222, 6):
        h.linie([(470, y), (479, y)], c("#3b4243", .8))
    h.kasten(550, 0, 10, 96, c("#3b4243")); h.kasten(550, 140, 10, 132, c("#3b4243")); h.kasten(548, 94, 12, 3, c("#8b8f80")); h.kasten(548, 139, 12, 3, c("#8b8f80"))
    h.kasten(0, 86, 160, 6, c("#4a4536")); h.kasten(160, 80, 390, 6, c("#4a4536"))
    h.kasten(0, 270, b, 2, c("#c9c39c"))
    h.nass(linie, 23, "kino_innen", .55, 5)

    bl = Blatt(b, hh)
    bl.kasten(0, 0, b, hh, c("#a9b6b0")); bl.kasten(0, 0, b, 5, c("#d5d8c8")); bl.kasten(0, 5, b, 2, c("#7d8a86"))
    for x in range(0, b, 28):
        bl.linie([(x, 8), (x, hh)], c("#a9b6b0", .94))
    for y in range(20, hh, 24):
        bl.linie([(0, y), (b, y)], c("#a9b6b0", .95))
    for x in (196, 256, 316, 376):                              # hohe blinde Bögen
        bl.kasten(x, 40, 34, 120, c("#93a29d")); bl.oval(x + 16.5, 40, 16.5, 16, c("#93a29d")); bl.linie([(x, 40), (x, 160)], c("#c6cdc0"))
    bl.kasten(30, 158, 120, 26, c("#8a9490")); bl.kasten(26, 154, 128, 5, c("#d5d8c8")); bl.kasten(34, 163, 112, 15, c("#d9d8bf"))   # leere Anzeigetafel
    for x in range(36, 146, 8):
        bl.kasten(x, 180, 3, 3, c("#b9b48a"))
    for x in (30, 92):                                          # Schaukästen
        bl.kasten(x, 196, 34, 44, c("#6d7b78")); bl.kasten(x + 3, 199, 28, 38, c("#41585f"))
    bl.kasten(0, 262, b, 10, c("#77827e"))
    loecher(bl.im, (0, 232, 10, 38), (0, 104, 10, 26), (550, 96, 10, 44))
    speichern(altern(schattieren(bl.im, 1.04, .86, .96), linie, 31, 1, 7), ZIEL / "kino_vorn.png")


def werk():
    p = PLAN["werk"]
    b, hh = p["gross"]
    h = Schnitt(b, hh, 37)
    z = h.z
    from stadtrand import mauerwerk
    for x0, x1, f in ((14, 150, "#7d9499"), (164, 300, "#72898c"), (314, 450, "#7d9499")):
        mauerwerk(h.bl, z, x0, 6, x1 - x0, hh - 6, f, "#64797c", 9, .25)
        h.kasten(x0, 6, x1 - x0, 5, c(f, .6))
        for y in range(34, hh - 20, 22):                        # Pegelstriche an der Wand
            h.kasten(x1 - 12, y, 7, 1, c("#cfd3b4", .9)); h.kasten(x1 - 8, y + 11, 3, 1, c("#cfd3b4", .8))
    for x0, x1 in ((84, 150), (164, 226), (314, 372)):          # dicke Rohre
        h.kasten(x0, 24, x1 - x0, 12, c("#5f7f78")); h.linie([(x0, 25), (x1 - 1, 25)], c("#8fb0a2")); h.linie([(x0, 35), (x1 - 1, 35)], c("#435c58"))
        for x in range(x0 + 8, x1 - 4, 26):
            h.kasten(x, 22, 5, 16, c("#6f9187")); h.kasten(x, 22, 5, 1, c("#a7c4b2"))
    for x, y0, y1 in ((88, 36, 160), (212, 36, 262), (326, 36, 262)):
        h.kasten(x, y0, 9, y1 - y0, c("#5f7f78")); h.linie([(x + 1, y0), (x + 1, y1)], c("#8fb0a2")); h.linie([(x + 8, y0), (x + 8, y1)], c("#435c58"))
        for y in range(y0 + 20, y1, 44):
            h.kasten(x - 2, y, 13, 4, c("#6f9187"))
        h.kasten(x - 3, y1 - 3, 15, 5, c("#6f9187"))
    for x in (40, 278, 424):                                    # Fenster ganz oben
        h.kasten(x - 9, 18, 18, 22, LEER); h.linie([(x - 10, 17), (x + 9, 17), (x + 9, 40), (x - 10, 40), (x - 10, 17)], c("#9aa79c")); h.linie([(x, 18), (x, 39)], c("#9aa79c")); h.linie([(x - 9, 28), (x + 8, 28)], c("#9aa79c"))
    grau = "#59686a"
    for x, y, bb, d in ((0, 168, 60, 7), (254, 88, 46, 13), (404, 64, 60, 13)):   # Stege aus Gitter
        h.kasten(x, y, bb, d, c("#6d7f7c")); h.linie([(x, y), (x + bb - 1, y)], c("#b5c4b4"))
        for q in range(x + 2, x + bb, 4):
            h.linie([(q, y + 2), (q, y + d - 2)], c("#4c5b5a"))
        s = x + bb - 1 if x == 0 else x
        for q in range(0, 20, 1):
            pass
        h.linie([(x + 3, y + d), (x + 3 + (12 if x == 0 else 0), y + d + 10)], c("#4c5b5a"), 2)
    for x, tuer in ((150, 24), (300, 24)):
        h.kasten(x, 0, 14, hh - 44, c(grau)); h.linie([(x, 6), (x, hh - 45)], c(grau, 1.25)); h.kasten(x - 2, hh - 47, 18, 4, c("#8b978d"))
        for y in range(10, hh - 48, 9):
            h.linie([(x, y), (x + 13, y)], c(grau, .82)); h.linie([(x + (4 if y % 2 else 9), y), (x + (4 if y % 2 else 9), y + 8)], c(grau, .82))
    for x, luecke in ((0, (120, 168)), (450, (16, 64))):
        for y0, y1 in ((0, luecke[0]), (luecke[1], hh)):
            h.kasten(x, y0, 14, y1 - y0, c(grau))
            for y in range(y0 + 6, y1, 9):
                h.linie([(x, y), (x + 13, y)], c(grau, .82))
        h.kasten(x - 1, luecke[0] - 3, 16, 4, c("#8b978d"))
    h.kasten(0, 0, b, 6, c("#4c5b5a")); h.kasten(0, hh - 2, b, 2, c("#c9c39c"))
    h.nass(290, 37, "werk_innen", .7, 5)

    im = Blatt(b, hh)
    im.kasten(0, 0, b, hh, c("#8f9f9a"))
    mauerwerk(im, z, 0, 0, b, hh, "#8f9f9a", "#7c8c88", 10, .15)
    im.kasten(0, 0, b, 8, c("#c9cfbf")); im.kasten(0, 8, b, 3, c("#6d7b77"))
    for x in (40, 118, 196, 274, 352, 424):                     # lange schmale Fenster, wie bei einem Kraftwerk
        im.kasten(x - 9, 30, 18, 96, c("#c9cfbf")); im.kasten(x - 7, 32, 14, 92, c("#2f4650"))
        for y in range(44, 124, 13):
            im.linie([(x - 7, y), (x + 6, y)], c("#8fa09a"))
        im.linie([(x, 32), (x, 123)], c("#8fa09a"))
    im.kasten(0, 150, b, 5, c("#c9cfbf", .92)); im.kasten(0, hh - 10, b, 10, c("#6d7b77"))
    loecher(im.im, (0, 120, 14, 48), (450, 16, 14, 48))
    speichern(altern(schattieren(im.im, 1.05, .84, .95), 180, 41, 1, 7), ZIEL / "werk_vorn.png")
    n = 34                                                      # das Rad, an dem man dreht
    bl = Blatt(n, n)
    m = n / 2 - .5
    bl.oval(m, m, 16, 16, c("#c0a24a")); bl.oval(m, m, 13, 13, LEER)
    for w in range(5):
        a = w * 2 * math.pi / 5
        bl.linie([(m, m), (m + math.cos(a) * 14, m + math.sin(a) * 14)], c("#a88d3e"), 3)
    bl.oval(m, m, 4, 4, c("#d9bf6a")); bl.oval(m, m, 1.5, 1.5, c("#6d5f34"))
    lege(schattieren(bl.im, 1.15, .75), "rad")
    bl = Blatt(16, 40)
    bl.kasten(5, 12, 6, 28, c("#5f7f78")); bl.linie([(6, 12), (6, 39)], c("#8fb0a2")); bl.kasten(2, 36, 12, 4, c("#4c5b5a")); bl.kasten(3, 10, 10, 4, c("#6f9187"))
    lege(bl, "radfuss")


def heim_innen():
    """Sein Zimmer, wie es ganz am Anfang gebaut worden ist. Alles steht, wo es bei ihm steht."""
    im = Image.open(GRAFIK / "daheim/zimmer.png").convert("RGBA")
    a = np.asarray(im).copy()
    fenster = a[14:38, 50:68]
    fenster[np.all(np.abs(fenster[..., :3].astype(int) - np.array([44, 60, 88])) < 14, axis=2)] = 0   # dahinter ist Wasser
    aus = altern(Image.fromarray(a, "RGBA"), 0, 91, .7, 0)
    ganz = Image.open(ZIEL / "heim.png").convert("RGBA")
    ganz.paste((0, 0, 0, 0), (0, 118, 120, 192))
    ganz.alpha_composite(aus, (1, 118))
    speichern(ganz, ZIEL / "heim_innen.png")


def tor():
    """Das alte Stadttor. Darüber kommt man nicht, nur unten hindurch."""
    from stadtrand import mauerwerk
    b, hh = 156, 290
    z = random.Random(61)
    bl = Blatt(b, hh)
    mauerwerk(bl, z, 0, 28, b, hh - 28, "#a7a98f", "#8b8d78", 11, .3)
    for x in range(0, b, 22):                                   # Zinnen
        bl.kasten(x, 14, 13, 16, c("#b0b298")); bl.kasten(x, 14, 13, 2, c("#c9cbb0"))
    bl.kasten(0, 28, b, 4, c("#c9cbb0")); bl.kasten(0, 32, b, 2, c("#7d7f6c"))
    for x in (34, 74, 114):
        bl.kasten(x, 58, 6, 22, c("#2c3638")); bl.kasten(x - 2, 56, 10, 3, c("#c9cbb0"))
    m = b // 2
    mauerwerk(bl, z, 0, hh - 48, b, 48, "#4f6a70", "#3f575d", 9, .1)
    bl.kasten(0, hh - 50, b, 4, c("#c9cbb0", .9)); bl.kasten(0, hh - 46, b, 3, c("#2f454c"))
    for x in (0, 46, 104, b - 6):                               # Rippen im Gewölbe
        bl.kasten(x, hh - 46, 6, 46, c("#6b8286")); bl.kasten(x, hh - 46, 1, 46, c("#8ba2a2"))
    speichern(altern(schattieren(bl.im, 1.05, .82, .95), 148, 61, 1, 0), ZIEL / "tor.png")
    g = Blatt(8, 15)                                            # das Fallgitter, von der Seite
    g.kasten(2, 0, 4, 11, c("#40565c")); g.flaeche([(1, 11), (6, 11), (3.5, 14)], c("#40565c")); g.linie([(2, 0), (2, 10)], c("#7f9698"))
    lege(g, "fallgitter")


def halle():
    """Die Markthalle: Eisenbögen, dazwischen Glas. Oben schaut nur der First aus dem Wasser."""
    b, hh, feld = 1240, 262, 155
    z = random.Random(83)
    eisen, glas = "#4f6f76", "#a9d8d8"
    bl = Blatt(b, hh)
    for i in range(b // feld):                                  # Rückwand: Fenster bis zum Boden
        x = i * feld
        for k in range(5):
            fx = x + 10 + k * 28
            bl.kasten(fx, 86, 23, 128, c(glas, z.uniform(.82, .98)))
            for y in range(86, 214, 21):
                bl.linie([(fx, y), (fx + 22, y)], c(eisen, 1.1))
                if z.random() < .3:
                    bl.kasten(fx + 1, y + 1, 21, 20, c(glas, .62))
                elif z.random() < .16:
                    bl.kasten(fx + 1, y + 1, 21, 20, LEER)
            bl.oval(fx + 11, 86, 11, 11, c(glas, .86))
        bl.kasten(x + 6, 214, feld - 8, hh - 214, c("#8d9d8c")); bl.kasten(x + 6, 214, feld - 8, 3, c("#c3ccb4"))
        for q in range(x + 10, x + feld, 24):
            bl.linie([(q, 218), (q, hh)], c("#72836f"))
    im = altern(schattieren(bl.im, 1.03, .9, .97), 30, 83, .9, 5)
    a = np.asarray(im).copy()
    fenster = a[80:214, :, 3] > 0
    a[80:214, :, 3][fenster] = 205                              # man sieht hindurch
    speichern(Image.fromarray(a, "RGBA"), ZIEL / "halle_innen.png")

    bl = Blatt(b, hh)                                           # davor: Bögen, Träger, Stützen, Giebelwände
    for i in range(b // feld):
        x = i * feld
        for q in range(0, feld + 1):                            # Tonnendach aus Glas
            y = 46 - 40 * math.sin(math.pi * q / feld) ** .6
            bl.kasten(x + q, int(y), 1, max(1, 47 - int(y)), c(glas, .9 if (q // 13) % 2 else .8))
        for q in range(0, feld, 13):
            y = 46 - 40 * math.sin(math.pi * q / feld) ** .6
            bl.linie([(x + q, int(y)), (x + q, 46)], c(eisen))
        p = [(x + q, 46 - 40 * math.sin(math.pi * q / feld) ** .6) for q in range(0, feld + 1, 5)]
        bl.linie(p, c(eisen, .8), 3); bl.linie([(u, v - 1) for u, v in p], c("#93b3b2"))
        if z.random() < .6:
            u = x + z.randint(30, 110)
            bl.kasten(u, 20, 12, 26, LEER)
    bl.kasten(0, 46, b, 14, c(eisen, .9)); bl.linie([(0, 46), (b, 46)], c("#93b3b2")); bl.linie([(0, 59), (b, 59)], c(eisen, .6))
    for x in range(4, b, 10):
        bl.linie([(x, 48), (x + 9, 57)], c(eisen, .62)); bl.linie([(x + 9, 48), (x, 57)], c(eisen, .62))
    for i in range(1, b // feld):                               # Stützen mit Kapitell
        x = i * feld
        bl.kasten(x - 3, 60, 6, hh - 60, c(eisen)); bl.kasten(x - 3, 60, 1, hh - 60, c("#93b3b2"))
        bl.kasten(x - 6, 60, 12, 4, c(eisen, 1.15)); bl.kasten(x - 5, hh - 12, 10, 12, c(eisen, .85))
        for s in (-1, 1):
            bl.linie([(x + s * 3, 80), (x + s * 9, 70), (x + s * 20, 61)], c(eisen, .9), 2)
    for l in PLAN["halle"]["luft"]:                             # Blech, das von den Trägern hängt
        for x in (l - 54, l + 48):
            bl.kasten(x, 60, 6, 34, c("#5f7f78")); bl.kasten(x, 60, 1, 34, c("#8fb0a2"))
            for y in (68, 82):
                bl.kasten(x + 2, y, 2, 2, c("#3c5552"))
    for x in (0, b - 12):
        bl.kasten(x, 60, 12, 138, c("#8d9d8c")); bl.kasten(x, 60, 2, 138, c("#c3ccb4")); bl.kasten(x - 2 if x else 0, 194, 14, 4, c("#c3ccb4"))
    speichern(altern(schattieren(bl.im, 1.03, .9, .97), 30, 84, .8, 0), ZIEL / "halle_vorn.png")


def dinge():
    z = random.Random(97)

    def kiste(b, h, f, name):
        bl = Blatt(b, h)
        bl.kasten(0, 0, b, h, c(f))
        for y in range(0, h, 4):
            bl.linie([(1, y + 3), (b - 2, y + 3)], c(f, .72))
        bl.kasten(0, 0, 2, h, c(f, .82)); bl.kasten(b - 2, 0, 2, h, c(f, .74)); bl.linie([(0, 0), (b - 1, 0)], c(f, 1.22))
        lege(bl, name)
    kiste(12, 10, "#a08d58", "kiste")
    bl = Blatt(11, 11)                                          # eine Boje aus Kork
    bl.oval(5, 5.5, 5, 4.5, c("#c9a752")); bl.kasten(0, 5, 11, 2, c("#e0dfc6")); bl.kasten(4, 0, 3, 2, c("#6d6447")); bl.oval(3.5, 3.5, 1, 1, c("#e6cf86"))
    lege(schattieren(bl.im, 1.06, .8), "boje")
    bl = Blatt(9, 12)                                           # Kanister
    bl.kasten(0, 3, 9, 9, c("#8fb0c0")); bl.kasten(1, 0, 4, 3, c("#d9dccb")); bl.kasten(6, 1, 3, 2, c("#7899aa")); bl.linie([(1, 4), (1, 10)], c("#c3dbe2"))
    lege(bl, "kanister")
    for i in range(3):                                          # Treibholz und Tonnen im Wasser
        bl = Blatt(30, 8)
        bl.linie([(1, 4), (28, 3 + i % 2)], c("#8d8263"), 4); bl.linie([(2, 2), (26, 2 + i % 2)], c("#b8ad87")); bl.linie([(8 + i * 5, 3), (11 + i * 5, 0)], c("#8d8263"), 2)
        lege(bl, f"treibholz{i + 1}")
    bl = Blatt(92, 10)                                          # Bohlen zwischen den Dächern
    for x in range(0, 92, 10):
        bl.kasten(x, 1 + (x // 10) % 2, 9, 5, c("#8d8263", z.uniform(.85, 1.05))); bl.linie([(x, 1 + (x // 10) % 2), (x + 8, 1 + (x // 10) % 2)], c("#b8ad87"))
    lege(bl, "bohle_morsch")
    # Der Uhrturm auf dem Platz. Nur das Obere schaut heraus.
    b, hh = 74, 394
    bl = Blatt(b, hh)
    from stadtrand import mauerwerk
    mauerwerk(bl, z, 6, 60, b - 12, hh - 60, "#b5a98a", "#978c70", 9, .2)
    bl.flaeche([(3, 62), (b // 2, 0), (b - 4, 62)], c("#5f7a80")); bl.flaeche([(b // 2, 0), (b - 4, 62), (b // 2 + 6, 62)], c("#4f676d"))
    bl.kasten(0, 60, b, 6, c("#d5cfb4")); bl.kasten(0, 118, b, 7, c("#d5cfb4")); bl.kasten(0, 125, b, 2, c("#857b62"))
    bl.oval(b // 2, 92, 17, 17, c("#857b62")); bl.oval(b // 2, 92, 15, 15, c("#e2e0cc"))
    for w in range(12):
        a = w * math.pi / 6
        bl.kasten(int(b / 2 + math.cos(a) * 12.5), int(92 + math.sin(a) * 12.5), 1, 1, c("#4c5b5a"))
    bl.linie([(b // 2, 92), (b // 2 + 3, 83)], c("#39444a"), 2); bl.linie([(b // 2, 92), (b // 2 - 9, 90)], c("#39444a"))
    for y in range(160, hh - 60, 46):
        bl.kasten(b // 2 - 5, y, 10, 22, c("#2c4650")); bl.oval(b // 2, y, 5, 5, c("#2c4650"))
    speichern(altern(schattieren(bl.im, 1.05, .85, .93), 130, 97, 1, 6), ZIEL / "uhrturm.png")
    # Ein Standbild ohne Gesicht: jemand, der auf das Wasser zeigt
    b, hh = 46, 364
    bl = Blatt(b, hh)
    f = "#b9c0b2"
    bl.kasten(5, 92, 36, hh - 92, c("#a7a690")); bl.kasten(1, 88, 44, 6, c("#c9c8b2")); bl.kasten(1, hh - 12, 44, 12, c("#8f8f7c"))
    bl.flaeche([(15, 88), (31, 88), (28, 50), (18, 50)], c(f, .9)); bl.flaeche([(16, 52), (30, 52), (29, 30), (17, 30)], c(f))
    bl.oval(23, 23, 5, 6, c(f, 1.05)); bl.linie([(28, 33), (43, 40)], c(f, .95), 4); bl.linie([(17, 33), (13, 56)], c(f, .85), 4)
    speichern(altern(schattieren(bl.im, 1.06, .82, .92), 104, 98, .8, 6), ZIEL / "standbild.png")
    # Eine Litfaßsäule mit rundem Dach
    b, hh = 60, 280
    bl = Blatt(b, hh)
    bl.kasten(6, 14, 48, hh - 14, c("#b9b48f"))
    for x, bb, f in ((6, 9, .86), (15, 8, .95), (40, 14, .9)):
        bl.kasten(x, 14, bb, hh - 14, c("#b9b48f", f))
    for y, x, bb, h2, f in ((30, 12, 18, 26, "#8fb0b8"), (34, 33, 16, 20, "#cdbf7a"), (66, 9, 24, 18, "#a9bf94"), (62, 36, 14, 28, "#d9d8bf"), (100, 14, 30, 20, "#87a3b0"), (130, 10, 18, 26, "#c4b06a"), (134, 32, 18, 18, "#9fb59d")):
        bl.kasten(x, y, bb, h2, c(f)); bl.kasten(x + 2, y + 4, bb - 4, 2, c(f, .72)); bl.kasten(x + 2, y + 9, bb - 7, 1, c(f, .72)); bl.kasten(x + 2, y + 12, bb - 5, 1, c(f, .72))
    bl.kasten(0, 6, b, 9, c("#5f7a80")); bl.kasten(0, 6, b, 2, c("#93aeb0")); bl.kasten(10, 2, 40, 4, c("#6d888c")); bl.kasten(24, 0, 12, 2, c("#93aeb0"))
    bl.kasten(2, hh - 14, 56, 14, c("#8f8f7c"))
    speichern(altern(schattieren(bl.im, 1.05, .84, .9), 18, 99, 1, 6), ZIEL / "saeule.png")
    bl = Blatt(14, 8)                                           # Schlüssel, größer als nötig, damit man ihn sieht
    bl.oval(3.5, 3.5, 3.3, 3.3, c("#d9bf6a")); bl.oval(3.5, 3.5, 1.3, 1.3, LEER); bl.kasten(7, 3, 7, 2, c("#c0a24a")); bl.kasten(10, 5, 1, 2, c("#c0a24a")); bl.kasten(12, 5, 2, 2, c("#c0a24a"))
    lege(bl.im.rotate(-90, expand=True), "schluessel")
    bl = Blatt(26, 46)                                          # Gittertür auf der Treppe
    for x in range(1, 26, 6):
        bl.kasten(x, 4, 2, 42, c("#43555b")); bl.linie([(x, 4), (x, 45)], c("#6f8588")); bl.flaeche([(x - 1, 4), (x + 2, 4), (x, 0)], c("#6f8588"))
    for y in (10, 38):
        bl.kasten(0, y, 26, 2, c("#43555b"))
    bl.kasten(17, 22, 6, 7, c("#8d8263"))
    lege(bl, "gitter")
    bl = Blatt(40, 12)                                          # Lager aus alten Vorhängen
    for x, bb, f in ((0, 40, "#6d8f88"), (3, 30, "#8a9f86"), (6, 20, "#a9ab8c")):
        bl.oval(x + bb / 2, 8, bb / 2, 4, c(f, .85))
    bl.kasten(2, 4, 11, 4, c("#c9c8b2"))
    lege(bl, "lager")
    bl = Blatt(22, 40)                                          # eine Luke, die offen steht
    bl.flaeche([(0, 0), (20, 6), (20, 39), (0, 39)], c("#6d6447")); bl.linie([(0, 0), (20, 6)], c("#9a9068"))
    lege(bl, "luke")


def kleinigkeiten():
    """Was hier lebt und sich bewegt, wenn er vorbeikommt."""
    def krebs(i):
        def m(bl):
            w = i % 2
            bl.oval(9, 6, 5, 3, c("#c08a4e")); bl.oval(9, 5, 4, 2, c("#d9ab6a")); bl.kasten(7, 2, 1, 2, c("#6b4c2c")); bl.kasten(11, 2, 1, 2, c("#6b4c2c"))
            for k, s in ((3, -1), (15, 1)):
                bl.linie([(9 + 4 * s, 6), (9 + 7 * s, 4 - w)], c("#c08a4e"), 2); bl.kasten(9 + 7 * s - (s < 0), 2 - w, 2, 2, c("#d9ab6a"))
            for k in range(3):
                for s in (-1, 1):
                    bl.linie([(9 + (3 + k) * s, 8), (9 + (4 + k + (k + i) % 2) * s, 10)], c("#8f6538"))
        return m
    streifen("krebs", 19, 11, [krebs(i) for i in range(10)])

    def muschel(i):
        auf = (5, 5, 4, 2, 1, 0, 0, 0)[i]
        def m(bl):
            bl.flaeche([(1, 9), (4, 11), (12, 11), (15, 9), (8, 7)], c("#a9b8b0"))
            if auf > 1:
                bl.oval(8, 8, 3, 1, c("#e8d9b4")); bl.kasten(8, 7, 1, 1, c("#fbf7e4"))
            bl.flaeche([(1, 8), (3, 7 - auf), (8, 5 - auf), (13, 7 - auf), (15, 8)], c("#c9d5ca"))
            for x in (4, 7, 10, 12):
                bl.linie([(8, 5 - auf), (x, 8)], c("#94a69e"))
            if 3 <= i <= 6:
                bl.oval(12, 4 - (i - 3) * 1.2, 1, 1, c("#eefaf6"))
        return m
    streifen("muschel", 17, 13, [muschel(i) for i in range(8)])

    def blume(i):
        t = i / 7
        def m(bl):
            bl.flaeche([(8, 18), (14, 18), (13, 10 + 4 * t), (9, 10 + 4 * t)], c("#7c8fa6"))
            for k in range(-3, 4):
                l = 8 * (1 - t) + 1
                bl.linie([(11 + k, 11 + 4 * t), (11 + k * (1 + .9 * (1 - t)), 11 + 4 * t - l + abs(k))], c("#e6c98f" if k % 2 else "#d3ae72"), 1)
                if t < .7:
                    bl.kasten(int(11 + k * (1 + .9 * (1 - t))), int(10 + 4 * t - l + abs(k)), 1, 1, c("#fbeecb"))
        return m
    streifen("blume", 22, 19, [blume(i) for i in range(8)])

    def fahne(i):
        s = math.cos(i / 9 * math.pi * 2)
        def m(bl):
            bl.kasten(12, 8, 1, 22, c("#4c5b5a")); bl.kasten(9, 14, 7, 1, c("#4c5b5a")); bl.oval(12.5, 29, 3, 1, c("#5f6f6c"))
            a, b = 12.5 - 11 * s, 12.5 + 10 * s
            bl.linie([(a, 7), (b, 7)], c("#6f8588"), 2)
            bl.flaeche([(b, 3), (b + 3 * s, 7), (b, 11)], c("#8fa5a0")); bl.flaeche([(a, 7), (a - 1 * s, 3), (a + 6 * s, 6), (a + 6 * s, 9), (a - 1 * s, 12)], c("#8fa5a0"))
        return m
    streifen("fahne", 26, 31, [fahne(i) for i in range(10)])

    def moewe(i):
        def m(bl):
            weiss, grau, dunkel = c("#eef3ee"), c("#aebcc0"), c("#4e5c62")
            if i == 0:
                bl.oval(13, 15, 6, 3.4, weiss); bl.oval(12, 14, 5, 2, grau); bl.oval(19, 11, 2.4, 2.4, weiss); bl.kasten(21, 11, 3, 1, c("#d9ab4e")); bl.kasten(19, 10, 1, 1, dunkel)
                bl.kasten(5, 14, 3, 1, dunkel); bl.kasten(12, 18, 1, 3, c("#d9ab4e")); bl.kasten(15, 18, 1, 3, c("#d9ab4e"))
                return
            h = (-7, -3, 3, 6, 2, -4)[i % 6]
            bl.oval(13, 12, 6, 2.6, weiss); bl.oval(19, 10.5, 2.2, 2, weiss); bl.kasten(21, 10, 3, 1, c("#d9ab4e")); bl.kasten(19, 10, 1, 1, dunkel)
            bl.flaeche([(9, 11), (16, 11), (10, 11 + h), (5, 11 + h * 1.4)], grau); bl.linie([(9, 11 + h), (5, 11 + h * 1.4)], dunkel)
        return m
    streifen("moewe", 27, 22, [moewe(i) for i in range(16)])

    def krake(i):
        t = min(1, i / 5)
        def m(bl):
            bl.oval(14, 14, 8, 7, c("#a9805a")); bl.oval(12, 12, 5, 4, c("#c49a70")); bl.kasten(10, 4, 8, 5, c("#a9805a")); bl.kasten(8, 3, 12, 3, c("#d1ab80")); bl.kasten(8, 19, 12, 2, c("#8c6846"))
            y = 3 + 7 * t
            if t < .95:
                bl.oval(14, y, 4, 4, c("#8f7fa8")); bl.kasten(12, int(y) - 1, 1, 2, c("#f4efe0")); bl.kasten(16, int(y) - 1, 1, 2, c("#f4efe0"))
                for s in (-1, 1):
                    bl.linie([(14 + 3 * s, y + 2), (14 + 6 * s, 4), (14 + 8 * s, 6 - 2 * t)], c("#7c6d96"), 2)
            bl.kasten(8, 5, 12, 2, c("#8c6846"))
        return m
    streifen("krake", 28, 22, [krake(i) for i in range(9)])

    def qualle(i):
        t = .5 + .5 * math.sin(i / 12 * 2 * math.pi)
        def m(bl):
            b = 6 + 2 * t
            bl.oval(10, 8, b, 5.5 - 1.4 * t, c("#d9eef2")); bl.kasten(0, 9, 20, 12, LEER)
            bl.oval(10, 7, b * .55, 2.6 - .5 * t, c("#f4fbfa"))
            for k in range(-2, 3):
                p = [(10 + k * b / 3 + math.sin(q * .8 + i / 12 * 2 * math.pi + k) * 1.4, 9 + q * 2.6) for q in range(5)]
                bl.linie(p, c("#bfdfe8"))
        return m
    streifen("qualle", 20, 22, [qualle(i) for i in range(12)])

    def pferd(i):
        s = 1 if i < 5 else -1
        f = lambda x: 5 + (x - 5) * s
        d = (0, 1, 1, 0, 0, 0, 1, 1, 0, 0)[i]
        def m(bl):
            g = c("#e0b660")
            p = [(5, 3 + d), (4, 6 + d), (6, 9 + d), (6, 12 + d), (4, 14 + d), (3, 13 + d)]
            bl.linie([(f(x), y) for x, y in p], g, 2); bl.linie([(f(5), 3 + d), (f(8), 4 + d)], g); bl.kasten(int(f(5)), 2 + d, 1, 1, c("#5b4a2a")); bl.kasten(int(f(3)), 8 + d, 1, 2, c("#f0d596"))
        return m
    streifen("seepferd", 11, 17, [pferd(i) for i in range(10)])


if __name__ == "__main__":
    ebenen()
    haeuser()
    dachboden()
    amt()
    kino()
    werk()
    heim_innen()
    tor()
    bogen()
    halle()
    dinge()
    kleinigkeiten()
    decke()
