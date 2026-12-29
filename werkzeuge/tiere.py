"""Zeichnet die Tiere: Katze, Krähe, Hund, das Rudel, Taube, Lerche, Hase und Pferde. Gleiches Format wie figuren.py."""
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
F, D, HELL, AUGE, SCHELLE, MAUL = "#12161d", "#0b0e13", "#c9cfd2", "#dfe6cf", "#d6c06a", "#a98a86"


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

    def miauen(i, n):
        """Hebt den Kopf und macht das Maul auf."""
        auf = [0, .6, 1, 1, .5][i]
        l = Leinwand(w, 28)
        l.linie([(-3.5, 1), (-7, 1.2), (-9.4, 3.4), (-9 + auf, 6.6)], .9, F)
        l.pixel(-9 + auf, 7.2, HELL)
        l.oval(-1.5, 3.6, 3.8, 3.7, F)
        l.oval(.6, 6.5, 2.5, 4, F)
        l.linie([(2, 5), (2.2, .8)], .95, F)
        l.linie([(.6, 5), (.8, .8)], .95, D)
        l.pixel(2.2, .5, HELL)
        katzenkopf(l, 1.8 + .5 * auf, 11.6 + auf)
        if auf > .5:
            l.punkte = [q for q in l.punkte if q[2] != AUGE]
            l.pixel(4.6, 10.8 + auf, MAUL)
            l.pixel(4.6, 9.8 + auf, MAUL)
        return l, (1.5, 14.5)

    def fallen(i, n):
        """Alle vier Beine nach unten, der Schwanz weht hinterher."""
        l = Leinwand(w, 28)
        a = math.sin(2 * math.pi * i / n)
        y = 7.5
        for x, dx, c in ((-4, -1.4, D), (4.4, 1.6, D), (-5.4, -2.2, F), (5.6, 2.4, F)):
            l.linie([(x, y), (x + dx * .5, y - 3), (x + dx, y - 5.6 + .4 * a)], .85, c)
        l.pixel(8, 1.6 + .4 * a, HELL)
        l.oval(0, y + .8, 7, 2.5, F)
        l.linie([(-6, y + 1.4), (-8.6, y + 5), (-9 + .8 * a, y + 9.5)], .85, F)
        l.pixel(-9 + .8 * a, y + 10, HELL)
        katzenkopf(l, 8.2, y + 3)
        return l, (8.2, y + 6.4)

    def kauern(i, n):
        """Flach am Boden, nur die Schwanzspitze zuckt."""
        l = Leinwand(w, 28)
        zuck = [0, 0, .9, 1.6, .4, 0][i]
        y = 2.7
        l.linie([(-5.5, y), (-9, 1), (-11.6, 1 + zuck)], .8, F)
        l.pixel(-12.2, 1.3 + zuck, HELL)
        l.oval(-1, y + .5, 6.8, 2.7, F)
        l.linie([(4, 2), (7.6, .8)], .85, D)
        l.linie([(3, 2), (6.4, .8)], .85, F)
        l.pixel(6.8, .5, HELL)
        katzenkopf(l, 6.4, y + 2.5)
        return l, (6.4, y + 6)

    def stupsen(i, n):
        """Ein Hieb mit der Vorderpfote."""
        l = Leinwand(w, 28)
        weit = [0, .5, 1, .8, .3][i]
        hoch = [0, 5, 3.4, 1, .4][i]
        y = 5.4
        for x, c in ((-4.5, D), (4, D), (-5.5, F)):
            l.linie([(x, y), (x, .8)], .85, c)
        l.oval(0, y + .9, 7, 2.6, F)
        l.oval(4, y + 1.2, 3, 2.6, F)
        l.linie([(5, y), (7 + 3 * weit, y * .5 + hoch), (7.6 + 6 * weit, .8 + hoch)], .85, F)
        l.pixel(8 + 6 * weit, .8 + hoch, HELL)
        l.linie([(-6, y + 1.5), (-9, y + 2.6), (-11, y + 4), (-11, y + 7)], .8, F)
        l.pixel(-11, y + 7.4, HELL)
        katzenkopf(l, 8.2, y + 3.4)
        return l, (8.2, y + 7)

    def getragen(i, n):
        """Quer über seiner Schulter. Der Schwanz hängt am Rücken herunter."""
        l = Leinwand(w, 28)
        a = math.sin(2 * math.pi * i / n)
        l.linie([(-4.6, 10.5), (-6.8, 7.6), (-6.6 + .5 * a, 4), (-7.6 + 1.3 * a, 1.6)], .8, F)
        l.pixel(-7.8 + 1.5 * a, 1.1, HELL)
        l.oval(-2.2, 10.6 + .15 * a, 4.4, 2.5, F)
        l.linie([(.6, 10), (2.8, 6.8)], .8, F)
        l.pixel(3, 6.3, HELL)
        katzenkopf(l, -3.4, 15 + .3 * a)
        return l, (-3.4, 18.4)

    blatt("katze", w, 28, {
        "sitzen": (sitzen, 6, 4, True), "zurueckblicken": (zurueck, 6, 4, True),
        "stehen": (gang(5.4, 0, 3.6, 3), 2, 2, True),
        "laufen": (gang(5.4, 4.2, 3.4, 3), 8, 13, True), "schleichen": (gang(3.6, 3.4, 1.6, -.5), 6, 9, True),
        "springen": (sprung, 2, 3, False),
        "kommen": (freudig(5.4, 3.6, 3.6, 0), 8, 13, True), "schmiegen": (schmiegen, 8, 8, True),
        "blinzeln": (blinzeln, 6, 4, False), "putzen": (putzen, 6, 6, True),
        "miauen": (miauen, 5, 8, False), "fallen": (fallen, 4, 9, True), "kauern": (kauern, 6, 4, True),
        "stupsen": (stupsen, 5, 14, False), "getragen": (getragen, 6, 4, True)})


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


