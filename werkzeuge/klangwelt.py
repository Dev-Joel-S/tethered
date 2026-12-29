"""Umgebungen, Schritte, Stimmen und alles, was sich wiederholt und deshalb mehrere Fassungen braucht.

Umgebungen sind lange, nahtlose Stereoschleifen aus Schichten: Luft, ein ferner Grund und einzelne Ereignisse
links und rechts. Heißen Dateien name, name_2, name_3, nimmt das Spiel jedes Mal eine andere.
Aufruf:  python3 klangwelt.py  oder  python3 klangwelt.py --neu wald_schleife
"""
from concurrent.futures import ProcessPoolExecutor

from klangbau import *

# ---------------------------------------------------------------- Ereignisse


def luft(z, s, tief, hoch, wellen=(1, 2, 3, 5, 8), ruhe=.35):
    """Wind in Stereo: Dieselbe Böe kommt links ein wenig früher an als rechts."""
    b = ruhe + (1 - ruhe) * verlauf(z, s, wellen)
    spaeter = np.roll(b, int(R * .5))
    return np.stack([norm(band(z.rausch(s), tief, hoch, .7)) * b, norm(band(z.rausch(s), tief, hoch, .7)) * spaeter])


def blaetter(z, s, hell=1.0):
    """Laub im Wind: Das Rauschen wird heller, wenn die Böe stärker wird."""
    b = verlauf(z, s, (2, 3, 5, 7, 11))
    return np.stack([norm(band(z.rausch(s), 500, 1800, .7)) * b * .6 + norm(band(z.rausch(s), 1800, 6500, .7)) * b ** 2.4 * .5 * hell for _ in (0, 1)])


def ton_weg(f0, form, s):
    """Sinus, dessen Höhe dem Verlauf form folgt."""
    return np.sin(2 * np.pi * np.cumsum(f0 * form) / R)


def amsel(z):
    """Ein paar geflötete Töne und ein Zwitschern am Ende."""
    s = z(1.4, 2.4)
    x = np.zeros(int(R * s))
    t0 = 0.0
    for _ in range(int(z(3, 6))):
        d = z(.12, .3)
        t = zeit(d)
        f = z(1700, 2700) * (1 + z(-.16, .16) * t / d + .012 * np.sin(2 * np.pi * z(18, 30) * t))
        y = np.sin(2 * np.pi * np.cumsum(f) / R) * np.sin(np.pi * t / d) ** .8
        i = int(t0 * R)
        m = min(len(y), len(x) - i)
        if m > 0:
            x[i:i + m] += y[:m]
        t0 += d + z(.02, .1)
    d = .3
    t = zeit(d)
    i = min(int(t0 * R), len(x) - len(t))
    x[i:i + len(t)] += .5 * np.sin(2 * np.pi * np.cumsum(3900 + 900 * np.sin(2 * np.pi * 22 * t)) / R) * np.sin(np.pi * t / d)
    return x


def spatz(z):
    x = np.zeros(int(R * 1.2))
    for k in range(int(z(2, 6))):
        d = z(.05, .09)
        t = zeit(d)
        y = np.sin(2 * np.pi * np.cumsum(z(3200, 4300) + 900 * np.sin(np.pi * t / d)) / R) * np.sin(np.pi * t / d) ** 1.4
        i = int((k * z(.14, .22)) * R)
        x[i:i + len(y)] += y[:len(x) - i] * z(.6, 1)
    return x


def kraehe_fern(z):
    x = np.zeros(int(R * 2.2))
    for k in range(int(z(2, 5))):
        d = z(.18, .3)
        t = zeit(d)
        f = z(470, 560) * (1 - .22 * t / d)
        ph = np.cumsum(f) / R
        y = band(2 * (ph % 1) - 1, 600, 2300) * (1 + .9 * np.sign(np.sin(2 * np.pi * 71 * t))) * np.sin(np.pi * t / d) ** .7
        i = int(k * z(.36, .46) * R)
        m = min(len(y), len(x) - i)
        x[i:i + m] += y[:m]
    return norm(band(x, 300, 1900, .5))


def kauz(z):
    """Hu, und nach einer Pause hu-hu-huuu."""
    x = np.zeros(int(R * 4.2))
    for wann, d in ((0, .55), (1.9, .12), (2.1, .14), (2.34, 1.3)):
        t = zeit(d)
        f = 760 * (1 + .05 * np.sin(np.pi * t / d)) * (1 + (.012 * np.sin(2 * np.pi * 9 * t) if d > 1 else 0))
        y = np.sin(2 * np.pi * np.cumsum(f) / R) * np.sin(np.pi * t / d) ** .6
        x[int(wann * R):int(wann * R) + len(y)] += y
    return x


def tropfen(z, tief=700, hoch=2100):
    t = zeit(.3)
    f = z(tief, hoch)
    y = np.sin(2 * np.pi * (f * t + f * z(.6, 1.6) * t ** 2)) * huelle(len(t), .0015, z(.02, .06))
    n = int(R * .02)
    y[:n] += norm(band(z.z.standard_normal(n), 1200, 6000)) * huelle(n, .0005, .003) * .4
    return y


def holz(z, s=.9, f=170, tempo=22):
    """Ein Balken arbeitet: viele kleine Rucke, die durch das Holz klingen."""
    n = int(R * s)
    x = np.zeros(n)
    t = 0.0
    while t < s:
        x[min(n - 1, int(t * R))] = z(.3, 1) * np.sin(np.pi * t / s) ** .7
        t += 1 / (tempo * z(.4, 1.8) * (.5 + t / s))
    y = np.zeros(n)
    for m, a in ((1, 1), (2.3, .7), (3.9, .45), (6.1, .3), (9.4, .18)):
        fm = f * m * z(.94, 1.06)
        ir = np.sin(2 * np.pi * fm * zeit(.09)) * np.exp(-zeit(.09) * (38 + fm * .02))
        y += np.convolve(x, ir)[:n] * a
    return norm(y)


def metall(z, s, f, scharf=1.0):
    t = zeit(s)
    return norm(sum(a * np.sin(2 * np.pi * f * m * t + z() * 6) * np.exp(-t * (1.6 + m * .9) * scharf)
                    for m, a in ((1, 1), (1.503, .8), (2.09, .7), (2.561, .55), (3.42, .4), (4.83, .3), (6.32, .2))))


def bach_glocke(z, f, s):
    t = zeit(s)
    return sum(a * np.sin(2 * np.pi * f * m * t) * np.exp(-t * d) for m, a, d in ((.5, .5, .5), (1, 1, .8), (1.19, .5, 1.1), (1.5, .3, 1.5), (2, .5, 1.8), (2.74, .2, 3)))


