"""Stimmen, Glocken und alles, was man anfasst. Die Umgebungen und Schritte stehen in klangwelt.py und
klang_draussen.py, die Stücke in musik.py, die Bausteine in klangbau.py und klang_kehle.py, die Tiere in klang_tiere.py.

Heißen Dateien name, name_2, name_3, nimmt das Spiel jedes Mal eine andere.
Aufruf:  python3 klaenge.py  oder  python3 klaenge.py --neu ente miau1
"""
from concurrent.futures import ProcessPoolExecutor

from klang_tiere import *
from klangwelt import amsel, holz, koerner, silbe, spatz

def morgen(z):
    """Der erste Morgen: ein wenig Luft, dann nach und nach ein paar Vögel. Bewusst keine Musik."""
    s = 19.0
    t = zeit(s)
    x = norm(band(z.rausch(s), 160, 900, .6) * (.6 + .4 * verlauf(z, s, (3, 5)))) * .05
    fern = np.zeros(len(t))
    for k in range(15):
        wann = 5.5 + 11 * (k + z(0, .9)) / 15
        lege(fern, amsel(z) if k % 3 == 0 else spatz(z), min(wann, s - 2.6), z(.05, .17) * (.6 + .5 * k / 15))
    y = raum(np.stack([fern, fern]), z, 1.8, .5, hoch=5200).mean(axis=0)
    return (x + y) * np.minimum(1, t / 4) * np.clip((s - t) / 3.0, 0, 1)


# ---------------------------------------------------------------- Menschen

LAUTE = {"a": (740, 1220, 2550), "e": (440, 1850, 2600), "o": (430, 820, 2450), "u": (320, 720, 2300), "m": (250, 1000, 2200), "ö": (420, 1450, 2300), "i": (300, 2150, 2900)}


def wort(z, f0, von, nach, d, hauch=.08, rau=.08, groesse=1.0, fall=.92):
    """Eine Silbe ohne Sinn. Der Mund geht von einem Laut zum nächsten."""
    n = int(R * d)
    f = f0 * kurve(n, (0, .97), (.3, 1.04), (1, fall))
    a, b = LAUTE[von], LAUTE[nach]
    maul = [(kurve(n, (0, p * groesse), (.35, p * groesse), (.8, q * groesse), (1, q * groesse)), br, g)
            for p, q, br, g in zip(a, b, (90, 120, 190), (1, .65, .3))]
    y = kehle(z, f, maul + [(3500 * groesse, 320, .12), (230, 110, .35)], hauch, rau, .62, 0, .006)
    return y * kurve(n, (0, 0), (.14, 1), (.6, .8), (1, 0))


def stimme(f0, groesse):
    def eine(z):
        y = wort(z, f0 * z(.93, 1.08), z.wahl("aeomöi"), z.wahl("aeouöm"), z(.1, .15), .1, .08, groesse)
        return draussen(y, z, .1, .1, 4500)
    return eine


def verrueckter_schrei(z):
    """Die Stimme kippt, weil er sie lange nicht mehr benutzt hat."""
    s = z(1.0, 1.35)
    n = int(R * s)
    t = np.arange(n) / R
    f = z(175, 210) * kurve(n, (0, .8), (.2, 1.6), (.45, 1.75), (.5, 2.3), (.7, 1.6), (1, .8)) * (1 + .03 * np.sin(2 * np.pi * z(7, 10) * t))
    auf = kurve(n, (0, .1), (.2, 1), (.7, .9), (1, .3))
    y = kehle(z, f, [(480 + 420 * auf, 140, 1), (1250 + 200 * auf, 170, .85), (2650, 260, .55), (3700, 420, .25)], .3, .75, .45, .3, .015)
    return draussen(y * kurve(n, (0, 0), (.06, .9), (.5, 1), (.75, .7), (1, 0)), z, .35, 1.0, 3400)


def verrueckter_lachen(z):
    x = np.zeros(int(R * 1.4))
    t0, f = .02, z(150, 180)
    for k in range(int(z(5, 8))):
        d = z(.1, .15)
        y = wort(z, f * (1.35 - .07 * k), "a" if k % 3 else "e", "ö", d, .45, .4, 1, .8)
        m = int(R * .035)
        lege(x, norm(band(z.z.standard_normal(m), 500, 2800)) * np.hanning(m), t0 - .02, .22)
        lege(x, y, t0, 1 - .1 * k)
        t0 += d + z(.03, .08)
    return draussen(x, z, .3, .7, 3400)


def pfiff(z):
    """Auf zwei Fingern: kurz tief, dann hoch."""
    n = int(R * .62)
    f = kurve(n, (0, 1050), (.12, 1250), (.3, 1220), (.42, 1060), (.55, 1350), (.8, 1620), (1, 1380))
    laut = kurve(n, (0, 0), (.06, 1), (.28, .9), (.36, .25), (.45, .9), (.85, .8), (1, 0))
    return draussen(pfeifen(z, f, laut, .14, (.2, .06)), z, .25, .7)


