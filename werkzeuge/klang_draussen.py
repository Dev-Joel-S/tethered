"""Klänge für die Gebiete hinter dem See: Sumpf, versunkene Stadt, Gebirge und Tal.

Die Umgebungen sind drei Minuten lang, damit man nicht merkt, wann sie von vorn anfangen.
Aufruf:  python3 klang_draussen.py  oder  python3 klang_draussen.py --neu sumpf_schleife
"""
from concurrent.futures import ProcessPoolExecutor

from klangbau import *
from klangwelt import amsel, blaetter, kauz, kraehe_fern, lerche, luft, spatz, tropfen, ton_weg

GRUNDTON = 311.1


def pulse(z, f0, s, takt, form, tief, hoch):
    """Ein Tier, das in Stößen ruft: Frösche, Kröten, Grillen."""
    t = zeit(s)
    ph = np.cumsum(f0 * np.ones(len(t))) / R
    y = band(2 * (ph % 1) - 1, tief, hoch, .5)
    stoss = np.clip(np.sin(2 * np.pi * takt * t), 0, 1) ** 1.6
    return norm(y * stoss) * np.sin(np.pi * np.clip(t / s, 0, 1)) ** form


def frosch(z, f0=None, s=None):
    f = f0 or z(210, 380)
    return pulse(z, f, s or z(.3, .6), z(24, 34), .7, f * .8, f * 7)


def kroete(z):
    """Unke: ein weicher, runder Ton, immer derselbe."""
    s = .36
    t = zeit(s)
    f = z(470, 560)
    return np.sin(2 * np.pi * np.cumsum(f * (1 - .03 * t / s)) / R) * np.sin(np.pi * t / s) ** 1.2 * (1 + .3 * np.sin(2 * np.pi * f * 2 * t))


def rohrdommel(z):
    """Weit weg im Schilf, wie jemand, der über eine Flasche bläst."""
    s = 1.3
    t = zeit(s)
    f = 128 + 16 * np.sin(np.pi * t / s)
    y = ton_weg(1.0, f, s) + .3 * ton_weg(2.0, f, s)
    return y * (np.exp(-((t - .28) / .12) ** 2) * .4 + np.exp(-((t - .8) / .26) ** 2))


def libelle(z, s=2.4):
    t = zeit(s)
    f = 132 + 9 * np.sin(2 * np.pi * z(.6, 1.4) * t)
    ph = np.cumsum(f) / R
    y = band(np.sign(np.sin(2 * np.pi * ph)), 300, 3600, .6)
    return norm(y) * np.sin(np.pi * t / s) ** 2.4 * (1 + .4 * np.sin(2 * np.pi * 9 * t))


def grillen(z, s, f, viele=5):
    """Ein Teppich aus Grillen, jede in ihrem eigenen Takt."""
    t = zeit(s)
    x = np.zeros((2, len(t)))
    for _ in range(viele):
        ff = f * z(.93, 1.07)
        takt = round(z(1.6, 3.1) * s) / s
        an = np.clip(np.sin(2 * np.pi * takt * t + z() * 6), 0, 1) ** 3
        y = np.sin(2 * np.pi * ff * t) * (.5 + .5 * np.sin(2 * np.pi * round(z(38, 60) * s) / s * t)) * an * z(.4, 1)
        seite = z(.1, .9)
        x[0] += y * (1 - seite)
        x[1] += y * seite
    return x / viele


def blubbern(z):
    x = np.zeros(int(R * 1.4))
    for _ in range(int(z(2, 6))):
        s = z(.05, .13)
        t = zeit(s)
        y = np.sin(2 * np.pi * np.cumsum(z(170, 420) * (1 + 1.2 * t / s)) / R) * np.sin(np.pi * t / s) ** 1.4
        i = int(z(0, 1.1) * R)
        x[i:i + len(y)] += y * z(.4, 1)
    return x


def glucksen(z, s, dicht):
    """Wasser zwischen Wurzeln: viele kleine runde Töne."""
    x = leer(s)
    for _ in range(int(s * dicht)):
        d = z(.03, .09)
        t = zeit(d)
        f = z(380, 1300)
        y = np.sin(2 * np.pi * np.cumsum(f * (1 + z(.2, .7) * t / d)) / R) * np.sin(np.pi * t / d) ** 2
        streuen(x, y, z(0, s), z(.1, .5), z(-1, 1))
    return x


# ---------------------------------------------------------------- Umgebungen

