"""Zeichnet das Tier in den verlassenen Häusern: groß wie ein Reh, lange dünne Beine, schmaler Kopf, große Ohren."""
import math

from tiere import Leinwand, blatt

B, H = 92, 60
FELL, FERN, KANTE, OHR, HELL = "#23282b", "#171b1e", "#4d5856", "#6f7568", "#8f9686"


def bein(l, oben, fuss, lang, f, dick, vorn):
    """Zwei lange Stücke. Vorn knickt es nach vorn, hinten nach hinten, wie bei einer Spinne."""
    (x, y), (u, v) = oben, fuss
    dx, dy = u - x, v - y
    weit = min(math.hypot(dx, dy), lang * 1.98)
    a = math.atan2(dy, dx) + (1 if vorn else -1) * math.acos(max(-1, min(1, weit / (2 * lang))))
    knie = (x + lang * math.cos(a), y + lang * math.sin(a))
    l.linie([(x, y), knie], dick, f)
    l.linie([knie, (u, v + .5)], dick * .7, f)
    l.linie([(u - .4, v + .4), (u + 2.0, v + .3)], .5, f)


def malen(fuesse, hueft=27.0, brust=28.0, kopf=(24, 34), ohren=.4, neig=-.35, atem=0.0, rute=0.0, x0=0.0):
    """fuesse: hinten fern, vorn fern, hinten nah, vorn nah (x, y). ohren: 0 angelegt, 1 weit gestellt."""
    l = Leinwand(B, H)
    hx, vx = -11 + x0, 11 + x0
    for (o, f, vorn) in (((hx + 2, hueft - 1), fuesse[0], False), ((vx + 1.5, brust - 2), fuesse[1], True)):
        bein(l, o, f, 15.2, FERN, 1.0, vorn)
    # Rute, dünn wie eine Gerte
    l.linie([(hx - 2, hueft + .5), (hx - 9, hueft - 3 + rute * 3), (hx - 16, hueft - 9 + rute * 9)], .5, FELL)
    # Rumpf: schmal in der Mitte, hohe Schultern
    l.linie([(hx, hueft), (hx + 8, hueft + 1.6), (vx - 5, brust + 1.8), (vx, brust + .5)], 2.5, FELL)
    l.oval(hx + .5, hueft - .3, 4.2, 3.6, FELL)
    l.oval(vx - 1, brust - .8, 5.0, 4.5 + atem * .5, FELL)
    l.linie([(hx - 2, hueft + 3.0), (hx + 8, hueft + 3.9), (vx - 5, brust + 4.2), (vx, brust + 3.6)], .35, KANTE)
    for k in range(4):                                   # Rippen
        l.linie([(vx - 6 + k * 2.1, brust + 1.2), (vx - 6.6 + k * 2.1, brust - 3.2)], .22, KANTE)
    # Hals: lang, in einem Bogen
    kx, ky = kopf[0] + x0, kopf[1]
    mitte = ((vx + kx) / 2 - 1.5, max(brust, ky) * .55 + min(brust, ky) * .45 + 2.6)
    l.linie([(vx + 1, brust + 1), mitte, (kx, ky)], 1.55, FELL)
    # Kopf: schmal und lang, ohne sichtbare Augen
    c, s = math.cos(neig), math.sin(neig)
    q = lambda a, b: (kx + a * c - b * s, ky + a * s + b * c)
    l.flaeche([q(-2.2, 1.9), q(3, 1.6), q(11.5, .2), q(11.5, -1.0), q(3, -1.7), q(-2, -1.8)], FELL)
    l.linie([q(-1, 1.4), q(4, 1.0), q(11, 0)], .3, KANTE)
    l.linie([q(4.5, -1.2), q(11, -.9)], .25, HELL)
    # Ohren: groß und dünn wie Blätter, sie verraten alles
    for nah, f in ((0, FERN), (1, OHR)):
        w = neig + 2.75 - 1.35 * ohren - .35 * (1 - nah)
        lang = 8.5 + 4 * ohren
        o = q(-1.2 + nah * .4, 1.2)
        sp = (o[0] + lang * math.cos(w), o[1] + lang * math.sin(w))
        n = (-math.sin(w), math.cos(w))
        br = 1.3 + 1.9 * ohren
        m = (o[0] + lang * .5 * math.cos(w), o[1] + lang * .5 * math.sin(w))
        l.flaeche([o, (m[0] + n[0] * br, m[1] + n[1] * br), sp, (m[0] - n[0] * br, m[1] - n[1] * br)], f)
    for (o, f, vorn) in (((hx, hueft - 1), fuesse[2], False), ((vx - .5, brust - 2), fuesse[3], True)):
        bein(l, o, f, 15.2, FELL, 1.1, vorn)
    return l, q(9, -.5)