def pusten(z):
    n = int(R * 1.0)
    laut = kurve(n, (0, 0), (.15, .8), (.5, 1), (1, 0))
    x = z.z.standard_normal(n)
    return norm(hohlraum(x, 480 + 260 * laut, 260) + .8 * hohlraum(x, 1300 + 500 * laut, 520) + .3 * hohlraum(x, 3600, 1600)) * laut * (1 + .15 * zittern(z, n, 8, 50))


# ---------------------------------------------------------------- Glocken, Metall, Glas

SCHELLE = ((1, 1, .16), (1.47, .7, .13), (1.96, .75, .11), (2.52, .5, .08), (3.11, .4, .06), (3.9, .3, .045), (4.7, .2, .03), (.5, .12, .05))


def katzenglocke(z):
    """Das Glöckchen am Halsband: eine kleine, dicke Schelle, in der eine Kugel herumrollt."""
    x = np.zeros(int(R * .85))
    f = 1480
    w = .004
    for k in range(int(z(6, 10))):
        y = anschlag(z, .55, f, SCHELLE, .45, .3, .006)
        lege(x, norm(y), w, (.5 + .5 * z()) * np.exp(-k * .24))
        w += z(.03, .085) * (1 + .1 * k)
    return draussen(band(x, 350, 7500, .5), z, .12, .25, 5000)


def gloeckchen(z):
    """Ein kleiner Ton, wenn etwas geschafft ist. Weiches Holz auf einem Metallstab."""
    y = anschlag(z, 1.8, 1175, ((1, 1, .5), (2.01, .1, .3), (2.756, .3, .16), (5.404, .16, .06), (8.93, .06, .02), (.5, .1, .3)), .3, .14, .0012)
    return raum(np.stack([y, y]), z, 1.1, .3, hoch=4800).mean(axis=0)


def klingel(z):
    """Ding, dong. Zwei lange Metallplatten in einem Holzkasten."""
    x = np.zeros(int(R * 2.4))
    for wann, f in ((0, 659.3), (.42, 523.3)):
        y = anschlag(z, 1.9, f, ((1, 1, .8), (2.76, .35, .3), (5.4, .2, .1), (8.93, .1, .04), (.5, .2, .4)), .5, .25, .001)
        lege(x, norm(y), wann)
    x += .35 * hohlraum(x, 420, 160)
    return raum(np.stack([x, x]), z, .8, .3, hoch=4200).mean(axis=0)


def fahrradklingel(z):
    x = np.zeros(int(R * 1.3))
    w = 0.0
    for k in range(13):
        f = (1820, 1965)[k % 2]
        lege(x, norm(anschlag(z, .7, f, ((1, 1, .28), (1.62, .5, .2), (2.35, .55, .14), (3.4, .35, .08), (4.6, .2, .05)), .8, .4, .003)), w, .35 + .65 * np.sin(np.pi * (k + 2) / 15))
        w += z(.026, .034) * (1 + .05 * k)
    return draussen(x, z, .18, .5, 5200)


def bronze(z, s, hart=.35):
    """Die große Glocke. Sie schwebt, weil keine Glocke ganz rund ist."""
    f = 174.6
    y = anschlag(z, s, f, ((.5, .75, 3.2), (1, 1, 2.1), (1.2, .75, 1.6), (1.5, .4, 1.2), (2, .85, 1.25), (2.52, .25, .7), (2.67, .25, .65), (3.01, .4, .6), (4.02, .32, .4), (5.18, .22, .25), (6.6, .15, .16), (8.2, .1, .1), (10.1, .07, .06)), hart, .3, .0014)
    n = int(R * .25)
    y[:n] += norm(band(z.z.standard_normal(n), 300, 1600)) * huelle(n, .001, .05) * .12 * np.abs(y).max()
    return y


def stadt_glocke(z):
    """Dieselbe Glocke überall. Hier steht man fast darunter."""
    y = bronze(z, 6.5, .5)
    y = raum(np.stack([y, y]), z, 2.6, .35, hoch=3200).mean(axis=0)
    return y * np.minimum(1, (6.5 - zeit(6.5)) / 2)


def glocke_fern(z):
    """Und hier kommt sie über die Dächer, mit allem, was dazwischen steht."""
    x = np.zeros((2, int(R * 9)))
    y = band(bronze(z, 6.5), 80, 1250, .6)
    x[:, :len(y)] = y * bogen(len(y), .02, 3.5)
    y = raum(x, z, 4.5, .8, hoch=1700).mean(axis=0)
    wind = 1 + .18 * verlauf(z, 9.0, (2, 3, 5))
    return y * wind * np.minimum(1, (9 - zeit(9)) / 3)


def blech(z):
    s = 1.5
    y = anschlag(z, s, z(105, 145), platte_toene(z, 46, 38, .55), .7, .5, .006)
    return draussen(y, z, .2, .4)