def sumpf_schleife(z):
    s = 186
    x = luft(z, s, 120, 700) * .24 + blaetter(z, s, .5) * .11 + glucksen(z, s, 3.4) * .5
    grund = grillen(z, s, 4300, 6) * (.35 + .65 * verlauf(z, s, (1, 2, 3)))
    x += grund * .07
    for _ in range(26):
        wo, wann = z(-1, 1), z(0, s)
        for k in range(int(z(1, 5))):
            streuen(x, frosch(z), wann + k * z(.5, .9), z(.05, .16), wo)
    for _ in range(9):
        wo, wann, viele = z(-1, 1), z(0, s), int(z(3, 8))
        for k in range(viele):
            streuen(x, kroete(z), wann + k * 1.35, .1, wo)
    for _ in range(5):
        streuen(x, rohrdommel(z), z(0, s), .3, z(-.8, .8))
    for _ in range(7):
        streuen(x, libelle(z), z(0, s), z(.05, .11), z(-1, 1))
    for _ in range(9):
        streuen(x, amsel(z) * .5, z(0, s), z(.03, .07), z(-1, 1))
    for _ in range(8):
        streuen(x, blubbern(z), z(0, s), z(.1, .24), z(-.8, .8))
    return raum(x, z, 2.4, .34, hoch=5200), -31


def sumpf_nacht_schleife(z):
    s = 186
    x = luft(z, s, 80, 420) * .2 + glucksen(z, s, 2.2) * .42
    x += grillen(z, s, 3700, 7) * (.5 + .5 * verlauf(z, s, (1, 2, 5))) * .16
    x += grillen(z, s, 5600, 4) * (.2 + .8 * verlauf(z, s, (1, 3))) * .06
    for wo in (-.85, -.4, .1, .5, .9):                              # fünf Unken, jede wartet auf die anderen
        takt = z(2.9, 3.3)
        still = verlauf(z, s, (1, 2, 3))
        for k in range(int(s / takt)):
            wann = k * takt + z(-.06, .06)
            laut = still[min(int(wann * R), len(still) - 1)]
            if laut > .35:
                streuen(x, kroete(z), wann, .1 * laut, wo)
    for _ in range(34):
        wo, wann = z(-1, 1), z(0, s)
        for k in range(int(z(2, 7))):
            streuen(x, frosch(z), wann + k * z(.45, .7), z(.05, .14), wo)
    for _ in range(4):
        streuen(x, kauz(z), z(0, s), .12, z(-1, 1))
    for _ in range(6):
        streuen(x, rohrdommel(z), z(0, s), .26, z(-.8, .8))
    for _ in range(6):
        streuen(x, blubbern(z), z(0, s), z(.12, .26), z(-.8, .8))
    return raum(x, z, 3.0, .42, hoch=4600), -31


def moewe(z):
    """Eine Möwe, weit weg: ein paar Rufe, jeder etwas tiefer."""
    x = np.zeros(int(R * 2.6))
    for k in range(int(z(2, 5))):
        s = z(.26, .42)
        t = zeit(s)
        f = z(980, 1150) * (1 - .05 * k) * (1 + .28 * np.sin(np.pi * np.clip(t / s * 1.25, 0, 1)))
        y = (np.sin(2 * np.pi * np.cumsum(f) / R) + .5 * np.sin(4 * np.pi * np.cumsum(f) / R)) * np.sin(np.pi * t / s) ** .8
        i = int(k * .47 * R)
        x[i:i + len(y)] += y[:len(x) - i]
    return x


def plaetschern(z, s, wellen):
    """Kleine Wellen an einer Mauer, jede kommt und läuft wieder ab."""
    x = leer(s)
    for _ in range(int(s * wellen)):
        d = z(.9, 2.2)
        t = zeit(d)
        y = norm(band(z.rausch(d), z(300, 520), z(1900, 3600), .5)) * np.sin(np.pi * np.clip(t / d, 0, 1) ** z(.5, .8)) ** 2
        streuen(x, y, z(0, s), z(.1, .5), z(-1, 1))
    return x


def versunken_schleife(z):
    """Über den Dächern: Wasser an Mauern, Möwen, irgendwo klappert etwas im Wind."""
    s = 190
    x = luft(z, s, 160, 1100) * .2 + plaetschern(z, s, 1.5) * .8 + glucksen(z, s, 4.4) * .5
    for _ in range(9):
        streuen(x, moewe(z), z(0, s), z(.03, .09), z(-1, 1))
    for _ in range(8):                                              # ein loser Laden
        wo, wann = z(-.9, .9), z(0, s)
        for k in range(int(z(1, 4))):
            streuen(x, holz_schlag(z), wann + k * z(.6, 1.1), z(.02, .05), wo)
    for _ in range(5):                                              # weit unten schlägt es noch
        t = zeit(5)
        y = sum(np.sin(2 * np.pi * f * t) * np.exp(-t / a) * g for f, a, g in ((196, 1.8, 1), (394, 1.2, .5), (531, .7, .3)))
        streuen(x, y * np.minimum(1, t / .02), z(0, s), z(.03, .06), z(-.6, .6))
    return raum(x, z, 2.0, .3, hoch=5600), -31