FORMANTEN = {"a": (760, 1250, 2500), "e": (460, 1900, 2600), "o": (440, 850, 2450), "u": (320, 760, 2300), "m": (240, 1000, 2200), "ö": (420, 1500, 2300)}


def silbe(z, f0, laut, d, hauch=.06, rau=0.0):
    """Eine Silbe ohne Sinn: Stimmlippen durch den Mundraum."""
    t = zeit(d)
    f = f0 * (1 + .06 * np.sin(np.pi * t / d) - .08 * t / d) * (1 + .006 * np.sin(2 * np.pi * 5.5 * t))
    ph = np.cumsum(f) / R % 1
    puls = np.where(ph < .6, np.sin(np.pi * ph / .6) ** 2, 0) - .3
    puls = np.diff(puls, prepend=0) * (1 + rau * z.z.standard_normal(len(t)))
    puls = puls / (np.abs(puls).max() + 1e-9) + hauch * z.z.standard_normal(len(t))
    f1, f2, f3 = FORMANTEN[laut]
    streck = 1 + max(0, (f0 - 130)) / 900
    y = band(puls, f1 * streck * .82, f1 * streck * 1.2, .25) + .5 * band(puls, f2 * streck * .9, f2 * streck * 1.1, .2) + .18 * band(puls, f3 * streck * .92, f3 * streck * 1.1, .2) + .25 * band(puls, 90, 320, .4)
    return norm(y) * np.minimum(1, t / .012) * np.sin(np.pi * np.clip(t / d, 0, 1) ** .7) ** .6


def gerede(z, s, f0):
    """Jemand redet in einem anderen Zimmer. Man versteht kein Wort."""
    x = np.zeros(int(R * s))
    t = 0.0
    while t < s - .4:
        for _ in range(int(z(2, 7))):
            d = z(.09, .2)
            y = silbe(z, f0 * z(.88, 1.14), z.wahl("aeouö"), d)
            i = int(t * R)
            if i + len(y) > len(x):
                break
            x[i:i + len(y)] += y * z(.5, 1)
            t += d * z(.85, 1.15)
        t += z(.25, 1.2)
    return x


# ---------------------------------------------------------------- Umgebungen


def aufbruch_schleife(z):
    """Die Stadt am Morgen. Niemand ist zu sehen, aber hinter den Fenstern ist schon jemand wach."""
    s = 44.0
    x = luft(z, s, 160, 700) * .16 + luft(z, s, 70, 210, (1, 2)) * .22
    fern = leer(s)
    for _ in range(9):
        streuen(fern, band(gerede(z, z(1.6, 4), z(100, 230)), 200, 1300, .5), z(0, s), z(.05, .12), z(-.9, .9))
    for _ in range(10):                                              # Geschirr
        streuen(fern, metall(z, .35, z(1500, 2900), 4) * .5, z(0, s), z(.02, .05), z(-.9, .9))
    for k in range(3):                                               # ein Karren auf dem Pflaster, zwei Straßen weiter
        d = 6.0
        rad = sum(np.roll(np.pad(holz(z, .12, 210, 60), (0, int(R * d) - int(R * .12))), int(R * (.1 + i * .21))) * z(.4, 1) for i in range(27))
        streuen(fern, band(rad, 120, 1100, .5) * np.sin(np.pi * zeit(d) / d) ** 2, 4 + k * 14, .08, (-.7, .6, -.2)[k])
    for k in range(7):                                               # jemand fegt
        t = zeit(.7)
        streuen(fern, norm(band(z.rausch(.7), 1200, 5200, .5)) * np.sin(np.pi * t / .7) ** 2, 24 + k * 1.05, .04, .5)
    for _ in range(15):
        streuen(x, spatz(z), z(0, s), z(.03, .1), z(-1, 1))
    for _ in range(5):
        streuen(fern, amsel(z), z(0, s), z(.05, .1), z(-.8, .8))
    return x + raum(fern, z, 1.6, .8, hoch=4200), -31


def wald_schleife(z):
    s = 48.0
    x = luft(z, s, 110, 420) * .5 + blaetter(z, s) * .5
    fern = leer(s)
    for _ in range(7):
        streuen(fern, holz(z, z(.7, 1.6), z(95, 190), z(9, 20)), z(0, s), z(.1, .24), z(-.9, .9))
    for _ in range(2):
        streuen(fern, kauz(z), z(0, s), .09, z(-.8, .8))
    for _ in range(3):
        streuen(fern, kraehe_fern(z), z(0, s), .07, z(-.9, .9))
    for _ in range(18):                                              # etwas knackt im Unterholz
        n = int(R * .05)
        streuen(fern, norm(band(z.z.standard_normal(n), 700, 4200) * huelle(n, .0008, .006)), z(0, s), z(.03, .12), z(-1, 1))
    return x + raum(fern, z, 2.4, .8, hoch=3600), -28


def klippe_schleife(z):
    s = 34.0
    x = luft(z, s, 90, 380) * .8 + luft(z, s, 380, 1300, (3, 5, 8, 13)) * .35
    b = verlauf(z, s, (2, 5, 9)) ** 3
    for k, f in ((0, 610), (1, 655)):                                # es pfeift an der Kante
        x[k] += norm(band(z.rausch(s), f * .97, f * 1.03, .05)) * np.roll(b, int(R * k)) * .16
    fern = leer(s)
    for _ in range(3):
        streuen(fern, kraehe_fern(z), z(0, s), .06, z(-.9, .9))
    return x + raum(fern, z, 3.5, .9), -26


def wind_schleife(z):
    s = 36.0
    x = luft(z, s, 120, 520) * .8 + luft(z, s, 520, 1600, (3, 5, 7, 11)) * .16
    return x, -29


def leere_schleife(z):
    """Kein Wind, keine Wände. Man hört nur, dass da Platz ist."""
    s = 48.0
    x = luft(z, s, 60, 190, (1, 2, 3)) * .7 + luft(z, s, 1900, 5200, (2, 3, 5)) * .035
    fern = leer(s)
    for note in ("A1", "E2", "A2", "Bb2"):
        streuen(fern, np.roll(flaeche(z, [note], s, hell=200, an=10, aus=10), int(R * z(0, s)), axis=1), 0, .5)
    for _ in range(6):
        t = zeit(5.0)
        f = z(180, 420)
        streuen(fern, np.sin(2 * np.pi * np.cumsum(f * (1 - .12 * t / 5)) / R) * np.sin(np.pi * t / 5) ** 2, z(0, s), .035, z(-1, 1))
    return x + raum(fern, z, 7.0, .9, hoch=3000), -31