def deckel(z):
    """Ein Topfdeckel, der sich noch einmal dreht."""
    x = np.zeros(int(R * .55))
    f, w = z(620, 700), 0.0
    for k in range(4):
        lege(x, norm(anschlag(z, .4, f, platte_toene(z, 16, 11, .1, .5), .6, .4, .006)), w, .62 ** k)
        w += z(.055, .08) * (1 - .12 * k)
    return x


def platte(z):
    """Eine lose Steinplatte unter dem Fuß. Sie klingt hohl."""
    y = anschlag(z, .7, 525, ((1, 1, .11), (1.83, .5, .07), (2.76, .5, .05), (4.1, .3, .03), (5.6, .2, .018), (.41, .5, .05)), .4, .4, .003)
    y[:int(R * .2)] += norm(band(z.z.standard_normal(int(R * .2)), 90, 420)) * huelle(int(R * .2), .002, .02) * .4 * np.abs(y).max()
    return draussen(y, z, .2, .3)


def rohr(z):
    """Etwas läuft innen durch ein langes Rohr."""
    x = np.zeros(int(R * 1.3))
    for k in range(7):
        lege(x, norm(anschlag(z, .8, 164, ((1, .8, .3), (2.76, 1, .24), (5.4, .7, .16), (8.93, .45, .1), (13.3, .3, .06), (18.6, .16, .04)), .5, .4, .003)), .01 + k * z(.09, .16), z(.25, 1))
    return raum(np.stack([x, x]), z, 1.0, .45, hoch=3600).mean(axis=0)


def tor(z):
    """Ein Eisentörchen, lange nicht geölt. Es ruckt, jeder Ruck reißt am Metall, und am Ende fällt es zu."""
    s = 1.7
    n = int(R * s)
    f = kurve(n, (0, 310), (.35, 520), (.6, 430), (1, 360)) * (1 + .03 * zittern(z, n, 6, 30))
    ph = np.cumsum(f) / R
    saege = np.exp(-(ph % 1) * 9) * (1 + .5 * z.z.standard_normal(int(ph[-1]) + 2)[ph.astype(int)])
    y = hohlraum(saege, 930, 60) + .9 * hohlraum(saege, 1540, 70) + .6 * hohlraum(saege, 2480, 110) + .4 * hohlraum(saege, 3700, 200)
    y = norm(y) * np.clip(.35 + .5 * zittern(z, n, 3, 9), 0, 1.4) * kurve(n, (0, 0), (.1, .8), (.6, 1), (.8, 0), (1, 0))
    return draussen(lege(norm(y) * .7, norm(anschlag(z, .4, 210, platte_toene(z, 20, 22, .14), .6, .5)), 1.32, .8), z, .22, .4)


def bremse(z):
    """Eisen auf Eisen."""
    s = 1.7
    n = int(R * s)
    f = kurve(n, (0, 780), (.3, 700), (1, 430)) * (1 + .012 * zittern(z, n, 8, 60))
    ph = np.cumsum(f) / R
    y = sum(np.sin(2 * np.pi * ph * k + k) / k ** .8 * (1 + .4 * zittern(z, n, 5, 45)) for k in (1, 2, 3, 5, 7))
    roh = z.z.standard_normal(n)
    y = norm(y) * .7 + .6 * norm(hohlraum(roh, 1450, 120) + hohlraum(roh, 2700, 260)) * (1 + .5 * zittern(z, n, 15, 70))
    return draussen(norm(y) * kurve(n, (0, 0), (.12, 1), (.7, .7), (1, 0)), z, .25, .6)


def aufprall_blech(z):
    s = 2.2
    y = norm(anschlag(z, s, 58, platte_toene(z, 60, 60, .8, .55), .5, .4, .005))
    n = len(y)
    t = zeit(s)
    y += .8 * np.sin(2 * np.pi * np.cumsum(48 + 80 * np.exp(-t * 22)) / R) * np.exp(-t * 9)
    y += .8 * norm(band(z.z.standard_normal(n), 90, 1500, .6) * huelle(n, .001, .09))
    for _ in range(9):                                               # Teile fallen hinterher
        lege(y, norm(anschlag(z, .5, z(240, 620), platte_toene(z, 12, 14, .12), .7, .5)), z(.18, 1.1), z(.05, .28))
    return draussen(y, z, .25, .5)


def schluessel(z):
    """Ein kleiner Bund in der Hand."""
    x = np.zeros(int(R * .8))
    baerte = [z(2100, 3300) for _ in range(4)]
    for k in range(12):
        lege(x, norm(anschlag(z, .22, z.wahl(baerte), ((1, 1, .035), (1.58, .7, .028), (2.4, .5, .02), (3.3, .4, .014), (.45, .3, .02)), .7, .6, .004)), .01 + .042 * k + z(0, .035), z(.2, 1))
    return x + .05 * norm(band(z.rausch(.8), 900, 5000)) * huelle(len(x), .05, .15)


# ---------------------------------------------------------------- Kleinigkeiten


