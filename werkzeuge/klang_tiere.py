"""Die Tiere. Jedes hat eine eigene Kehle und ein eigenes Maul, siehe klang_kehle.py."""
from klang_kehle import *

GRUNDTON = 311.1                       # auf diesen Ton sind Schilfrohr und Frosch im Sumpf gestimmt


def ente(z):
    """Quaken: Das Maul geht ruckartig auf und zu, und jedes Quak ist etwas müder als das davor."""
    x = np.zeros(int(R * 1.15))
    f0 = z(215, 250)
    t0 = .01
    for k in range(int(z(3, 6))):
        n = int(R * z(.15, .2) * (1 - .06 * k))
        f = f0 * kurve(n, (0, .86), (.18, 1.08), (.5, 1), (1, .74)) * (1 - .03 * k)
        auf = kurve(n, (0, 0), (.22, 1), (.6, .8), (1, .1))
        y = kehle(z, f, [(620 + 420 * auf, 170, .8), (1350 + 500 * auf, 190, 1), (2550 + 250 * auf, 300, .55), (3900, 600, .22)], .22, .35, .45, .22)
        y *= kurve(n, (0, 0), (.06, 1), (.5, .8), (1, 0)) * (1 - .13 * k)
        lege(x, y, t0)
        t0 += n / R + z(.035, .075) + .012 * k
    return draussen(x, z, .22, .4)


def reiher(z):
    """Ein heiseres Krächzen, das hinten abreißt."""
    n = int(R * z(.42, .55))
    f = z(170, 205) * kurve(n, (0, .8), (.15, 1.12), (.6, 1), (1, .7))
    auf = kurve(n, (0, .2), (.2, 1), (1, .4))
    y = kehle(z, f, [(700 + 300 * auf, 220, 1), (1500 + 250 * auf, 260, .9), (2700, 420, .5)], .55, .9, .5, .5)
    return draussen(y * kurve(n, (0, 0), (.07, 1), (.6, .8), (1, 0)), z, .3, .6, 3400)


def frosch(z):
    """Quak heißt bei ihm: viele kleine Stöße, die durch die Schallblase gehen."""
    s = z(.28, .4)
    n = int(R * s)
    x = np.zeros(n)
    takt = z(34, 42)
    t0 = .004
    while t0 < s - .02:
        x[int(t0 * R):int(t0 * R) + 40] += z(.8, 1.1) * np.hanning(40)
        x[int(t0 * R):int(t0 * R) + 200] += .12 * z.z.standard_normal(200) * np.exp(-np.arange(200) / 40)
        t0 += 1 / takt * z(.94, 1.06) * (1 + .25 * t0 / s)
    voll = kurve(n, (0, .7), (.3, 1), (1, .85))
    y = hohlraum(x, 540 * voll, 85) + .8 * hohlraum(x, 1180 * voll, 120) + .3 * hohlraum(x, 2350, 260)
    return draussen(norm(y) * kurve(n, (0, .2), (.2, 1), (.75, 1), (1, 0)), z, .25, .35, 3000)


def frosch_ruf(z):
    """Dieselbe Kehle, aber er hält einen Ton."""
    n = int(R * .5)
    t = np.arange(n) / R
    f = GRUNDTON * np.ones(n)
    y = kehle(z, f, [(320, 60, 1), (930, 140, .7), (1700, 260, .3)], .08, .06, .55, 0, .002)
    y *= .5 + .5 * np.clip(np.sin(2 * np.pi * 27 * t) * 1.5 + .5, 0, 1)
    return draussen(y * kurve(n, (0, 0), (.1, 1), (.7, .9), (1, 0)), z, .3, .5, 2600)


def miau(z, s, tief, hoch, frage=0.0):
    """M, i, a, u: Das Maul geht langsam auf und wieder zu, und die Tonhöhe geht mit."""
    n = int(R * s)
    f = kurve(n, (0, tief), (.14, tief * 1.12), (.42, hoch), (.7, hoch * .93), (1, tief * (.86 + frage)))
    auf = kurve(n, (0, 0), (.1, .08), (.3, .75), (.55, 1), (.8, .45), (1, .1))
    f1 = 520 + 780 * auf
    f2 = kurve(n, (0, 1500), (.12, 2700), (.35, 2300), (.6, 1900), (1, 1250))
    y = kehle(z, f, [(f1, 130 + 90 * auf, 1), (f2, 190, .75), (3500, 380, .32), (5200, 700, .14), (330, 90, .5 * .8)], .07, .1, .62, .05, .006)
    y *= kurve(n, (0, 0), (.05, .3), (.2, .8), (.5, 1), (.78, .6), (1, 0))
    # Das M am Anfang: der Mund ist noch zu.
    zu = kurve(n, (0, 1), (.1, 1), (.2, 0), (1, 0))
    y = y * (1 - zu) + band(y, 150, 900) * zu
    return draussen(y, z, .14, .3, 5000)