def tiefe_schleife(z):
    """Unter Wasser: alles ist nah und dumpf, und ganz unten summt es."""
    s = 184
    t = zeit(s)
    x = luft(z, s, 45, 260) * .5
    for f, g in ((55, .16), (82.5, .1), (110.3, .06)):
        ton = np.sin(2 * np.pi * round(f * s) / s * t) * (.3 + .7 * verlauf(z, s, (1, 2, 3, 5))) * g
        x += np.stack([ton * z(.7, 1), ton * z(.7, 1)])
    for _ in range(46):
        streuen(x, blubbern(z), z(0, s), z(.05, .2), z(-1, 1))
    for _ in range(150):                                            # Krebse und Steinchen, ganz leises Knistern
        d = .012
        streuen(x, norm(band(z.rausch(d), 1500, 5200, .5)) * huelle(int(R * d), .001, .003), z(0, s), z(.02, .09), z(-1, 1))
    for _ in range(7):                                              # Balken, die arbeiten
        d = z(1.6, 2.8)
        q = zeit(d)
        f = z(62, 96) * (1 + .12 * np.sin(2 * np.pi * z(.3, .8) * q))
        y = norm(band(2 * ((np.cumsum(f) / R) % 1) - 1, 70, 520, .5)) * np.sin(np.pi * q / d) ** 2
        streuen(x, y, z(0, s), z(.05, .12), z(-1, 1))
    return raum(x, z, 4.2, .55, hoch=1500), -30


def gebirge_schleife(z):
    """Hoch oben: viel leere Luft, weit weg ein Pfeifen an einer Kante, ab und zu rutscht irgendwo Schnee."""
    s = 194
    x = luft(z, s, 90, 640) * .34 + luft(z, s, 900, 3200, (2, 3, 5, 7)) * .07
    t = zeit(s)
    for _ in range(3):                                              # Wind an einer Felskante
        f0 = z(420, 760)
        f = f0 * (1 + .16 * (verlauf(z, s, (1, 2, 3, 5)) - .5))
        y = norm(band(z.rausch(s), f0 * .92, f0 * 1.1, .2)) * verlauf(z, s, (1, 2, 3)) ** 2.4
        x += np.stack([y * z(.4, 1), y * z(.4, 1)]) * .05
        x += np.stack([np.sin(2 * np.pi * np.cumsum(f) / R) * verlauf(z, s, (1, 3, 4)) ** 4] * 2) * .012
    for _ in range(6):
        streuen(x, schnee_rutscht(z), z(0, s), z(.02, .06), z(-1, 1))
    for _ in range(7):
        streuen(x, kraehe_fern(z), z(0, s), z(.02, .05), z(-1, 1))
    for _ in range(4):
        streuen(x, ziege(z), z(0, s), z(.015, .03), z(-1, 1))
    return raum(x, z, 3.6, .4, hoch=5200), -32


def sturm_schleife(z):
    """Mitten im Schneesturm. Man hört nur noch den Wind und das Prasseln der Körner auf dem Mantel."""
    s = 188
    x = luft(z, s, 60, 380, (3, 5, 8, 13), .5) * .5 + luft(z, s, 380, 1900, (3, 5, 8, 13, 21), .3) * .42
    x += luft(z, s, 2600, 8000, (5, 8, 13), .4) * .1
    t = zeit(s)
    for f0 in (310, 470, 655):                                      # er heult in drei Tönen, die sich reiben
        f = f0 * (1 + .1 * np.sin(2 * np.pi * round(z(.05, .12) * s) / s * t + z() * 6) + .05 * np.sin(2 * np.pi * round(z(.2, .4) * s) / s * t))
        y = np.sin(2 * np.pi * np.cumsum(f) / R) * verlauf(z, s, (3, 5, 8, 13)) ** 3.2
        x += np.stack([y * z(.4, 1), y * z(.4, 1)]) * .035
    return raum(x, z, 1.6, .25, hoch=6000), -27