def uhr(z):
    """Ein Tick vom Wecker: das kleine Rad, und das Gehäuse klingt mit."""
    y = anschlag(z, .12, z(1500, 1650), ((1, 1, .006), (1.7, .8, .005), (2.9, .6, .003), (.28, .7, .012)), .8, .9, .01)
    return lege(y, y.copy(), .021, .35)


def auswahl(z):
    """Ein Fingernagel auf Holz."""
    return anschlag(z, .14, 392, ((1, 1, .02), (2.4, .35, .012), (3.9, .2, .008), (.5, .25, .02)), .2, .3, .004)


def gewaehlt(z):
    """Zwei Tasten von einem alten Klavier, ganz leise angeschlagen."""
    x = np.zeros(int(R * .9))
    for wann, note in ((0, "D4"), (.05, "A4")):
        lege(x, klavier(z, note, .35, .4).mean(axis=0), wann)
    return x


def schilfrohr(z):
    """Über ein hohles Schilfrohr geblasen: erst Luft, dann findet sich der Ton."""
    n = int(R * 1.05)
    t = np.arange(n) / R
    f = GRUNDTON * (1 - .02 * np.exp(-t / .04)) * (1 + .003 * np.clip((t - .25) / .2, 0, 1) * np.sin(2 * np.pi * 5.2 * t))
    laut = kurve(n, (0, 0), (.06, .9), (.4, 1), (.62, .7), (1, 0))
    y = pfeifen(z, f, laut, .04, (.14, .3, .05, .09))
    roh = z.z.standard_normal(n)
    luft_ = norm(hohlraum(roh, GRUNDTON * 3, 160) + .8 * hohlraum(roh, GRUNDTON * 5, 260) + .5 * hohlraum(roh, 2800, 1500))
    return draussen(y + luft_ * (np.exp(-t / .045) * .55 + laut * .17), z, .22, .5, 3600)


def schimmern(z):
    """Viele kleine helle Töne kurz hintereinander, wie Eis, das in der Sonne knackt."""
    x = np.zeros((2, int(R * 3.2)))
    for i in range(20):
        f = GRUNDTON * z.wahl((2, 2.25, 2.5, 3, 3.3333, 4, 4.5, 5, 6)) * z(.998, 1.002)
        y = anschlag(z, 1.5, f, ((1, 1, .4), (2.756, .18, .12), (5.4, .07, .04)), .1, .02, .0015)
        a = z(.1, .9)
        w = z(0, 1.2)
        for k, g in ((0, 1 - a), (1, a)):
            lege(x[k], y, w, g * z(.4, 1) * (GRUNDTON * 3 / f) ** .4)
    return raum(x, z, 1.8, .5, hoch=5200).mean(axis=0) * np.minimum(1, (3.2 - zeit(3.2)) / .8)


def ball(z):
    """Ein Gummiball auf Stein."""
    y = anschlag(z, .32, 155, ((1, 1, .045), (2.1, .5, .03), (3.6, .3, .018), (6.2, .15, .01)), .3, .25, .004)
    n = len(y)
    return y + .3 * norm(band(z.z.standard_normal(n), 400, 2600) * huelle(n, .0008, .012))


def klick(z, f, s=.06, hart=.8):
    return norm(anschlag(z, s, f, ((1, 1, .008), (1.63, .7, .006), (2.7, .5, .004), (4.1, .3, .003)), hart, .8, .008))


def automat(z):
    """Eine Münze fällt durch, etwas rattert, und unten klappert es."""
    x = np.zeros(int(R * 1.1))
    for k, w in enumerate((0, .07, .15, .2)):
        lege(x, norm(anschlag(z, .25, z(1900, 2500), ((1, 1, .05), (1.52, .7, .04), (2.3, .5, .03), (3.2, .3, .02)), .8, .5)), w, .5 - .07 * k)
    for k in range(5):
        lege(x, klick(z, z(380, 620)), .34 + .045 * k + z(0, .01), z(.4, .7))
    lege(x, norm(anschlag(z, .45, 150, platte_toene(z, 24, 20, .12), .5, .5)), .62, 1)
    return x


def klappe(z):
    x = np.zeros(int(R * .5))
    y = tor(z)[int(R * .3):int(R * .45)]
    lege(x, norm(y) * np.hanning(len(y)), 0, .25)
    lege(x, norm(anschlag(z, .35, z(230, 300), platte_toene(z, 22, 16, .08), .6, .5)), .13)
    return lege(x, norm(anschlag(z, .2, z(260, 330), platte_toene(z, 14, 12, .04), .6, .5)), .2, .3)


def karren(z):
    """Ein Holzrad auf Pflaster."""
    x = holz(z, .5, z(200, 260), 34) * .7
    for _ in range(3):
        n = int(R * .12)
        lege(x, norm(band(z.z.standard_normal(n), 90, 900) * huelle(n, .002, .02)), z(0, .34), z(.4, .9))
    return x + koerner(z, .5, 40, 800, 4200, lambda u: np.sin(np.pi * u)) * .25


def speiche(z):
    return klick(z, z(1500, 1900), .07)