def verfall_schleife(z):
    s = 48.0
    x = luft(z, s, 110, 420) * .5 + luft(z, s, 420, 1500, (3, 5, 8)) * .14
    t = zeit(s)
    summen = sum(np.sin(2 * np.pi * round(f * s) / s * t) * a for f, a in ((50, .6), (100, 1), (150, .3), (200, .4), (300, .12))) * (.6 + .4 * verlauf(z, s, (1, 3)))
    x += np.stack([summen, np.roll(summen, int(R * .003))]) * .045
    fern = leer(s)
    for _ in range(9):                                               # Blech, das im Wind schlägt
        w, seite, f = z(0, s), z(-.9, .9), z(150, 330)
        for k in range(int(z(1, 4))):
            streuen(fern, metall(z, 1.3, f * z(.99, 1.01), 2.2) * .5 + holz(z, 1.3, 240, 14) * .15, w + k * z(.3, .8), z(.04, .13), seite)
    for _ in range(26):
        streuen(fern, tropfen(z, 800, 2400), z(0, s), z(.03, .12), z(-1, 1))
    for _ in range(3):
        streuen(fern, kraehe_fern(z), z(0, s), .08, z(-.9, .9))
    for _ in range(2):                                               # ein Tor, das keiner mehr zumacht
        d = 1.8
        tt = zeit(d)
        f = 430 + 160 * np.sin(np.pi * tt / d) + 14 * np.sin(2 * np.pi * 11 * tt)
        y = np.sin(2 * np.pi * np.cumsum(f) / R) + .5 * np.sin(2 * np.pi * np.cumsum(f * 2.7) / R)
        streuen(fern, y * np.sin(np.pi * tt / d) ** 1.5 * (.6 + .4 * np.sin(2 * np.pi * 29 * tt)), z(0, s), .05, z(-.9, .9))
    return x + raum(fern, z, 2.2, .7, hoch=4200), -28


def haeuser_schleife(z):
    """Eine Straße, in der niemand mehr wohnt. Der Wind geht durch die offenen Fenster."""
    s = 48.0
    x = luft(z, s, 90, 340) * .5
    for f, a in ((290, .13), (438, .09), (585, .05)):                # die Häuser pfeifen, jedes in seinem Ton
        b = verlauf(z, s, (2, 3, 7)) ** 2.5
        y = norm(band(z.rausch(s), f * .975, f * 1.025, .06)) * b
        seite = z(.2, .8)
        x += np.stack([y * (1 - seite), y * seite]) * a * 2
    fern = leer(s)
    for _ in range(8):
        streuen(fern, holz(z, z(.8, 1.9), z(130, 300), z(7, 16)), z(0, s), z(.06, .2), z(-.9, .9))
    for _ in range(4):                                               # ein Fensterladen schlägt
        w, seite = z(0, s), z(-.9, .9)
        for k in range(int(z(1, 4))):
            n = int(R * .3)
            streuen(fern, norm(band(z.z.standard_normal(n), 90, 700) * huelle(n, .002, .035)), w + k * z(.5, 1.2), z(.05, .14), seite)
    return x + raum(fern, z, 2.8, .8, hoch=3400), -29


def stadt_schleife(z):
    """Die Stadt am Abend. Alles ist gleichmäßig: das Gemurmel, die Schritte, das Summen der Lampen."""
    s = 48.0
    t = zeit(s)
    x = luft(z, s, 130, 520, (1, 2)) * .22
    summen = sum(np.sin(2 * np.pi * round(f * s) / s * t + k) * a for k, (f, a) in enumerate(((98, 1), (196, .5), (294, .2), (392, .14))))
    x += np.stack([summen, np.roll(summen, int(R * .001))]) * .05
    fern = leer(s)
    for i in range(22):
        streuen(fern, band(gerede(z, z(1.6, 4.5), z(95, 220)), 220, 1500, .5), i * s / 22 + z(0, 1), z(.05, .13), z(-1, 1))
    schritt = [norm(band(z.rausch(.12), 260, 1500) * huelle(int(R * .12), .002, .014)) for _ in range(4)]
    for w, takt, seite, laut in ((2, .5, -.7, .03), (17, .5, .6, .035), (31, .5, -.2, .028)):   # alle im selben Takt
        for k in range(22):
            streuen(fern, schritt[k % 4], w + k * takt, laut * np.sin(np.pi * (k + 1) / 24), seite + .02 * k)
    for _ in range(7):
        streuen(fern, metall(z, .35, z(1500, 2800), 4) * .5, z(0, s), z(.02, .04), z(-.9, .9))
    return x + raum(fern, z, 1.7, .7, hoch=4000), -28


def neubau_schleife(z):
    s = 50.0
    x = luft(z, s, 70, 300, (1, 2, 3)) * .45 + luft(z, s, 300, 1000, (2, 5)) * .06
    fern = leer(s)
    for _ in range(5):                                               # die Last am Kran, ein Seil, eine Plane
        streuen(fern, metall(z, 2.6, z(110, 180), .8) * bogen(int(R * 2.6), .3, 1.6), z(0, s), z(.04, .09), z(-.9, .9))
    for _ in range(5):
        b = z(.4, .9)
        streuen(fern, norm(band(z.rausch(b), 300, 2600, .5)) * np.sin(np.pi * zeit(b) / b) ** 3, z(0, s), z(.03, .07), z(-.9, .9))
    for _ in range(8):
        streuen(fern, tropfen(z, 900, 2600), z(0, s), z(.03, .08), z(-1, 1))
    return x + raum(fern, z, 4.0, .85, hoch=5200), -30


def lerche(z):
    d = z(1.2, 2.8)
    t = zeit(d)
    takt = z(11, 17)
    f = z(2900, 3900) + 420 * np.sin(2 * np.pi * takt * t) * np.sin(2 * np.pi * takt * .37 * t) + 260 * np.sin(2 * np.pi * takt * .11 * t)
    return np.sin(2 * np.pi * np.cumsum(f) / R) * np.abs(np.sin(np.pi * takt * t)) ** .8 * np.sin(np.pi * t / d) ** .7


def land_schleife(z):
    s = 52.0
    x = luft(z, s, 110, 480) * .42
    b = verlauf(z, s, (2, 3, 5, 9))
    for k in (0, 1):                                                 # das Gras wogt von links nach rechts
        x[k] += norm(band(z.rausch(s), 1100, 5600, .7)) * np.roll(b, int(R * 1.4 * k)) ** 1.8 * .24
    fern = leer(s)
    for _ in range(12):
        streuen(fern, lerche(z), z(0, s), z(.02, .07), z(-1, 1))
    for _ in range(9):                                               # Grashüpfer
        d = z(.5, 1.3)
        t = zeit(d)
        streuen(fern, norm(band(z.rausch(d), 4300, 7800, .4)) * (np.sin(2 * np.pi * 17 * t) > 0) * np.sin(np.pi * t / d), z(0, s), z(.01, .03), z(-1, 1))
    for _ in range(3):                                               # eine Hummel fliegt vorbei
        d = 3.2
        t = zeit(d)
        ph = np.cumsum(170 + 12 * np.sin(2 * np.pi * .9 * t) + 5 * np.sin(2 * np.pi * 6 * t)) / R
        y = band(2 * (ph % 1) - 1, 140, 1100, .5) * np.sin(np.pi * t / d) ** 3
        u = t / d
        streuen(fern, np.stack([y * np.cos(u * np.pi / 2), y * np.sin(u * np.pi / 2)]), z(0, s), .05)
    return x + raum(fern, z, 1.4, .35), -27


