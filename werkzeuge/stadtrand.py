"""Zeichnet den Rand der Stadt: Ball, Treppe, Durchgang mit Fundstücken, Bank und die große Ansicht.

Maße in Spielpixeln. Die Treppe hat 32 Stufen, jede 6 breit und 4 hoch.
"""
import math
import random

import numpy as np
from PIL import Image, ImageDraw

from gebaeude import BAYER, Blatt, c, grob, schattieren
from gemeinsam import GRAFIK, hexfarbe, speichern, speichern_json

ZIEL = GRAFIK / "stadt"
STUFEN, TRITT, STEIGUNG = 32, 6, 4
#: Bis zu dieser Stufe ist sie ausgetreten, darüber wie neu.
AUSGETRETEN = 17

STEIN, FUGE = "#7d8a8a", "#5f6b6d"


def mauerwerk(bl, z, x, y, b, h, f=STEIN, fuge=FUGE, hoehe=8, moos=0.0):
    """Quader im Verband."""
    bl.kasten(x, y, b, h, c(fuge))
    reihe = 0
    yy = y
    while yy < y + h:
        hh = min(hoehe - 1, y + h - yy)
        xx = x - (reihe % 2) * 9 - z.randint(0, 3)
        while xx < x + b:
            bb = z.randint(13, 21)
            l, r = max(x, xx), min(x + b, xx + bb - 1)
            if r > l:
                ton = z.uniform(.9, 1.06)
                bl.kasten(l, yy, r - l, hh, c(f, ton))
                bl.kasten(l, yy, r - l, 1, c(f, ton * 1.09))
                if z.random() < moos:
                    bl.kasten(l + z.randint(0, max(0, r - l - 5)), yy, z.randint(2, 5), 1, c("#7c9164"))
            xx += bb
        yy += hoehe
        reihe += 1


# ------------------------------------------------------------------ Ball

BALL, BALL_HELL = "#4377a3", "#e9e2c4"


def ball(b=9, farbe=BALL, hell=BALL_HELL, muster=3, matt=0.0):
    """Acht Bilder einer Umdrehung nebeneinander."""
    aus = Image.new("RGBA", (b * 8, b), (0, 0, 0, 0))
    grau = (128, 130, 118)
    def t(h, m=1.0):
        return tuple(int(v * (1 - matt) + g * matt) for v, g in zip(c(h, m)[:3], grau)) + (255,)
    for i in range(8):
        w0 = i * math.tau / 8
        for y in range(b):
            for x in range(b):
                dx, dy = x - (b - 1) / 2, y - (b - 1) / 2
                r = math.hypot(dx, dy)
                if r > b / 2 - .05:
                    continue
                w = (math.atan2(dy, dx) - w0) % math.tau
                f = hell if int(w / math.tau * muster * 2) % 2 and r > 1.0 else farbe
                licht = 1.1 if dy + dx * .4 < -b * .22 else .8 if dy - dx * .2 > b * .24 else 1.0
                aus.putpixel((i * b + x, y), t(f, licht))
    return aus


# ------------------------------------------------------------------ Treppe