def blinker(z):
    """Ein Relais, und das Blech davor."""
    return lege(klick(z, 640, .1), klick(z, 1700, .04), .004, .5)


def schalter(z):
    """Ein schwerer Hebel in einem Blechkasten."""
    x = np.zeros(int(R * .65))
    lege(x, klick(z, 520, .1), 0, .5)
    lege(x, norm(anschlag(z, .5, 118, platte_toene(z, 26, 26, .12), .55, .6)), .13)
    return draussen(x, z, .2, .3)


def lampe_an(z):
    """Die Röhre flackert, zündet, und dann brummt sie."""
    x = np.zeros(int(R * 1.2))
    for wann, laut in ((.0, 1), (.1, .5), (.19, .35), (.33, .8)):
        lege(x, norm(anschlag(z, .12, z(1300, 1700), ((1, 1, .02), (1.9, .6, .014), (3.1, .4, .01)), .8, .7)), wann, laut)
        n = int(R * .05)
        lege(x, norm(band(z.z.standard_normal(n), 1500, 7000)) * np.hanning(n), wann, laut * .16)
    t = zeit(1.2)
    brumm = sum(np.sin(2 * np.pi * 100 * k * t + k) / k ** .7 for k in range(1, 9))
    return x + norm(brumm) * .2 * np.clip((t - .33) / .05, 0, 1) * np.minimum(1, (1.2 - t) / .5)


def seil(z):
    """Hanf unter Zug."""
    n = int(R * .75)
    x = np.zeros(n)
    t0 = .0
    while t0 < .7:
        lege(x, norm(band(z.z.standard_normal(260), 300, 3400) * np.exp(-np.arange(260) / 45)), t0, z(.2, 1) * np.sin(np.pi * t0 / .7))
        t0 += z(.004, .022)
    return norm(hohlraum(x, 340, 120) + .8 * hohlraum(x, 760, 200) + .3 * x) + .05 * norm(band(z.z.standard_normal(n), 900, 4200)) * bogen(n, .2, .3)


def schwung(z):
    n = int(R * .34)
    laut = kurve(n, (0, 0), (.5, 1), (1, 0)) ** 2
    x = z.z.standard_normal(n)
    return norm(hohlraum(x, 500 + 900 * laut, 340) + .5 * hohlraum(x, 1400 + 1700 * laut, 800)) * laut


def stoss(z):
    """Ein Körper trifft etwas, das nicht nachgibt."""
    s = .6
    n = int(R * s)
    t = zeit(s)
    y = np.sin(2 * np.pi * np.cumsum(62 + 120 * np.exp(-t * 30)) / R) * np.exp(-t * 14)
    y += .8 * norm(band(z.z.standard_normal(n), 110, 700, .5) * huelle(n, .0015, .035)) + .5 * norm(band(z.z.standard_normal(n), 700, 4200, .6) * huelle(n, .0008, .018))
    for _ in range(4):                                               # der Mantel, die Knöpfe
        m = int(R * .08)
        lege(y, norm(band(z.z.standard_normal(m), 500, 3200) * np.hanning(m)), z(.04, .3), z(.04, .13))
    return draussen(y, z, .2, .3)


def aufprall(z):
    """Unten. Erst der Schlag, dann rieselt die Erde nach."""
    s = 2.0
    n = int(R * s)
    t = zeit(s)
    y = np.sin(2 * np.pi * np.cumsum(38 + 90 * np.exp(-t * 18)) / R) * np.exp(-t * 4.2)
    y += 1.0 * norm(band(z.z.standard_normal(n), 70, 520, .5) * huelle(n, .002, .07)) + .55 * norm(band(z.z.standard_normal(n), 500, 5200, .6) * huelle(n, .0008, .03))
    y += .16 * koerner(z, s, 90, 500, 5200, lambda u: np.exp(-u * 3.4) * min(1, u * 14))
    return draussen(y, z, .3, .8, 3000)


# ---------------------------------------------------------------- Der Faden


def fallen(z):
    s = 3.2
    t = zeit(s)
    x = z.rausch(s)
    x = norm(band(x, 200, 700)) * (1 - t / s) + norm(band(x, 600, 1900)) * (t / s)
    return x * np.minimum(1, t / .8) * (.6 + .4 * t / s)


def faden_dehnen(z):
    """Der Faden unter Zug: eine Saite, die immer höher wird."""
    s = 3.4
    t = zeit(s)
    ph = 2 * np.pi * np.cumsum(70 * 2 ** (1.9 * (t / s) ** 1.6)) / R
    x = sum(np.sin(ph * m + m) / m ** 1.1 for m in range(1, 7)) * (.3 + .7 * t / s)
    x *= 1 + .5 * np.sin(2 * np.pi * np.cumsum(7 + 16 * t / s) / R)
    return (norm(x) * .7 + .8 * holz(z, s, 380, 34) * t / s) * np.minimum(1, t / .5)