def see_schleife(z):
    s = 46.0
    x = luft(z, s, 90, 360, (1, 2, 3)) * .2
    for f, takt, a, seite in ((4150, 2.1, .1, .2), (4480, 2.6, .06, .8), (3900, 1.7, .05, .5), (4310, 2.3, .04, .05)):
        t = zeit(s)
        an = np.clip(np.sin(2 * np.pi * round(takt * s) / s * t) * 3 - 1.2, 0, 1)
        y = np.sin(2 * np.pi * f * t) * (.5 + .5 * np.sin(2 * np.pi * round(38 * s) / s * t)) * an * (.5 + .5 * verlauf(z, s, (1, 2, 5)))
        x += np.stack([y * (1 - seite), y * seite]) * a * .8
    fern = leer(s)
    for _ in range(24):                                              # Wasser am Ufer
        d = z(.6, 1.5)
        streuen(fern, norm(band(z.rausch(d), 220, 1000, .5)) * np.sin(np.pi * (zeit(d) / d) ** .7) ** 2, z(0, s), z(.05, .14), z(-.8, .8))
    for _ in range(16):
        streuen(fern, tropfen(z, 380, 900), z(0, s), z(.03, .09), z(-.8, .8))
    streuen(fern, kauz(z), 21, .05, -.7)
    return x + raum(fern, z, 2.2, .4), -30


def regenschicht(z, s, viele, tief, hoch, laut):
    x = leer(s)
    for _ in range(viele):
        d = z(.008, .035)
        n = int(R * d)
        y = np.sin(2 * np.pi * z(tief, hoch) * zeit(d))[:n] * huelle(n, .0008, d * .3) + .5 * norm(band(z.z.standard_normal(n), 1500, 7000)) * huelle(n, .0005, .002)
        streuen(x, y, z(0, s), laut * z(.2, 1) ** 2, z(-1, 1))
    return x


def regen_schleife(z):
    s = 34.0
    x = np.stack([norm(band(z.rausch(s), 900, 8500, .7)) for _ in (0, 1)]) * (.8 + .2 * verlauf(z, s)) * .4 + luft(z, s, 120, 600) * .22
    return x + regenschicht(z, s, 700, 900, 3200, .34), -28


def waldregen_schleife(z):
    s = 40.0
    x = np.stack([norm(band(z.rausch(s), 450, 4600, .7)) for _ in (0, 1)]) * (.72 + .28 * verlauf(z, s)) * .34 + luft(z, s, 90, 380) * .24
    x = x + regenschicht(z, s, 620, 420, 1700, .42)
    fern = leer(s)
    for _ in range(4):
        streuen(fern, holz(z, z(.7, 1.4), z(90, 170), 12), z(0, s), .14, z(-.9, .9))
    for _ in range(2):                                               # sehr weit weg
        t = zeit(5)
        streuen(fern, norm(band(z.rausch(5), 28, 130, .5)) * np.exp(-t * .8) * np.minimum(1, t / .9), z(0, s), .22, z(-.5, .5))
    return x + raum(fern, z, 2.6, .8, hoch=3000), -28


def tropfen_schleife(z):
    """Wasser läuft durch die Decke, in immer dieselbe Pfütze."""
    s = 14.0
    x = leer(s)
    for _ in range(74):
        streuen(x, tropfen(z, 500, 1500), z(0, s), z(.2, 1) ** 1.6 * .5)
    for _ in range(16):
        streuen(x, tropfen(z, 240, 480), z(0, s), z(.3, .7))
    rinnt = norm(band(z.rausch(s), 1400, 6000, .6)) * (.5 + .5 * verlauf(z, s, (3, 5, 9))) * .06
    y = raum(x, z, 1.1, .45, hoch=4200).mean(axis=0) + rinnt
    return y[None], -28


def haus_schleife(z):
    """Ein leeres Haus von innen: Balken, Zugluft und etwas, das in der Wand rieselt."""
    s = 38.0
    x = luft(z, s, 80, 260, (1, 2, 3)) * .3
    b = verlauf(z, s, (2, 5)) ** 3
    x += np.stack([norm(band(z.rausch(s), 340, 372, .06)) * b, norm(band(z.rausch(s), 350, 382, .06)) * np.roll(b, R)]) * .1
    fern = leer(s)
    for _ in range(10):
        streuen(fern, holz(z, z(.5, 1.8), z(110, 260), z(6, 15)), z(0, s), z(.08, .3), z(-.9, .9))
    for _ in range(5):
        n = int(R * .25)
        streuen(fern, norm(band(z.z.standard_normal(n), 60, 260) * huelle(n, .004, .04)), z(0, s), z(.05, .16), z(-.9, .9))
    for _ in range(6):
        d = z(.5, 1.4)
        korn = z.rausch(d) * (z.z.random(int(R * d)) > .992)
        streuen(fern, norm(band(korn, 1200, 5200)) * np.sin(np.pi * zeit(d) / d), z(0, s), z(.03, .08), z(-.9, .9))
    return (x + raum(fern, z, 1.3, .7, hoch=3600)).mean(axis=0)[None], -29


def spannung_schleife(z):
    """Mehr im Bauch als im Ohr."""
    s = 24.0
    t = zeit(s)
    x = np.stack([sum(np.sin(2 * np.pi * round(f * d * s) / s * t + k) * (.5 + .5 * verlauf(z, s, (1, 2, 3))) for k, f in enumerate((41.2, 43.7, 61.7, 82.6, 87.3))) for d in (1, 1.004)]) * .2
    x += luft(z, s, 55, 170, (3, 5)) * .25
    for k in range(20):                                              # ein Puls, der nicht seiner sein muss
        for d, laut in ((0, 1), (.27, .55)):
            tt = zeit(.4)
            streuen(x, np.sin(2 * np.pi * np.cumsum(44 + 46 * np.exp(-tt * 34)) / R) * huelle(len(tt), .005, .07), k * 1.2 + d, laut * .8)
    return x, -38