def treppe():
    """Linke Kante des Bildes liegt 16 vor der ersten Stufe, die Straße auf Zeile 164."""
    z = random.Random(5)
    bl = Blatt(16 + STUFEN * TRITT + 12, 172)
    strasse = 164
    mauer = Blatt(bl.b, bl.h)
    mauerwerk(mauer, z, 16, 0, bl.b - 16, bl.h, moos=.05)
    stein = np.asarray(schattieren(mauer.im, 1.0, .74)).copy()
    maske = np.zeros(stein.shape[:2], bool)
    for i in range(STUFEN):
        maske[strasse - (i + 1) * STEIGUNG:, 16 + i * TRITT:16 + (i + 1) * TRITT] = True
    maske[strasse - STUFEN * STEIGUNG:, 16 + STUFEN * TRITT:] = True
    stein[~maske] = 0
    bl.im.alpha_composite(Image.fromarray(stein, "RGBA"))
    # Geländer hinter den Stufen: unten blank gegriffen, oben noch lackiert.
    hinten = Blatt(bl.b, bl.h)
    for i in range(1, STUFEN, 5):
        x, y = 16 + i * TRITT + 3, strasse - (i + 1) * STEIGUNG
        hinten.kasten(x, y - 21, 1, 22, c("#3b4a4c"))
    for i in range(STUFEN):
        x, y = 16 + i * TRITT, strasse - (i + 1) * STEIGUNG
        alt = i < AUSGETRETEN
        for q in range(TRITT):
            yy = y - 22 - q * STEIGUNG // TRITT
            hinten.kasten(x + q, yy, 1, 2, c("#c3ab6a" if alt and (q + i) % 4 else "#8f7f52") if alt else c("#3f5557"))
            if alt and (x + q) % 3 == 0:
                hinten.kasten(x + q, yy, 1, 1, c("#e0cc8c"))
    hinten.im.alpha_composite(bl.im)
    bl.im, bl.d = hinten.im, ImageDraw.Draw(hinten.im)
    for i in range(STUFEN):
        x, y = 16 + i * TRITT, strasse - (i + 1) * STEIGUNG
        bl.kasten(x, y, 1, STEIGUNG, c("#4c5759"))                 # Schatten an der Setzstufe
        if i < AUSGETRETEN:
            # In der Mitte ausgetreten: eine flache Mulde, vom vielen Gehen hell.
            bl.kasten(x + 1, y, TRITT - 1, 2, c("#b9b69f"))
            bl.im.paste((0, 0, 0, 0), (x + 2, y, x + 5, y + 1))
            bl.kasten(x + 2, y + 1, 3, 1, c("#d6d0b2"))
            bl.kasten(x, y, 1, 1, c("#8d9187"))
        else:
            bl.kasten(x, y, TRITT + 1, 1, c("#9fb0b0"))
            bl.kasten(x, y + 1, TRITT, 1, c("#8598a0"))
            if z.random() < .3:
                bl.kasten(x + TRITT - 2, y - 1, 2, 1, c("#7f9a5e"))   # Moos, wo nie einer hintritt
    speichern(bl.im, ZIEL / "treppe.png")

    # Das Törchen am Fuß. Zu sieht man es nur von der Kante, offen von vorn.
    im = Image.new("RGBA", (40, 34), (0, 0, 0, 0))
    zu, auf = Blatt(20, 34), Blatt(20, 34)
    eisen, hell = c("#33474a"), c("#55696b")
    for b in (zu, auf):
        b.kasten(2, 2, 3, 32, c("#4b5a5c"))
        b.kasten(1, 0, 5, 3, c("#5f7072"))
    zu.kasten(6, 8, 1, 24, eisen)
    zu.kasten(6, 14, 2, 2, c("#b99f55"))
    for x in range(6, 19, 3):
        auf.kasten(x, 9, 1, 23, eisen)
        auf.kasten(x, 7, 1, 2, hell)
    auf.kasten(5, 10, 14, 1, hell)
    auf.kasten(5, 28, 14, 1, hell)
    auf.kasten(17, 17, 2, 2, c("#b99f55"))
    im.alpha_composite(zu.im, (0, 0))
    im.alpha_composite(auf.im, (20, 0))
    speichern(im, ZIEL / "tor.png")


# ------------------------------------------------------------------ Terrasse und Durchgang

OFFEN = 363      # so breit ist der Durchgang unter der Terrasse