# ------------------------------------------------------------------ Das Rudel
RB, RH = 56, 36


def rudelhund(name, g, fell, dunkel, hell, dick=1.0, ohr="spitz", flecken=(), auge="#e6d98a"):
    """Ein Hund, der lebt. g ist die Größe, dick der Leib, ohr "spitz", "knick" oder "haengt"."""
    def malen(hueft, brust, kopf, beine, rute, maul=0.0, blick=0.0, ohren=0.0, zu=False, struppig=0.0, x0=0.0):
        """hueft und brust: Höhe des Rückens hinten und vorn. kopf: (x, y). beine: vier Füße (x, y), erst die hinteren.
        rute: zwei Punkte. ohren 0 hoch, 1 angelegt. blick: Neigung der Schnauze."""
        l = Leinwand(RB, RH)
        q = lambda x, y: (x0 + x * g, y * g)
        d = 2.9 * dick
        ho, br = (-7.2, hueft), (6.2, brust)
        for (oben, fuss, farbe) in ((ho, beine[0], dunkel), (br, beine[2], dunkel)):
            keule(l, q, oben, fuss, farbe, oben is ho)
        l.linie([q(ho[0] - 1.6, ho[1] + .8), q(*rute[0]), q(*rute[1])], .95 * g, fell)
        l.linie([q(*ho), q((ho[0] + br[0]) / 2, (ho[1] + br[1]) / 2 + .2), q(*br)], d * .82 * g, fell)
        l.oval(*q(br[0] - .8, br[1] - .9), 3.7 * g, 3.8 * dick * g, fell)
        l.oval(*q(ho[0] + .6, ho[1] - .3), 3.0 * g, 3.0 * dick * g, fell)
        for fx, fy, fr in flecken:
            m = (fx + 7.2) / 13.4
            l.oval(*q(fx, ho[1] + (br[1] - ho[1]) * m + fy), fr * g, fr * .8 * g, dunkel)
        l.linie([q(-3, (ho[1] + br[1]) / 2 - d * .55), q(4, br[1] - d * .95)], .7 * g, hell)
        if struppig:
            for k in range(6):
                m = k / 5
                x = ho[0] + 3 + (br[0] - ho[0] - 1) * m
                y = ho[1] + (br[1] - ho[1]) * m + d * .72
                l.flaeche([q(x - 1.1, y), q(x - 1.4, y + 1.2 + struppig * 1.5), q(x + .9, y)], dunkel)
        for (oben, fuss, farbe) in ((ho, beine[1], fell), (br, beine[3], fell)):
            keule(l, q, oben, fuss, farbe, oben is ho)
        kx, ky = kopf
        l.linie([q(br[0] + .6, br[1] + .6), q(kx - .6, ky - .2)], 2.2 * dick ** .5 * g, fell)
        l.oval(*q(kx, ky), 2.75 * g, 2.35 * g, fell)
        sx, sy = kx + 5.4 * math.cos(blick), ky - .9 + 5.4 * math.sin(blick)
        if maul:
            l.linie([q(kx + 1, ky - 1.4), q(sx - .8, sy - .6 - 2.2 * maul)], .7 * g, dunkel)
        l.linie([q(kx + 1, ky - .5), q(sx, sy)], 1.12 * g, fell)
        l.linie([q(kx + 2.4, ky + .1), q(sx - .3, sy + .5)], .5 * g, hell)
        if ohr == "haengt":
            l.flaeche([q(kx - 1.9, ky + 1.7), q(kx - 3.7 - ohren, ky - 2.6 + ohren), q(kx - .2, ky + .4)], dunkel)
        else:
            hoch = 4.9 - 3.4 * ohren
            l.flaeche([q(kx - 2.3, ky + 1.0), q(kx - 2.4 - 2.4 * ohren, ky + hoch), q(kx + .1, ky + 1.9)], dunkel)
            if ohr == "knick":
                l.flaeche([q(kx - .9, ky + 1.5), q(kx + .5, ky + 3.6 - 1.6 * ohren), q(kx + 2.6, ky + 2.1), q(kx + .9, ky + 1.5)], fell)
            else:
                l.flaeche([q(kx - .7, ky + 1.4), q(kx - .2 - 2 * ohren, ky + hoch), q(kx + 1.2, ky + 1.6)], fell)
        l.pixel(*q(sx + .9, sy + .35), "#15171a")
        if maul:
            l.pixel(*q(sx - 1.2, sy - .9), "#d9dcd2")
            l.pixel(*q(sx - 2.6, sy - .7), "#d9dcd2")
        l.pixel(*q(kx + 1.4, ky + .7), dunkel if zu else auge)
        return l, q(kx, ky + 2.6)

    def keule(l, q, oben, fuss, farbe, hinten):
        (ox, oy), (fx, fy) = oben, fuss
        if hinten:
            knie = (ox + (fx - ox) * .35 + 1.5, fy + (oy - fy) * .56)
            ferse = (fx - 1.3, fy + (oy - fy) * .26)
            l.linie([q(ox, oy - .6), q(*knie)], 1.55 * dick ** .5 * g, farbe)
            l.linie([q(*knie), q(*ferse), q(fx, fy + .7)], .8 * g, farbe)
        else:
            knie = (ox + (fx - ox) * .5 - .5, fy + (oy - fy) * .45)
            l.linie([q(ox, oy - .8), q(*knie)], 1.2 * dick ** .5 * g, farbe)
            l.linie([q(*knie), q(fx, fy + .7)], .78 * g, farbe)
        l.linie([q(fx, fy + .55), q(fx + 1.1, fy + .5)], .55 * g, farbe)

    STAND = ((-8.4, 0), (-6.4, 0), (5.2, 0), (7.4, 0))
    H = 11.2

    def stehen(i, n):
        a = math.sin(2 * math.pi * i / n)
        return malen(H, H + .4 + .15 * a, (12.6, H + 4.4 + .3 * a), STAND, ((-11.6, H - .4), (-13.4 - .3 * a, H - 3.6)))

    def wittern(i, n):
        a = math.sin(2 * math.pi * i / n)
        return malen(H, H + .7, (12.2, H + 6.6 + .25 * a), STAND, ((-11.8, H + 1.2), (-14.2, H + 3 + .4 * a)), blick=.12 + .08 * a)

    def knurren(i, n):
        z = .22 * (-1) ** i
        return malen(H - .8, H - 3.2, (12.9, H - 3.6 + z), ((-9.2, 0), (-7.0, 0), (6.6, 0), (9.0, 0)),
                     ((-11.9, H + .2), (-15.2, H + .6 + z)), maul=.45, ohren=.75, struppig=1.0, blick=-.05)

    def pirschen(i, n):
        f = 2 * math.pi * i / n
        fuss = lambda x, ph: (x + 2.4 * math.sin(f + ph), max(0, math.cos(f + ph)) * 1.3)
        return malen(H - 1.4, H - 3.0, (12.9, H - 3.0 + .3 * math.sin(2 * f)), (fuss(-8.2, math.pi), fuss(-6.6, 0), fuss(5.8, 0), fuss(7.6, math.pi)),
                     ((-11.9, H - .6), (-15, H - 1.6)), ohren=.55, struppig=.6, blick=-.05)

    def bellen(i, n):
        m = (.0, .95, .7, .1)[i % 4]
        return malen(H, H + .5 + .5 * m, (12.4 + .8 * m, H + 4.8 + 1.0 * m), STAND, ((-11.8, H + 1), (-14.4, H + 2.4 + m)), maul=m, blick=.1 + .16 * m, struppig=.5)

    def gehen(i, n):
        f = 2 * math.pi * i / n
        hub = .3 * math.sin(2 * f)
        fuss = lambda x, ph: (x + 3.5 * math.sin(f + ph), max(0, math.cos(f + ph)) * 2.0)
        return malen(H + hub, H + .3 - hub, (12.8, H + 2.6 + hub), (fuss(-7.4, math.pi), fuss(-7.0, 0), fuss(6.0, 0), fuss(6.8, math.pi)),
                     ((-11.8, H + .2), (-14.4, H - .8 + .6 * math.sin(f))), blick=-.1)

    def rennen(i, n):
        f = 2 * math.pi * i / n
        s, k = math.sin(f), math.cos(f)
        hub = 1.5 + 1.4 * k
        hinten = lambda ph: (-7 + 6.6 * math.sin(f + ph), max(0, .9 + 2.6 * math.cos(f + ph)))
        vorn = lambda ph: (6.4 + 6.8 * math.sin(f + math.pi + ph), max(0, .9 + 2.8 * math.cos(f + math.pi + ph)))
        return malen(H - .8 + hub + .9 * s, H - 1.2 + hub - .9 * s, (13.0, H + 1.4 + hub - .9 * s), (hinten(.5), hinten(0), vorn(.55), vorn(0)),
                     ((-11.8, H + hub + .4), (-15.6, H + hub + 1.0 + s)), ohren=.7, blick=-.08)

    def springen(i, n):
        k = .3 if i == 0 else -.24
        dreh = lambda x, y: (x * math.cos(k) - y * math.sin(k), H + 1.5 + x * math.sin(k) + y * math.cos(k))
        h, b = dreh(-7.2, 0), dreh(6.2, 0)
        return malen(h[1], b[1], (b[0] + 6.4, b[1] + 1.8), (dreh(-12, -5.5), dreh(-10, -6), dreh(9.5, -4.5), dreh(12, -4)),
                     ((h[0] - 4, h[1] + 1.4), (h[0] - 7.6, h[1] + 2.4)), ohren=.8, maul=.6 if i else 0, blick=k * .4)

    def fressen(i, n):
        a = (0, .8, .2, 1.0, .4, .9)[i % 6]
        return malen(H, H - 2.6, (12.6, 3.0 + a), ((-8.4, 0), (-6.4, 0), (6.4, 0), (8.8, 0)), ((-11.6, H - .2), (-13.8, H - 2 + .5 * a)),
                     blick=-.42 + .1 * a, ohren=.35, maul=.35 * (i % 2))

    def streiten(i, n):
        """Hoch, zuschnappen, zurück."""
        t = (0, .5, 1, .8, .35, .1)[i % 6]
        return malen(H - 1.6, H + 1.4 + 3.4 * t, (12.0 + 2.2 * t, H + 4.2 + 4.0 * t), ((-8.8, 0), (-6.6, 0), (6.6 + 3 * t, 6.5 * t), (8.6 + 3.6 * t, 8.4 * t)),
                     ((-11.6, H - .4), (-14.6, H + .2)), maul=(.3, 1, .2, 1, .6, .9)[i % 6], ohren=.95, struppig=1.0, blick=-.1 + .2 * t)

    def ducken(i, n):
        """Klein machen: Rute unter dem Bauch, Ohren flach, er zittert."""
        z = .18 * (-1) ** i
        return malen(4.6 + z, 3.9 + z, (11.4, 3.4), ((-9.4, 0), (-6.4, 0), (8.6, 0), (11, 0)), ((-10.6, 2.0), (-6.2, .9)), ohren=1.0, blick=-.06)

    def kriechen(i, n):
        f = 2 * math.pi * i / n
        fuss = lambda x, ph: (x + 2.6 * math.sin(f + ph), max(0, math.cos(f + ph)) * 1.2)
        return malen(H - 3.2, H - 3.8, (12.2, H - 4.2), (fuss(-8.4, math.pi), fuss(-6.6, 0), fuss(6, 0), fuss(8, math.pi)),
                     ((-10.6, H - 5.6), (-6.8, H - 8)), ohren=1.0, blick=-.1)

    def liegen(heb):
        def z(i, n):
            a = .3 * math.sin(2 * math.pi * i / n)
            l = Leinwand(RB, RH)
            q = lambda x, y: (x * g, y * g)
            l.linie([q(-8, 2.6), q(-11.6, 1.2), q(-13, .9 + (a * 3 if heb else 0))], .8 * g, dunkel)
            l.oval(*q(-4.4, 3.5 + a * .4), 5.4 * g, 3.5 * dick ** .5 * g, fell)
            l.oval(*q(2.6, 3.4 + a * .3), 4.6 * g, 3.1 * dick ** .5 * g, fell)
            for fx, fy, fr in flecken:
                l.oval(*q(fx * .8, 4 + fy), fr * g, fr * .7 * g, dunkel)
            l.linie([q(4, 1.4), q(10.4, .8)], .9 * g, dunkel)
            l.linie([q(-6, 1.2), q(-1.6, .9)], 1.0 * g, dunkel)
            hx, hy = 8.6 - 1.0 * heb, 3.4 + 6.2 * heb
            l.linie([q(4.4, 4.2), q(hx - .8, hy)], 1.8 * g, fell)
            l.oval(*q(hx, hy), 2.6 * g, 2.2 * g, fell)
            l.linie([q(hx + 1, hy - .5), q(hx + 5, hy - 1)], 1.05 * g, fell)
            if ohr == "haengt" or heb < .6:
                l.flaeche([q(hx - 1.9, hy + 1.6), q(hx - 3.4, hy - 1.8), q(hx - .4, hy + .2)], dunkel)
            else:
                l.flaeche([q(hx - 2.2, hy + 1), q(hx - 2.2, hy + 4.6), q(hx + .3, hy + 1.8)], dunkel)
            l.pixel(*q(hx + 5.8, hy - .5), "#15171a")
            l.pixel(*q(hx + 1.3, hy + .6), auge if heb > .5 else dunkel)
            return l, q(hx - .5, hy + 2.6)
        return z

    def heben(i, n):
        return liegen((i + 1) / n)(0, 4)

    blatt(name, RB, RH, {
        "stehen": (stehen, 4, 3, True), "wittern": (wittern, 4, 4, True), "knurren": (knurren, 4, 12, True),
        "pirschen": (pirschen, 8, 9, True), "bellen": (bellen, 4, 9, False), "laufen": (gehen, 8, 12, True),
        "rennen": (rennen, 8, 17, True), "springen": (springen, 2, 1, False), "fressen": (fressen, 6, 7, True),
        "streiten": (streiten, 6, 11, True), "ducken": (ducken, 4, 14, True), "kriechen": (kriechen, 8, 11, True),
        "liegen": (liegen(0), 4, 2, True), "heben": (heben, 4, 7, False), "wach": (liegen(1), 4, 3, True)})