def miau1(z):
    return miau(z, z(.5, .58), z(480, 530), z(690, 760), .3)


def miau2(z):
    return miau(z, z(.8, .92), z(440, 490), z(660, 730))


def kraehe(z):
    x = np.zeros(int(R * .95))
    t0 = .01
    for _ in range(2 if z() < .7 else 1):
        n = int(R * z(.24, .33))
        f = z(300, 350) * kurve(n, (0, .82), (.2, 1.1), (.55, 1.04), (1, .8))
        auf = kurve(n, (0, .1), (.25, 1), (.7, .9), (1, .3))
        y = kehle(z, f, [(850 + 250 * auf, 170, .7), (1450 + 250 * auf, 180, 1), (2350 + 150 * auf, 300, .6), (3700, 500, .22)], .5, .75, .5, .35)
        lege(x, y * kurve(n, (0, 0), (.08, 1), (.6, .85), (1, 0)), t0, z(.8, 1))
        t0 += n / R + z(.08, .14)
    return draussen(x, z, .3, .7, 3200)


def moewe(z):
    """Eine Möwe, weit weg: ein paar Rufe, jeder etwas tiefer."""
    x = np.zeros(int(R * 2.7))
    f0 = z(640, 720)
    for k in range(int(z(3, 6))):
        n = int(R * z(.3, .42))
        f = f0 * (1 - .035 * k) * kurve(n, (0, .72), (.2, 1.1), (.5, 1.2), (1, .84))
        auf = kurve(n, (0, .2), (.3, 1), (1, .3))
        y = kehle(z, f, [(1150 + 300 * auf, 200, 1), (2300 + 250 * auf, 260, .6), (3600, 500, .2)], .2, .3, .55, .16)
        lege(x, y * kurve(n, (0, 0), (.12, 1), (.6, .8), (1, 0)) * (1 - .1 * k), .02 + k * .46)
    return band(draussen(x, z, .55, 1.3, 3000), 300, 3800, .5)


def kauz(z):
    """Hu, und nach einer Pause hu-hu-huuu."""
    x = np.zeros(int(R * 4.0))
    f0 = z(560, 600)
    for wann, d in ((.02, .6), (1.95, .15), (2.17, .16), (2.42, 1.25)):
        n = int(R * d)
        t = np.arange(n) / R
        f = f0 * kurve(n, (0, .93), (.25, 1.03), (.7, 1), (1, .92))
        wackeln = np.clip((t - .2) / .3, 0, 1) if d > 1 else 0
        f = f * (1 + .02 * wackeln * np.sin(2 * np.pi * 8.5 * t))
        y = pfeifen(z, f, kurve(n, (0, 0), (.2, 1), (.7, .8), (1, 0)) * (1 + .3 * wackeln * np.sin(2 * np.pi * 8.5 * t)), .1, (.16, .1, .03))
        lege(x, y, wann)
    return band(draussen(x, z, .5, 2.0, 2200), 200, 2600, .5)


def murmeltier(z):
    """Ein Pfiff, kurz und scharf, und die anderen sind weg."""
    x = np.zeros(int(R * .95))
    for k in range(int(z(1, 4))):
        n = int(R * z(.13, .18))
        f = z(2150, 2350) * kurve(n, (0, .8), (.15, 1.12), (.6, 1), (1, .72))
        y = pfeifen(z, f, kurve(n, (0, 0), (.08, 1), (.6, .8), (1, 0)), .16, (.3, .12)) + .25 * kehle(z, f / 2, [(2200, 300, 1), (3300, 500, .5)], .3, .3)
        lege(x, y, .01 + k * z(.22, .27))
    return draussen(x, z, .4, 1.2, 4200)


def ziege(z):
    """Meckern: Die Stimme zittert zehnmal in der Sekunde, und das Maul zittert mit."""
    s = z(.6, .9)
    n = int(R * s)
    t = np.arange(n) / R
    w = np.sin(2 * np.pi * np.cumsum(z(9.5, 11.5) * (1 - .2 * t / s)) / R)
    f = z(250, 330) * kurve(n, (0, .9), (.25, 1.08), (1, .86)) * (1 + .05 * w)
    auf = kurve(n, (0, 0), (.15, .8), (.6, 1), (1, .3)) * (.85 + .15 * w)
    y = kehle(z, f, [(480 + 420 * auf, 130, 1), (1850 - 250 * auf, 180, .8), (2800, 320, .45), (3900, 500, .18)], .16, .35, .5, .12)
    return draussen(y * (.62 + .38 * w) * kurve(n, (0, 0), (.06, 1), (.7, .75), (1, 0)), z, .25, .6)