def terrasse():
    """Beginnt an der obersten Stufe. Zeile 40 ist die Lauffläche, Zeile 168 die Straße."""
    z = random.Random(9)
    b, oben, strasse = 820, 40, 168
    bl = Blatt(b, strasse + 6)
    mauerwerk(bl, z, 0, oben + 3, b, strasse + 6 - oben - 3, moos=.06)
    bl.im = schattieren(bl.im, 1.02, .72, 1.0)
    bl.d = ImageDraw.Draw(bl.im)
    bl.im.paste((0, 0, 0, 0), (0, oben + 12, OFFEN, strasse + 6))    # hier liegt der Durchgang dahinter
    bl.kasten(0, oben + 3, b, 9, c("#6d7a7b"))                       # Gesims
    bl.kasten(0, oben + 11, b, 1, c("#465254"))
    x = 0
    while x < b:
        w = z.randint(17, 25)
        bl.kasten(x, oben, w - 1, 3, c("#a3b2b1", z.uniform(.95, 1.05)))
        bl.kasten(x, oben, w - 1, 1, c("#c1cbc6"))
        bl.kasten(x + w - 1, oben + 1, 1, 2, c("#5f6b6d"))
        if z.random() < .62:                                         # Gras in den Fugen, nie zertreten
            for q in range(z.randint(2, 4)):
                h = z.randint(2, 6)
                bl.linie([(x + w - 2 + q, oben), (x + w - 2 + q + z.randint(-1, 1), oben - h)], c("#6f9a5a", z.uniform(.8, 1.15)))
        x += w
    # Geländer zur Stadt hin, liegt hinter Bank und Figur.
    g = Blatt(b, bl.h)
    for x in range(8, b, 26):
        g.kasten(x, oben - 17, 2, 18, c("#3f5557"))
        g.kasten(x - 1, oben - 18, 4, 1, c("#56706f"))
    g.kasten(8, oben - 15, b - 8, 1, c("#4b6464"))
    g.kasten(8, oben - 8, b - 8, 1, c("#445b5b"))
    g.im.alpha_composite(bl.im)
    speichern(g.im, ZIEL / "terrasse.png")

    # Innen: ein Gang, der nirgends hinführt.
    ih = strasse + 6 - oben - 12
    bl = Blatt(OFFEN, ih)
    mauerwerk(bl, z, 0, 0, OFFEN, ih, "#6b7f86", "#4d5d64", moos=.08)
    d = Image.new("L", (OFFEN, ih), 0)
    dd = ImageDraw.Draw(d)
    for x in range(46, OFFEN - 20, 84):                              # Nischen
        dd.rectangle([x, 46, x + 46, ih], fill=150)
        dd.ellipse([x, 22, x + 46, 70], fill=150)
    dunkel = Image.new("RGBA", (OFFEN, ih), c("#3c4e56"))
    bl.im = Image.composite(dunkel, bl.im, d)
    bl.d = ImageDraw.Draw(bl.im)
    for x in range(30, OFFEN, 84):
        bl.kasten(x, 6, 7, ih, c("#54636a"))
        bl.kasten(x + 6, 6, 1, ih, c("#2c363b"))
        bl.kasten(x - 2, 0, 11, 8, c("#5e6e74"))
    a = np.asarray(bl.im).astype(float).copy()
    y, x = np.mgrid[0:ih, 0:OFFEN]
    # Durch einen Rost in der Decke fällt Licht, der Rest liegt im Dunkeln.
    schacht = np.clip(1 - np.abs(x - 214 - (y - 60) * .18) / (26 + y * .22), 0, 1)
    f = .5 + .5 * schacht + .16 * np.clip(1 - x / 60, 0, 1)
    m = np.tile(BAYER, (ih // 4 + 1, OFFEN // 4 + 1))[:ih, :OFFEN]
    a[..., :3] *= (np.floor(f * 12 + m) / 12)[..., None]
    im = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")
    dd = ImageDraw.Draw(im)
    dd.rectangle([198, 0, 230, 3], fill=c("#93a5a4"))
    for q in range(200, 231, 4):
        dd.line([(q, 0), (q, 3)], fill=c("#39464a"))
    speichern(im, ZIEL / "durchgang.png")

    # Die Mauer davor. Im Spiel blendet sie aus, sobald man dahinter ist.
    b, h = OFFEN - 22, ih
    bl = Blatt(b, h)
    mauerwerk(bl, z, 0, 0, b, h, moos=.07)
    bl.im = schattieren(bl.im, .96, .72, 1.0)
    bl.d = ImageDraw.Draw(bl.im)
    bl.kasten(0, 0, 3, h, c("#a0adaa"))                              # Kante der Ecke
    bl.kasten(3, 0, 1, h, c("#5a6668"))
    for x, y0 in ((60, 30), (170, 12), (262, 44)):                   # Efeu
        for _ in range(70):
            px, py = x + z.gauss(0, 13), y0 + abs(z.gauss(0, 20))
            if 0 < px < b - 2 and 0 < py < h:
                bl.kasten(int(px), int(py), 2, 1, c("#5f8456", z.uniform(.65, 1.1)))
    bl.kasten(b - 8, 0, 8, h, c("#8d9b99"))                          # Pfeiler am Übergang zur Mauer dahinter
    bl.kasten(b - 8, 0, 1, h, c("#a0adaa"))
    bl.kasten(b - 1, 0, 1, h, c("#5a6668"))
    for y in range(14, h, 16):
        bl.kasten(b - 7, y, 6, 1, c("#66757a"))
    # Sie steht vor dem Boden, deshalb hört sie genau an der Straße auf.
    speichern(bl.im.crop((0, 0, b, h - 5)), ZIEL / "durchgang_vorn.png")

    # Bank von hinten. Kein Kratzer, kein Name, keine Spur.
    bl = Blatt(46, 24)
    for x in (4, 40):
        bl.kasten(x, 3, 2, 21, c("#2f4348"))
    bl.kasten(1, 14, 44, 2, c("#6f8a5a"))
    for y in (3, 8):
        bl.kasten(1, y, 44, 4, c("#87a86b"))
        bl.kasten(1, y, 44, 1, c("#a5c284"))
    speichern(bl.im, ZIEL / "bank_oben.png")


# ------------------------------------------------------------------ Fundstücke

def funde():
    z = random.Random(23)
    ziel = ZIEL / "funde"
    matt = .45
    for name, b, f, h, m in (("ball_gelb", 11, "#c2a64a", "#d8d3bd", 2), ("ball_gruen", 8, "#5f8f6a", "#cfd0b0", 3),
                             ("ball_leder", 10, "#7d6f52", "#968a6a", 4), ("ball_klein", 6, "#7a94a0", "#d6d6c6", 1)):
        speichern(ball(b, f, h, m, matt if b > 7 else .3).crop((b * 2, 0, b * 3, b)), ziel / f"{name}.png")

    def hut(d, p, f):
        d.polygon(p([(5, 7), (6, 1.5), (9, 2.2), (12, 1.4), (13, 7)]), fill=c("#4e5a5c"))
        d.polygon(p([(5, 5.4), (13, 5.4), (13, 7), (5, 7)]), fill=c("#2f393b"))
        d.ellipse([.5 * f, 5.6 * f, 17.5 * f, 9 * f], fill=c("#59666a"))
    speichern(grob(18, 9, hut), ziel / "hut_grau.png")

    def strohhut(d, p, f):
        d.ellipse([.4 * f, 5 * f, 19.6 * f, 9 * f], fill=c("#b09a5e"))
        d.ellipse([5 * f, .8 * f, 15 * f, 8 * f], fill=c("#c2ad70"))
        d.polygon(p([(5, 4.6), (15, 4.6), (15, 6.2), (5, 6.2)]), fill=c("#567a86"))
        d.polygon(p([(14, 5), (18.6, 8.4), (16.4, 8.8)]), fill=c("#567a86"))
    speichern(grob(20, 10, strohhut), ziel / "hut_stroh.png")

    def muetze(d, p, f):
        d.polygon(p([(1, 7), (2, 3), (6, 1), (10, 2.4), (11, 7)]), fill=c("#6d7f95"))
        d.polygon(p([(1, 5.4), (11, 5.4), (11, 7), (1, 7)]), fill=c("#8d9fb0"))
        d.ellipse([5 * f, -.2 * f, 7.6 * f, 2.2 * f], fill=c("#c4c9c6"))
    speichern(grob(12, 7, muetze), ziel / "muetze.png")

    def brief(auf):
        def malen(d, p, f):
            d.polygon(p([(0, 2), (12, 0), (13.4, 7.6), (1.4, 9)]), fill=c("#d2ccb0" if auf else "#c2bda2"))
            d.line(p([(0, 2), (7, 6), (12, 0)]), fill=c("#9a9479"), width=int(.9 * f))
            if auf:
                d.polygon(p([(3, 0), (10, -1), (10.4, 3), (6.8, 5.4)]), fill=c("#ece8d2"))
                d.line(p([(4.6, 1.6), (9, 1)]), fill=c("#8a93a0"), width=int(.7 * f))
            else:
                d.rectangle([9.6 * f, 1.6 * f, 11.6 * f, 4 * f], fill=c("#5f8a80"))
        return malen
    speichern(grob(14, 9, brief(False)), ziel / "brief.png")
    speichern(grob(14, 9, brief(True)), ziel / "brief_offen.png")

    def schuh(d, p, f):                                    # ein einzelner, sehr klein
        d.polygon(p([(1, 1.4), (4, 1), (4.6, 3.2), (8, 4.2), (8.6, 6), (1, 6)]), fill=c("#c2a24a"))
        d.polygon(p([(.8, 5.6), (8.8, 5.6), (8.8, 7), (.8, 7)]), fill=c("#efe8cc"))
        d.line(p([(4, 2.6), (6, 3.8)]), fill=c("#f3eed8"), width=int(.8 * f))
    speichern(grob(9, 7, schuh), ziel / "kinderschuh.png")

    def schirm(d, p, f):
        d.polygon(p([(1, 15), (3, 6), (10, 1), (17, 3), (22, 10), (17, 9), (13, 12), (8, 11.4), (5, 14)]), fill=c("#47606e"))
        d.polygon(p([(10, 1), (13, 12), (17, 9)]), fill=c("#3a4f5b"))
        d.line(p([(10, 1), (22, 21)]), fill=c("#2c3336"), width=int(.9 * f))
        d.line(p([(5, 14), (2, 19)]), fill=c("#8a9294"), width=int(.6 * f))
        d.arc([20 * f, 18.4 * f, 24.4 * f, 22.4 * f], -40, 170, fill=c("#7a6a48"), width=int(1.2 * f))
    speichern(grob(25, 23, schirm), ziel / "schirm.png")

    def drachen(d, p, f):
        d.polygon(p([(9, 0), (17, 8), (8, 22), (1, 9)]), fill=c("#b9a34e"))
        d.polygon(p([(9, 0), (17, 8), (8.6, 9)]), fill=c("#5f8f94"))
        d.polygon(p([(1, 9), (8.6, 9), (8, 22)]), fill=c("#7d9a62"))
        d.line(p([(9, 0), (8, 22)]), fill=c("#4b4a3a"), width=int(.6 * f))
        d.line(p([(1, 9), (17, 8)]), fill=c("#4b4a3a"), width=int(.6 * f))
        d.line(p([(8, 22), (12, 25), (17, 23.4), (22, 26), (28, 25)]), fill=c("#a9a88f"), width=int(.7 * f))
        for x, y in ((13, 24.8), (19, 24.4), (25, 25.6)):
            d.polygon(p([(x - 1.6, y - 1.4), (x + 1.6, y + 1.2), (x + 1.6, y - 1.4), (x - 1.6, y + 1.2)]), fill=c("#5f8f94"))
    speichern(grob(29, 27, drachen), ziel / "drachen.png")

    def ballon(d, p, f):                                   # schlaff, das Band hängt noch dran
        d.polygon(p([(1, 6), (2, 2.6), (6, 1.4), (10, 3), (11, 5.6), (8, 7), (3, 7)]), fill=c("#b89a3c"))
        d.line(p([(4, 2.6), (7, 4.4), (9, 3.6)]), fill=c("#94792c"), width=int(.7 * f))
        d.line(p([(11, 5.6), (14, 6.6), (18, 5.6), (22, 6.6)]), fill=c("#aab2b4"), width=int(.5 * f))
    speichern(grob(23, 8, ballon), ziel / "ballon.png")

    def blatt(d, p, f):
        d.polygon(p([(0, 2), (9, 0), (17, 2.4), (15, 6), (7, 5), (1, 7)]), fill=c("#a9ad9f"))
        d.line(p([(9, 0), (7, 5)]), fill=c("#83887d"), width=int(.7 * f))
        for y in (2.4, 3.8):
            d.line(p([(2.4, y + .4), (7, y - .6)]), fill=c("#6f756e"), width=int(.5 * f))
            d.line(p([(9.6, y - .7), (14.4, y + .4)]), fill=c("#6f756e"), width=int(.5 * f))
    speichern(grob(17, 7, blatt), ziel / "zeitung.png")

    # Die unterste Schicht liegt schon so lange da, dass sie fast nur noch eine Farbe hat.
    bl = Blatt(150, 40)
    for schicht in range(4):
        for _ in range(24):
            x = min(146, max(3, z.gauss(100, 34)))
            hoch = 30 * max(0.0, 1 - ((x - 104) / 78) ** 2) * (1 - schicht * .24)
            y = 39 - z.uniform(.55, 1) * hoch
            t = "#4c5a5e" if schicht < 2 else z.choice(("#5f6d6c", "#6d6f5e", "#5c6b78"))
            art = z.random()
            if art < .34:
                r = z.uniform(2.4, 5)
                bl.oval(x, y, r, r, c(t, z.uniform(.85, 1.15)))
                bl.oval(x - r * .3, y - r * .4, r * .4, r * .3, c(t, 1.3))
            elif art < .62:
                w = z.uniform(-.5, .5)
                p = [(-6, -3), (6, -3), (6, 3), (-6, 3)]
                bl.flaeche([(x + a * math.cos(w) - q * math.sin(w), y + a * math.sin(w) + q * math.cos(w)) for a, q in p], c(t, z.uniform(1, 1.35)))
            elif art < .84:
                bl.oval(x, y + 2, 8, 2, c(t, .85))
                bl.oval(x, y - 1, 4.4, 4, c(t, 1.02))
            else:
                bl.linie([(x - 8, y + 4), (x + 7, y - 6)], c(t, .7), 1)
    for x in range(20, 150):                               # Staub und Laub am Boden
        if z.random() < .6:
            bl.kasten(x, 39 - z.randint(0, 2), 1, 2, c("#596a63", z.uniform(.8, 1.1)))
    speichern(bl.im, ziel / "haufen.png")


# ------------------------------------------------------------------ Die ganze Stadt

BREIT, HOCH = 1240, 640
HORIZONT = 214
DUNST = hexfarbe("#d8cba6")
WAENDE = ("#c2a552", "#5f8fa8", "#8fa872", "#cfc49a", "#7c86a8", "#6fa396", "#a9b4b0", "#a08a62")
DAECHER = ("#4c5f6a", "#4a5a52", "#54625f", "#56656f", "#474f63", "#4b5a5e")


def panorama():
    """Blick von der Terrasse. Hinten blass, vorn satt. Links liegt das Viertel ohne Lichter und ohne Fäden,
    dahinter der Wald und die Klippe. Dazu die Punkte, an denen die Fäden beginnen."""
    z = random.Random(88)
    im = Image.new("RGBA", (BREIT, HOCH), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    haeuser, strasse = [], []

    def dunst(h, nah, m=1.0):
        """nah 0 bis 1: ganz hinten geht alles im Dunst unter."""
        a = .1 + .9 * nah ** .8
        f = c(h, m * (.92 + .1 * nah))
        return tuple(int(v * a + g * (1 - a)) for v, g in zip(f[:3], DUNST)) + (255,)

    # Hügel am Horizont, links bewaldet, ganz links bricht das Land ab.
    huegel = [HORIZONT - 6 - 9 * math.sin(x * .006 + 1) - 5 * math.sin(x * .017) for x in range(BREIT)]
    for x in range(BREIT):
        y = huegel[x]
        wald = max(0.0, 1 - abs(x - 190) / 190)
        if x < 74:
            y = 9999 if x < 62 else HORIZONT + 4 - (x - 62) * 1.6      # die Klippe
        if wald > 0 and x >= 74:
            y -= wald * (10 + 5 * abs(math.sin(x * 1.3)) + 3 * abs(math.sin(x * .7 + 2)))
        if y < HOCH:
            f = dunst("#4d6b62" if wald > .15 else "#7f94a0", .22 + .2 * wald)
            d.line([(x, y), (x, HORIZONT + 34)], fill=f)
    d.rectangle([0, HORIZONT + 6, BREIT, HOCH], fill=dunst("#7b867c", .3))

    def haus(x, y, b, h, nah, tot=False):
        wand = z.choice(WAENDE)
        if tot:
            wand = z.choice(("#6f6c57", "#66706f", "#77704f"))
        wf, df = dunst(wand, nah, z.uniform(.86, 1.02)), dunst(z.choice(DAECHER), nah, z.uniform(.9, 1.1))
        d.rectangle([x, y - h, x + b - 1, y], fill=wf)
        d.rectangle([x + b - max(1, b // 6), y - h, x + b - 1, y], fill=dunst(wand, nah, .78))
        dh = max(2, int(b * z.uniform(.24, .42)))
        if tot:
            n = z.randint(-1, 1)
            d.polygon([(x - 1, y - h + n), (x + b, y - h - n), (x + b, y - h - n - 2), (x - 1, y - h + n - 2)], fill=dunst("#565b53", nah))
        elif z.random() < .55:
            d.polygon([(x - 1, y - h), (x + b / 2, y - h - dh), (x + b, y - h)], fill=df)
        else:
            d.polygon([(x - 1, y - h), (x + b * .14, y - h - dh * .8), (x + b * .86, y - h - dh * .8), (x + b, y - h)], fill=df)
        if b > 9 and z.random() < .6:
            kx = x + z.randint(1, b - 3)
            d.rectangle([kx, y - h - dh, kx + max(1, b // 12), y - h - dh // 3], fill=dunst("#6d6f68", nah))
        fb, fh = max(1, int(b * .11)), max(1, int(b * .15))
        for wy in range(int(y - h + fh), int(y - fh), max(3, int(fh * 2.2))):
            for wx in range(int(x + fb), int(x + b - fb), max(3, int(fb * 2.6))):
                if z.random() < (.0 if tot else .4):
                    lf = c(z.choice(("#f6d871", "#f0cf62", "#fbe9a6")))
                    a = .45 + .55 * nah
                    d.rectangle([wx, wy, wx + fb - 1, wy + fh - 1], fill=tuple(int(v * a + g * (1 - a)) for v, g in zip(lf[:3], wf[:3])) + (255,))
                elif b > 7:
                    d.rectangle([wx, wy, wx + fb - 1, wy + fh - 1], fill=dunst("#33424c", nah * .8))

    reihen = 17
    for r in range(reihen):
        t = r / (reihen - 1)
        y = HORIZONT + 6 + 330 * t ** 1.55
        nah = t ** .85
        b0 = 5 + 58 * t ** 1.5
        # Straße vor der vorigen Reihe
        d.rectangle([0, y - 1, BREIT, y + 2 + 22 * t], fill=dunst("#98a096", nah * .9, 1.02))
        x = -z.uniform(0, 20)
        while x < BREIT:
            b = max(4, int(b0 * z.uniform(.75, 1.3)))
            rand_l = 208 + 60 * t                            # links davon beginnt das tote Viertel
            if x < 96 - 60 * t and t < .5:
                x += b
                continue
            tot = x < rand_l
            if tot and z.random() < .35:
                x += b
                continue
            h = max(4, int(b * (z.uniform(.4, .7) if tot else z.uniform(.95, 1.7))))
            haus(int(x), int(y), b, h, nah, tot)
            if not tot:
                # Aus den Häusern kommen Fäden wie von der Straße.
                if z.random() < .34 + .2 * t:
                    haeuser.append((int(x + b * z.uniform(.2, .8)), int(y - h * z.uniform(.35, .9)), t))
            elif z.random() < .22:
                d.line([(x + b / 2, y), (x + b / 2 + z.randint(-1, 1), y - h * 2.2)], fill=dunst("#4c4f47", nah), width=1)
            x += b + (z.choice((0, 0, 0, 1)) if z.random() < .9 else b0 * z.uniform(.5, 1.1))
        for _ in range(int(10 - 5 * t)):                     # Leute auf der Straße, die zeichnet das Spiel
            strasse.append((int(z.uniform(rand_l + 20, BREIT)), int(y + 1 + 14 * t), t))
        for _ in range(int(9 * (1 - t) + 3)):                # Bäume
            px, g = z.uniform(rand_l, BREIT), 2 + 11 * t
            d.ellipse([px - g, y - g * 1.7, px + g, y + 1], fill=dunst("#5f8456", nah, z.uniform(.82, 1.05)))
        if r == 5:                                           # die beiden Türme
            for tx, th, tb in ((560, 118, 15), (905, 98, 14)):
                f = dunst("#6b7f8c", nah)
                d.rectangle([tx, y - th, tx + tb, y], fill=f)
                d.rectangle([tx + tb - 4, y - th, tx + tb, y], fill=dunst("#5a6c78", nah))
                d.polygon([(tx - 2, y - th), (tx + tb / 2, y - th - 26), (tx + tb + 2, y - th)], fill=dunst("#4a5f6a", nah))
                d.ellipse([tx + 4, y - th + 7, tx + tb - 4, y - th + tb - 1], fill=c("#f3dc8d"))
                haeuser.append((tx + tb // 2, int(y - th + 12), t))

    # Nach unten wird es dunkel, dort steht im Spiel die Straße davor.
    a = np.asarray(im).astype(float).copy()
    y, x = np.mgrid[0:HOCH, 0:BREIT]
    m = np.tile(BAYER, (HOCH // 4 + 1, BREIT // 4 + 1))[:HOCH, :BREIT]
    f = 1 - .5 * np.clip((y - 430) / 140, 0, 1)
    f = np.floor(f * 16 + m) / 16
    a[..., :3] *= np.where(a[..., 3] > 0, f, 1)[..., None]
    speichern(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA"), ZIEL / "panorama.png")
    speichern_json({n: [[x, y, round(t, 2)] for x, y, t in liste if x < BREIT]
                    for n, liste in (("haeuser", haeuser), ("strasse", strasse))}, ZIEL / "panorama.json")
    print(len(haeuser), "Fäden aus Häusern,", len(strasse), "auf der Straße")


if __name__ == "__main__":
    speichern(ball(), ZIEL / "ball.png")
    treppe()
    terrasse()
    funde()
    panorama()
