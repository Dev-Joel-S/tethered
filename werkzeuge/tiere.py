"""Zeichnet die Tiere: Katze, Krähe, Hund, Taube. Gleiches Format wie figuren.py."""
import math

from PIL import Image, ImageDraw

from gemeinsam import GRAFIK, hexfarbe, speichern, speichern_json, verkleinern

S = 8


class Leinwand:
    def __init__(self, b, h):
        self.b, self.h = b, h
        self.im = Image.new("RGBA", (b * S, h * S), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)
        self.punkte = []

    def _p(self, x, y):       # Ursprung: Füße, y nach oben positiv
        return ((x + self.b / 2) * S, (self.h - 2 - y) * S)

    def oval(self, x, y, rx, ry, f):
        a, b = self._p(x - rx, y + ry), self._p(x + rx, y - ry)
        self.d.ellipse([*a, *b], fill=hexfarbe(f))

    def linie(self, pts, w, f):
        q = [self._p(*p) for p in pts]
        self.d.line([c for p in q for c in p], fill=hexfarbe(f), width=max(1, int(w * 2 * S)), joint="curve")
        for x, y in q:
            self.d.ellipse([x - w * S, y - w * S, x + w * S, y + w * S], fill=hexfarbe(f))

    def flaeche(self, pts, f):
        self.d.polygon([self._p(*p) for p in pts], fill=hexfarbe(f))

    def pixel(self, x, y, f):
        self.punkte.append((x, y, f))

    def fertig(self):
        k = verkleinern(self.im, S)
        for x, y, f in self.punkte:
            px, py = int(math.floor(x + self.b / 2)), int(math.floor(self.h - 2 - y))
            if 0 <= px < self.b and 0 <= py < self.h:
                k.putpixel((px, py), hexfarbe(f) + (255,))
        return k


def blatt(name, b, h, bewegungen):
    """bewegungen: name -> (zeichner(i, n) -> (leinwand, kopf), n, fps, schleife)"""
    info = {"breite": b, "hoehe": h, "fuss": 2, "bewegungen": {}}
    zeilen = []
    for bn, (zeichner, n, fps, schleife) in bewegungen.items():
        bilder, koepfe = [], []
        for i in range(n):
            lw, kopf = zeichner(i, n)
            bilder.append(lw.fertig())
            koepfe.append([round(kopf[0], 1), round(-kopf[1], 1)])
        info["bewegungen"][bn] = {"zeile": len(zeilen), "bilder": n, "fps": fps, "schleife": schleife,
                                  "kopf": koepfe, "hand": koepfe}
        zeilen.append(bilder)
    im = Image.new("RGBA", (max(map(len, zeilen)) * b, len(zeilen) * h), (0, 0, 0, 0))
    for y, z in enumerate(zeilen):
        for x, q in enumerate(z):
            im.paste(q, (x * b, y * h))
    ziel = GRAFIK / "figuren" / f"{name}.png"
    speichern(im, ziel)
    speichern_json(info, ziel.with_suffix(".json"))


# ------------------------------------------------------------------ Katze
F, D, HELL, AUGE, SCHELLE = "#12161d", "#0b0e13", "#c9cfd2", "#dfe6cf", "#d6c06a"


def katzenkopf(l, x, y, blick=1):
    l.oval(x, y, 2.7, 2.3, F)
    l.flaeche([(x - 2.4, y + 1), (x - 1.9, y + 4.4), (x - .2, y + 1.8)], F)
    l.flaeche([(x + .3, y + 1.8), (x + 1.7, y + 4.4), (x + 2.4, y + 1)], F)
    l.oval(x + 2.2 * blick, y - .6, 1.2, .9, F)
    l.pixel(x + 1.2 * blick, y + .2, AUGE)
    l.pixel(x - 1.2 * blick, y - 2.6, SCHELLE)