def wiehern(z):
    """Hoch hinauf, dann in lauter kleinen Stufen herunter, und am Ende nur noch Luft."""
    s = 1.7
    n = int(R * s)
    t = np.arange(n) / R
    w = np.sin(2 * np.pi * np.cumsum(kurve(n, (0, 14), (1, 9))) / R)
    f = kurve(n, (0, 420), (.12, 980), (.25, 1020), (.6, 700), (1, 330)) * (1 + .07 * w * np.clip(t / .25, 0, 1))
    y = kehle(z, f, [(900, 240, 1), (1700, 280, .8), (2900, 420, .4), (450, 150, .5)], .2, .4, .55, .12)
    y *= (.65 + .35 * w) * kurve(n, (0, 0), (.08, .8), (.25, 1), (.75, .6), (1, 0))
    ende = lippen(z, .6, 24)
    aus = np.zeros(n + int(R * .3))
    aus[:n] = y
    return draussen(lege(aus, ende, s - .35, .35), z, .2, .6)


def lippen(z, s, takt):
    """Luft, die durch weiche Lippen flattert."""
    n = int(R * s)
    f = takt * kurve(n, (0, 1.3), (.3, 1), (1, .55))
    ph = np.cumsum(f * (1 + .12 * zittern(z, n, 3, 12))) / R % 1
    y = z.z.standard_normal(n) * (.12 + np.exp(-ph * 5))
    y = hohlraum(y, 330, 220) + .7 * hohlraum(y, 850, 380) + .3 * hohlraum(y, 2300, 900)
    return norm(y) * kurve(n, (0, 0), (.1, 1), (.5, .5), (1, 0))


def schnauben(z):
    return draussen(lippen(z, z(.75, .95), z(19, 24)), z, .15, .25)


def bell(z, s, tief, hoch, rau, maul, druck):
    """Ein Bellen: ein Stoß aus dem Bauch, bei dem das Maul aufreißt und sofort wieder zuklappt."""
    n = int(R * s)
    f = kurve(n, (0, tief), (.22, hoch), (.45, hoch * .92), (1, tief * .8))
    auf = kurve(n, (0, .05), (.2, 1), (.5, .8), (1, .1))
    f1, f2, f3 = maul
    y = kehle(z, f, [(f1 * (.65 + .5 * auf), f1 * .28, 1), (f2 * (.8 + .25 * auf), f2 * .16, .8), (f3, f3 * .14, .4), (f3 * 1.5, f3 * .2, .15)], .3, rau, .5, .25 * rau)
    y *= kurve(n, (0, 0), (.05, 1), (.4, .75), (1, 0)) ** 1.2
    m = int(R * .05)
    y[:m] += norm(band(z.z.standard_normal(m), f1 * .6, f3 * 1.3)) * huelle(m, .002, .01) * .35
    t = np.arange(n) / R
    y += druck * np.sin(2 * np.pi * np.cumsum(tief * .8 * np.exp(-t * 6)) / R) * np.exp(-t * 26)
    return y


def bellen_tief(z):
    return draussen(bell(z, z(.24, .3), z(115, 135), z(225, 270), .9, (640, 1250, 2500), .35), z, .24, .45, 3600)


def bellen_hell(z):
    return draussen(bell(z, z(.17, .22), z(210, 250), z(420, 500), .65, (900, 1800, 3100), .2), z, .24, .45)


def bellen_jung(z):
    return draussen(bell(z, z(.12, .16), z(360, 410), z(640, 760), .4, (1250, 2400, 3900), .1), z, .22, .4)


def knurren(z):
    """Ganz unten im Hals. Man hört jeden einzelnen Stoß."""
    s = z(1.5, 2.0)
    n = int(R * s)
    f = z(58, 72) * kurve(n, (0, .9), (.4, 1.12), (1, .86))
    zieht = 1 + .25 * zittern(z, n, 1, 5)
    y = kehle(z, f, [(310, 130, 1), (720 + 90 * zieht, 200, .8), (1500, 320, .4), (2700, 600, .22)], .35, .8, .4, .3, .02)
    y *= kurve(n, (0, 0), (.15, .8), (.6, 1), (1, 0)) * (.8 + .2 * zieht)
    return draussen(y, z, .15, .3)