def tal_schleife(z):
    """Im Tal: ein Bach, viele Vögel, Bienen im Klee, Laub. Nichts davon erschrickt."""
    s = 208
    x = luft(z, s, 200, 1200) * .1 + blaetter(z, s, .7) * .13 + glucksen(z, s, 9) * .3
    x += norm(band(z.rausch(s), 420, 2400, .5)) * .05 * (.7 + .3 * verlauf(z, s, (1, 2)))
    for _ in range(34):
        streuen(x, amsel(z), z(0, s), z(.04, .15), z(-1, 1))
    for _ in range(22):
        streuen(x, lerche(z), z(0, s), z(.03, .09), z(-1, 1))
    for _ in range(26):
        streuen(x, spatz(z), z(0, s), z(.03, .08), z(-1, 1))
    for _ in range(14):
        streuen(x, libelle(z, z(1.6, 3.2)), z(0, s), z(.03, .07), z(-1, 1))
    for _ in range(5):                                              # ein Kuckuck, sehr weit weg
        wo, wann = z(-1, 1), z(0, s)
        for k in range(int(z(3, 9))):
            for f, d in ((655, 0), (524, .36)):
                streuen(x, ton_weg(f / 262, 262, .26) * np.sin(np.pi * zeit(.26) / .26) ** .8, wann + k * 1.25 + d, .04, wo)
    return raum(x, z, 2.2, .3, hoch=6000), -31


def tal_nacht_schleife(z):
    s = 196
    x = luft(z, s, 90, 500) * .14 + glucksen(z, s, 7) * .28 + norm(band(z.rausch(s), 360, 1800, .5)) * .03
    x += grillen(z, s, 4100, 8) * (.55 + .45 * verlauf(z, s, (1, 2, 3))) * .17
    x += grillen(z, s, 5200, 5) * (.3 + .7 * verlauf(z, s, (1, 2))) * .07
    for _ in range(7):
        streuen(x, kauz(z), z(0, s), z(.05, .1), z(-1, 1))
    for _ in range(18):
        wo, wann = z(-1, 1), z(0, s)
        for k in range(int(z(2, 6))):
            streuen(x, kroete(z), wann + k * 1.1, z(.02, .05), wo)
    return raum(x, z, 2.8, .4, hoch=5000), -32


UMGEBUNGEN = [sumpf_schleife, sumpf_nacht_schleife, versunken_schleife, tiefe_schleife, gebirge_schleife, sturm_schleife, tal_schleife, tal_nacht_schleife]


# ---------------------------------------------------------------- Kurze Töne

def abtauchen(z):
    s = 1.1
    x = norm(band(z.rausch(s), 160, 1500, .5)) * huelle(int(R * s), .03, .2)
    x[:int(R * 1.1)] += blubbern(z)[:int(R * 1.1)] * .8
    return x


def auftauchen(z):
    s = .9
    t = zeit(s)
    x = norm(band(z.rausch(s), 500, 4600, .5)) * huelle(len(t), .05, .17)
    for _ in range(9):
        y = tropfen(z)
        i = int(z(.12, .5) * R)
        m = min(len(y), len(x) - i)
        x[i:i + m] += y[:m] * z(.08, .25)
    return x


def luft_holen(z):
    """Ein tiefer, hastiger Atemzug."""
    s = 1.0
    t = zeit(s)
    form = np.sin(np.pi * np.clip(t / .55, 0, 1)) ** .8
    y = norm(band(z.rausch(s), 700, 3400, .5)) * form
    y += norm(band(z.rausch(s), 300, 900, .5)) * np.sin(np.pi * np.clip((t - .6) / .38, 0, 1)) * .4
    return y


def luftnot(z):
    s = 1.6
    t = zeit(s)
    herz = sum(np.sin(2 * np.pi * 52 * (t - a)) * np.exp(-np.maximum(0, t - a) / .07) * (t > a) for a in (.05, .22, .85, 1.02))
    x = herz * .8
    x[:int(R * 1.4)] += blubbern(z) * .7
    return x


def brocken_atmet(z):
    s = 2.6
    t = zeit(s)
    y = norm(band(z.rausch(s), 70, 420, .5)) * (np.sin(np.pi * np.clip(t / 1.1, 0, 1)) ** 1.5 + .7 * np.sin(np.pi * np.clip((t - 1.3) / 1.2, 0, 1)) ** 1.5)
    return y + .5 * np.sin(2 * np.pi * np.cumsum(44 + 5 * np.sin(2 * np.pi * .5 * t)) / R) * np.sin(np.pi * t / s) ** 2


def wasser_faellt(z, s, spaet=.0):
    x = np.zeros(int(R * s))
    for _ in range(46):
        y = tropfen(z)
        i = int((spaet + z(0, 1) ** 1.8 * (s - spaet - .3)) * R)
        m = min(len(y), len(x) - i)
        x[i:i + m] += y[:m] * z(.1, .5)
    return norm(x)