def rudel():
    rudelhund("hund_gross", 1.2, "#3f403c", "#2a2b2a", "#5c5b50", 1.14, "knick")
    rudelhund("hund_schnell", 1.02, "#a89d7c", "#7f765c", "#c4bb9d", .8)
    rudelhund("hund_alt", 1.05, "#7f827b", "#5c5f5b", "#a9aba2", 1.02, "haengt", auge="#c9ccb8")
    rudelhund("hund_jung1", .82, "#8a7f63", "#4d473b", "#b3aa8c", .95, "knick", ((-3.5, .8, 2.3), (2.6, 1.0, 1.7)))
    rudelhund("hund_jung2", .8, "#b0aa96", "#5a5448", "#cbc6b4", .95, "haengt", ((-5.4, .6, 2.0), (.4, 1.1, 2.2)))


def streuner():
    """Zwei, die allein in der Straße vor den verlassenen Häusern leben."""
    rudelhund("hund_streuner1", 1.0, "#6f7470", "#454b4a", "#9a9f95", .9, "haengt")
    rudelhund("hund_streuner2", .84, "#4f4b3e", "#35332c", "#777059", .95, "knick")


def stadthund():
    """Wohnt in der Straße, ist satt und zu jedem freundlich."""
    rudelhund("hund_stadt", .94, "#a8895c", "#7d6340", "#cdb88c", 1.12, "haengt", ((-4.4, .8, 2.4),))