def winseln(z):
    s = z(.6, .9)
    n = int(R * s)
    f = z(760, 960) * kurve(n, (0, .84), (.2, 1.1), (.5, 1), (1, .7)) * (1 + .02 * np.sin(2 * np.pi * z(6, 9) * np.arange(n) / R))
    y = kehle(z, f, [(900, 260, 1), (1900, 320, .4), (3100, 500, .16)], .1, .12, .75, .06)
    return draussen(y * kurve(n, (0, 0), (.15, .8), (.45, 1), (1, 0)), z, .18, .35)


def raufen(z):
    """Zwei auf einmal, und keiner lässt los."""
    x = np.zeros(int(R * 1.5))
    for _ in range(2):
        lege(x, knurren(z), z(0, .15), .5)
    for k in range(6):
        if k % 2:
            lege(x, bell(z, z(.14, .2), z(220, 300), z(420, 560), .8, (950, 1800, 3000), .1), .06 + k * .19 + z(0, .06), z(.5, .9))
        else:
            lege(x, bell(z, z(.2, .3), z(110, 150), z(260, 330), 1, (620, 1250, 2500), .3), .02 + k * .19 + z(0, .06), z(.6, 1))
    n = len(x)
    return x + norm(band(z.z.standard_normal(n), 200, 2400, .6)) * np.clip(zittern(z, n, 3, 12), 0, 2) * .07


def schmatzen(z):
    x = np.zeros(int(R * .62))
    for k in range(4):
        n = int(R * z(.06, .09))
        zu = kurve(n, (0, 1), (1, .5))
        y = hohlraum(z.z.standard_normal(n), 900 * zu + 300, 200) + .7 * hohlraum(z.z.standard_normal(n), 2100 * zu + 500, 300)
        w = .02 + k * z(.12, .14)
        lege(x, norm(y) * huelle(n, .012, .018), w, z(.5, 1))
        for _ in range(3):
            lege(x, blase(z, z(700, 2200), .25), w + z(0, .05))
    return x


def vogelruf(z, toene, hauch=.03, ober=(.1, .03)):
    """toene: (wann, Dauer, von, bis, Triller je Sekunde, wie weit der Triller geht)."""
    x = np.zeros(int(R * (max(w + d for w, d, *_ in toene) + .05)))
    for wann, d, von, bis, takt, weit in toene:
        n = int(R * d)
        t = np.arange(n) / R
        f = kurve(n, (0, von), (.5, (von + bis) / 2 * 1.03), (1, bis)) + weit * np.sin(2 * np.pi * takt * t)
        lege(x, pfeifen(z, f, kurve(n, (0, 0), (.15, 1), (.6, .8), (1, 0)) ** 1.3, hauch, ober), wann, z(.6, 1))
    return x


def vogel(z):
    """Der Vogel im Käfig. Zwei kurze Töne, dann ein Triller."""
    a = z(2700, 3000)
    toene = [(.02, .07, a, a * 1.2, 0, 0), (.13, .06, a * 1.25, a, 0, 0), (.24, .09, a * .95, a * 1.15, 0, 0)]
    toene += [(.42 + .055 * k, .045, a * (1.2 - .03 * k), a * (.95 - .03 * k), 0, 0) for k in range(int(z(5, 8)))]
    return draussen(vogelruf(z, toene), z, .16, .4, 5200)


def piep(z):
    a = z(2500, 2900)
    return draussen(vogelruf(z, [(.01, .08, a, a * 1.18, 0, 0), (.15, .08, a * 1.15, a * 1.3, 0, 0), (.31, .12, a * 1.1, a * .85, 34, 90)]), z, .2, .4)


def vogel_ruft(z):
    """Ein großer Vogel, sehr hoch. Der Ruf fällt und kommt von den Wänden zurück."""
    n = int(R * 1.4)
    t = np.arange(n) / R
    f = kurve(n, (0, 780), (.07, 1020), (.3, 900), (1, 560)) * (1 + .025 * np.sin(2 * np.pi * 15 * t) * np.exp(-t / .4))
    y = kehle(z, f, [(1100, 260, 1), (2100, 320, .8), (3200, 500, .35)], .4, .35, .6, .15)
    y *= kurve(n, (0, 0), (.05, 1), (.35, .7), (1, 0))
    x = np.zeros(int(R * 4))
    for wann, g in ((0, 1), (.62, .3), (1.25, .16), (1.9, .08)):
        lege(x, band(y, 300, 3800 * g ** .3, .5), wann, g)
    return draussen(x, z, .4, 1.5, 2600)[:int(R * 4.6)]