def brocken_hebt(z):
    """Der Schlamm lässt los, und das Wasser läuft von seinem Rücken."""
    s = 2.4
    t = zeit(s)
    saugt = norm(band(z.rausch(s), 60, 520, .4)) * np.exp(-((t - .35) / .22) ** 2)
    x = saugt + norm(band(z.rausch(s), 420, 3400, .5)) * np.clip((t - .3) / .3, 0, 1) * np.exp(-np.maximum(0, t - .6) / .55) * .5
    return x + wasser_faellt(z, s, .5) * .4 + np.sin(2 * np.pi * np.cumsum(38 + 12 * t) / R) * np.sin(np.pi * np.clip(t / 1.4, 0, 1)) * .5


def brocken_schnaubt(z):
    s = 1.1
    t = zeit(s)
    y = norm(band(z.rausch(s), 180, 1400, .5)) * np.exp(-((t - .22) / .12) ** 2)
    return y * (1 + .7 * np.sin(2 * np.pi * 31 * t)) + norm(band(z.rausch(s), 100, 500)) * np.exp(-((t - .6) / .16) ** 2) * .5


def brocken_grollt(z):
    """Es macht das Maul auf. Ganz tief, man spürt es eher."""
    s = 1.2
    t = zeit(s)
    f = 46 + 9 * t
    ph = np.cumsum(f) / R
    y = band(2 * (ph % 1) - 1, 40, 460, .5) * (.6 + .4 * np.sin(2 * np.pi * 23 * t))
    return norm(y) * np.clip(t / .3, 0, 1) * np.exp(-np.maximum(0, t - .8) / .14) + norm(band(z.rausch(s), 200, 900)) * np.clip(t / .7, 0, 1) * np.exp(-np.maximum(0, t - .75) / .1) * .18


def brocken_schnappt(z):
    s = 1.0
    n = int(R * s)
    x = norm(band(z.rausch(s), 90, 900, .5)) * huelle(n, .002, .05)
    x += norm(band(z.rausch(s), 900, 3600, .5)) * huelle(n, .001, .012) * .7
    return x + norm(band(z.rausch(s), 350, 4200, .5)) * np.roll(huelle(n, .03, .16), int(R * .04)) * .55


def brocken_schritt(z):
    s = .9
    t = zeit(s)
    x = np.sin(2 * np.pi * np.cumsum(72 * np.exp(-t * 5) + 34) / R) * huelle(len(t), .01, .1)
    return x + norm(band(z.rausch(s), 200, 1500, .5)) * np.exp(-((t - .2) / .12) ** 2) * .4


def ente(z):
    x = np.zeros(int(R * 1.1))
    for k in range(int(z(3, 6))):
        d = z(.09, .15)
        t = zeit(d)
        ph = np.cumsum(z(330, 390) * (1 - .15 * t / d)) / R
        y = band(2 * (ph % 1) - 1, 700, 3000, .5) * np.sin(np.pi * t / d) ** .8
        i = int(k * z(.17, .21) * R)
        x[i:i + len(y)] += y[:len(x) - i] * (1 - .12 * k)
    return x


def reiher_ruf(z):
    s = .5
    t = zeit(s)
    ph = np.cumsum(z(240, 290) * (1 - .3 * t / s) * (1 + .06 * np.sin(2 * np.pi * 47 * t))) / R
    return norm(band(2 * (ph % 1) - 1, 420, 2600, .5)) * np.sin(np.pi * t / s) ** .6


def tropft(z):
    x = np.zeros(int(R * .9))
    for _ in range(5):
        y = tropfen(z, 700, 1500)
        i = int(z(0, .45) * R)
        x[i:i + len(y)] += y[:len(x) - i] * z(.4, 1)
    return x


def holz_schlag(z):
    """Ein schweres Brett schlägt auf Holz auf und federt kurz nach."""
    t = zeit(.55)
    x = np.zeros(len(t))
    for wann, laut in ((0, 1), (z(.085, .11), .34), (z(.16, .19), .12)):
        a = int(wann * R)
        s = t[:len(t) - a]
        for f, d, g in ((z(118, 132), 17, 1), (z(262, 290), 26, .7), (z(480, 540), 40, .42), (z(890, 980), 70, .2)):
            x[a:] += laut * g * np.sin(2 * np.pi * f * s) * np.exp(-d * s)
        x[a:] += laut * .5 * np.array([z(-1, 1) for _ in range(len(s))]) * np.exp(-160 * s)
    return x


def frosch_ruf(z):
    return pulse(z, GRUNDTON, .46, 30, .6, 260, 2600) + .4 * np.sin(2 * np.pi * GRUNDTON * zeit(.46)) * np.sin(np.pi * zeit(.46) / .46)