STEH = [(-8, 0), (13.5, 0), (-13, 0), (9, 0)]


def gang(phasen, weit, hoch, stand):
    def ort(p, i, n, x):
        t = (i / n + p) % 1.0
        if t < stand:
            return (x + weit * (1 - 2 * t / stand), 0)
        u = (t - stand) / (1 - stand)
        return (x + weit * (2 * u - 1), hoch * math.sin(math.pi * u))
    return lambda i, n: [ort(p, i, n, x) for p, (x, _) in zip(phasen, STEH)]


schritt = gang((.5, .75, 0, .25), 7.5, 6.5, .64)
eile = gang((.45, .0, .55, .1), 13, 9, .42)
w = lambda i, n: 2 * math.pi * i / n


def stehen(i, n):
    a = math.sin(w(i, n))
    return malen(STEH, kopf=(22, 31 + a * .5), ohren=.35 + .1 * a, neig=-.45, atem=a)


def horchen(i, n):
    # Der Kopf steht still, nur die Ohren drehen sich.
    return malen(STEH, brust=29, kopf=(19, 41), ohren=(1, .8, 1, 1, .7, .95)[i], neig=-.12, atem=math.sin(w(i, n)))


def laufen(i, n):
    a = w(i, n)
    return malen(schritt(i, n), 26.5 + .7 * math.sin(2 * a), 27.5 + .7 * math.sin(2 * a + 1.4),
                 (24 + 1.2 * math.sin(a), 28 + .8 * math.sin(2 * a)), .3, -.5, rute=.2 + .15 * math.sin(a))


def eilen(i, n):
    a = w(i, n)
    return malen(eile(i, n), 24 + 1.8 * math.sin(a), 24.5 - 1.8 * math.sin(a), (26, 25 - 1.5 * math.sin(a)), .1, -.18,
                 rute=1.2 + .2 * math.sin(a))


def schnuppern(i, n):
    a = w(i, n)
    return malen([(-8, 0), (17, 0), (-14, 0), (6, 0)], 27, 22, (22 + 1.6 * math.sin(a), 11 + .9 * math.sin(2 * a)),
                 .55 + .3 * math.sin(2 * a), -.75, atem=math.sin(2 * a))


def ducken(i, n):
    t = (i + 1) / n
    return malen([(-10, 0), (15, 0), (-15, 0), (10, 0)], 27 - 9 * t, 28 - 14 * t, (24 - 2 * t, 31 - 14 * t), 1 - .9 * t, -.1,
                 rute=.4 + t)


def sprung(i, n):
    if i == 0:
        return malen([(-24, 5), (22, 17), (-26, 2), (18, 14)], 23, 29, (25, 33), .1, .1, rute=1.1)
    return malen([(-15, 14), (22, 4), (-19, 12), (18, 2)], 30, 25, (26, 23), .1, -.4, rute=1.5)


def scheuen(i, n):
    a = math.sin(w(i, n))
    return malen([(-14, 0), (11, 0), (-19, 0), (6, 0)], 21, 29, (9 + a, 38 + a * .6), 0, .55, atem=a, rute=-.3, x0=-3)


def liegen(i, n):
    a = math.sin(w(i, n))
    return malen([(-3, 0), (22, 0), (-20, 0), (20, 0)], 8, 9, (23, 9 + a * .4), .15 + .1 * a, -.15, atem=a, rute=.6)


def jaeger():
    blatt("jaeger", B, H, {
        "stehen": (stehen, 6, 4, True), "horchen": (horchen, 6, 3, True), "laufen": (laufen, 12, 10, True),
        "eilen": (eilen, 8, 14, True), "schnuppern": (schnuppern, 8, 7, True), "ducken": (ducken, 4, 10, False),
        "sprung": (sprung, 2, 5, False), "scheuen": (scheuen, 6, 8, True), "liegen": (liegen, 6, 2, True)})


if __name__ == "__main__":
    jaeger()