# ------------------------------------------------------------------ Pferde

def bein(l, oben, fuss, hoch, dick, f, huf, vorn):
    """Zwei Stücke mit Gelenk. Vorn knickt es nach vorn, hinten nach hinten."""
    (x, y), (u, v) = oben, fuss
    lang = hoch * .53
    dx, dy = u - x, v + 1.6 - y
    weit = min(math.hypot(dx, dy), lang * 1.985)
    a = math.atan2(dy, dx) + (1 if vorn else -1) * math.acos(max(-1, min(1, weit / (2 * lang))))
    knie = (x + lang * math.cos(a), y + lang * math.sin(a))
    fessel = (u - .3, v + 1.6)
    l.linie([(x, y), knie], dick, f)
    l.linie([knie, fessel], dick * .62, f)
    l.flaeche([(u - 1.5, v + 1.9), (u + 1.0, v + 1.9), (u + 1.7, v), (u - 1.6, v)], huf)


def pferd(name, fell, dunkel, maehne, bauch, hell, huf="#2c2d2c"):
    """Schaut nach rechts. Ein Mensch reicht ihm gerade bis über den Rücken."""
    B, H = 76, 50

    def malen(fuesse, kopf, hebe=0.0, nick=0.0, schweif=0.0, ohr=0.0, atem=0.0):
        """fuesse: hinten fern, vorn fern, hinten nah, vorn nah. kopf: 0 am Boden, 1 oben, dazwischen gestreckt."""
        l = Leinwand(B, H)
        hx, hy = -11.5, 21.5 + hebe - nick
        vx, vy = 9.5, 21 + hebe + nick
        hinten, vorne = 18.2, 16.4                          # Vorn steht es auf fast geraden Beinen
        fern = [(hx + 2.2, hy - 2), (vx + 1.8, vy - 3)]
        nah = [(hx + .4, hy - 2), (vx, vy - 3)]
        for (o, f, v) in ((fern[0], fuesse[0], False), (fern[1], fuesse[1], True)):
            bein(l, o, f, vorne if v else hinten, 1.45 if v else 1.6, dunkel, huf, v)
        # Schweif
        sx, sy = hx - 6.6, hy + 2.6
        l.linie([(sx + 1, sy), (sx - 2 - schweif * 3, sy - 3 + schweif * 3), (sx - 2.4 - schweif * 7, sy - 10 + schweif * 9),
                 (sx - 1.6 - schweif * 9, sy - 14 + schweif * 13)], 1.25, maehne)
        # Hals und Kopf
        hals = (vx + 2.6, vy + 2.2)
        if kopf >= .5:
            t = (kopf - .5) * 2
            g = (vx + 9.5 + 5 * (1 - t), vy + 6 + 7.2 * t)
            richtung = -.62 + .25 * (1 - t)
        else:
            t = kopf * 2
            g = (vx + 12.5 + 2 * t, 4.2 + (vy + 1.8) * t)
            richtung = -1.05 + .68 * t
        mitte = ((hals[0] + g[0]) / 2 + (-.8 if kopf > .5 else .9), (hals[1] + g[1]) / 2 + (.4 if kopf > .5 else 1.2))
        n = (-(g[1] - hals[1]), g[0] - hals[0])
        r = math.hypot(*n) or 1
        n = (n[0] / r, n[1] / r)
        for a, b, w in ((hals, mitte, 4.7), (mitte, g, 3.5)):
            l.linie([a, b], w, fell)
        # Rumpf
        l.oval(hx + .6, hy + .3, 6.9, 5.7, fell)
        l.oval(-1, (hy + vy) / 2 - 1.1 - atem * .3, 11.5, 5.1 + atem * .3, fell)
        l.oval(vx - 1.2, vy - .3, 6.3, 5.6, fell)
        l.oval(-1.5, (hy + vy) / 2 - 5.2 - atem * .4, 9.5, 1.1, bauch)
        l.linie([(hx + 1, hy + 5.1), (vx - 3, vy + 3.6)], .5, hell)
        # Mähne liegt oben auf dem Hals
        kamm = [(hals[0] - 1.8 + n[0] * 3.4, hals[1] + 1.4 + n[1] * 3.4), (mitte[0] + n[0] * 3.9, mitte[1] + n[1] * 3.9),
                (g[0] + n[0] * 3.3, g[1] + n[1] * 3.3)]
        l.linie(kamm, 1.35, maehne)
        c, s = math.cos(richtung), math.sin(richtung)
        m = (g[0] + 9.0 * c, g[1] + 9.0 * s)
        l.linie([(g[0] - .4 * c, g[1] - .4 * s), (g[0] + 3 * c - .3 * s, g[1] + 3 * s - .3 * c)], 3.0, fell)
        l.linie([(g[0] + 3 * c, g[1] + 3 * s), m], 2.0, fell)
        l.oval(m[0] + .4 * c, m[1] + .4 * s, 1.8, 1.7, dunkel)
        # Ohren und Stirnschopf
        o = (g[0] - 1.2 * c - 2.0 * s, g[1] - 1.2 * s + 2.0 * c)
        q = richtung + 1.35 + ohr
        l.flaeche([(o[0] - .9 * c, o[1] - .9 * s), (o[0] + 3.8 * math.cos(q), o[1] + 3.8 * math.sin(q)), (o[0] + 1.1 * c, o[1] + 1.1 * s)], fell)
        l.linie([o, (g[0] + 1.6 * c - 1.6 * s, g[1] + 1.6 * s + 1.6 * c)], .7, maehne)
        l.pixel(g[0] + 1.9 * c - .7 * s, g[1] + 1.9 * s + .7 * c, "#15171a")
        # Beine auf unserer Seite
        l.linie([nah[0], (nah[0][0] + .2, nah[0][1] - 3)], 3.3, fell)
        l.linie([nah[1], (nah[1][0] - .2, nah[1][1] - 2)], 2.4, fell)
        bein(l, nah[0], fuesse[2], hinten, 1.8, fell, huf, False)
        bein(l, nah[1], fuesse[3], vorne, 1.6, fell, huf, True)
        return l, (g[0], g[1] + 3)

    steh = [(-10.5, 0), (12.3, 0), (-13.5, 0), (9.3, 0)]

    def grasen(i, n):
        a = 2 * math.pi * i / n
        return malen(steh, .02 + .05 * max(0, math.sin(a)), nick=0, schweif=.12 * math.sin(a), ohr=.25 * math.sin(2 * a), atem=math.sin(a))

    def schauen(i, n):
        a = 2 * math.pi * i / n
        return malen(steh, 1.0, schweif=.1 * math.sin(a), ohr=.35 if i == 2 else 0, atem=math.sin(a))

    def heben(i, n):
        return malen(steh, (i + 1) / n)

    def beugen(i, n):
        a = 2 * math.pi * i / n
        return malen(steh, .62 + .04 * math.sin(a), schweif=.1 * math.sin(a), ohr=.2 * math.sin(a), atem=math.sin(a))

    def gang(phasen, weit, hoch, stand):
        def ort(p, i, n, x):
            t = (i / n + p) % 1.0
            if t < stand:
                return (x + weit * (1 - 2 * t / stand), 0)
            u = (t - stand) / (1 - stand)
            return (x + weit * (2 * u - 1), hoch * math.sin(math.pi * u))
        return lambda i, n: [ort(p, i, n, x) for p, (x, _) in zip(phasen, steh)]

    schritt = gang((.5, .75, 0, .25), 5.2, 2.6, .62)

    def gehen(i, n):
        a = 2 * math.pi * i / n
        return malen(schritt(i, n), .84 + .05 * math.sin(2 * a), hebe=.3 * math.sin(2 * a), schweif=.15 + .08 * math.sin(a))

    lauf = gang((.0, .52, .12, .4), 12.5, 6.6, .3)

    def galopp(i, n):
        a = 2 * math.pi * (i / n + .06)
        return malen(lauf(i, n), .7 + .06 * math.sin(a), hebe=1.6 + 1.5 * math.sin(a), nick=1.5 * math.cos(a), schweif=.95 + .12 * math.sin(a), ohr=.45)

    blatt(name, B, H, {
        "grasen": (grasen, 8, 4, True), "stehen": (schauen, 6, 3, True), "heben": (heben, 6, 9, False),
        "beugen": (beugen, 6, 4, True), "laufen": (gehen, 12, 12, True), "rennen": (galopp, 10, 17, True)})