def schilfrohr(z):
    """Über ein hohles Schilfrohr geblasen."""
    s = .95
    t = zeit(s)
    f = GRUNDTON * (1 - .012 * np.exp(-t / .05))
    ph = 2 * np.pi * np.cumsum(f) / R
    y = np.sin(ph) + .22 * np.sin(2 * ph + 1) + .13 * np.sin(3 * ph)
    hauch = norm(band(z.rausch(s), 260, 4200, .6))
    form = np.clip(t / .05, 0, 1) * np.exp(-np.maximum(0, t - .42) / .13)
    return y * form * .8 + hauch * (np.exp(-t / .05) * .5 + form * .13)


def schimmern(z):
    """Viele ganz kleine helle Töne kurz hintereinander."""
    s = 2.6
    x = np.zeros(int(R * s))
    for i in range(16):
        f = GRUNDTON * 4 * z.wahl((1, 1.125, 1.25, 1.5, 1.6667, 2)) * z(.998, 1.002)
        t = zeit(1.4)
        y = np.sin(2 * np.pi * f * t) * np.minimum(1, t / .03) * np.exp(-t / .3)
        k = int(z(0, 1.1) * R)
        x[k:k + len(y)] += y * z(.3, 1)
    return x


def fisch_ruft(z):
    """Der lange Fisch: ein Ton, den man eher im Bauch hat als im Ohr. Er steigt ein kleines Stück."""
    s = 2.8
    t = zeit(s)
    f = 58 + 16 * np.sin(np.pi * np.clip(t / 2.2, 0, 1)) ** 2
    ph = np.cumsum(f) / R
    y = np.sin(2 * np.pi * ph) + .5 * np.sin(4 * np.pi * ph) + .22 * np.sin(6 * np.pi * ph + 1)
    return y * np.clip(t / .5, 0, 1) * np.exp(-np.maximum(0, t - 1.7) / .35) * (1 + .15 * np.sin(2 * np.pi * 7 * t)) + norm(band(z.rausch(s), 90, 420, .5)) * np.sin(np.pi * t / s) ** 3 * .25


def fisch_kommt(z):
    s = 2.4
    t = zeit(s)
    y = norm(band(z.rausch(s), 60, 700, .5)) * np.clip(t / 1.9, 0, 1) ** 2 * np.exp(-np.maximum(0, t - 1.9) / .12)
    return y * (.65 + .35 * np.sin(2 * np.pi * (2.2 + 1.2 * t) * t)) + np.sin(2 * np.pi * np.cumsum(40 + 14 * t) / R) * np.clip(t / 2, 0, 1) ** 2 * np.exp(-np.maximum(0, t - 1.9) / .1) * .7


def fisch_schnappt(z):
    s = 1.3
    n = int(R * s)
    x = norm(band(z.rausch(s), 60, 700, .5)) * huelle(n, .003, .09) + np.sin(2 * np.pi * np.cumsum(90 * np.exp(-zeit(s) * 9) + 38) / R) * huelle(n, .004, .13)
    x[:int(R * 1.3)] += np.pad(blubbern(z), (0, n))[:n][:int(R * 1.3)] * .5
    return x


def aal_zischt(z):
    s = .8
    t = zeit(s)
    return norm(band(z.rausch(s), 700, 3800, .5)) * np.clip(t / .05, 0, 1) * np.exp(-np.maximum(0, t - .3) / .14) * (1 + .5 * np.sin(2 * np.pi * 37 * t))


def aal_flieht(z):
    s = 1.5
    t = zeit(s)
    y = norm(band(z.rausch(s), 160, 1700, .5)) * np.clip(t / .04, 0, 1) * np.exp(-t / .3) * (.6 + .4 * np.sin(2 * np.pi * 9 * t))
    y[:int(R * 1.4)] += blubbern(z) * .5
    return y


def rad_dreht(z):
    """Ein großes, altes Rad: Es klemmt, dann gibt es nach."""
    s = 2.0
    t = zeit(s)
    x = np.zeros(len(t))
    for k in range(9):
        i = int((.1 + k * .19 + z(0, .04)) * R)
        d = zeit(.5)[:len(t) - i]
        for f, a, g in ((z(210, 260), .05, 1), (z(560, 700), .035, .6), (z(1300, 1650), .02, .25)):
            x[i:i + len(d)] += np.sin(2 * np.pi * f * d) * np.exp(-d / a) * g * (.5 + .07 * k)
    f = 150 + 70 * np.clip(t / 1.4, 0, 1) + 9 * np.sin(2 * np.pi * 5.3 * t)
    quietscht = norm(band(2 * ((np.cumsum(f) / R) % 1) - 1, 300, 1700, .4)) * np.sin(np.pi * np.clip(t / 1.8, 0, 1)) ** 1.4 * (.6 + .4 * np.sin(2 * np.pi * 21 * t))
    return x + quietscht * .5