def katze():
    w = 32
    def sitzen(i, n):
        l = Leinwand(w, 28)
        a = math.sin(2 * math.pi * i / n)
        l.linie([(-3.5, 1), (-7, 1.2), (-9 + a, 3 + a), (-8.5 + 2 * a, 6 + 1.5 * a)], .9, F)
        l.pixel(-8.5 + 2 * a, 6.5 + 1.5 * a, HELL)
        l.oval(-1.5, 3.6, 3.8, 3.7, F)
        l.oval(.6, 6.5, 2.5, 4, F)
        l.linie([(2, 5), (2.2, .8)], .95, F)
        l.linie([(.6, 5), (.8, .8)], .95, D)
        l.pixel(2.2, .5, HELL)
        katzenkopf(l, 1.8, 11.6 + .3 * a)
        return l, (1.5, 14.5)

    def zurueck(i, n):
        l, k = sitzen(i, n)
        l = Leinwand(w, 28)
        a = math.sin(2 * math.pi * i / n)
        l.linie([(-3.5, 1), (-7, 1.2), (-9 + a, 3), (-8.5 + 2 * a, 6)], .9, F)
        l.pixel(-8.5 + 2 * a, 6.5, HELL)
        l.oval(-1.5, 3.6, 3.8, 3.7, F)
        l.oval(.6, 6.5, 2.5, 4, F)
        l.linie([(2, 5), (2.2, .8)], .95, F)
        l.pixel(2.2, .5, HELL)
        katzenkopf(l, .8, 11.6, -1)
        return l, (.8, 14.5)

    def gang(hoehe, weite, kopfhoch, schwanz):
        def z(i, n):
            l = Leinwand(w, 28)
            f = 2 * math.pi * i / n
            hub = .5 * math.sin(2 * f)
            y = hoehe + hub
            for x, ph, c in ((-4.5, math.pi, D), (4, 0, D), (-5.5, 0, F), (5, math.pi, F)):
                s = math.sin(f + ph)
                heb = max(0, math.cos(f + ph)) * 1.6
                l.linie([(x, y), (x + s * weite * .4, y * .5 + heb * .5), (x + s * weite, .8 + heb)], .85, c)
                if x == 5:
                    l.pixel(x + s * weite, .6 + heb, HELL)
            l.oval(0, y + .9, 7, 2.6, F)
            l.oval(4, y + 1.2, 3, 2.6, F)
            sx = math.sin(f)
            l.linie([(-6, y + 1.5), (-9, y + 2 + schwanz * .3), (-11, y + 2 + schwanz + sx), (-10.5 + sx, y + 4.5 + schwanz)], .8, F)
            l.pixel(-10.5 + sx, y + 4.8 + schwanz, HELL)
            katzenkopf(l, 8.2, y + kopfhoch + hub * .5)
            return l, (8.2, y + kopfhoch + 3.4)
        return z

    def sprung(i, n):
        l = Leinwand(w, 28)
        auf = i == 0
        k = .28 if auf else -.22
        def q(x, y): return (x * math.cos(k) - y * math.sin(k), 7 + x * math.sin(k) + y * math.cos(k))
        l.linie([q(-5, 0), q(-9, -2 if auf else -1), q(-11, -4 if auf else 0)], .85, F)
        l.linie([q(5, 0), q(8, -2), q(10, -3 if auf else -5)], .85, F)
        l.pixel(*q(10, -3 if auf else -5), HELL)
        l.linie([q(-7.5, 0), q(7, 0)], 2.4, F)
        l.linie([q(-6, 1), q(-10, 3), q(-13, 3)], .8, F)
        katzenkopf(l, *q(8.6, 2.6))
        return l, q(8.6, 6)

    def blinzeln(i, n):
        """Sitzt und macht die Augen langsam zu und wieder auf."""
        l, k = sitzen(0, 6)
        if 1 <= i <= 3:
            l.punkte = [q for q in l.punkte if q[2] != AUGE]
        return l, k

    def putzen(i, n):
        """Leckt die Pfote und fährt sich damit über das Ohr."""
        l = Leinwand(w, 28)
        a = math.sin(2 * math.pi * i / n)
        l.linie([(-3.5, 1), (-7, 1.2), (-9, 3), (-8.5, 6)], .9, F)
        l.pixel(-8.5, 6.5, HELL)
        l.oval(-1.5, 3.6, 3.8, 3.7, F)
        l.oval(.6, 6.3, 2.5, 3.9, F)
        l.linie([(.6, 5), (.8, .8)], .95, D)
        l.linie([(2, 6), (5.2, 7.4), (4.4, 10 + 1.4 * a)], .85, F)
        l.pixel(4.4, 10.6 + 1.4 * a, HELL)
        katzenkopf(l, 2, 11 - .5 * a)
        l.punkte = [q for q in l.punkte if q[2] != AUGE]
        return l, (2, 14.2)

    def freudig(hoehe, weite, kopfhoch, kopfvor):
        """Der Schwanz steht steil nach oben. So laufen Katzen auf jemanden zu, den sie kennen."""
        def z(i, n):
            l = Leinwand(w, 28)
            f = 2 * math.pi * i / n
            hub = .4 * math.sin(2 * f)
            y = hoehe + hub
            for x, ph, farbe in ((-4.5, math.pi, D), (4, 0, D), (-5.5, 0, F), (5, math.pi, F)):
                s = math.sin(f + ph)
                heb = max(0, math.cos(f + ph)) * 1.4
                l.linie([(x, y), (x + s * weite * .4, y * .5 + heb * .5), (x + s * weite, .8 + heb)], .85, farbe)
                if x == 5:
                    l.pixel(x + s * weite, .6 + heb, HELL)
            l.oval(0, y + .9, 7, 2.6, F)
            l.oval(4, y + 1.2, 3, 2.6, F)
            sx = .7 * math.sin(f)
            l.linie([(-6, y + 1.5), (-7.6, y + 4.5), (-7.4, y + 8.5), (-6.2 + sx, y + 10.6)], .8, F)
            l.pixel(-6 + sx, y + 11, HELL)
            katzenkopf(l, 8.2 + kopfvor, y + kopfhoch + hub * .5)
            return l, (8.2, y + kopfhoch + 3.4)
        return z

    def schmiegen(i, n):
        l, k = freudig(5.6, 1.9, 1.7, .4)(i, n)
        l.oval(-.5, 7.3, 4.6, 2.3, F)                      # der Rücken wölbt sich gegen das Bein
        l.punkte = [q for q in l.punkte if q[2] != AUGE]
        return l, k

    blatt("katze", w, 28, {
        "sitzen": (sitzen, 6, 4, True), "zurueckblicken": (zurueck, 6, 4, True),
        "stehen": (gang(5.4, 0, 3.6, 3), 2, 2, True),
        "laufen": (gang(5.4, 4.2, 3.4, 3), 8, 13, True), "schleichen": (gang(3.6, 3.4, 1.6, -.5), 6, 9, True),
        "springen": (sprung, 2, 3, False),
        "kommen": (freudig(5.4, 3.6, 3.6, 0), 8, 13, True), "schmiegen": (schmiegen, 8, 8, True),
        "blinzeln": (blinzeln, 6, 4, False), "putzen": (putzen, 6, 6, True)})


