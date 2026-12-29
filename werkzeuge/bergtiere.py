"""Zeichnet die Tiere im Gebirge: Ziegen, den großen Vogel und das Murmeltier. Gleiches Format wie tiere.py."""
import math

from gemeinsam import verkleinern
from tiere import S, Leinwand, bein, blatt


def ziege(name, fell, dunkel, hell, horn, gross=1.0, bart=True):
    """Schaut nach rechts. Der Rücken reicht ihm etwas über das Knie, mit Hörnern ist sie so hoch wie seine Brust."""
    B, H = 52, 44
    g_ = gross

    def malen(fuesse, kopf, hebe=0.0, nick=0.0, atem=0.0, ohr=0.0, ruecken=0.0):
        """kopf: 0 am Boden, 1 oben."""
        l = Leinwand(B, H)
        hx, hy = -7.2 * g_, 13.4 * g_ + hebe - nick
        vx, vy = 6.0 * g_, 13.8 * g_ + hebe + nick
        hinten, vorne = 11.6 * g_, 11.0 * g_
        for o, f, v in (((hx + 1.4, hy - 1), fuesse[0], False), ((vx + 1.2, vy - 1.6), fuesse[1], True)):
            bein(l, o, f, vorne if v else hinten, 1.05, dunkel, "#2a2c33", v)
        l.linie([(hx - 4.2 * g_, hy + 2.6), (hx - 6.0 * g_, hy + 4.0 + ohr)], .9, dunkel)
        hals = (vx + 1.6 * g_, vy + 1.6 * g_)
        if kopf >= .5:
            t = (kopf - .5) * 2
            g = (vx + (6.4 - .9 * t) * g_, vy + (3.6 + 5.2 * t) * g_)
            richtung = -.42 + .1 * t
        else:
            t = kopf * 2
            g = (vx + (7.6 - 1.2 * t) * g_, 3.6 + (vy + .2) * t)
            richtung = -1.1 + .68 * t
        l.linie([hals, ((hals[0] + g[0]) / 2 - .4, (hals[1] + g[1]) / 2), g], 2.3 * g_, fell)
        l.oval(hx + .4, hy + .2, 4.9 * g_, 4.4 * g_, fell)
        l.oval(-.6, (hy + vy) / 2 - .4 - atem * .25, 7.8 * g_, 4.3 * g_ + atem * .25, fell)
        l.oval(vx - .6, vy, 4.5 * g_, 4.6 * g_, fell)
        l.oval(-.8, (hy + vy) / 2 - 3.6 * g_, 6.6 * g_, 1.2, hell)
        l.linie([(hx - 1, hy + 4.0 * g_), (vx - .5, vy + 4.2 * g_)], .55, dunkel)
        # Zottiges Fell am Bauch
        for i in range(6):
            x = hx + (i + .3) * (vx - hx) / 5.4
            l.linie([(x, vy - 3.4 * g_), (x - .4, vy - (5.4 + (i % 2) * .9) * g_)], .5, dunkel if i % 2 else fell)
        c, s = math.cos(richtung), math.sin(richtung)
        m = (g[0] + 5.0 * g_ * c, g[1] + 5.0 * g_ * s)
        # Hörner in einem Bogen nach hinten, mit Wülsten
        bogen = []
        for i in range(8):
            t = i / 7
            a = 1.95 + 1.75 * t
            bogen.append((g[0] - .2 + (-1.4 + 5.0 * math.cos(a)) * g_ * (.35 + .9 * t), g[1] + (1.4 + (4.6 * math.sin(a) + 1.6) * (.5 + .6 * t)) * g_))
        l.linie(bogen, .95 * g_, horn)
        for q in bogen[1:7:2]:
            l.pixel(q[0], q[1] + .4, dunkel)
        l.linie([g, (g[0] + 1.6 * c, g[1] + 1.6 * s)], 2.0 * g_, fell)
        l.linie([(g[0] + 1.6 * c, g[1] + 1.6 * s), m], 1.35 * g_, fell)
        l.oval(m[0], m[1], 1.2 * g_, 1.05 * g_, hell)
        l.linie([(g[0] - .8, g[1] + .6), (g[0] - 3.0, g[1] + .2 + ohr)], .6, dunkel)
        if bart:
            l.linie([(m[0] - 1.6 * c, m[1] - 1.6 * s - 1), (m[0] - 2.2 * c, m[1] - 4.4 * g_)], .6, dunkel)
        l.pixel(g[0] + 1.4 * c - .4 * s, g[1] + 1.4 * s + .8 * c, "#14161b")
        for o, f, v in (((hx, hy - 1), fuesse[2], False), ((vx, vy - 1.6), fuesse[3], True)):
            l.linie([o, (o[0], o[1] - 1.5)], 1.9 * g_ if not v else 1.5 * g_, fell)
            bein(l, o, f, vorne if v else hinten, 1.2, fell, "#2a2c33", v)
        return l, (g[0], g[1] + 3)

    steh = [(-6.2 * g_, 0), (7.4 * g_, 0), (-8.4 * g_, 0), (5.6 * g_, 0)]

    def stehen(i, n):
        a = 2 * math.pi * i / n
        return malen(steh, 1.0, atem=math.sin(a), ohr=.9 if i == 3 else 0)

    def grasen(i, n):
        a = 2 * math.pi * i / n
        return malen(steh, .04 + .05 * max(0, math.sin(a)), atem=math.sin(a), ohr=.5 * math.sin(2 * a))

    def heben(i, n):
        return malen(steh, (i + 1) / n)

    def gang(phasen, weit, hoch, stand):
        def ort(p, i, n, x):
            t = (i / n + p) % 1.0
            if t < stand:
                return (x + weit * (1 - 2 * t / stand), 0)
            u = (t - stand) / (1 - stand)
            return (x + weit * (2 * u - 1), hoch * math.sin(math.pi * u))
        return lambda i, n: [ort(p, i, n, x) for p, (x, _) in zip(phasen, steh)]

    schritt, lauf = gang((.5, .75, 0, .25), 3.4 * g_, 2.0, .6), gang((0, .5, .1, .4), 7.6 * g_, 4.2, .32)

    def gehen(i, n):
        a = 2 * math.pi * i / n
        return malen(schritt(i, n), .9 + .05 * math.sin(2 * a), hebe=.25 * math.sin(2 * a))

    def rennen(i, n):
        a = 2 * math.pi * (i / n + .06)
        return malen(lauf(i, n), .82, hebe=1.2 + 1.2 * math.sin(a), nick=1.1 * math.cos(a), ohr=.8)

    def springen(i, n):
        t = i / (n - 1)
        v = 1 - 2 * t                                               # erst zieht sie die Vorderbeine an, dann streckt sie sie
        fu = [(steh[0][0] - 3 * v, 2 + 2 * t), (steh[1][0] + 1.5 - v * 2, 3.4 - 2 * t), (steh[2][0] - 3.4 * v, 1.6 + 2.6 * t), (steh[3][0] + 2 - v * 2, 4.2 - 3 * t)]
        return malen(fu, .95, hebe=2.4, nick=1.8 * v, ohr=1.0)

    def ducken(i, n):
        a = 2 * math.pi * i / n
        fu = [(x * .8, 0) for x, _ in steh]
        return malen(fu, .55, hebe=-3.6 * g_, atem=math.sin(a), ohr=-.6)

    blatt(name, B, H, {"grasen": (grasen, 8, 4, True), "stehen": (stehen, 8, 3, True), "heben": (heben, 5, 9, False), "laufen": (gehen, 12, 13, True),
                       "rennen": (rennen, 8, 15, True), "springen": (springen, 5, 8, False), "ducken": (ducken, 6, 4, True)})