def schacht_laeuft(z):
    """Wasser schießt durch ein enges Rohr. Lang genug, dass es sich überlappen lässt."""
    s = 2.6
    t = zeit(s)
    y = norm(band(z.rausch(s), 110, 2100, .5)) + .8 * norm(band(z.rausch(s), 50, 240, .5))
    return y * np.sin(np.pi * np.clip(t / s, 0, 1)) ** .9 + wasser_faellt(z, s) * .3


def schritt_schnee(z):
    """Schnee knirscht erst, wenn man ihn zusammendrückt."""
    s = .3
    t = zeit(s)
    x = np.zeros(len(t))
    for _ in range(int(z(60, 90))):
        d = z(.004, .012)
        i = int(abs(z(.02, .2)) * R)
        y = norm(band(z.rausch(d), z(700, 1500), z(3000, 6500), .5)) * huelle(int(R * d), .0008, .003)
        x[i:i + len(y)] += y * z(.15, .8) * np.exp(-((i / R - .1) / .07) ** 2)
    dumpf = norm(band(z.rausch(s), 90, 420, .5)) * np.sin(np.pi * np.clip(t / .2, 0, 1)) ** 1.5
    return norm(x) + dumpf * .5


def schnee_rollt(z):
    s = .8
    t = zeit(s)
    y = norm(band(z.rausch(s), 70, 620, .5)) + .4 * norm(band(z.rausch(s), 900, 3600, .5))
    return y * np.sin(np.pi * t / s) ** 1.6 * (.7 + .3 * np.sin(2 * np.pi * 11 * t + z() * 6))


def schnee_rutscht(z):
    s = 2.2
    t = zeit(s)
    y = norm(band(z.rausch(s), 60, 340, .5)) + .7 * norm(band(z.rausch(s), 700, 4200, .5)) * np.exp(-t / .9)
    return y * np.clip(t / .3, 0, 1) * np.exp(-np.maximum(0, t - .4) / .5)


def ziege(z):
    """Meckern: ein Ton, der zehnmal in der Sekunde zittert."""
    s = z(.5, .85)
    t = zeit(s)
    f = z(330, 430) * (1 + .1 * np.sin(np.pi * t / s)) * (1 + .035 * np.sin(2 * np.pi * z(10, 13) * t))
    x = 2 * ((np.cumsum(f) / R) % 1) - 1
    y = sum(norm(band(x, a, b, .3)) * g for a, b, g in ((500, 1100, 1), (1500, 2300, .6), (2700, 3500, .25)))
    return y * np.sin(np.pi * t / s) ** .6 * (.45 + .55 * np.clip(np.sin(2 * np.pi * 11.5 * t), 0, 1) ** .6)


def vogel_ruft(z):
    """Ein großer Vogel, sehr hoch. Der Ruf fällt und kommt von den Wänden zurück."""
    s = 1.5
    t = zeit(s)
    f = 1750 - 720 * (t / s) ** .8 + 60 * np.sin(2 * np.pi * 17 * t) * np.exp(-t / .3)
    y = np.sin(2 * np.pi * np.cumsum(f) / R) + .55 * np.sin(4 * np.pi * np.cumsum(f) / R)
    y = (y + .5 * norm(band(z.rausch(s), 1100, 3600, .5))) * np.clip(t / .05, 0, 1) * np.exp(-np.maximum(0, t - .5) / .35)
    x = np.zeros(int(R * 4))
    for wann, g in ((0, 1), (.62, .3), (1.25, .16), (1.9, .08)):
        i = int(wann * R)
        x[i:i + len(y)] += band(y, 300, 3800 * g ** .3, .5) * g
    return x


def vogel_stuerzt(z):
    s = 1.3
    t = zeit(s)
    y = norm(band(z.rausch(s), 180, 900, .5)) * (t / s) ** 2.2 + norm(band(z.rausch(s), 900, 3400, .5)) * (t / s) ** 4 * .7
    return y * np.clip((s - t) / .08, 0, 1)


def vogel_greift(z):
    s = .9
    t = zeit(s)
    x = norm(band(z.rausch(s), 60, 420, .5)) * np.exp(-t / .1) + .5 * norm(band(z.rausch(s), 900, 5200, .5)) * np.exp(-t / .16)
    for k in range(2):
        i = int((.18 + .3 * k) * R)
        q = t[:len(t) - i]
        x[i:] += norm(band(z.rausch(len(q) / R + .01), 90, 620, .5))[:len(q)] * np.sin(np.pi * np.clip(q / .22, 0, 1)) * .7
    return x