# ------------------------------------------------------------------ Krähe, Taube
def vogel(name, gross, f, d, schnabel, auge):
    g = gross
    b, h = int(26 * g) // 2 * 2 + 4, int(22 * g) + 4

    def sitzen(neig=0.0):
        def z(i, n):
            l = Leinwand(b, h)
            a = neig if neig else (0.25 if i == n - 1 else 0)
            l.linie([(-.4 * g, 3 * g), (-.4 * g, .5)], .4, d)
            l.linie([(1.0 * g, 3 * g), (1.0 * g, .5)], .4, d)
            l.flaeche([(-2 * g, 6.5 * g), (-9 * g, 2.6 * g), (-8.4 * g, 1.6 * g), (0, 2.8 * g)], d)
            l.oval(0, 5 * g, 4.4 * g, 2.9 * g, f)
            hx, hy = 4 * g + 2 * a * g, 8.6 * g - 6.5 * a * g
            l.linie([(2.4 * g, 6 * g), (hx, hy)], 1.7 * g, f)
            l.oval(hx, hy, 2.1 * g, 1.9 * g, f)
            l.flaeche([(hx + 1.2 * g, hy + .8 * g), (hx + 4.6 * g, hy - .4 * g - 3 * a * g), (hx + 1.2 * g, hy - .8 * g)], schnabel)
            l.pixel(hx + .8 * g, hy + .3 * g, auge)
            return l, (hx, hy + 2 * g)
        return z

    def picken(i, n):
        return sitzen([0.0, .5, 1.0, .6, .9, .3][i % 6] or .01)(i, 99)

    def flug(i, n):
        l = Leinwand(b, h)
        hoch = [1, .35, -.8, -.1][i % 4]
        y = 8 * g
        l.flaeche([(-3 * g, y + g), (-9 * g, y - 1 * g), (-8 * g, y - 2 * g), (-2 * g, y - g)], d)
        l.flaeche([(-2.5 * g, y), (2.5 * g, y), (-1 * g, y + 9 * g * hoch), (-5 * g, y + 8 * g * hoch)], f)
        l.oval(0, y, 4.6 * g, 1.9 * g, f)
        l.oval(4.8 * g, y + .8 * g, 1.9 * g, 1.6 * g, f)
        l.flaeche([(6 * g, y + 1.4 * g), (9 * g, y + .4 * g), (6 * g, y)], schnabel)
        l.pixel(5.4 * g, y + 1 * g, auge)
        return l, (4.8 * g, y + 2.6 * g)

    blatt(name, b, h, {"sitzen": (sitzen(), 5, 2, True), "picken": (picken, 6, 6, True), "fliegen": (flug, 4, 11, True)})