def pferde():
    pferd("pferd_falbe", "#a89468", "#7d6d4c", "#3b372f", "#93805a", "#b9a677")
    pferd("pferd_grau", "#aab2ae", "#808a89", "#dfe3da", "#959e9b", "#c0c7c1")
    pferd("pferd_dunkel", "#4c4a45", "#35343a", "#23242a", "#403f3e", "#5b5850")


# ------------------------------------------------------------------ Hase
def hase():
    F, D, W = "#8d8468", "#6a634f", "#dcdac8"

    def sitzen(i, n):
        l = Leinwand(20, 16)
        a = .25 * math.sin(2 * math.pi * i / n)
        l.oval(-3.4, 2.2, 1.0, 1.0, W)
        l.oval(-1, 3 + a, 3.2, 3, F)
        l.linie([(1.6, 3), (2.4, .8)], .7, D)
        l.linie([(-2.6, 1), (.6, .8)], .8, D)
        l.oval(2.2, 6.4 + a, 1.8, 1.6, F)
        w = .35 if i == 2 else 0
        l.linie([(1.5, 7.5), (.6 - w, 11.2 - w)], .55, F)
        l.linie([(2.2, 7.5), (2.2 - w, 11.6 - w)], .5, D)
        l.pixel(2.8, 6.6 + a, "#15171a")
        return l, (2, 8)

    def rennen(i, n):
        l = Leinwand(20, 16)
        t = i / n
        a = 2 * math.pi * t
        s = math.sin(a)
        y = 3.2 + 1.8 * max(0, math.cos(a))
        l.oval(-4.6, y + 1.2, 1.0, 1.0, W)
        l.linie([(-2.6, y), (-2.6 - 3.4 * s, max(.6, y - 2.4))], .8, D)
        l.linie([(-2.6, y + .3), (2, y + .6)], 2.0 + .3 * s, F)
        l.linie([(1.8, y), (1.8 + 3.2 * s, max(.6, y - 2.2))], .6, D)
        l.oval(3.8, y + 2, 1.7, 1.5, F)
        l.linie([(3, y + 3), (-.4, y + 4.6)], .5, F)
        l.linie([(3.2, y + 2.8), (0, y + 3.4)], .5, D)
        l.pixel(4.4, y + 2.2, "#15171a")
        return l, (3.6, y + 4)

    blatt("hase", 20, 16, {"sitzen": (sitzen, 6, 3, True), "rennen": (rennen, 6, 15, True)})


if __name__ == "__main__":
    katze()
    vogel("kraehe", 1.0, "#1b2029", "#12161d", "#3b4048", "#c8ccd0")
    vogel("taube", .62, "#7f8c98", "#5f6b77", "#c2a65a", "#1a1e24")
    hund()
    rudel()
    streuner()
    stadthund()
    vogel("lerche", .5, "#8f8562", "#6e664c", "#b5a066", "#1a1e24")
    pferde()
    hase()