def murmeltier(z):
    """Ein Pfiff, kurz und scharf, und die anderen sind weg."""
    x = np.zeros(int(R * .9))
    for k in range(int(z(1, 4))):
        s = .16
        t = zeit(s)
        y = np.sin(2 * np.pi * np.cumsum(2700 - 900 * t / s) / R) * np.sin(np.pi * t / s) ** .7
        i = int(k * .24 * R)
        x[i:i + len(y)] += y
    return x


def quelle(z):
    """Warmes Wasser kommt aus dem Stein."""
    s = 2.4
    t = zeit(s)
    x = norm(band(z.rausch(s), 260, 1500, .5)) * .35
    for _ in range(5):
        y = blubbern(z)
        i = int(z(0, .9) * R)
        x[i:i + len(y)] += y[:len(x) - i] * .6
    return x * np.sin(np.pi * t / s) ** .8


def obst(z):
    """Er beißt in einen Apfel."""
    s = .55
    x = np.zeros(int(R * s))
    for wann, g in ((.0, 1), (.09, .5), (.3, .4), (.42, .3)):
        d = .06
        y = norm(band(z.rausch(d), 500, 4600, .5)) * huelle(int(R * d), .002, .014) * g
        i = int(wann * R)
        x[i:i + len(y)] += y
    return x


def obst_faellt(z):
    s = .4
    t = zeit(s)
    return np.sin(2 * np.pi * np.cumsum(150 * np.exp(-t * 7) + 60) / R) * np.exp(-t / .06) + .3 * norm(band(z.rausch(s), 900, 4000, .5)) * np.exp(-t / .03)


def summen(z):
    """Eine Biene kommt vorbei."""
    s = 1.8
    t = zeit(s)
    f = 215 + 14 * np.sin(2 * np.pi * 1.7 * t) + 9 * np.sin(2 * np.pi * 4.3 * t)
    return band(2 * ((np.cumsum(f) / R) % 1) - 1, 200, 2600, .5) * np.sin(np.pi * t / s) ** 2.2


KURZ = {
    "schritt_schnee": (schritt_schnee, 5, .4), "schnee_rollt": (schnee_rollt, 3, .5), "schnee_rutscht": (schnee_rutscht, 2, .6),
    "ziege": (ziege, 3, .4), "vogel_ruft": (vogel_ruft, 2, .6), "vogel_stuerzt": (vogel_stuerzt, 1, .7), "vogel_greift": (vogel_greift, 1, .8),
    "murmeltier": (murmeltier, 2, .35), "quelle": (quelle, 2, .4), "obst": (obst, 3, .45), "obst_faellt": (obst_faellt, 2, .5), "summen": (summen, 2, .3),
    "fisch_ruft": (fisch_ruft, 2, .8), "fisch_kommt": (fisch_kommt, 1, .75), "fisch_schnappt": (fisch_schnappt, 2, .8),
    "moewe": (moewe, 1, .4), "aal_zischt": (aal_zischt, 2, .4), "aal_flieht": (aal_flieht, 1, .55), "rad_dreht": (rad_dreht, 1, .5), "schacht_laeuft": (schacht_laeuft, 2, .55),
    "abtauchen": (abtauchen, 2, .5), "auftauchen": (auftauchen, 3, .5), "luft_holen": (luft_holen, 2, .42), "luftnot": (luftnot, 1, .5),
    "brocken_atmet": (brocken_atmet, 2, .6), "brocken_hebt": (brocken_hebt, 2, .7), "brocken_schnaubt": (brocken_schnaubt, 2, .5),
    "brocken_grollt": (brocken_grollt, 2, .75), "brocken_schnappt": (brocken_schnappt, 2, .8), "brocken_schritt": (brocken_schritt, 4, .55),
    "ente": (ente, 3, .35), "reiher": (reiher_ruf, 2, .4),
    "tropft": (tropft, 3, .3), "holz_schlag": (holz_schlag, 3, .6),
    "frosch_ruf": (frosch_ruf, 1, .5), "schilfrohr": (schilfrohr, 1, .5), "schimmern": (schimmern, 2, .3),
}


def eins(was):
    art, name = was
    if art == "umgebung":
        if darf(SOUNDS / f"{name}.ogg"):
            ogg(name, *globals()[name](Zufall(name)), guete=5)
        return
    f, fassungen, spitze = KURZ[name]
    for k in range(1, fassungen + 1):
        voll = name if k == 1 else f"{name}_{k}"
        if darf(SOUNDS / f"{voll}.wav"):
            wav(voll, f(Zufall(voll)), spitze)


if __name__ == "__main__":
    with ProcessPoolExecutor(4) as p:
        list(p.map(eins, [("umgebung", f.__name__) for f in UMGEBUNGEN] + [("kurz", n) for n in KURZ]))