def gefahr_schleife(z):
    """Die obere Hälfte davon: dünne Saiten, viel zu nah beieinander."""
    s = 26.0
    x = leer(s)
    for note in ("E5", "F5", "F#5", "B4", "C5"):
        t = zeit(s)
        f = hz(note)
        for seite in (0, 1):
            b = verlauf(z, s, (2, 3, 5, 7))
            zitter = .55 + .45 * np.sin(2 * np.pi * round(z(8, 12) * s) / s * t + z() * 6)
            y = sum(np.sin(2 * np.pi * round(f * k * s) / s * t + z() * 6 + .5 * np.sin(2 * np.pi * round(5.1 * s) / s * t)) / k ** 1.3 for k in (1, 2, 3, 4))
            x[seite] += y * b ** 1.5 * zitter * .12
    x += luft(z, s, 1800, 4200, (3, 7)) * .05
    return raum(x, z, 3.0, .6, hoch=6000), -31


UMGEBUNGEN = [aufbruch_schleife, wald_schleife, klippe_schleife, wind_schleife, leere_schleife, verfall_schleife, haeuser_schleife, stadt_schleife,
              neubau_schleife, land_schleife, see_schleife, regen_schleife, waldregen_schleife, tropfen_schleife, haus_schleife, spannung_schleife, gefahr_schleife]

# ---------------------------------------------------------------- Kurze Töne mit mehreren Fassungen


def stoffe(z, s, laut=.05):
    """Der Mantel bewegt sich mit."""
    t = zeit(s)
    return norm(band(z.rausch(s), 700, 3200, .7)) * np.sin(np.pi * np.clip(t / s, 0, 1)) ** 2 * laut


def tritt(z, s, ferse, ballen, abstand=.055):
    """Erst die Ferse, dann der Ballen."""
    x = stoffe(z, s, z(.03, .07))
    for wann, (tief, hoch, ab, laut) in ((0, ferse), (abstand * z(.8, 1.3), ballen)):
        n = int(R * (s - wann - .01))
        i = int(wann * R)
        x[i:i + n] += norm(band(z.z.standard_normal(n), tief * z(.88, 1.14), hoch * z(.9, 1.12), .5) * huelle(n, .0025, ab * z(.85, 1.2))) * laut
    return x


def schritt_stein(z):
    x = tritt(z, .22, (170, 700, .012, .8), (500, 2100, .009, .5))
    n = int(R * .06)
    x[int(R * .05):int(R * .05) + n] += norm(band(z.z.standard_normal(n), 2600, 6500) * huelle(n, .004, .012)) * .14
    return x


def schritt_erde(z):
    return tritt(z, .26, (60, 260, .03, 1), (110, 620, .022, .5), .07)


def schritt_gras(z):
    t = zeit(.42)
    return tritt(z, .42, (60, 300, .03, .7), (160, 700, .03, .3), .08) + norm(band(z.rausch(.42), 1400, 6200, .6)) * np.sin(np.pi * np.clip(t / z(.26, .4), 0, 1)) ** 2 * .42


def koerner(z, s, dicht, tief, hoch, form):
    n = int(R * s)
    x = np.zeros(n)
    t = 0.0
    while t < s - .02:
        d = z(.002, .008)
        m = int(R * .012)
        i = int(t * R)
        y = norm(band(z.z.standard_normal(m), tief * z(.7, 1.2), hoch * z(.7, 1.1), .6) * huelle(m, .0004, d * .4))
        x[i:i + m] += y[:n - i] * z(.2, 1) * form(t / s)
        t += z(.3, 1.7) / dicht
    return x


def schritt_kies(z):
    return tritt(z, .3, (110, 480, .02, .6), (300, 1100, .02, .35), .06) + koerner(z, .3, 190, 900, 6000, lambda u: np.exp(-((u - .16) / .13) ** 2) + .6 * np.exp(-((u - .42) / .16) ** 2)) * .75


def schritt_laub(z):
    return tritt(z, .34, (70, 330, .028, .8), (160, 700, .02, .3), .07) + koerner(z, .34, 150, 1500, 7500, lambda u: np.exp(-((u - .2) / .16) ** 2) + .5 * np.exp(-((u - .55) / .2) ** 2)) * .55


def schritt_holz(z):
    x = tritt(z, .34, (90, 420, .018, .5), (300, 1300, .01, .3))
    t = zeit(.34)
    for wann, laut in ((0, 1), (.055, .5)):                          # die Diele klingt nach
        i = int(wann * R)
        y = sum(np.sin(2 * np.pi * f * z(.94, 1.06) * t) * a * np.exp(-t * d) for f, a, d in ((118, 1, 26), (203, .7, 34), (331, .45, 44), (560, .2, 60)))
        x[i:] += y[:len(x) - i] * laut * .5
    if z() < .5:
        x[int(R * .06):int(R * .06) + int(R * .24)] += holz(z, .24, z(260, 420), 40) * .14
    return x


def knarren_brett(z):
    x = schritt_holz(z)
    y = np.zeros(int(R * .9))
    y[:len(x)] = x * .7
    y += np.roll(np.pad(holz(z, .72, z(190, 300), z(16, 26)), (0, len(y) - int(R * .72))), int(R * .05)) * .8
    return y


def scherben(z):
    s = .7
    x = np.pad(tritt(z, .22, (170, 700, .012, .35), (500, 2100, .009, .2)), (0, int(R * s) - int(R * .22)))
    for _ in range(int(z(14, 22))):
        w, f = z(0, 1) ** 1.8 * .3, z(2100, 7600)
        t = zeit(.2)
        y = sum(np.sin(2 * np.pi * f * m * t + z() * 6) * a for m, a in ((1, 1), (1.52, .5), (2.3, .25)) if f * m < 15000) * huelle(len(t), .0004, z(.008, .05))
        i = int(w * R)
        x[i:i + len(y)] += y * z(.15, 1) * .5
    return x + koerner(z, s, 120, 2500, 9000, lambda u: np.exp(-(u / .2) ** 2)) * .4


def waten(z):
    s = .6
    t = zeit(s)
    x = norm(band(z.rausch(s), 300, 2600, .6)) * huelle(len(t), .02, .1) * .8 + norm(band(z.rausch(s), 90, 340, .5)) * huelle(len(t), .01, .06) * .5
    for _ in range(8):
        y = tropfen(z, 380, 1300)
        i = int(z(.04, .28) * R)
        x[i:i + len(y)] += y[:len(x) - i] * z(.1, .3)
    return x


def schritt_oben(z):
    t = zeit(.45)
    return norm(band(z.rausch(.45), 45, 230, .5)) * huelle(len(t), .005, .06) + holz(z, .45, 150, 24) * .12


def sprung(z):
    t = zeit(.3)
    return stoffe(z, .3, .7) + norm(band(z.rausch(.3), 160, 700)) * huelle(len(t), .004, .03) * .5


