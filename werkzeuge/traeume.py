"""Zeichnet, was er nachts träumt, und das Buch, aus dem es kommt. Jeder Traum hat seine eigenen Farben, Rot kommt in
keinem vor. Alles ist 480x270 groß oder passt hinein, gemalt wird es von rust/src/traeume/.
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


def kamm(z, b, mitte, amp, wellen=(1, 2, 3)):
    """Eine Hügellinie, die an den Rändern zusammenpasst."""
    ph = [(z.uniform(0, 6.28), z.uniform(.5, 1) / w) for w in wellen]
    return [mitte + amp * sum(a * math.sin(2 * math.pi * w * x / b + p) for w, (p, a) in zip(wellen, ph)) for x in range(b)]


def unter(im, linie, oben, unten, tief):
    a = np.asarray(im).copy()
    h = a.shape[0]
    o, u = np.array(hexfarbe(oben), float), np.array(hexfarbe(unten), float)
    y = np.arange(h)
    for x, k in enumerate(linie):
        t = np.clip((y - k) / tief, 0, 1)
        t = np.floor(t * 6 + BAYER[y % 4, x % 4]) / 6
        m = y >= k
        a[m, x, :3] = (o + (u - o) * t[:, None])[m]
        a[m, x, 3] = 255
    return Image.fromarray(a, "RGBA")


def leer(b=B, h=H):
    return Image.new("RGBA", (b, h), (0, 0, 0, 0))


# ------------------------------------------------------------------ Der Falter

def halm(d, z, x, unten, hoch, neigung, breit, f, dunkel):
    """Ein breiter Grashalm, wie ihn einer sieht, der kaum größer ist als eine Blüte."""
    n = 14
    links, rechts = [], []
    for i in range(n + 1):
        t = i / n
        mx = x + neigung * t * t
        my = unten - hoch * t
        w = breit * (1 - t) ** .7
        links.append((mx - w, my))
        rechts.append((mx + w * .4, my))
    d.polygon(links + rechts[::-1], fill=c(f))
    d.line(links, fill=c(dunkel))


def falter():
    z = random.Random(5)
    him = verlauf([(0, "#5fa7bd"), (.45, "#a9d2c4"), (.75, "#e9e6b2"), (1, "#f5e3a0")])
    ab(scheibe(him, 372, 70, 17, "#fff6cf", 90, .5), "falter_himmel")
    fern = unter(leer(), kamm(z, B, 186, 16), "#9cc08f", "#7fae86", 60)
    fern = unter(fern, kamm(z, B, 206, 12), "#7fae6e", "#5b9367", 60)
    d = ImageDraw.Draw(fern)
    for _ in range(90):                                            # ferne Blütentupfer
        x, y = z.randrange(B), z.randrange(214, 262)
        d.point((x, y), fill=c(z.choice(["#f4ecc0", "#e9c95c", "#b9a7dd", "#8fc4dd"])))
    ab(fern, "falter_fern")
    for name, viele, farben, hoehen, breit in (
            ("falter_nah", 58, [("#3f8557", "#2f6b4c"), ("#5a9c56", "#417b48"), ("#76ae5b", "#558c4d")], (60, 150), (2.4, 4.4)),
            ("falter_vorn", 16, [("#1f4d42", "#173c36"), ("#285a48", "#1c463c")], (40, 105), (5, 9))):
        gross = leer(B * 3)
        d = ImageDraw.Draw(gross)
        halme = [(z.randrange(B), z.uniform(*hoehen), z.uniform(-34, 34), z.uniform(*breit), z.choice(farben)) for _ in range(viele)]
        for x, h, n, w, (f, dunkel) in sorted(halme, key=lambda q: -q[1]):
            for dx in (0, B, 2 * B):
                halm(d, z, x + dx, H + 2, h, n, w, f, dunkel)
        ab(gross.crop((B, 0, 2 * B, H)), name)
    # Blüten: zu und offen, der Kopf sitzt bei (28, 28), der Stiel reicht bis unten
    for i, (blatt, licht, mitte, zahl, r) in enumerate((
            ("#f2efdd", "#ffffff", "#e6b93f", 11, 17), ("#8a78c8", "#a99be0", "#f0dc8a", 6, 16),
            ("#e9c13f", "#f7dd73", "#8c6a2a", 9, 18), ("#5f9fd0", "#8fc4e6", "#f4ecc0", 5, 15),
            ("#dfa8c8", "#efc6dc", "#f0dc8a", 7, 17))):
        bilder = []
        for offen in (False, True):
            g = Image.new("RGBA", (56 * 6, 150 * 6), (0, 0, 0, 0))
            d = ImageDraw.Draw(g)
            s = 6
            d.line([(28 * s, 30 * s), (27 * s, 80 * s), (30 * s, 150 * s)], fill=c("#4f8f53"), width=11)
            d.polygon([(28 * s, 100 * s), (47 * s, 84 * s), (52 * s, 88 * s), (30 * s, 112 * s)], fill=c("#5a9c56"))
            if offen:
                for k in range(zahl):
                    a = 2 * math.pi * k / zahl
                    px, py = 28 + math.cos(a) * r * .62, 28 + math.sin(a) * r * .5
                    p = Image.new("RGBA", g.size, (0, 0, 0, 0))
                    pd = ImageDraw.Draw(p)
                    pd.ellipse([(px - r * .46) * s, (py - r * .24) * s, (px + r * .46) * s, (py + r * .24) * s], fill=c(licht if k % 2 else blatt))
                    p = p.rotate(-math.degrees(math.atan2(math.sin(a) * .82, math.cos(a))), center=(px * s, py * s))
                    g.alpha_composite(p)
                d = ImageDraw.Draw(g)
                d.ellipse([23 * s, 23.5 * s, 33 * s, 32.5 * s], fill=c(mitte))
                d.ellipse([25 * s, 24.5 * s, 30 * s, 28 * s], fill=c(mitte, 1.25))
            else:
                d.polygon([(22 * s, 34 * s), (24 * s, 21 * s), (28 * s, 15 * s), (32 * s, 21 * s), (34 * s, 34 * s)], fill=c(blatt, .92))
                d.polygon([(28 * s, 35 * s), (28 * s, 15 * s), (32 * s, 21 * s), (34 * s, 34 * s)], fill=c(blatt, .78))
                d.ellipse([21 * s, 29 * s, 35 * s, 38 * s], fill=c("#4f8f53"))
            from gemeinsam import verkleinern
            bilder.append(verkleinern(g, 6, .4))
        streifen(bilder, f"bluete{i}")
    # Er selbst: sechs Bilder Flügelschlag, das letzte sitzt mit geschlossenen Flügeln
    bilder = []
    for w in (1.0, .7, .25, -.35, .25, .7):
        l = Leinwand(46, 44)
        for weit, f, rand, tupf in ((.74, "#2f7487", "#1f4c5c", "#d9bf62"), (1.0, "#4aa0b2", "#22566a", "#f3dc83")):
            v = 15 * w * weit
            hinten = [(-2, 18), (-15 * weit, 18 + v * 1.05), (-12 * weit, 18 + v * 1.4), (-4, 18 + v * 1.3), (4, 19)]
            vorn = [(1, 18), (4, 18 + v * 1.5), (13 * weit, 18 + v * 1.6), (17 * weit, 18 + v * 1.15), (6, 18)]
            for form in (hinten, vorn):
                l.flaeche(form, rand)
                mx, my = sum(p[0] for p in form) / 5, sum(p[1] for p in form) / 5
                l.flaeche([(mx + (x - mx) * .8, my + (y - my) * .8 - .4 * w) for x, y in form], f)
            l.oval(-8.6 * weit, 18 + v * .98, 2.2, max(.6, 2.2 * abs(w)), tupf)
            l.oval(9.4 * weit, 18 + v * 1.12, 2.7, max(.6, 2.5 * abs(w)), tupf)
        l.linie([(-10, 16), (0, 18), (8, 20)], 1.2, "#22303a"), l.oval(9.5, 20.6, 1.7, 1.7, "#22303a")
        l.linie([(10, 21), (14.5, 26)], .4, "#22303a"), l.linie([(10, 21), (16, 23.6)], .4, "#22303a")
        bilder.append(l.fertig())
    streifen(bilder, "falter")
    # Am Ende ein offenes Fenster. Dahinter liegt jemand und schläft, riesengroß.
    l = Leinwand(230, 200)
    l.flaeche([(-115, 198), (115, 198), (115, -2), (-115, -2)], "#7b8f9c")
    for y in range(6, 198, 12):
        for x in range(-115 + (y // 12 % 2) * 12, 115, 24):
            l.linie([(x, y), (x + 22, y)], .3, "#8a9eaa")
    l.flaeche([(-84, 176), (84, 176), (84, 22), (-84, 22)], "#d8d3bb")
    l.flaeche([(-77, 169), (77, 169), (77, 30), (-77, 30)], "#33505c")
    l.flaeche([(-77, 169), (77, 169), (77, 118), (-77, 104)], "#3e6470")
    l.oval(52, 140, 13, 13, "#f6e7a4"), l.oval(52, 140, 9, 9, "#fff6cf")
    l.flaeche([(-77, 78), (-70, 92), (20, 96), (77, 88), (77, 30), (-77, 30)], "#e8e4d2")      # Kissen
    l.flaeche([(-77, 60), (-60, 74), (40, 72), (77, 62), (77, 30), (-77, 30)], "#d3cdb6")
    l.flaeche([(-77, 52), (-20, 56), (77, 50), (77, 30), (-77, 30)], "#4f7f86")                # Decke
    l.flaeche([(-77, 48), (-20, 51), (77, 46), (77, 30), (-77, 30)], "#44707a")
    l.oval(-14, 84, 36, 24, "#1f2935"), l.oval(-34, 90, 20, 18, "#1f2935")                     # Haare
    l.flaeche([(-20, 96), (14, 103), (30, 95), (34, 84), (46, 79), (36, 74), (34, 66), (22, 58), (-8, 58), (-20, 72)], "#dcc6a4")
    l.flaeche([(-8, 58), (22, 58), (34, 66), (10, 66)], "#c3ab8a")
    l.flaeche([(-20, 96), (6, 105), (22, 104), (6, 95), (-12, 82)], "#1f2935")
    l.oval(-14, 78, 5, 7, "#cdb592"), l.linie([(-14, 82), (-12, 78), (-15, 75)], .6, "#a58d6c")
    l.linie([(14, 85), (18, 83), (24, 84)], .7, "#3a3434"), l.linie([(12, 91), (18, 93), (25, 91)], .7, "#2a2f38")
    l.linie([(28, 67), (34, 68)], .6, "#8f7258")
    l.flaeche([(-88, 26), (88, 26), (88, 16), (-88, 16)], "#c5bfa6"), l.flaeche([(-88, 18), (88, 18), (88, 14), (-88, 14)], "#9a957f")
    for x in (-84, 84):                                            # offene Flügel
        s = 1 if x > 0 else -1
        l.flaeche([(x, 176), (x + 26 * s, 186), (x + 26 * s, 12), (x, 22)], "#d8d3bb")
        l.flaeche([(x + 5 * s, 168), (x + 21 * s, 176), (x + 21 * s, 104), (x + 5 * s, 102)], "#9fc3cc")
        l.flaeche([(x + 5 * s, 96), (x + 21 * s, 98), (x + 21 * s, 24), (x + 5 * s, 30)], "#8fb6c2")
    ab(l.fertig(), "falter_fenster")


# ------------------------------------------------------------------ Die Stachelschweine

def stachelschwein(koerper, sten, spitze, haltung, takt=0.0):
    l = Leinwand(46, 30)
    h, breit = 8.6, 12.5
    gebuckelt = haltung == "schlaf"
    if gebuckelt:
        h, breit = 6.4 + .4 * math.sin(takt * 6.28), 13
    beine = [(-7, 0), (-3, .5), (4, .25), (8, .75)]
    if not gebuckelt:
        for x, p in beine:
            s = math.sin((takt + p) * 6.28) if haltung == "lauf" else 0
            l.linie([(x, 5), (x + 2.2 * s, max(.6, 1.6 * max(0, s) + .5))], 1.1, "#2b2a2c")
    atem = .35 * math.sin(takt * 6.28) if haltung == "steh" else 0
    l.oval(0, h + atem, breit, 6.2, koerper)
    if gebuckelt:
        l.oval(12, 4, 4.4, 3.4, "#4b4644"), l.pixel(13, 4.4, "#1d1b1d")
    else:
        l.oval(13, h - 1.6, 5.4, 4.0, "#5b5450"), l.oval(17.6, h - 2.8, 2.2, 1.9, "#6f6862")
        l.pixel(19, h - 2.3, "#17181b"), l.pixel(14, h - .4, "#f1ead2"), l.pixel(14.9, h - .4, "#17181b")
        l.oval(10.2, h + 1.6, 1.4, 1.6, "#4b4644")
    z = random.Random(3)
    lang = {"hoch": 11.5, "schlaf": 6.5}.get(haltung, 8.4)
    for i in range(30):
        t = i / 29
        a = math.radians(168 - t * 128 + z.uniform(-7, 7)) if haltung != "hoch" else math.radians(176 - t * 150)
        fuss = (math.cos(a) * breit * .8, h + atem + math.sin(a) * 4.8)
        lage = a + (0 if haltung == "hoch" else .5 * (1 - t) + .15)
        k = (fuss[0] + math.cos(lage) * lang, fuss[1] + math.sin(lage) * lang)
        m = (fuss[0] + math.cos(lage) * lang * .55, fuss[1] + math.sin(lage) * lang * .55)
        l.linie([fuss, m], .55, sten), l.linie([m, k], .42, spitze)
    return l.fertig()


def stachel():
    z = random.Random(9)
    him = verlauf([(0, "#101b38"), (.5, "#294b73"), (.8, "#6c93ad"), (1, "#9fbcc6")])
    d = ImageDraw.Draw(him)
    for _ in range(120):
        x, y = z.randrange(B), z.randrange(0, 130)
        d.point((x, y), fill=c("#dce9f2", z.uniform(.5, 1)))
    him = scheibe(him, 104, 58, 15, "#f2f1dc", 70, .35)
    him = unter(him, kamm(z, B, 168, 14), "#7f9fb8", "#6a8ba8", 40)
    him = unter(him, kamm(z, B, 186, 10), "#a4bfd0", "#87a6bd", 40)
    d = ImageDraw.Draw(him)
    for _ in range(9):                                             # kahle Bäume
        x, y = z.randrange(20, 460), z.randrange(176, 192)
        h = z.randrange(26, 48)
        d.line([(x, y), (x, y - h)], fill=c("#3a5068"), width=2)
        for i in range(7):
            yy = y - h * (.35 + i * .1)
            s = z.choice((-1, 1))
            w = z.uniform(6, 15) * (1 - i * .08)
            d.line([(x, yy), (x + s * w, yy - w * .8)], fill=c("#3a5068"))
    him = unter(him, [208 + 1.5 * math.sin(x / 31) + 1.2 * math.sin(x / 13) for x in range(B)], "#dbe8ee", "#8fb0c6", 58)
    ab(him, "stachel_welt")
    for name, k, s, p in (("stachel", "#3d3835", "#59504a", "#e9e1c6"), ("stachel_er", "#4a4136", "#6d5f48", "#fbf3cf")):
        bilder = [stachelschwein(k, s, p, "steh", t) for t in (.25, .75)] + [stachelschwein(k, s, p, "lauf", t / 4) for t in range(4)]
        bilder += [stachelschwein(k, s, p, "hoch"), stachelschwein(k, s, p, "schlaf", .25), stachelschwein(k, s, p, "schlaf", .75)]
        streifen(bilder, name)


# ------------------------------------------------------------------ Der Stein

def hang(x):
    """Dieselbe Kurve wie in rust/src/traeume/stein.rs."""
    t = min(1, max(0, (x - 80) / 310))
    return 232 - 136 * t * t * (3 - 2 * t)


def stein():
    z = random.Random(21)
    himmel = {
        "morgen": [(0, "#7fa9c9"), (.55, "#d6dcc0"), (.8, "#f3e2a2"), (1, "#e8c988")],
        "tag": [(0, "#4f9fce"), (.6, "#a5d3e0"), (1, "#e0eed9")],
        "abend": [(0, "#4d5f9a"), (.5, "#a08fb6"), (.78, "#e6c98c"), (1, "#f0dc98")],
        "nacht": [(0, "#0c1530"), (.6, "#22406a"), (1, "#4c7592")],
    }
    for i, (name, f) in enumerate(himmel.items()):
        im = verlauf(f)
        d = ImageDraw.Draw(im)
        if name == "nacht":
            for _ in range(170):
                x, y = z.randrange(B), z.randrange(0, 200)
                d.point((x, y), fill=c("#e2edf5", z.uniform(.45, 1)))
            im = scheibe(im, 130, 52, 12, "#f4f2dd", 60, .3)
        elif name == "tag":
            im = scheibe(im, 210, 40, 14, "#fffbe0", 60, .5)
        else:
            im = scheibe(im, 120 if name == "abend" else 446, 150 if name == "abend" else 84, 15, "#fff2bd", 100, .55)
        im = unter(im, kamm(z, B, 226, 14), "#6f93a5" if name != "nacht" else "#27435f", "#5d8296" if name != "nacht" else "#203a55", 40)
        ab(im, f"stein_{name}")
    linie = [hang(x) for x in range(B)]
    buckel = [h + .9 * math.sin(x / 7) + .7 * math.sin(x / 3.1) for x, h in enumerate(linie)]
    for stufe in range(4):
        z = random.Random(4)
        oben, unten = [("#9a8f7c", "#4f4a45"), ("#8f9068", "#4f4d42"), ("#76964f", "#47513c"), ("#6ea04a", "#40533a")][stufe]
        im = unter(leer(), buckel, oben, unten, 90)
        d = ImageDraw.Draw(im)
        for _ in range(46):                                        # Steine im Hang
            x = z.randrange(B)
            y = buckel[x] + z.uniform(12, 120)
            w = z.uniform(2, 6)
            if y < H:
                d.polygon([(x - w, y + 2), (x - w * .5, y - w * .5), (x + w * .6, y - w * .4), (x + w, y + 2)], fill=c(unten, 1.25))
        for x in range(0, B, 2):
            if z.random() < [0, .45, .85, 1][stufe]:
                h = z.uniform(2, 3 + stufe * 1.6)
                d.line([(x, buckel[x] + 1), (x + z.uniform(-1.5, 1.5), buckel[x] - h)], fill=c(oben, z.uniform(.85, 1.25)))
        if stufe > 1:
            for _ in range(26 if stufe == 2 else 80):
                x = z.randrange(4, B - 4)
                y = buckel[x] - z.uniform(3, 8)
                f = z.choice(["#f4ecc0", "#e9c95c", "#b9a7dd", "#8fc4dd", "#ffffff"])
                d.line([(x, y), (x, buckel[x])], fill=c("#4f7f45"))
                d.rectangle([x - 1, y - 1, x + 1, y], fill=c(f)), d.point((x, y), fill=c("#c99f3a"))
        if stufe == 3:                                             # ein junger Baum auf der Höhe
            d.line([(452, buckel[452]), (451, 62), (453, 48)], fill=c("#5d4e3c"), width=2)
            for x, y, r in ((444, 52, 10), (460, 50, 11), (452, 40, 12), (468, 60, 7), (438, 62, 6)):
                d.ellipse([x - r, y - r * .8, x + r, y + r * .8], fill=c("#5f9a4c")), d.ellipse([x - r * .7, y - r * .8, x + r * .5, y + r * .2], fill=c("#7ab558"))
        ab(im, f"stein_hang{stufe}")
    ecken = [(math.cos(a) * r, math.sin(a) * r) for a, r in ((2 * math.pi * i / 11, 13.6 + z.uniform(-1.5, 1.2)) for i in range(11))]
    flecken = [(z.uniform(-7, 7), z.uniform(-7, 7), z.uniform(1.5, 3.4)) for _ in range(7)]
    bilder = []
    for i in range(12):
        a = -2 * math.pi * i / 12
        dreh = lambda p: (p[0] * math.cos(a) - p[1] * math.sin(a), p[0] * math.sin(a) + p[1] * math.cos(a) + 14)
        l = Leinwand(32, 32)
        l.flaeche([dreh(p) for p in ecken], "#6d6b6c")
        l.flaeche([(x * .86 - .9, (y - 14) * .86 + 15) for x, y in (dreh(p) for p in ecken)], "#8d8a86")
        for x, y, r in flecken:
            q = dreh((x, y))
            l.oval(q[0], q[1], r, r * .75, "#76736f")
        q = dreh((3, 5))
        l.linie([q, dreh((-3, 1)), dreh((-6, -5))], .45, "#5a5859")
        bilder.append(l.fertig())
    streifen(bilder, "stein")


# ------------------------------------------------------------------ Der Flur

def flur():
    wand, holz = "#5f7f7a", "#7a6440"
    bl = Blatt(120, H)
    bl.kasten(0, 0, 120, H, c("#141c22"))
    bl.kasten(0, 44, 120, 118, c(wand))
    for x in range(0, 120, 12):
        bl.kasten(x, 44, 6, 118, c(wand, 1.06))
        for y in range(52, 160, 16):
            bl.kasten(x + 2, y + (x // 12 % 2) * 8, 2, 3, c("#c9b36a", .8))
    bl.kasten(0, 40, 120, 5, c("#3b4c4c")), bl.kasten(0, 44, 120, 1, c("#2b3939"))
    bl.kasten(0, 150, 120, 40, c(holz, .9)), bl.kasten(0, 150, 120, 2, c(holz, 1.3)), bl.kasten(0, 186, 120, 6, c(holz, .7))
    for x in range(0, 120, 20):
        bl.kasten(x + 3, 156, 14, 26, c(holz, .8)), bl.kasten(x + 3, 156, 14, 1, c(holz, .6)), bl.kasten(x + 4, 181, 13, 1, c(holz, 1.1))
    bl.kasten(0, 192, 120, 24, c("#4b3d31")), bl.kasten(0, 192, 120, 1, c("#6a573f"))
    for y in (198, 205, 211):
        bl.kasten(0, y, 120, 1, c("#3d3229"))
    bl.kasten(0, 196, 120, 14, c("#3f6470")), bl.kasten(0, 196, 120, 1, c("#c9b36a")), bl.kasten(0, 209, 120, 1, c("#c9b36a", .8))
    for x in range(4, 120, 12):                                    # der Läufer
        bl.flaeche([(x, 203), (x + 4, 200), (x + 8, 203), (x + 4, 206)], c("#55808c"))
    bl.kasten(0, 216, 120, H - 216, c("#0d1216"))
    # eine Lampe je Stück
    bl.kasten(59, 45, 2, 16, c("#2a3335")), bl.flaeche([(50, 70), (54, 61), (66, 61), (70, 70)], c("#c9b36a"))
    bl.kasten(52, 70, 16, 2, c("#fff3c4"))
    a = np.asarray(bl.im).astype(float).copy()                     # ihr Schein auf der Wand
    yy, xx = np.mgrid[0:H, 0:120]
    m = np.tile(BAYER, (H // 4 + 1, 31))[:H, :120]
    k = np.clip(1 - np.hypot((xx - 60) / 60, (yy - 86) / 92), 0, 1)
    k = np.floor(k * 9 + m) / 9
    f = np.where((yy > 44) & (yy < 216), .62 + .62 * k, 1)
    a[..., :3] *= f[..., None]
    ab(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA"), "flur_wand")
    bilder = []
    for offen in (0, 1, 2):
        bl = Blatt(56, 110)
        bl.kasten(4, 4, 48, 106, c("#3b2f24")), bl.kasten(6, 6, 44, 104, c("#59472f")), bl.kasten(6, 6, 44, 1, c("#8c7347"))
        bl.kasten(10, 10, 36, 100, c("#fff6cf"))
        if offen < 2:
            w = 36 if not offen else 25
            bl.kasten(10, 10, w, 100, c("#a07c42")), bl.kasten(10, 10, w, 1, c("#c9a25c"))
            for y, h in ((16, 26), (48, 22), (76, 26)):
                bl.kasten(14, y, w - 8, h, c("#8a6a37")), bl.kasten(14, y, w - 8, 1, c("#6d532c"))
            bl.kasten(10 + w - 5, 62, 2, 4, c("#e8d08a"))
        else:
            bl.kasten(10, 10, 5, 100, c("#8a6a37"))
        bilder.append(bl.im)
    streifen(bilder, "flur_tuer")


# ------------------------------------------------------------------ Das Boot

def boot():
    z = random.Random(12)
    him = verlauf([(0, "#33507c"), (.35, "#7b95b5"), (.55, "#d5cfb0"), (.6, "#efe0a6")], h=170)
    him = scheibe(him, 330, 128, 13, "#fff6cf", 90, .55)
    him = unter(him, kamm(z, B, 150, 8), "#6d8792", "#5b7684", 30)
    see = verlauf([(0, "#cfcaa8"), (.25, "#86a3ae"), (1, "#27475f")], h=100)
    welt = leer()
    welt.paste(him, (0, 0)), welt.paste(see, (0, 170))
    d = ImageDraw.Draw(welt)
    for _ in range(230):
        y = 170 + int(100 * z.random() ** 1.4)
        w = z.uniform(4, 8 + (y - 170) * .5)
        x = z.randrange(-20, B)
        d.line([(x, y), (x + w, y)], fill=c(z.choice(["#e9deb0", "#b9c4b4", "#5f8191", "#44687c"])))
    ab(welt, "boot_welt")
    # Rumpf: 200 breit, dazwischen sieben Planken zu je 20, die davor gesetzt werden
    for name, f, dunkel in (("boot_neu", "#c39a56", "#8d6c39"), ("boot_alt", "#6f6352", "#4a4237")):
        bl = Blatt(204, 44)
        bl.flaeche([(0, 4), (32, 8), (32, 40), (16, 32)], c(f, .92)), bl.flaeche([(204, 4), (172, 8), (172, 40), (188, 32)], c(f, .86))
        bl.linie([(1, 5), (32, 14)], c(dunkel)), bl.linie([(203, 5), (172, 14)], c(dunkel))
        bl.linie([(6, 14), (32, 24)], c(dunkel)), bl.linie([(198, 14), (172, 24)], c(dunkel))
        bl.kasten(31, 38, 142, 4, c(dunkel, .8))
        bl.linie([(0, 3), (32, 7), (172, 7), (203, 3)], c(f, 1.2), 2)
        ab(bl.im, name)
    bilder = []
    for f, dunkel, art in (("#6f6352", "#4a4237", "alt"), ("#5c5244", "#35302a", "morsch"), ("#c39a56", "#8d6c39", "neu")):
        bl = Blatt(20, 32)
        bl.kasten(0, 0, 20, 32, c(f)), bl.kasten(0, 0, 1, 32, c(dunkel)), bl.kasten(19, 0, 1, 32, c(dunkel, 1.1))
        bl.kasten(1, 0, 18, 1, c(f, 1.2))
        for x, y, w in ((4, 6, 9), (7, 14, 10), (3, 22, 8)):
            bl.kasten(x, y, w, 1, c(dunkel, 1.25))
        for y in (3, 28):
            bl.kasten(3, y, 1, 1, c("#2a2c2e")), bl.kasten(16, y, 1, 1, c("#2a2c2e"))
        if art == "morsch":
            bl.flaeche([(6, 12), (13, 10), (15, 16), (12, 23), (7, 21)], c("#1a2026")), bl.linie([(9, 1), (10, 10)], c("#1a2026")), bl.linie([(11, 22), (9, 31)], c("#1a2026"))
        bilder.append(bl.im)
    streifen(bilder, "planke")


# ------------------------------------------------------------------ Der Bär

def baer():
    z = random.Random(8)
    him = verlauf([(0, "#6f8f9c"), (.6, "#b9c4a8"), (1, "#d9cf9c")])
    him = unter(him, kamm(z, B, 150, 9), "#8fa392", "#7d9484", 30)
    d = ImageDraw.Draw(him)
    d.polygon([(250, 96), (350, 58), (480, 92), (480, 104), (250, 108)], fill=c("#4f4a3f"))             # der Holzstall
    d.rectangle([262, 100, 480, 212], fill=c("#75654a"))
    for x in range(262, 480, 9):
        d.line([(x, 100), (x, 212)], fill=c("#5d5039"))
        for y in range(108, 212, 26):
            d.point((x + 4, y + x % 7), fill=c("#4b412f"))
    d.rectangle([300, 128, 372, 212], fill=c("#2c2a25"))
    for x, y in ((20, 150), (56, 154), (92, 151), (128, 155), (164, 151), (200, 154)):                   # Zaun
        d.rectangle([x, y, x + 5, 212], fill=c("#6a5d47")), d.line([(x, y), (x + 5, y)], fill=c("#8c7c5d"))
    for y in (166, 188):
        d.rectangle([0, y, 256, y + 4], fill=c("#7a6b50")), d.line([(0, y), (256, y)], fill=c("#948463"))
    him = unter(him, [210 + 1.2 * math.sin(x / 9) for x in range(B)], "#b7a262", "#6d6440", 56)
    d = ImageDraw.Draw(him)
    for _ in range(420):                                           # Stroh
        x, y = z.randrange(B), z.randrange(212, 268)
        w = z.uniform(2, 7)
        d.line([(x, y), (x + w, y + z.uniform(-1.6, 1.6))], fill=c(z.choice(["#d9c27c", "#c4ab63", "#8f8150"])))
    d.rectangle([398, 110, 406, 214], fill=c("#4a3d2c")), d.line([(398, 110), (398, 214)], fill=c("#6d5b41"))   # sein Pfahl
    ab(him, "baer_welt")
    f, dunkel, hell = "#5b4632", "#3f3024", "#7a6046"
    bilder = []
    for haltung in ("steht", "atmet", "hoch", "tief", "sitzt"):
        l = Leinwand(110, 116)
        dy = 1 if haltung == "atmet" else 0
        if haltung == "sitzt":
            l.oval(6, 26, 30, 25, f), l.oval(4, 46, 24, 24, f), l.oval(-14, 8, 14, 7, dunkel), l.oval(24, 8, 15, 7, dunkel)
            l.oval(-4, 74, 15, 13, f), l.oval(-17, 70, 8, 6, hell), l.oval(-23, 71, 2.4, 2, "#17181b")
            l.oval(2, 86, 4.5, 4.5, dunkel), l.oval(-9, 86, 4, 4, dunkel)
            l.oval(-11, 76, 1.2, 1.4, "#17181b"), l.linie([(-18, 40), (-24, 20)], 6, f), l.linie([(20, 44), (26, 22)], 6, dunkel)
            l.oval(0, 40, 13, 16, hell)
            bilder.append(l.fertig())
            continue
        l.linie([(14, 26), (18, 6)], 8, dunkel), l.linie([(-6, 26), (-8, 6)], 8.5, f)                    # Beine
        l.oval(-12, 3, 10, 3.4, dunkel), l.oval(15, 3, 10, 3.4, dunkel)
        l.oval(5, 44 + dy, 24, 28, f), l.oval(2, 62 + dy, 21, 20, f), l.oval(-4, 44 + dy, 13, 21, hell)
        l.oval(-6, 88 + dy, 14, 12.5, f), l.oval(-19, 84 + dy, 8, 5.6, hell), l.oval(-25, 85.5 + dy, 2.4, 2, "#17181b")
        l.linie([(-24, 81 + dy), (-15, 80 + dy)], .5, dunkel)
        l.oval(0, 99 + dy, 4.6, 4.6, dunkel), l.oval(-11, 99.5 + dy, 4, 4, dunkel)
        l.oval(-13, 90 + dy, 1.3, 1.6, "#17181b"), l.pixel(-13.5, 91 + dy, "#f1ead2")
        l.linie([(20, 62 + dy), (27, 48), (18, 38)], 6, dunkel)
        tatze = {"steht": (-31, 66), "atmet": (-31, 67), "hoch": (-38, 86), "tief": (-39, 38)}[haltung]
        l.linie([(-12, 64 + dy), ((-12 + tatze[0]) / 2 - 2, (64 + tatze[1]) / 2 - 4), tatze], 6.5, f)
        l.oval(*tatze, 7.5, 6.5, dunkel)
        for i in range(4):
            y = tatze[1] + 4 - i * 2.6
            l.linie([(tatze[0] - 6, y), (tatze[0] - 10, y - 1)], .5, "#e6ddbf")
        bilder.append(l.fertig())
    streifen(bilder, "baer")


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
    for name, malen in (("falter", bild_falter), ("stachel", bild_stachel), ("stein", bild_stein), ("flur", bild_flur),
                        ("boot", bild_boot), ("tuer", bild_tuer), ("baer", bild_baer), ("fluss", bild_fluss)):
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

    def leeren(self, x, y, rx, ry):
        self.d.ellipse([(x - rx) * self.s, (y - ry) * self.s, (x + rx) * self.s, (y + ry) * self.s], fill=(0, 0, 0, 0))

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


def bild_falter(t):
    for s in (-1, 1):
        t.strich([(68, 44), (68 + s * 30, 10), (68 + s * 46, 14), (68 + s * 40, 40), (68, 52)], 1.4)
        t.strich([(68, 52), (68 + s * 34, 56), (68 + s * 28, 76), (68 + s * 12, 74), (68, 58)], 1.4)
        for i in range(7):
            t.strich([(68 + s * 4, 48), (68 + s * (16 + i * 4.4), 18 + i * 3.4)], .5)
        t.rund(68 + s * 33, 25, 4, 4), t.rund(68 + s * 22, 65, 2.6, 2.6)
        t.strich([(68, 36), (68 + s * 6, 22), (68 + s * 11, 19)], .6)
    t.strich([(68, 36), (68, 72)], 3)
    t.schraffur(24, 88, 80, 5, 4)
    t.strich([(20, 94), (46, 92), (90, 95), (116, 93)], .9)        # darunter liegt einer
    t.rund(38, 90, 4, 3.4), t.voll([(42, 93), (44, 87), (88, 88), (92, 93)])


def bild_stachel(t):
    t.boden(84)
    for x, s in ((44, 1), (94, -1)):
        t.rund(x, 74, 15, 8.5), t.rund(x + s * 17, 76, 6, 4.4), t.strich([(x + s * 21, 77), (x + s * 25, 78)], 2)
        for bx in (-8, -3, 5, 10):
            t.strich([(x + bx, 80), (x + bx, 85)], 1.8)
        for i in range(22):
            a = math.radians(200 - i * 7.6) if s > 0 else math.radians(-20 + i * 7.6)
            t.strich([(x + math.cos(a) * 13, 73 - math.sin(a) * 7), (x + math.cos(a) * 28, 73 - math.sin(a) * 24)], .75)
    for x, y in ((12, 14), (30, 30), (58, 12), (69, 34), (84, 18), (108, 12), (122, 32), (22, 50), (118, 54)):
        t.rund(x, y, 1.1, 1.1)
    t.strich([(63, 92), (75, 92)], .7), t.strich([(63, 90), (63, 94)], .7), t.strich([(75, 90), (75, 94)], .7)


def bild_stein(t):
    t.strich([(6, 92), (30, 88), (96, 34), (110, 28), (130, 28)], 1.5)
    for i in range(16):
        x = 26 + i * 6.4
        y = 90 - i * 3.9 if i < 12 else 40
        t.strich([(x, y + 5), (x - 6, y + 16)], .55)
    t.rund(77, 34, 14, 14, 1.4), t.schraffur(70, 34, 10, 11, 3), t.strich([(68, 28), (74, 32), (72, 38)], .7)
    mann(t, 50, 71, 34, .32), t.strich([(58, 45), (66, 41)], 1.8)
    t.strich([(112, 14), (118, 10), (124, 14)], .7), t.strich([(100, 9), (105, 6), (110, 9)], .7)


def bild_flur(t):
    t.boden(78)
    x, w = 14.0, 104.0
    for i in range(6):                                             # immer die Hälfte vom Rest
        t.strich([(x, 72 if i else 66), (x, 84 if i else 88)], 1.0)
        w /= 2
        if w > 5:
            for j in range(9):
                a, b = j / 9 * math.pi, (j + 1) / 9 * math.pi
                t.strich([(x + w * (1 - math.cos(a)) / 2, 72 - math.sin(a) * w * .32), (x + w * (1 - math.cos(b)) / 2, 72 - math.sin(b) * w * .32)], .7)
        x += w
    t.strich([(118, 78), (118, 40), (130, 40), (130, 78)], 1.5), t.rund(121, 60, 1, 1)
    mann(t, 22, 78, 30, .2)


def bild_boot(t):
    for y in (82, 88, 95):
        for x in range(4, 128, 16):
            t.strich([(x + y % 5, y), (x + 4 + y % 5, y - 2), (x + 9 + y % 5, y)], .6)
    t.strich([(22, 62), (34, 80), (100, 80), (114, 60)], 1.6), t.strich([(22, 62), (114, 60)], 1.0)
    for i in range(6):
        t.strich([(38 + i * 11, 62), (39 + i * 11, 80)], .6)
    t.schraffur(60, 63, 22, 16, 2.4), t.strich([(68, 61), (68, 12)], 1.4)
    t.strich([(68, 14), (96, 40), (68, 52)], 1.0), t.strich([(66, 16), (44, 46), (66, 52)], 1.0), t.schraffur(48, 40, 14, 9, 3)
    t.strich([(10, 40), (22, 44)], 2.2), t.strich([(8, 50), (20, 49)], 2.2), t.strich([(118, 88), (130, 92)], 2.2)   # was herausgenommen wurde


def bild_tuer(t):
    t.boden(92)
    t.strich([(44, 92), (44, 22), (56, 10), (80, 10), (92, 22), (92, 92)], 1.6)
    t.schraffur(48, 60, 36, 32, 4), t.schraffur(52, 24, 26, 30, 4), t.strich([(68, 12), (68, 92)], .8), t.strich([(68, 12), (84, 22), (84, 90)], .9)
    t.voll([(100, 92), (103, 52), (108, 46), (116, 46), (121, 52), (124, 92)]), t.rund(112, 40, 5.4, 6)   # Pelzmantel
    t.strich([(107, 43), (109, 56), (112, 60)], 1.0), t.voll([(104, 36), (107, 26), (117, 26), (120, 36)])
    mann(t, 22, 92, 26, .06), t.strich([(12, 84), (32, 84)], 1.2), t.strich([(14, 84), (14, 92)], 1), t.strich([(30, 84), (30, 92)], 1)


def bild_baer(t):
    t.boden(94)
    t.rund(98, 56, 15, 24), t.rund(92, 27, 9, 8), t.rund(82, 29, 5, 3.4), t.rund(96, 19, 3, 3), t.rund(87, 19, 2.6, 2.6)
    t.voll([(88, 74), (84, 94), (96, 94), (98, 76)]), t.voll([(100, 74), (104, 94), (114, 94), (110, 72)])
    t.strich([(90, 44), (74, 48), (68, 40)], 5.5), t.strich([(68, 36), (63, 34)], .8), t.strich([(66, 39), (61, 39)], .8), t.strich([(67, 42), (62, 44)], .8)
    t.leeren(88.5, 26, 1.2, 1.2)
    mann(t, 30, 94, 46, .12), t.strich([(34, 60), (46, 57)], 2.4), t.strich([(46, 57), (72, 50)], .9), t.strich([(46, 53), (47, 61)], 1.2)
    t.strich([(122, 94), (122, 14)], 2.4)


def bild_fluss(t):
    for i in range(9):
        y = 40 + i * 6.4
        p = [(4 + x * 6, y + 2.6 * math.sin(x * .9 + i * 1.3) + (x - 10) * .25 * (i - 3) / 4) for x in range(22)]
        t.strich(p[:9 + i % 3], .8), t.strich(p[11 + i % 3:], .8)
    for x, h in ((12, 26), (20, 34), (118, 30), (126, 22)):
        t.strich([(x, 38), (x + 1, 38 - h)], 1.0), t.rund(x + 1, 36 - h, 1.6, 4)
    t.voll([(62, 48), (64, 18), (72, 18), (76, 48)]), t.rund(68, 11, 4.6, 5.4), t.strich([(66, 46), (64, 62)], 2.4), t.strich([(72, 46), (75, 62)], 2.4)
    t.rund(64, 64, 8, 2, .6), t.rund(76, 64, 8, 2, .6)


if __name__ == "__main__":
    falter()
    stachel()
    stein()
    flur()
    boot()
    baer()
    buch()