def faden_riss(z):
    s = 2.6
    t = zeit(s)
    x = norm(band(z.rausch(s), 900, 9000) * huelle(len(t), .0005, .012))
    x += .7 * np.sin(2 * np.pi * np.cumsum(620 * np.exp(-t * 5) + 48) / R) * np.exp(-t * 2.4)
    return x + .25 * np.sin(2 * np.pi * 1864 * t) * np.exp(-t * 1.9)


def faden_summen_schleife(z):
    s = 10.0
    t = zeit(s)
    x = sum(np.sin(2 * np.pi * round(f * s) / s * t + z(0, 6)) * (.5 + .5 * np.sin(2 * np.pi * (z.wahl((1, 2)) * t / s + z()))) for f in (110, 110.6, 165, 220.4, 330.2)) / 5
    return x + .1 * band(z.rausch(s), 1500, 2600)


# ---------------------------------------------------------------- Feuer, Wasser, Wind, Strom


def knacken(z, s, dicht, tief, hoch):
    x = np.zeros(int(R * s))
    for _ in range(int(s * dicht)):
        d = np.exp(z(np.log(.0015), np.log(.02)))
        n = int(R * d * 5)
        y = band(z.z.standard_normal(n), tief * z(.6, 1.6), hoch * z(.6, 1.2), .6) * huelle(n, .0002, d)
        lege(x, norm(y), z(0, s - d * 5), z(.05, 1) ** 2.6)
    return x


def im_kreis(x, s):
    """Was hinten übersteht, kommt vorn dazu. Dann hört man die Naht nicht."""
    n = int(R * s)
    y = x[:n].copy()
    y[:len(x) - n] += x[n:]
    return y


def feuer_schleife(z):
    s = 12.0
    lodern = norm(band(z.rausch(s), 45, 380, .6) * (.55 + .45 * verlauf(z, s, (7, 13, 19, 31)))) * .55
    zischen = norm(band(z.rausch(s), 1800, 8000, .7) * verlauf(z, s, (3, 5, 11)) ** 2) * .06
    x = np.zeros(int(R * (s + .2)))
    lege(x, knacken(z, s, 34, 700, 6500), 0, .6)
    for _ in range(7):                                               # ein Scheit springt
        lege(x, ast(z), z(0, s - .2), z(.25, .7))
    return lodern + zischen + im_kreis(x, s)


def ast(z):
    n = int(R * .16)
    return norm(band(z.z.standard_normal(n), 300, 7000, .6) * huelle(n, .0004, .006) + .6 * band(z.z.standard_normal(n), 150, 900) * huelle(n, .001, .02))


def feuer_an(z):
    s = 1.8
    n = int(R * s)
    laut = kurve(n, (0, 0), (.12, .5), (.25, 1), (.5, .6), (1, 0))
    y = norm(band(z.rausch(s), 60, 700, .6) * (1 + .4 * zittern(z, n, 6, 26))) * laut + .22 * norm(band(z.rausch(s), 900, 6500, .7)) * laut ** 2
    return y + knacken(z, s, 26, 900, 6500) * .35


def koecheln_schleife(z):
    s = 9.0
    x = np.zeros(int(R * (s + .4)))
    lege(x, wassertropfen(z, s, 26, 190, 620), 0)
    lege(x, wassertropfen(z, s, 9, 620, 1600), 0, .4)
    return im_kreis(x, s) + .05 * norm(band(z.rausch(s), 700, 3600, .7) * (.7 + .3 * verlauf(z, s, (5, 9))))


def bach_schleife(z):
    """Lauter kleine Blasen. Das ist es, was man an einem Bach hört."""
    s = 16.0
    x = np.zeros(int(R * (s + .4)))
    lege(x, wassertropfen(z, s, 210, 420, 2600), 0, .5)
    lege(x, wassertropfen(z, s, 26, 220, 520), 0, .8)
    grund = norm(band(z.rausch(s), 300, 2400, .8) * (.75 + .25 * verlauf(z, s, (5, 9, 17)))) * .5
    return im_kreis(x, s) + grund + .1 * norm(band(z.rausch(s), 2400, 8000, .7))


def wasser(z):
    """Aus der Flasche ins Glas, dann nur noch Tropfen."""
    s = 5.0
    t = zeit(s)
    laut = np.minimum(1, t / .4) * np.minimum(1, (s - t) / 1.8)
    grund = norm(band(z.rausch(s), 700, 6500, .7) * (1 + .25 * zittern(z, len(t), 5, 30)))
    return (grund * .45 + wassertropfen(z, s, 190, 600, 3400) * .7) * laut


def boe(z):
    """Eine Böe, die heranrollt und vorbeizieht."""
    s = 3.6
    n = int(R * s)
    form = kurve(n, (0, 0), (.3, .6), (.45, 1), (.7, .5), (1, 0))
    y = norm(band(z.rausch(s), 130, 560, .6)) * form + .5 * norm(band(z.rausch(s), 560, 2200, .7)) * form ** 2.2
    roh = z.rausch(s)
    return y + .25 * norm(hohlraum(roh, 560 + 260 * form, 60)) * form ** 3 + .12 * norm(band(z.rausch(s), 2200, 7000, .7)) * form ** 3