def ziegen():
    ziege("ziege_braun", "#857d6c", "#575248", "#a9a18c", "#4a463f")
    ziege("ziege_grau", "#9a9c9b", "#6a6e74", "#c4c6c2", "#55534e", .94)
    ziege("ziege_jung", "#a39a83", "#746d5e", "#c6bea6", "#5e594f", .66, False)


class Fern(Leinwand):
    """Halb so groß, aber neu gerechnet, damit jeder Pixel ein ganzer bleibt."""

    def fertig(self):
        return verkleinern(self.im, 2 * S)


def greifvogel(fern=False):
    """Schwebt von der Seite gesehen nach rechts. Mit offenen Flügeln so breit wie ein halbes Haus."""
    B, H = 190, 112
    F, D, L, FEDER, SCHNABEL = "#3f3d43", "#29282f", "#6b6660", "#8d8574", "#c2a24a"

    def malen(schlag, sturz=0.0, faenge=0.0, kopf=0.0, nah=None):
        """schlag: -1 Flügel unten bis 1 oben. sturz: 0 schwebt, 1 stürzt mit angelegten Flügeln."""
        l = (Fern if fern else Leinwand)(B, H)
        my = 52.0
        # Kreist er, liegt der hintere Flügel oben und der vordere unten im Bild.
        schlaege = (schlag if nah is None else nah, schlag)
        neig = -.75 * sturz
        c, s = math.cos(neig), math.sin(neig)

        def o(x, y):
            return (x * c - y * s, my + x * s + y * c)

        def fluegel(hinten):
            schlag = schlaege[hinten]
            f, rand = (D, "#1f1f26") if hinten else (F, D)
            v = 5 if hinten else 0
            # Schulter, Handgelenk, Spitze
            weit = 1 - .62 * sturz
            sch = (3 + v, 4)
            hand = (8 + v - 16 * sturz, 4 + 24 * schlag * weit + 6 * weit * (1 - abs(schlag)))
            spitze = (-10 + v - 34 * sturz, 5 + 52 * schlag * weit)
            hinter = (-16 + v - 12 * sturz, 2 + 14 * schlag * weit)
            l.flaeche([o(*sch), o(*hand), o(*spitze), o((spitze[0] + hinter[0]) / 2 - 7, (spitze[1] + hinter[1]) / 2), o(*hinter), o(-9 + v, 0)], f)
            # Handschwingen, einzeln gespreizt
            for i in range(6):
                t = i / 5
                wx = hand[0] + (spitze[0] - hand[0]) * (.55 + .45 * t)
                wy = hand[1] + (spitze[1] - hand[1]) * (.55 + .45 * t)
                ex = wx - (15 - 5 * t) * (1 - .3 * sturz) + 6 * t
                ey = wy + (4 + 7 * t) * (1 if schlag >= 0 else -1) * weit
                l.linie([o(wx, wy), o(ex, ey)], 1.5, rand if i % 2 else f)
            l.linie([o(*sch), o(*hand), o(*spitze)], 1.7, f)
            if not hinten:
                for t in (.2, .4, .6, .8):
                    a = (hand[0] + (spitze[0] - hand[0]) * t, hand[1] + (spitze[1] - hand[1]) * t)
                    q = (sch[0] - 10 + (hinter[0] - sch[0]) * t * .4, hinter[1] * (.3 + .5 * t))
                    l.linie([o(a[0] - 2, a[1] - 1 * (1 if schlag > 0 else -1)), o((a[0] + q[0]) / 2 - 3, (a[1] + q[1]) / 2)], .6, L)

        fluegel(True)
        # Schwanz, Rumpf, Kopf
        l.flaeche([o(-14, 3), o(-37, 6 - 3 * sturz), o(-40, 0), o(-37, -5 + 3 * sturz), o(-14, -4)], D)
        for i in (-1, 0, 1):
            l.linie([o(-20, i * 1.6), o(-38, i * 3.4)], .6, F)
        l.linie([o(-14, -.5), o(-2, -1.5), o(10, 1)], 5.4, F)
        l.linie([o(-10, -4.2), o(6, -4.0)], 1.3, L)
        l.linie([o(10, 1.5), o(17, 4 - kopf * 3)], 4.0, FEDER)
        k = (19.5, 4.6 - kopf * 4)
        l.oval(*o(*k), 4.1, 3.7, "#c9c0a8")
        l.flaeche([o(k[0] + 2.6, k[1] + 2), o(k[0] + 8.2, k[1] - .2), o(k[0] + 7.4, k[1] - 3.0), o(k[0] + 2.4, k[1] - 1.8)], SCHNABEL)
        l.pixel(*[v for v in o(k[0] + 1.6, k[1] + 1.1)], "#17171c")
        # Fänge
        for i, x in enumerate((-2, 3)):
            fx, fy = x + 5 * faenge + i, -7 - 10 * faenge
            l.linie([o(x, -4), o(fx, fy)], 1.5, FEDER if faenge else L)
            for q in (-2.6, 0, 2.6):
                l.linie([o(fx, fy), o(fx + q, fy - 3.4 * faenge - .8)], .8, SCHNABEL)
        fluegel(False)
        return l, (0, my)

    def schweben(i, n):
        a = 2 * math.pi * i / n
        return malen(.62 + .04 * math.sin(a), kopf=.5 + .5 * math.sin(a), nah=-.5 - .04 * math.sin(a))

    def schlagen(i, n):
        a = 2 * math.pi * i / n
        return malen(.15 + .8 * math.cos(a), kopf=.3)

    def stuerzen(i, n):
        return malen(.8 + .06 * math.sin(2 * math.pi * i / n), sturz=1.0, kopf=0)

    def greifen(i, n):
        return malen(.95 - .1 * i / n, sturz=.12, faenge=1.0, kopf=1)

    blatt("grosser_vogel_fern" if fern else "grosser_vogel", B // (2 if fern else 1), H // (2 if fern else 1), {"schweben": (schweben, 8, 5, True), "schlagen": (schlagen, 10, 11, True), "stuerzen": (stuerzen, 4, 14, True), "greifen": (greifen, 3, 8, False)})


def murmeltier():
    """Sitzt aufrecht und schaut. Wenn es pfeift, ist es im nächsten Augenblick weg."""
    F, D, L = "#8a7d62", "#5c5342", "#b3a684"

    def aufrecht(h, kopf=0.0, maul=False):
        l = Leinwand(26, 24)
        if h > 0:
            l.oval(-1.5, 3.6 * h, 4.4, 3.8 * h, D)
            l.oval(-.4, 6.0 * h, 3.4, 5.4 * h, F)
            l.oval(.6, 5.4 * h, 1.9, 3.8 * h, L)
            l.oval(.6 + kopf, 12.6 * h, 2.7, 2.4, F)
            l.oval(2.6 + kopf, 12.0 * h, 1.4, 1.1, L if not maul else D)
            l.pixel(1.4 + kopf, 13.2 * h, "#15161a")
            l.pixel(-1 + kopf, 14.6 * h, D)
            l.linie([(1.2, 7 * h), (2.6, 6 * h)], .6, D)
            l.linie([(-5, 1), (-8.5, 1.2)], .9, D)
        return l, (0, 12)

    hoehen = [1, 1, 1, 1, 1, 1, .8, .45, .2, 0]
    blatt("murmeltier", 26, 24, {
        "stehen": (lambda i, n: aufrecht(1, [0, 0, 0, -.8, -.8, 0][i]), 6, 2, True),
        "pfeifen": (lambda i, n: aufrecht(1.04, .4, True), 3, 6, False),
        "weg": (lambda i, n: aufrecht([1, .8, .5, .2, 0][i]), 5, 15, False)})


if __name__ == "__main__":
    ziegen()
    greifvogel()
    greifvogel(True)
    murmeltier()