# ------------------------------------------------------------------ Hund
def hund():
    F2, D2 = "#4a4c44", "#35372f"

    def liegen(heb):
        def z(i, n):
            l = Leinwand(40, 26)
            a = .3 * math.sin(2 * math.pi * i / n)
            k = heb if heb < 1.5 else 1.0
            l.linie([(-9, 3), (-13, 1.6), (-15, 1.1 + (a * 4 if heb else 0))], .8, D2)
            l.oval(-5, 3.6 + a * .5, 6, 3.6, F2)
            l.oval(2, 3.6 + a * .4, 5, 3.2, F2)
            l.linie([(3, 2), (10, 1)], 1, D2)
            l.linie([(-6, 1.2), (-2, 1)], 1.1, D2)
            hx, hy = 8 - .8 * k, 4 + 6.5 * k
            l.linie([(4, 4.5), (hx - 1, hy)], 1.9, F2)
            l.oval(hx, hy, 2.8, 2.3, F2)
            l.linie([(hx + 1, hy - .5), (hx + 5, hy - 1)], 1.2, F2)
            l.flaeche([(hx - 2, hy + 1.6), (hx - 3.6, hy - 2.4), (hx - .6, hy)], D2)
            l.pixel(hx + 6, hy - .4, "#15171a")
            if heb:
                l.pixel(hx + 1.2, hy + .8, "#d8dccf")
            return l, (hx - .5, hy + 2.6)
        return z

    def heben(i, n):
        return liegen(max(.01, (i + 1) / n))(0, 4)

    blatt("hund", 40, 26, {"liegen": (liegen(0), 4, 2, True), "heben": (heben, 4, 7, False), "wach": (liegen(1), 4, 3, True)})


if __name__ == "__main__":
    katze()
    vogel("kraehe", 1.0, "#1b2029", "#12161d", "#3b4048", "#c8ccd0")
    vogel("taube", .62, "#7f8c98", "#5f6b77", "#c2a65a", "#1a1e24")
    hund()