def donner(z, nah):
    s = 6.5
    n = int(R * s)
    t = zeit(s)
    y = np.zeros(n)
    for k in range(9):                                               # es rollt an den Wolken entlang
        w = 0.0 if k == 0 else z(.15, 3.4)
        m = int(R * z(.7, 1.6))
        lege(y, norm(band(z.z.standard_normal(m), 24, 190 if nah else 120, .6)) * huelle(m, .02 if nah else .18, .35), w, z(.35, 1) * np.exp(-w * .38))
    y += .35 * norm(band(z.rausch(s), 80, 700 if nah else 260, .8)) * np.exp(-t * .9) * np.clip(1 + .5 * zittern(z, n, 2, 9), 0, 3)
    if nah:
        for _ in range(26):                                          # der Riss am Anfang
            m = int(R * .09)
            lege(y, norm(band(z.z.standard_normal(m), 350, 7500, .7) * huelle(m, .0004, .012)), z(0, 1) ** 2 * .45, z(.15, .7))
    else:
        y *= np.minimum(1, t / .7)
    return y * np.minimum(1, (s - t) / 1.2)


def dampf(z):
    s = 1.4
    n = int(R * s)
    x = z.rausch(s)
    laut = kurve(n, (0, 0), (.06, 1), (.5, .7), (1, 0))
    return norm(hohlraum(x, 2600 + 900 * laut, 1500) + .8 * hohlraum(x, 5600, 2600) + .4 * hohlraum(x, 900, 500)) * laut * (1 + .12 * zittern(z, n, 15, 90))


def funken(z):
    """Strom springt über: ein Brummen, das in lauter Stücke zerrissen ist."""
    s = 1.0
    n = int(R * s)
    t = zeit(s)
    y = np.zeros(n)
    for k in range(100):
        if z() < .3 + .5 * np.exp(-k / 30):
            m = int(R * .009)
            lege(y, norm(band(z.z.standard_normal(m), 900, 12000, .6)) * huelle(m, .0002, .0018), k * .01 + z(0, .0015), z(.2, 1) * np.exp(-k / 45))
    return y + knacken(z, s, 60, 1500, 9000) * np.exp(-t * 2) * .6


def knistern(z):
    return knacken(z, 1.0, 45, 1800, 9000) * np.linspace(.4, 1, R)


def radio_schleife(z):
    """Kein Sender. Manchmal ist fast eine Stimme darin."""
    s = 14.0
    t = zeit(s)
    x = norm(band(z.rausch(s), 420, 4200, .6)) * (.75 + .25 * verlauf(z, s, (3, 7, 11))) * .5
    x += .3 * band(knacken(z, s, 9, 900, 5000), 400, 4200)
    schweb = np.sin(2 * np.pi * np.cumsum(900 + 420 * (verlauf(z, s, (1, 2, 3)) - .5)) / R)
    x += .05 * schweb * verlauf(z, s, (2, 5)) ** 3
    fern = np.zeros(len(t))
    for wann in (2.2, 7.4, 11.0):
        w = wann
        for _ in range(int(z(5, 9))):
            y = silbe(z, z(110, 140), z.wahl("aeouö"), z(.1, .18))
            lege(fern, y, w, .8)
            w += z(.14, .24)
    x += .16 * band(fern, 500, 2300, .4) * (1 + .4 * zittern(z, len(t), 4, 14))
    return np.tanh(x * 1.6)


def fenstermusik_schleife(z):
    """Ein langsamer Walzer von einer alten Platte, durch ein Fenster gehört."""
    viertel, takte = .5, 16
    s = viertel * 3 * takte
    x = leer(s)
    namen = ("C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B")

    def note(halb):                                                  # halbe Töne über dem Kammerton
        midi = 69 + halb
        return f"{namen[midi % 12]}{midi // 12 - 1}"
    bass = [-24, -17, -19, -12, -16, -9, -17, -17, -24, -17, -19, -12, -16, -17, -24, -24]
    drei = {-24: (-12, -9), -17: (-10, -5), -19: (-7, -4), -12: (-9, -5), -16: (-9, -5), -9: (-5, 0)}
    melodie = [(7, 3), (5, 2), (3, 1), (8, 3), (7, 3), (3, 2), (5, 1), (7, 3), (2, 3), (-2, 3),
               (7, 3), (5, 2), (3, 1), (8, 3), (12, 3), (10, 2), (8, 1), (7, 2), (2, 1), (3, 3), (3, 3)]
    for i, b in enumerate(bass):
        streuen(x, klavier(z, note(b), 1.4, .55), i * 3 * viertel)
        for q in (1, 2):
            for h in drei[b]:
                streuen(x, klavier(z, note(h), .4, .3), (i * 3 + q) * viertel + z(-.012, .012), .7)
    wann = 0
    for h, d in melodie:
        streuen(x, klavier(z, note(h - 12), min(2.4, d * viertel + .4), .75), wann * viertel + z(-.01, .014))
        wann += d
    x = raum(leiern(x, z, 2.2), z, .9, .4, hoch=2600).mean(axis=0)
    platte_ = .05 * band(knacken(z, s, 7, 900, 5000), 500, 3000) + .012 * norm(band(z.rausch(s), 300, 2600, .6))
    return band(norm(x), 170, 1500, .5) + platte_