def landung(z):
    s = .42
    t = zeit(s)
    x = np.sin(2 * np.pi * np.cumsum(58 + 60 * np.exp(-t * 32)) / R) * huelle(len(t), .003, .055) * .7
    x += norm(band(z.rausch(s), 110, 900)) * huelle(len(t), .002, .035) * .8
    n = int(R * .3)
    x[int(R * .05):int(R * .05) + n] += norm(band(z.z.standard_normal(n), 300, 1500)) * huelle(n, .004, .04) * .3
    return x + stoffe(z, s, .14)


def greifen(z):
    t = zeit(.24)
    return norm(band(z.rausch(.24), 260, 1500)) * huelle(len(t), .006, .03) + stoffe(z, .24, .3)


def ast_knarren(z):
    return holz(z, z(.9, 1.3), z(120, 190), z(14, 26))


def ast_bruch(z):
    s = 1.3
    n = int(R * s)
    x = norm(band(z.rausch(s), 160, 5200) * huelle(n, .0008, .035))
    for _ in range(9):
        i = int(z(.02, .45) * R)
        m = int(R * .16)
        x[i:i + m] += norm(band(z.z.standard_normal(m), 350, 5200) * huelle(m, .0008, .01)) * z(.15, .6)
    x += np.pad(holz(z, .6, 150, 40), (0, n - int(R * .6))) * .4
    t = zeit(s)
    return x + np.sin(2 * np.pi * np.cumsum(62 + 70 * np.exp(-t * 20)) / R) * np.exp(-t * 11) * .6


def holz_splittern(z):
    s = .85
    n = int(R * s)
    x = norm(band(z.rausch(s), 220, 4200) * huelle(n, .001, .04))
    for _ in range(16):
        i = int(z(0, .5) ** 1.3 * R)
        m = int(R * .07)
        x[i:i + m] += norm(band(z.z.standard_normal(m), 500, 6500) * huelle(m, .0005, .006)) * z(.15, .7)
    return x + np.pad(holz(z, .5, 250, 36), (0, n - int(R * .5))) * .35


def blech(z):
    s = 1.4
    n = int(R * s)
    return metall(z, s, z(185, 240), 1.3) + norm(band(z.rausch(s), 500, 6500) * huelle(n, .0008, .02)) * .5


def stein(z):
    n = int(R * .4)
    x = norm(band(z.z.standard_normal(n), 220, 1000) * huelle(n, .0015, .022)) + .5 * norm(band(z.z.standard_normal(n), 1700, 5200) * huelle(n, .0008, .01))
    t = zeit(.4)
    x += sum(np.sin(2 * np.pi * f * z(.95, 1.05) * t) * np.exp(-t * 60) for f in (840, 1370, 2240)) * .16
    m = int(R * .1)
    x[int(R * .12):int(R * .12) + m] += norm(band(z.z.standard_normal(m), 400, 1800) * huelle(m, .001, .012)) * .22
    return x


def glas(z):
    s = 1.0
    x = np.zeros(int(R * s))
    for _ in range(30):
        w, f = z(0, 1) ** 1.8 * .5, z(1900, 8200)
        t = zeit(.3)
        y = (np.sin(2 * np.pi * f * t) + .5 * np.sin(2 * np.pi * f * 1.51 * t + 1)) * huelle(len(t), .0004, z(.01, .07))
        i = int(w * R)
        x[i:i + len(y)] += y * z(.2, 1) * .5
    return x + norm(band(z.rausch(s), 1800, 9000) * huelle(len(x), .0008, .03))


def platsch(z):
    s = .75
    t = zeit(s)
    x = norm(band(z.rausch(s), 350, 4200, .6)) * huelle(len(t), .004, .07) + norm(band(z.rausch(s), 90, 420)) * huelle(len(t), .003, .04) * .6
    for _ in range(9):
        y = tropfen(z, 450, 1700)
        i = int(z(.05, .4) * R)
        x[i:i + len(y)] += y[:len(x) - i] * z(.08, .3)
    return x


def fluegel(z):
    x = np.zeros(int(R * .75))
    for k in range(int(z(4, 7))):
        m = int(R * .075)
        i = int((.01 + k * z(.085, .105)) * R)
        x[i:i + m] += norm(band(z.z.standard_normal(m), 220, 2400, .6) * np.hanning(m))[:len(x) - i] * (1 - k * .11)
    return x


def kraehe(z):
    x = np.zeros(int(R * .85))
    for k in range(2 if z() < .7 else 1):
        d = z(.2, .28)
        t = zeit(d)
        f = z(500, 560) * (1 + .1 * np.sin(np.pi * t / d) - .2 * t / d)
        ph = np.cumsum(f * (1 + .03 * z.z.standard_normal(len(t)))) / R % 1
        roh = (2 * ph - 1) * (1 + .7 * np.sin(2 * np.pi * z(66, 80) * t)) + .3 * z.z.standard_normal(len(t))
        y = band(roh, 850, 1500, .3) + .7 * band(roh, 1900, 2900, .3) + .3 * band(roh, 400, 800)
        i = int(k * z(.3, .36) * R)
        x[i:i + len(y)] += norm(y) * np.sin(np.pi * np.clip(t / d, 0, 1) ** .6) ** .6
    return x


def huf(z):
    n = int(R * .22)
    return norm(band(z.z.standard_normal(n), 50, 240) * huelle(n, .002, .032)) + .3 * norm(band(z.z.standard_normal(n), 380, 1500) * huelle(n, .001, .012))


def tuer_auf(z):
    s = 1.6
    n = int(R * s)
    x = np.zeros(n)
    m = int(R * .06)
    x[:m] = norm(band(z.z.standard_normal(m), 900, 4200) * huelle(m, .0008, .006)) * .5
    x[int(R * .08):] += np.pad(holz(z, 1.35, z(230, 300), 11), (0, n))[:n - int(R * .08)] * .8
    return x + norm(band(z.rausch(s), 70, 300)) * bogen(n, .3, .8) * .12


def tuer_zu(z):
    s = .8
    n = int(R * s)
    x = norm(band(z.rausch(s), 60, 420) * huelle(n, .002, .06)) + .3 * norm(band(z.rausch(s), 500, 2200) * huelle(n, .001, .015))
    m = int(R * .07)
    x[int(R * .07):int(R * .07) + m] += norm(band(z.z.standard_normal(m), 1100, 4800) * huelle(m, .0006, .008)) * .35
    return x


def bell(z, s, tief, hoch, rau, laut):
    """Bellen und Winseln laufen durch denselben Hals."""
    t = zeit(s)
    u = t / s
    f = (tief + (hoch - tief) * np.sin(np.pi * np.clip(u * 1.5, 0, 1)) ** .7) * (1 + .02 * band(z.rausch(s), 15, 80) / .05)
    ph = np.cumsum(f) / R % 1
    roh = (2 * ph - 1) * (1 + rau * norm(band(z.rausch(s), 30, 160))) + .35 * rau * z.z.standard_normal(len(t))
    f1, f2 = laut
    offen = .7 + .3 * np.sin(np.pi * u)
    y = band(roh, f1 * .7, f1 * 1.3, .4) * offen + .55 * band(roh, f2 * .8, f2 * 1.2, .3) + .25 * band(roh, tief * .8, tief * 2, .4)
    return norm(y) * np.minimum(1, t / .008) * np.minimum(1, (s - t) / (s * .6)) ** 1.6