# Name: (Funktion, Fassungen, Spitze). Die Spitzen sind so gewählt, dass alles gleich laut ist wie vorher.
KURZ = {
    "ente": (ente, 4, .44), "reiher": (reiher, 3, .56), "frosch": (frosch, 3, .48), "frosch_ruf": (frosch_ruf, 1, .36),
    "miau1": (miau1, 1, .52), "miau2": (miau2, 1, .51), "kraehe": (kraehe, 4, .42), "moewe": (moewe, 2, .73), "kauz": (kauz, 2, .47),
    "murmeltier": (murmeltier, 3, .65), "ziege": (ziege, 4, .46), "wiehern": (wiehern, 2, .62), "schnauben": (schnauben, 2, .77),
    "bellen_tief": (bellen_tief, 5, .65), "bellen_hell": (bellen_hell, 5, .55), "bellen_jung": (bellen_jung, 4, .51), "knurren": (knurren, 3, .50),
    "winseln": (winseln, 3, .27), "raufen": (raufen, 2, .45), "schmatzen": (schmatzen, 2, .20), "vogel": (vogel, 3, .42), "piep": (piep, 2, .31),
    "vogel_ruft": (vogel_ruft, 2, .84), "morgen": (morgen, 1, .46),
    "stimme_tief": (stimme(104, 1.0), 8, .31), "stimme_mittel": (stimme(148, 1.05), 8, .36), "stimme_hoch": (stimme(205, 1.14), 8, .33),
    "stimme_kind": (stimme(285, 1.3), 8, .31), "verrueckter_schrei": (verrueckter_schrei, 3, .59), "verrueckter_lachen": (verrueckter_lachen, 3, .46),
    "pfiff": (pfiff, 1, .33), "pusten": (pusten, 2, .31),
    "katzenglocke": (katzenglocke, 4, .34), "gloeckchen": (gloeckchen, 1, .18), "klingel": (klingel, 1, .37), "fahrradklingel": (fahrradklingel, 1, .42),
    "stadt_glocke": (stadt_glocke, 1, .35), "glocke_fern": (glocke_fern, 1, .45), "blech": (blech, 4, .77), "deckel": (deckel, 2, .30), "platte": (platte, 1, .53),
    "rohr": (rohr, 2, .38), "tor": (tor, 1, .54), "bremse": (bremse, 1, .89), "aufprall_blech": (aufprall_blech, 1, .92), "schluessel": (schluessel, 2, .33),
    "uhr": (uhr, 3, .41), "auswahl": (auswahl, 1, .37), "gewaehlt": (gewaehlt, 1, .24), "schilfrohr": (schilfrohr, 1, .65), "schimmern": (schimmern, 2, .31),
    "ball": (ball, 3, .59), "automat": (automat, 1, .36), "klappe": (klappe, 2, .45), "karren": (karren, 3, .22), "speiche": (speiche, 3, .26),
    "blinker": (blinker, 1, .33), "schalter": (schalter, 1, .83), "lampe_an": (lampe_an, 1, .54), "seil": (seil, 2, .82), "schwung": (schwung, 3, .70),
    "stoss": (stoss, 2, .85), "aufprall": (aufprall, 1, .92),
    "fallen": (fallen, 1, .5), "faden_dehnen": (faden_dehnen, 1, .55), "faden_riss": (faden_riss, 1, .85), "faden_summen_schleife": (faden_summen_schleife, 1, .3),
    "feuer_schleife": (feuer_schleife, 1, .31), "feuer_an": (feuer_an, 1, .42), "koecheln_schleife": (koecheln_schleife, 1, .32), "bach_schleife": (bach_schleife, 1, .39),
    "wasser": (wasser, 1, .39), "boe": (boe, 2, .73), "donner1": (lambda z: donner(z, True), 1, .92), "donner2": (lambda z: donner(z, False), 1, .42),
    "dampf": (dampf, 1, .42), "funken": (funken, 2, .92), "knistern": (knistern, 2, .26), "radio_schleife": (radio_schleife, 1, .16),
    "fenstermusik_schleife": (fenstermusik_schleife, 1, .45),
}


def eins(name):
    f, fassungen, spitze = KURZ[name]
    for k in range(1, fassungen + 1):
        voll = name if k == 1 else f"{name}_{k}"
        if darf(SOUNDS / f"{voll}.wav"):
            wav(voll, f(Zufall(voll)), spitze)


if __name__ == "__main__":
    with ProcessPoolExecutor(4) as p:
        list(p.map(eins, KURZ))