def bellen_tief(z):
    return np.pad(bell(z, z(.24, .32), z(120, 145), z(240, 290), .9, (560, 1200)), (0, 2000))


def bellen_hell(z):
    return np.pad(bell(z, z(.16, .22), z(240, 290), z(470, 560), .6, (900, 1900)), (0, 2000))


def bellen_jung(z):
    return np.pad(bell(z, z(.11, .16), z(390, 450), z(720, 860), .35, (1300, 2700)), (0, 2000))


def knurren(z):
    s = z(1.4, 2.0)
    t = zeit(s)
    f = z(62, 78) * (1 + .1 * np.sin(np.pi * t / s))
    ph = np.cumsum(f * (1 + .05 * norm(band(z.rausch(s), 8, 60)))) / R % 1
    zug = np.exp(-ph * 7)
    roh = (zug - zug.mean()) * (1 + .5 * z.z.standard_normal(len(t)))
    x = band(roh, 90, 420, .5) + .5 * band(roh, 420, 1100, .4) + .12 * band(roh, 1500, 3600, .4)
    return norm(x) * np.sin(np.pi * t / s) ** .6 * (.75 + .25 * np.sin(2 * np.pi * 2.3 * t))


def winseln(z):
    s = z(.55, .9)
    t = zeit(s)
    u = t / s
    f = z(1050, 1350) * (1 - .32 * u ** 1.4 + .05 * np.sin(2 * np.pi * z(6, 9) * t))
    ph = 2 * np.pi * np.cumsum(f) / R
    return (np.sin(ph) + .35 * np.sin(2 * ph) + .1 * np.sin(3 * ph)) * np.sin(np.pi * u) ** 1.1 + .03 * band(z.rausch(s), 1500, 6000)


def stimme(f0):
    def eine(z):
        d = z(.08, .13)
        return np.pad(silbe(z, f0 * z(.95, 1.06), z.wahl("aeouömaeo"), d, .05), (0, 600))
    return eine


def verrueckter_schrei(z):
    s = z(.9, 1.3)
    t = zeit(s)
    u = t / s
    f = z(190, 230) * (1 + .65 * np.sin(np.pi * u ** .7) + .04 * np.sin(2 * np.pi * z(8, 11) * t))
    f = f * (1 + .02 * norm(band(z.rausch(s), 10, 70)))
    ph = np.cumsum(f) / R % 1
    bruch = 1 + .8 * (np.sin(2 * np.pi * np.cumsum(f / 2) / R) > 0) * np.clip(np.sin(np.pi * u) * 1.6 - .8, 0, 1)
    roh = (2 * ph - 1) * bruch + .4 * z.z.standard_normal(len(t))
    x = band(roh, 620, 1050, .3) + .7 * band(roh, 1150, 1700, .3) + .3 * band(roh, 2400, 3400, .3) + .2 * band(roh, 180, 480)
    return norm(x) * np.minimum(1, t / .05) * np.minimum(1, (s - t) / .3) ** 1.3


def verrueckter_atem(z):
    s = z(1.3, 1.7)
    x = np.zeros(int(R * s))
    i = 0
    while i < len(x) - int(R * .3):
        for tief, hoch, d, laut in ((900, 3000, z(.16, .24), .7), (450, 1800, z(.2, .3), 1)):
            m = min(int(R * d), len(x) - i)
            if m < 400:
                break
            x[i:i + m] += norm(band(z.z.standard_normal(m), tief, hoch, .6)) * np.sin(np.pi * np.arange(m) / m) ** 1.5 * laut
            i += int(m * 1.05)
    return x


def verrueckter_lachen(z):
    x = np.zeros(int(R * 1.25))
    t = 0.0
    f = z(150, 185)
    for k in range(int(z(4, 7))):
        d = z(.09, .14)
        y = silbe(z, f * (1.25 - .06 * k), "a" if k % 3 else "e", d, .35, .3)
        i = int(t * R)
        x[i:i + len(y)] += y[:len(x) - i] * (1 - .1 * k)
        t += d + z(.03, .08)
    return x


def jaeger_klick(z):
    """Es horcht, und dabei klickt etwas in seinem Hals."""
    x = np.zeros(int(R * .8))
    t = 0.0
    for k in range(int(z(4, 8))):
        f = z(900, 1300)
        tt = zeit(.05)
        y = (np.sin(2 * np.pi * f * tt) + .6 * np.sin(2 * np.pi * f * 2.6 * tt)) * huelle(len(tt), .0004, .006)
        i = int(t * R)
        x[i:i + len(y)] += y[:len(x) - i] * (.5 + .5 * np.sin(np.pi * (k + 1) / 8))
        t += z(.045, .1) * (1 + .12 * k)
    return x


def jaeger_atem(z):
    """Bevor es springt: Luft durch einen sehr langen, engen Hals."""
    s = .95
    t = zeit(s)
    u = t / s
    y = z.rausch(s)
    x = band(y, 260, 520, .2) * (1 - u) + band(y, 480, 980, .2) * u + .3 * band(y, 1900, 3600, .4) * u ** 2
    return norm(x) * np.sin(np.pi * u ** 1.6) ** .8


def jaeger_faucht(z):
    s = 1.1
    t = zeit(s)
    u = t / s
    roh = z.rausch(s) * (1 + .7 * np.sin(2 * np.pi * np.cumsum(46 - 16 * u) / R))
    return norm(band(roh, 1100, 5600, .5) + .5 * band(roh, 300, 800, .4)) * np.minimum(1, t / .03) * np.exp(-t * 2.6)


def jaeger_wittert(z):
    x = np.zeros(int(R * .9))
    t = 0.0
    for _ in range(int(z(3, 6))):
        d = z(.06, .1)
        m = int(R * d)
        i = int(t * R)
        x[i:i + m] += norm(band(z.z.standard_normal(m), 700, 2800, .5)) * np.hanning(m)
        t += d + z(.03, .1)
    return x


def zischen(z):
    s = 1.8
    t = zeit(s)
    return norm(band(z.rausch(s), 1800, 8500, .6)) * np.minimum(1, t / .015) * np.exp(-t * 2.6) + koerner(z, s, 60, 1500, 7000, lambda u: np.exp(-u * 4)) * .5


def stadt_glocke(z):
    """Dieselbe Glocke überall. Hier steht man fast darunter."""
    x = bach_glocke(z, 174.6, 6.5)
    n = int(R * .05)
    x[:n] += norm(band(z.z.standard_normal(n), 500, 3200) * huelle(n, .0008, .01)) * .35
    return x * np.minimum(1, (6.5 - zeit(6.5)) / 2)


def glocke_fern(z):
    """Und hier kommt sie über die Dächer, mit allem, was dazwischen steht."""
    x = np.zeros((2, int(R * 9)))
    y = bach_glocke(z, 174.6, 6.5)
    x[:, :len(y)] = band(y, 90, 1100, .6) * bogen(len(y), .03, 3.5)
    x = raum(x, z, 4.5, .85, hoch=1600).mean(axis=0)
    return x * np.minimum(1, (9 - zeit(9)) / 3)


def auswahl(z):
    t = zeit(.09)
    return (np.sin(2 * np.pi * 392 * t) + .25 * np.sin(2 * np.pi * 1176 * t)) * huelle(len(t), .003, .016)


def gewaehlt(z):
    t = zeit(.32)
    return (np.sin(2 * np.pi * 294 * t) + .5 * np.sin(2 * np.pi * 440 * t) + .12 * np.sin(2 * np.pi * 882 * t)) * huelle(len(t), .004, .055)


def schluessel(z):
    """Ein kleiner Bund in der Hand."""
    x = np.zeros(int(R * .75))
    for k in range(9):
        ab, t = int(R * (.02 + .05 * k + z(0, .03))), zeit(.16)
        grund = z(2900, 4600)
        y = sum(a * np.sin(2 * np.pi * grund * f * t + z(0, 6)) for f, a in ((1, 1), (1.52, .6), (2.31, .35)))
        y *= huelle(len(t), .0008, z(.012, .04)) * z(.35, 1)
        x[ab:ab + len(y)] += y[:len(x) - ab]
    return band(x + .15 * z.rausch(.75) * huelle(len(x), .05, .12), 900, 9000)


def uhr(z):
    """Ein Tick vom Wecker."""
    t = zeit(.07)
    y = np.sin(2 * np.pi * z(2300, 2500) * t) * huelle(len(t), .0006, .006) + .5 * z.rausch(.07) * huelle(len(t), .0006, .004)
    y[int(R * .018):] += .3 * y[:len(y) - int(R * .018)]
    return band(y, 700, 6500)


def blaettern(z):
    """Eine alte Seite wird umgeschlagen."""
    t = zeit(.34)
    y = band(z.rausch(.34), 1500, 7500) * np.interp(t, [0, .05, .16, .24, .34], [0, .5, .22, 1, 0]) ** 1.3
    for wann in (.05, .11, .22, .26):
        k = int(R * wann * z(.9, 1.1))
        y[k:] += z(.3, .6) * z.rausch(.34)[:len(y) - k] * huelle(len(y) - k, .0008, .007)
    return band(y, 700, 8000)


def klinge(z):
    """Eine dünne Klinge wird zur Seite geschlagen."""
    t = zeit(.55)
    grund = z(1650, 1800)
    y = sum(a * np.sin(2 * np.pi * grund * v * t) * np.exp(-t * d) for v, a, d in ((1, .7, 9), (1.47, .5, 12), (2.09, .4, 16), (2.93, .22, 22)))
    y += 1.4 * z.rausch(.55) * huelle(len(t), .0005, .012)
    return band(y, 500, 8000) * huelle(len(t), .0006, .22)


# Name: (Funktion, Fassungen, Spitze)
KURZ = {
    "schritt_stein": (schritt_stein, 5, .45), "schritt_erde": (schritt_erde, 5, .5), "schritt_gras": (schritt_gras, 5, .42), "schritt_kies": (schritt_kies, 5, .5),
    "schritt_laub": (schritt_laub, 5, .5), "schritt_holz": (schritt_holz, 6, .5), "schritt_oben": (schritt_oben, 3, .6), "waten": (waten, 4, .5),
    "knarren_brett": (knarren_brett, 4, .55), "scherben": (scherben, 5, .5), "sprung": (sprung, 3, .32), "landung": (landung, 4, .6), "greifen": (greifen, 3, .45),
    "ast_knarren": (ast_knarren, 4, .55), "ast_bruch": (ast_bruch, 2, .85), "holz_splittern": (holz_splittern, 3, .7), "blech": (blech, 3, .7), "stein": (stein, 4, .65),
    "glas": (glas, 2, .45), "platsch": (platsch, 3, .48), "fluegel": (fluegel, 3, .36), "kraehe": (kraehe, 4, .32), "kauz": (kauz, 2, .3), "huf": (huf, 4, .6),
    "tuer_auf": (tuer_auf, 2, .4), "tuer_zu": (tuer_zu, 2, .6), "bellen_tief": (bellen_tief, 4, .5), "bellen_hell": (bellen_hell, 4, .5), "bellen_jung": (bellen_jung, 3, .5),
    "knurren": (knurren, 3, .5), "winseln": (winseln, 3, .22), "stimme_tief": (stimme(104), 6, .3), "stimme_mittel": (stimme(150), 6, .3), "stimme_hoch": (stimme(205), 6, .3),
    "stimme_kind": (stimme(290), 6, .3), "verrueckter_schrei": (verrueckter_schrei, 3, .5), "verrueckter_atem": (verrueckter_atem, 3, .5), "verrueckter_lachen": (verrueckter_lachen, 3, .5),
    "jaeger_klick": (jaeger_klick, 4, .5), "jaeger_atem": (jaeger_atem, 3, .5), "jaeger_faucht": (jaeger_faucht, 2, .5), "jaeger_wittert": (jaeger_wittert, 3, .45),
    "zischen": (zischen, 2, .45), "stadt_glocke": (stadt_glocke, 1, .4), "glocke_fern": (glocke_fern, 1, .45), "auswahl": (auswahl, 1, .28), "gewaehlt": (gewaehlt, 1, .28),
    "schluessel": (schluessel, 2, .4), "uhr": (uhr, 2, .35),
    "blaettern": (blaettern, 3, .4), "klinge": (klinge, 3, .45),
}


def eins(was):
    art, name = was
    if art == "umgebung":
        f = globals()[name]
        if darf(SOUNDS / f"{name}.ogg"):
            ogg(name, *f(Zufall(name)), guete=3)
        return
    f, fassungen, spitze = KURZ[name]
    for k in range(1, fassungen + 1):
        voll = name if k == 1 else f"{name}_{k}"
        if darf(SOUNDS / f"{voll}.wav"):
            wav(voll, f(Zufall(voll)), spitze)


if __name__ == "__main__":
    with ProcessPoolExecutor(4) as p:
        list(p.map(eins, [("umgebung", f.__name__) for f in UMGEBUNGEN] + [("kurz", n) for n in KURZ]))
