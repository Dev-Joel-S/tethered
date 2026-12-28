"""Erzeugt die kleinen Töne, die es nur einmal gibt. Alles andere kommt aus klangwelt.py, die Stücke aus musik.py.

Schleifen sind nahtlos, weil im Kreis gefiltert wird."""
import wave

import numpy as np

from gemeinsam import SOUNDS, WURZEL, darf
from klangwelt import KURZ, UMGEBUNGEN

R = 22050
WOANDERS = {"schluss", *KURZ, *(f.__name__ for f in UMGEBUNGEN)}
Z = np.random.default_rng(7)


def zeit(s):
    return np.arange(int(R * s)) / R


def band(x, tief, hoch, weich=0.35):
    """Bandfilter im Frequenzbereich, kreisförmig."""
    f = np.fft.rfftfreq(len(x), 1 / R)
    lf = np.log2(np.maximum(f, 1.0))
    a = 1 / (1 + np.exp(-(lf - np.log2(tief)) / weich * 4))
    b = 1 / (1 + np.exp((lf - np.log2(hoch)) / weich * 4))
    return np.fft.irfft(np.fft.rfft(x) * a * b, len(x))


def norm(x, spitze=0.6):
    return x / (np.abs(x).max() + 1e-9) * spitze


def rausch(s):
    return Z.standard_normal(int(R * s))


def boeen(s, wellen=((1, .5), (2, .3), (3, .25), (5, .18), (8, .1))):
    """Langsame, sich wiederholende Schwankung zwischen 0 und 1."""
    t = zeit(s) / s
    x = sum(a * np.sin(2 * np.pi * (n * t + Z.random())) for n, a in wellen)
    x -= x.min()
    return x / x.max()


def ton(f, s, phase=None):
    """Sinus, dessen Frequenz auf ganze Perioden je Schleife gerundet ist."""
    f = round(f * s) / s
    return np.sin(2 * np.pi * f * zeit(s) + (Z.random() * 6.28 if phase is None else phase))


def huelle(n, an, ab, kurve=1.0):
    t = np.arange(n) / R
    return np.minimum(1, t / max(an, 1e-4)) * np.exp(-np.maximum(0, t - an) / ab) ** kurve


def streuen(basis, klang, wann, laut):
    n = len(basis)
    i = (int(wann * R) + np.arange(len(klang))) % n
    np.add.at(basis, i, klang * laut)


def schreiben(name, x, spitze=0.6, weich=True):
    pfad = SOUNDS / f"{name}.wav"
    if name in WOANDERS or not darf(pfad):
        return
    x = norm(x, spitze)
    if weich and not name.endswith("_schleife"):
        n = min(len(x) // 4, 200)
        x[-n:] *= np.linspace(1, 0, n)
    with wave.open(str(pfad), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(R)
        w.writeframes((x * 32767).astype("<i2").tobytes())
    print("erzeugt:", pfad.relative_to(WURZEL), f"{len(x) / R:.1f}s")


def knarren(s=0.9, f=140, tempo=26):
    """Holz unter Last: unregelmäßige kurze Stöße durch ein Resonanzband."""
    n = int(R * s)
    x = np.zeros(n)
    t = 0.0
    while t < s:
        x[int(t * R)] = Z.uniform(.4, 1) * np.sin(np.pi * t / s)
        t += 1 / (tempo * Z.uniform(.5, 1.7) * (0.6 + t / s))
    return band(x, f, f * 5, .3) + .5 * band(x, f * 7, f * 11, .2)


def wind(s, tief, hoch, pfeifen=0.0):
    b = boeen(s)
    x = band(rausch(s), tief, hoch, .6) * (.35 + .65 * b)
    x = norm(x, 1)
    if pfeifen:
        x += pfeifen * norm(band(rausch(s), hoch * 1.1, hoch * 1.35, .08) * b ** 3, 1)
    return x


def flaeche(s, toene, zittern=3):
    return sum(ton(f, s) * (.5 + .5 * np.sin(2 * np.pi * (Z.integers(1, zittern + 1) * zeit(s) / s + Z.random())))
               for f in toene) / len(toene)


def schleifen():
    s = 20.0
    x = wind(s, 180, 700) * .6 + flaeche(s, [55, 82.4, 110, 164.8]) * .55
    for _ in range(5):
        streuen(x, knarren(Z.uniform(.6, 1.2), Z.uniform(110, 190), 18), Z.random() * s, Z.uniform(.5, 1.1))
    schreiben("wald_schleife", x, .42)
    schreiben("klippe_schleife", wind(16.0, 140, 620, .22) + flaeche(16.0, [41.2, 61.7]) * .4, .5)
    schreiben("wind_schleife", wind(18.0, 160, 560, .12), .4)
    s = 24.0
    schreiben("leere_schleife", wind(s, 150, 420, .1) * .7 + flaeche(s, [49, 73.4, 98, 146.8]) * .5, .36)

    s = 20.0
    x = wind(s, 120, 420) * .45 + (ton(50, s) + .5 * ton(100, s) + .25 * ton(150, s)) * .16 + flaeche(s, [65.4, 98, 130.8, 155.6]) * .4
    for _ in range(9):
        n = int(R * .5)
        f = Z.uniform(900, 2100)
        tropf = np.sin(2 * np.pi * (f * zeit(.5) + 160 * zeit(.5) ** 2)) * huelle(n, .002, .035)
        streuen(x, tropf, Z.random() * s, Z.uniform(.1, .3))
    for _ in range(3):
        streuen(x, blech(1.6, Z.uniform(180, 260)) * .5, Z.random() * s, .25)
    schreiben("verfall_schleife", x, .4)

    s = 20.0
    x = wind(s, 220, 460, .3) * .65 + flaeche(s, [58.3, 87.3, 116.5, 174.6]) * .4
    for _ in range(4):
        streuen(x, knarren(Z.uniform(.8, 1.5), Z.uniform(220, 340), 14), Z.random() * s, Z.uniform(.4, .8))
    schreiben("haeuser_schleife", x, .4)

    s = 24.0
    x = flaeche(s, [65.4, 98, 130.8, 164.8, 196, 246.9]) * .5 + wind(s, 200, 900) * .16
    for _ in range(26):          # Stimmengewirr hinter Wänden
        d = Z.uniform(.8, 2.2)
        t = zeit(d)
        silben = np.maximum(0, np.sin(2 * np.pi * Z.uniform(3, 5) * t + Z.random() * 6)) ** 1.5
        f0 = Z.uniform(110, 210)
        stimme = band(np.sign(np.sin(2 * np.pi * np.cumsum(f0 * (1 + .06 * np.sin(5 * t + Z.random() * 6))) / R)), 280, 760, .4)
        streuen(x, stimme * silben * np.sin(np.pi * t / d), Z.random() * s, Z.uniform(.05, .13))
    # Keine Glocken: In der Stadt schlägt es nur, wenn der Abend von vorn beginnt.
    schreiben("stadt_schleife", x, .4)
    s = 14.0                      # Radio ohne Sender
    x = band(rausch(s), 700, 5200) * (.8 + .2 * boeen(s, ((1, .5), (3, .4), (7, .2))))
    x += .5 * band(rausch(s) * (Z.random(len(x)) > .9985), 1200, 7000) * 6
    x += .05 * ton(1240, s) * (.5 + .5 * np.sin(2 * np.pi * 2 * zeit(s) / s))
    schreiben("radio_schleife", x, .3)
    s = 10.0
    schreiben("faden_summen_schleife", flaeche(s, [110, 110.6, 165, 220.4, 330.2], 2) + .1 * band(rausch(s), 1500, 2600), .3)


def fenstermusik():
    """Ein langsamer Walzer von einer alten Platte, durch ein Fenster gehört."""
    viertel, takte = .5, 16
    s = viertel * 3 * takte
    x = np.zeros(int(R * s))
    a4 = 440.0
    def note(halb, dauer, laut, ab=.9):
        t = zeit(dauer)
        f = a4 * 2 ** (halb / 12)
        leiern = 1 + .003 * np.sin(2 * np.pi * .7 * t)
        ph = 2 * np.pi * np.cumsum(f * leiern) / R
        return sum(np.sin(ph * m) / m ** 1.6 for m in (1, 2, 3)) * huelle(len(t), .02, ab) * laut
    bass = [-24, -17, -19, -12, -16, -9, -17, -17, -24, -17, -19, -12, -16, -17, -24, -24]
    drei = {-24: (-12, -9), -17: (-10, -5), -19: (-7, -4), -12: (-9, -5), -16: (-9, -5), -9: (-5, 0)}
    melodie = [(7, 3), (5, 2), (3, 1), (8, 3), (7, 3), (3, 2), (5, 1), (7, 3), (2, 3), (-2, 3),
               (7, 3), (5, 2), (3, 1), (8, 3), (12, 3), (10, 2), (8, 1), (7, 2), (2, 1), (3, 3), (3, 3)]
    for i, b in enumerate(bass):
        streuen(x, note(b, 1.4, .5), i * 3 * viertel, 1)
        for q in (1, 2):
            for h in drei[b]:
                streuen(x, note(h, .6, .16, .25), (i * 3 + q) * viertel, 1)
    wann = 0
    for h, d in melodie:
        streuen(x, note(h - 12, min(2.4, d * viertel + .5), .55), wann * viertel, 1)
        wann += d
    knacken = rausch(s) * (Z.random(len(x)) > .9994)
    x = norm(band(x, 180, 1300), 1) + .05 * norm(band(knacken, 1500, 5000), 1) + .015 * norm(band(rausch(s), 800, 3000), 1)
    schreiben("fenstermusik_schleife", x, .4)


def blech(s, f):
    t = zeit(s)
    x = sum(a * np.sin(2 * np.pi * f * m * t + Z.random() * 6) * np.exp(-t * (2.5 + m * 1.1))
            for m, a in ((1, 1), (1.47, .8), (2.09, .7), (2.56, .55), (3.4, .4), (4.8, .3), (6.3, .2)))
    return x


def glocke(f, s):
    t = zeit(s)
    return sum(a * np.sin(2 * np.pi * f * m * t) * np.exp(-t * d)
               for m, a, d in ((1, 1, 1.6), (2.0, .6, 2.4), (2.4, .45, 3.2), (3.0, .25, 4), (5.4, .2, 7)))


def einzeln():
    n = int(R * .16)
    schreiben("schritt_erde", band(rausch(.16), 90, 420) * huelle(n, .004, .035) + .25 * band(rausch(.16), 1200, 3000) * huelle(n, .008, .02), .5)
    n = int(R * .24)
    knister = band(rausch(.24) * (Z.random(n) > .93), 1400, 6000) * huelle(n, .02, .06)
    schreiben("schritt_laub", norm(band(rausch(.24), 110, 480) * huelle(n, .004, .035), 1) + .55 * norm(knister, 1), .5)
    n = int(R * .14)
    schreiben("schritt_stein", norm(band(rausch(.14), 240, 900) * huelle(n, .002, .018), 1) + .5 * norm(band(rausch(.14), 2200, 5000) * huelle(n, .001, .008), 1), .45)
    n = int(R * .22)
    schreiben("schritt_kies", band(rausch(.22) * (Z.random(n) > .8), 700, 5000) * huelle(n, .012, .05) + .3 * band(rausch(.22), 120, 400) * huelle(n, .004, .03), .45)

    n = int(R * .25)
    schreiben("sprung", band(rausch(.25), 300, 1500) * np.sin(np.pi * np.arange(n) / n) ** 2, .35)
    n = int(R * .3)
    t = zeit(.3)
    schreiben("landung", norm(np.sin(2 * np.pi * (95 * t - 90 * t ** 2)) * huelle(n, .003, .05), 1) + .5 * norm(band(rausch(.3), 150, 1200) * huelle(n, .003, .04), 1), .6)
    n = int(R * .2)
    schreiben("greifen", band(rausch(.2), 250, 1800) * huelle(n, .01, .04), .45)
    schreiben("ast_knarren", knarren(1.1, 170, 24), .55)
    s = 1.1
    n = int(R * s)
    x = norm(band(rausch(s), 200, 5000) * huelle(n, .001, .045), 1)
    for w, l in ((.05, .8), (.09, .5), (.17, .6), (.24, .3), (.4, .25)):
        k = norm(band(rausch(.2), 500, 4500) * huelle(int(R * .2), .001, .015), 1)
        x[int(w * R):int(w * R) + len(k)] += k * l
    schreiben("ast_bruch", x, .85)
    s = 3.2
    t = zeit(s)
    x = rausch(s)
    x = norm(band(x, 200, 700), 1) * (1 - t / s) + norm(band(x, 600, 1900), 1) * (t / s)
    schreiben("fallen", x * np.minimum(1, t / .8) * (.6 + .4 * t / s), .5)
    s = 3.4                       # der Faden unter Zug: Saite, die höher wird
    t = zeit(s)
    f = 70 * 2 ** (1.9 * (t / s) ** 1.6)
    ph = 2 * np.pi * np.cumsum(f) / R
    x = sum(np.sin(ph * m + m) / m ** 1.1 for m in range(1, 7)) * (.3 + .7 * t / s)
    x *= 1 + .5 * np.sin(2 * np.pi * np.cumsum(7 + 16 * t / s) / R)
    x = norm(x, 1) * .7 + .8 * np.interp(np.arange(len(t)), np.arange(len(t)), norm(knarren(s, 380, 34)[:len(t)], 1)) * t / s
    schreiben("faden_dehnen", x * np.minimum(1, t / .5), .55)
    s = 2.6
    t = zeit(s)
    n = len(t)
    x = norm(band(rausch(s), 900, 9000) * huelle(n, .0005, .012), 1)
    x += .7 * np.sin(2 * np.pi * np.cumsum(620 * np.exp(-t * 5) + 48) / R) * np.exp(-t * 2.4)
    x += .25 * np.sin(2 * np.pi * 1864 * t) * np.exp(-t * 1.9)
    schreiben("faden_riss", x, .85)
    s = 1.6
    t = zeit(s)
    n = len(t)
    x = np.sin(2 * np.pi * np.cumsum(34 + 60 * np.exp(-t * 14)) / R) * np.exp(-t * 3.6)
    x = norm(x, 1) + .7 * norm(band(rausch(s), 90, 900) * huelle(n, .002, .07), 1)
    schreiben("aufprall", x, .92)

    gl = sum(glocke(f, .7)[:int(R * .7)] * a for f, a in ((2350, 1), (3140, .5)))
    x = np.zeros(int(R * .8))
    for w, l in ((0, 1), (.09, .6)):
        i = int(w * R)
        x[i:i + len(gl)] += (gl * l)[:len(x) - i]
    schreiben("gloeckchen", x, .3)
    x = knarren(.42, 520, 40) + .5 * band(rausch(.42), 90, 260)      # Karrenrad
    schreiben("karren", x, .4)
    n = int(R * .05)
    schreiben("speiche", band(rausch(.05), 1800, 5200) * huelle(n, .0005, .006), .3)
    schreiben("blinker", band(rausch(.05), 500, 2600) * huelle(n, .0005, .009), .4)
    n = int(R * .5)
    t = zeit(.5)
    schreiben("fluegel", band(rausch(.5), 300, 2200) * np.maximum(0, np.sin(2 * np.pi * 11 * t)) ** 2 * (1 - t / .5), .45)
    x = np.zeros(int(R * .6))
    for w in (0, .24):
        t = zeit(.2)
        f0 = 520 - 500 * t
        k = np.sign(np.sin(2 * np.pi * np.cumsum(f0) / R)) * (1 + .8 * np.sign(np.sin(2 * np.pi * 73 * t)))
        x[int(w * R):int(w * R) + len(t)] += band(k, 700, 2400) * np.sin(np.pi * t / .2) ** .7
    schreiben("kraehe", x, .3)

    for i, (f0, name) in enumerate(((118, "stimme_tief"), (172, "stimme_mittel"), (228, "stimme_hoch"), (300, "stimme_kind"))):
        t = zeit(.09)
        k = np.sign(np.sin(2 * np.pi * np.cumsum(f0 * (1 - .8 * t)) / R))
        schreiben(name, (band(k, 260, 620) + .5 * band(k, 900, 1700)) * np.sin(np.pi * t / .09), .3)
    t = zeit(.06)
    schreiben("auswahl", np.sin(2 * np.pi * 420 * t) * np.exp(-t * 60), .3)
    t = zeit(.18)
    schreiben("gewaehlt", (np.sin(2 * np.pi * 330 * t) + .5 * np.sin(2 * np.pi * 495 * t)) * np.exp(-t * 24), .3)

    n = int(R * .45)
    t = zeit(.45)
    schreiben("stoss", norm(np.sin(2 * np.pi * np.cumsum(50 + 90 * np.exp(-t * 20)) / R) * np.exp(-t * 9), 1) + .6 * norm(band(rausch(.45), 200, 2600) * huelle(n, .001, .04), 1), .85)
    schreiben("blech", blech(1.3, 210) + .8 * band(rausch(1.3), 500, 5000) * huelle(int(R * 1.3), .001, .03), .75)
    n = int(R * .7)
    schreiben("holz_splittern", band(rausch(.7) * (Z.random(n) > .5), 300, 3800) * huelle(n, .001, .08) + .4 * knarren(.7, 260, 40)[:n], .7)
    n = int(R * .28)
    schreiben("schwung", band(rausch(.28), 500, 2200) * np.sin(np.pi * np.arange(n) / n) ** 3, .5)
    for name, s, f0 in (("verrueckter_schrei", 1.1, 210), ("verrueckter_atem", 1.4, 0), ("verrueckter_lachen", 1.0, 160)):
        t = zeit(s)
        n = len(t)
        if name.endswith("atem"):
            x = band(rausch(s), 500, 2100) * np.maximum(0, np.sin(2 * np.pi * 2.1 * t)) ** 1.4
        else:
            f = f0 * (1 + .5 * np.sin(np.pi * t / s) + .12 * np.sin(2 * np.pi * 9 * t) + .05 * band(rausch(s), 1, 30, .3) * 6)
            k = np.sign(np.sin(2 * np.pi * np.cumsum(f) / R)) + .6 * rausch(s)
            x = band(k, 480, 1300) + .6 * band(k, 1900, 3200)
            x *= np.sin(np.pi * t / s) ** .6
            if name.endswith("lachen"):
                x *= np.maximum(0, np.sin(2 * np.pi * 6 * t)) ** .8
        schreiben(name, x, .5)
    schreiben("stadt_glocke", glocke(174.6, 4.0), .4)
    t = zeit(5.0)
    schreiben("schluss", sum(np.sin(2 * np.pi * f * t) / (i + 1) for i, f in enumerate((55, 82.4, 110, 164.8, 220))) * np.sin(np.pi * t / 5) ** 1.2, .4)


    t = zeit(.2)                  # Gummiball auf Stein
    n = len(t)
    schreiben("ball", np.sin(2 * np.pi * (185 * t - 210 * t ** 2)) * huelle(n, .002, .035) + .6 * band(rausch(.2), 500, 3200) * huelle(n, .001, .016), .5)
    t = zeit(1.3)                 # Eisentörchen, lange nicht geölt
    f = 620 + 240 * np.sin(np.pi * t / 1.3) + 26 * np.sin(2 * np.pi * 13 * t)
    x = np.sin(2 * np.pi * np.cumsum(f) / R) + .5 * np.sin(2 * np.pi * np.cumsum(f * 2.71) / R)
    x *= np.maximum(0, np.sin(2 * np.pi * 1.6 * t + .4)) ** .6 * (.6 + .4 * np.sin(2 * np.pi * 31 * t)) * np.sin(np.pi * t / 1.3) ** .5
    x = band(x, 500, 3400)
    x[-int(R * .3):] += blech(.3, 330) * .5
    schreiben("tor", x, .4)

    # Kleinigkeiten an der Straße
    n = int(R * .5)                # Steinplatte, klingt wie ein Klangstein. Hell genug, um über dem Stadtbrummen zu liegen.
    t = zeit(.5)
    x = np.sin(2 * np.pi * 1050 * t) * huelle(n, .002, .09) + .3 * np.sin(2 * np.pi * 1050 * 2.76 * t) * huelle(n, .001, .03)
    schreiben("platte", x + .25 * norm(band(rausch(.5), 700, 2600) * huelle(n, .001, .01), 1), .45)
    n = int(R * .55)
    t = zeit(.55)
    x = norm(band(rausch(.55), 500, 3800) * huelle(n, .004, .07), 1)
    x += .5 * np.sin(2 * np.pi * np.cumsum(380 + 900 * t) / R) * huelle(n, .03, .06)
    schreiben("platsch", x, .45)
    x = glocke(1320, 1.4)
    x[int(R * .28):] += glocke(1046, 1.4)[:len(x) - int(R * .28)]
    schreiben("klingel", x, .35)
    x = np.zeros(int(R * .9))
    for i in range(9):
        k = glocke(2480, .4) * (.5 + .5 * (i % 2))
        w = int(R * (.028 * i))
        x[w:w + len(k)] += k[:len(x) - w]
    schreiben("fahrradklingel", x, .3)
    x = np.zeros(int(R * .9))
    for w, f, l in ((0, 900, .5), (.09, 700, .5), (.3, 1500, 1), (.38, 1750, .8), (.45, 1600, .6), (.58, 2100, .4)):
        k = np.sin(2 * np.pi * f * zeit(.08)) * huelle(int(R * .08), .001, .012) + .5 * band(rausch(.08), 1200, 5000) * huelle(int(R * .08), .001, .006)
        x[int(R * w):int(R * w) + len(k)] += k * l
    schreiben("automat", x, .4)
    n = int(R * .3)
    x = .5 * norm(band(rausch(.3), 1800, 6000) * huelle(n, .02, .04), 1)
    k = norm(blech(.16, 720) * huelle(int(R * .16), .001, .03), 1)
    x[int(R * .12):int(R * .12) + len(k)] += k
    schreiben("klappe", x, .35)
    t = zeit(.5)
    x = (np.sin(2 * np.pi * 1180 * t) + .8 * np.sin(2 * np.pi * 1480 * t) + .25 * band(rausch(.5), 1000, 3000)) * np.sin(np.pi * t / .5) ** .4
    schreiben("pfiff", x * (1 - .7 * ((t > .17) & (t < .23))), .3)
    x = np.zeros(int(R * .6))
    for w, f0 in ((0, 3100), (.13, 3700), (.3, 3300)):
        t = zeit(.09)
        k = np.sin(2 * np.pi * np.cumsum(f0 + 900 * np.sin(np.pi * t / .09)) / R) * np.sin(np.pi * t / .09)
        x[int(R * w):int(R * w) + len(k)] += k
    schreiben("piep", x, .25)


def neubau():
    """Das Viertel hinter der Terrasse: sehr still, dafür hört man jede Kleinigkeit."""
    s = 24.0
    ruhe = .8 * norm(band(rausch(s), 90, 420, .7) * (.5 + .5 * boeen(s)), 1) + .18 * flaeche(s, (110, 164.8, 220.2), 2)
    schreiben("neubau_schleife", ruhe, .34)

    def klick(f, laenge=.05, ab=.012):
        n = int(R * laenge)
        return band(Z.standard_normal(n), f * .7, f * 1.5) * huelle(n, .001, ab)

    x = np.zeros(int(R * .9))
    for wann, laut in ((0, 1), (.09, .5), (.2, .7)):
        k = klick(2400)
        x[int(wann * R):int(wann * R) + len(k)] += k * laut * 3
    t = zeit(.9)
    x += .16 * sum(np.sin(2 * np.pi * f * t) / (i + 1) for i, f in enumerate((100, 200, 300, 500))) * huelle(len(t), .12, .3)
    schreiben("lampe_an", x, .5)

    x = np.zeros(int(R * .5))
    for wann, f, laut in ((0, 700, .5), (.13, 260, 1.0), (.14, 1500, .6)):
        k = klick(f, .2, .035)
        x[int(wann * R):int(wann * R) + len(k)] += norm(k, laut)
    schreiben("schalter", x, .7)

    n = int(R * .34)
    x = norm(band(Z.standard_normal(n), 240, 900) * huelle(n, .002, .035), 1) + .5 * norm(band(Z.standard_normal(n), 1500, 3400) * huelle(n, .001, .02), 1)
    schreiben("stein", x, .7)

    x = knarren(.6, 260, 34) + .25 * norm(band(rausch(.6), 700, 2200) * huelle(int(R * .6), .1, .2), .5)
    schreiben("seil", x, .5)

    s = 5.0
    b = band(rausch(s), 900, 5200, .5) * (.6 + .4 * boeen(s, ((7, .5), (13, .4), (29, .3))))
    x = norm(b, 1) * np.minimum(1, zeit(s) / .9) * np.minimum(1, (s - zeit(s)) / 1.8)
    schreiben("wasser", x, .45)

    # Der erste Morgen: ein wenig Luft, dann nach und nach ein paar Vögel. Bewusst keine Musik.
    s = 19.0
    x = norm(band(rausch(s), 180, 900) * (.6 + .4 * boeen(s, ((9, .5), (17, .3)))), .1)
    x *= np.minimum(1, zeit(s) / 5) * np.clip((s - zeit(s)) / 4.0, 0, 1)
    for _ in range(16):
        an, f, l = Z.uniform(6, 16.5), Z.uniform(2300, 3600), Z.uniform(.06, .16)
        for k in range(Z.integers(2, 5)):
            tt = zeit(l)
            ruf = np.sin(2 * np.pi * (f * tt + Z.uniform(-1, 1) * 2600 * tt ** 2)) * np.sin(np.pi * tt / l) ** 2
            i = int((an + k * l * 1.35) * R)
            x[i:i + len(ruf)] += ruf * .09
    schreiben("morgen", x, .6)


def strecken():
    """Kabel, Rohr, Bremse und der tiefe Ton, wenn etwas nah ist."""
    s = 1.0
    n = int(R * s)
    an = (Z.random(n) > .985) * Z.uniform(.4, 1, n)
    x = norm(band(an, 900, 7000), 1) * huelle(n, .001, .3) + .5 * np.sign(np.sin(2 * np.pi * 50 * zeit(s))) * huelle(n, .002, .16) * band(rausch(s), 400, 3000)
    schreiben("funken", x, .6)
    s = 1.0
    n = int(R * s)
    x = band((Z.random(n) > .996) * 1.0, 1500, 8000) * np.linspace(.3, 1, n)
    schreiben("knistern", x, .4)
    s = 1.3
    n = int(R * s)
    x = band(rausch(s), 1600, 7500, .5) * np.minimum(1, zeit(s) / .08) * np.minimum(1, (s - zeit(s)) / .5)
    schreiben("dampf", x, .4)
    s = 1.0
    x = knarren(s, 420, 17) + .3 * norm(blech(s, 300), 1) * huelle(int(R * s), .01, .3)
    schreiben("rohr", x, .4)
    s = 1.5
    t = zeit(s)
    x = band(np.sign(np.sin(2 * np.pi * np.cumsum(560 - 170 * t + 18 * np.sin(2 * np.pi * 21 * t)) / R)), 400, 2600)
    x = norm(x, 1) * np.sin(np.pi * t / s) ** .7 + .5 * norm(knarren(s, 180, 22)[:len(t)], 1)
    schreiben("bremse", x, .5)
    s = 2.0
    n = int(R * s)
    x = norm(blech(s, 92), 1) + norm(band(rausch(s), 60, 700) * huelle(n, .002, .16), 1) + .4 * norm(band(rausch(s), 900, 5000) * huelle(n, .004, .2), 1)
    schreiben("aufprall_blech", x, .85)
    s = .7
    x = np.zeros(int(R * s))
    for _ in range(14):
        w, f = Z.uniform(0, .3) ** 1.4, Z.uniform(2400, 6200)
        k = np.sin(2 * np.pi * f * zeit(.16)) * huelle(int(R * .16), .0005, .03)
        i = int(w * R)
        x[i:i + len(k)] += k * Z.uniform(.3, 1)
    schreiben("glas", x + .3 * norm(band(rausch(s), 2500, 8000) * huelle(len(x), .001, .03), 1), .4)
    n = int(R * .3)                # Schritte über der Kellerdecke
    schreiben("schritt_oben", norm(band(rausch(.3), 50, 260) * huelle(n, .004, .05), 1), .6)
    s = 12.0                       # tief, fast nur zu spüren, dazu ein langsamer Puls
    t = zeit(s)
    x = .7 * flaeche(s, (41.2, 43.7, 61.7), 3) + .25 * norm(band(rausch(s), 60, 190, .6) * (.4 + .6 * boeen(s)), 1)
    puls = np.zeros(len(t))
    for k in range(10):
        for d, l in ((0, 1), (.26, .6)):
            i = int((k * 1.2 + d) * R)
            m = int(R * .22)
            puls[i:i + m] += l * np.sin(2 * np.pi * np.cumsum(38 + 34 * np.exp(-zeit(.22) * 30)) / R)[:m] * huelle(m, .006, .06)
    schreiben("spannung_schleife", x + .9 * puls, .6)


def strasse():
    """Der Vogel im Käfig und die Tür, die er selbst zudrückt."""
    s = .9
    x = np.zeros(int(R * s))
    for w, f, l in ((.02, 3900, .07), (.13, 4500, .05), (.2, 4200, .09), (.42, 4700, .05), (.5, 4100, .11)):
        t = zeit(l)
        ton = np.sin(2 * np.pi * np.cumsum(f + 700 * np.sin(np.pi * t / l) + 160 * np.sin(2 * np.pi * 38 * t)) / R)
        i = int(w * R)
        x[i:i + len(t)] += ton * np.sin(np.pi * t / l) ** 1.5
    schreiben("vogel", x, .3)
    s = .5
    n = int(R * s)
    x = np.zeros(n)
    for _ in range(9):                                      # schlagende Flügel
        i = int(Z.uniform(0, .36) * R)
        m = int(R * .05)
        x[i:i + m] += band(rausch(.05), 300, 1900)[:m] * np.hanning(m)
    schreiben("fluegel", x, .3)
    s = 1.4
    x = knarren(s, 210, 13) * np.minimum(1, zeit(s) / .15)
    schreiben("tuer_auf", x, .4)
    s = .5
    n = int(R * s)
    x = norm(band(rausch(s), 70, 420) * huelle(n, .002, .07), 1) + .35 * norm(blech(s, 340), 1) * huelle(n, .002, .08)
    schreiben("tuer_zu", x, .6)


def land():
    """Das offene Land: Luft und Lerchen, ein Bach, Wind, Regen und die Grillen am See."""
    s = 26.0
    x = norm(band(rausch(s), 170, 800, .5) * (.45 + .55 * boeen(s)), 1) * .5
    for _ in range(9):                                              # Lerchen: lange, schnelle Triller hoch oben
        an, d = Z.random() * s, Z.uniform(.9, 2.2)
        t = zeit(d)
        takt = Z.uniform(11, 17)
        f = Z.uniform(2900, 3700) + 520 * np.sign(np.sin(2 * np.pi * takt * t)) * np.sin(2 * np.pi * takt * .37 * t)
        lied = np.sin(2 * np.pi * np.cumsum(f) / R) * np.abs(np.sin(np.pi * takt * t)) * np.sin(np.pi * t / d) ** .7
        streuen(x, lied, an, Z.uniform(.03, .09))
    schreiben("land_schleife", x, .36)

    s = 16.0
    x = norm(band(rausch(s), 380, 1500, .5) * (.75 + .25 * boeen(s, ((5, .5), (9, .4), (17, .3)))), 1) * .5
    for _ in range(90):
        f, d = Z.uniform(420, 1250), Z.uniform(.05, .13)
        t = zeit(d)
        streuen(x, np.sin(2 * np.pi * (f * t + f * 1.6 * t ** 2)) * huelle(len(t), .006, d * .4), Z.random() * s, Z.uniform(.05, .2))
    schreiben("bach_schleife", x, .42)

    s = 18.0
    x = norm(band(rausch(s), 900, 7000, .5) * (.7 + .3 * boeen(s)), 1) * .6 + norm(band(rausch(s), 160, 700, .5), 1) * .25
    tropfen = band((Z.random(len(x)) > .9988) * Z.uniform(.4, 1, len(x)), 1400, 6000)
    schreiben("regen_schleife", x + .5 * norm(tropfen, 1), .42)

    s = 20.0
    x = norm(band(rausch(s), 120, 420, .5) * (.5 + .5 * boeen(s)), 1) * .16
    for f, takt, laut in ((4150, 2.1, .16), (4480, 2.6, .1), (3900, 1.7, .08)):  # Grillen
        t = zeit(s)
        n = round(takt * s) / s
        an = np.clip(np.sin(2 * np.pi * n * t) * 3 - 1.2, 0, 1)
        x += laut * np.sin(2 * np.pi * f * t) * (.5 + .5 * np.sin(2 * np.pi * round(38 * s) / s * t)) * an
    for _ in range(12):                                             # Wasser am Ufer
        d = Z.uniform(.5, 1.1)
        streuen(x, norm(band(rausch(d), 260, 900) * np.sin(np.pi * zeit(d) / d) ** 2, 1), Z.random() * s, Z.uniform(.05, .12))
    schreiben("see_schleife", x, .3)

    s = 3.4                                                         # eine Böe, die heranrollt und vorbeizieht
    t = zeit(s)
    form = np.sin(np.pi * np.clip(t / s, 0, 1) ** .7) ** 1.6
    x = norm(band(rausch(s), 170, 620, .5) * form, 1) + .35 * norm(band(rausch(s), 760, 1000, .1) * form ** 3, 1)
    schreiben("boe", x, .7)

    for nr, (s, hart) in enumerate(((5.5, .9), (6.5, .25)), 1):     # Donner, einmal nah und einmal fern
        t = zeit(s)
        x = norm(band(rausch(s), 26, 150, .5) * np.exp(-t * .75) * (.4 + .6 * boeen(s, ((3, .5), (7, .5), (11, .4)))), 1)
        n = int(R * .5)
        x[:n] += hart * norm(band(rausch(.5)[:n], 120, 1600, .5) * huelle(n, .004, .12), 1)
        x *= np.minimum(1, t / (.02 if nr == 1 else .8))
        schreiben(f"donner{nr}", x, .75 if nr == 1 else .55)

    t = zeit(.9)                                                    # Schnauben
    x = norm(band(rausch(.9), 160, 900, .5) * (.55 + .45 * np.sign(np.sin(2 * np.pi * 21 * t + 3 * t ** 2))) * huelle(len(t), .05, .22), 1)
    schreiben("schnauben", x, .5)
    t = zeit(1.5)                                                   # Wiehern
    f = 760 + 260 * np.exp(-((t - .25) / .18) ** 2) - 300 * np.clip(t - .4, 0, 2) + 52 * np.sin(2 * np.pi * 12 * t)
    ph = 2 * np.pi * np.cumsum(f) / R
    x = sum(np.sin(ph * k) / k for k in (1, 2, 3, 4)) * np.sin(np.pi * t / 1.5) ** .6 * (.75 + .25 * np.sin(2 * np.pi * 12 * t))
    schreiben("wiehern", band(x, 500, 3200, .4), .42)
    n = int(R * .16)                                                # ein Huf auf weichem Boden
    x = norm(band(Z.standard_normal(n), 55, 260) * huelle(n, .002, .035), 1) + .2 * norm(band(Z.standard_normal(n), 400, 1300) * huelle(n, .001, .015), 1)
    schreiben("huf", x, .6)

    s = .5                                                          # ein Schritt im Wasser
    t = zeit(s)
    x = norm(band(rausch(s), 420, 3000, .5) * huelle(len(t), .012, .09), 1)
    for _ in range(5):
        f, i = Z.uniform(600, 1500), int(Z.uniform(.05, .3) * R)
        tt = zeit(.07)
        x[i:i + len(tt)] += .25 * np.sin(2 * np.pi * (f * tt + 5200 * tt ** 2)) * huelle(len(tt), .004, .02)
    schreiben("waten", x, .5)
    t = zeit(.3)                                                    # Frosch
    x = np.sign(np.sin(2 * np.pi * 172 * t)) * (np.sin(2 * np.pi * 27 * t) > -.2) * np.sin(np.pi * t / .3) ** .5
    schreiben("frosch", band(x, 500, 1800, .4), .36)
    t = zeit(.45)                                                   # Gras streift am Mantel
    schreiben("schritt_gras", norm(band(rausch(.45), 1300, 5200, .5) * huelle(len(t), .03, .08), 1) + .5 * norm(band(rausch(.45), 160, 480, .5) * huelle(len(t), .004, .05), 1), .4)


def tiere():
    """Die Katze: ein kurzes und ein längeres Miauen."""
    for nr, (s, tief, hoch) in enumerate(((.46, 560, 780), (.72, 500, 860)), 1):
        t = zeit(s)
        u = t / s
        f = tief + (hoch - tief) * np.sin(np.pi * np.clip(u * 1.15, 0, 1)) ** .8 - 90 * u + 6 * np.sin(2 * np.pi * 23 * t)
        ph = 2 * np.pi * np.cumsum(f) / R
        # Das Maul geht auf und wieder zu, dabei wandern die Obertöne: mi, a, u.
        offen = np.sin(np.pi * np.clip((u - .08) / .8, 0, 1)) ** 1.2
        x = np.zeros(len(t))
        for k in range(1, 9):
            oberton = f * k
            a = 900 + 700 * offen
            x += np.sin(ph * k) * (np.exp(-((oberton - a) / 520) ** 2) + .4 * (1 - offen) * np.exp(-((oberton - 2500) / 500) ** 2) + .16 / k)
        x += .05 * band(rausch(s), 1500, 5000)
        x *= np.minimum(1, t / .035) * np.minimum(1, (s - t) / .16) ** 1.3
        schreiben(f"miau{nr}", band(x, 380, 4200, .4), .5)


def lager():
    """Feuer, Pusten, köchelnder Topf und der Regen auf den Blättern."""
    s = 12.0
    x = norm(band(rausch(s), 60, 420, .5) * (.7 + .3 * boeen(s, ((7, .5), (13, .4), (19, .3)))), 1) * .32
    for _ in range(150):                                            # Knacken im Holz
        d = Z.uniform(.008, .05)
        n = int(R * d)
        streuen(x, norm(band(rausch(d), 700, 5200), 1) * huelle(n, .0006, d * .25), Z.random() * s, Z.uniform(.08, .5) ** 1.5)
    schreiben("feuer_schleife", x, .42)
    s = 9.0
    x = np.zeros(int(R * s))
    for _ in range(130):                                            # Blasen steigen auf
        f, d = Z.uniform(150, 420), Z.uniform(.04, .1)
        t = zeit(d)
        streuen(x, np.sin(2 * np.pi * (f * t + f * 2.4 * t ** 2)) * huelle(len(t), .006, d * .35), Z.random() * s, Z.uniform(.1, .5))
    schreiben("koecheln_schleife", x, .3)
    s = 1.0
    x = band(rausch(s), 260, 2400, .5) * np.sin(np.pi * np.minimum(1, zeit(s) / .9)) ** 1.4
    schreiben("pusten", x, .3)
    s = 1.5
    n = int(R * s)
    x = band(rausch(s), 90, 1400, .5) * np.minimum(1, zeit(s) / .18) * np.exp(-zeit(s) / .5)
    schreiben("feuer_an", x, .42)
    s = .26
    n = int(R * s)
    x = sum(np.sin(2 * np.pi * f * zeit(s)) * a for f, a in ((1380, 1), (2210, .6), (3170, .4))) * huelle(n, .001, .05)
    schreiben("deckel", x + .3 * band(rausch(s), 1500, 6000) * huelle(n, .001, .02), .3)
    s = 20.0
    x = norm(band(rausch(s), 500, 4200, .5) * (.72 + .28 * boeen(s)), 1) * .5
    for _ in range(260):                                            # dicke Tropfen von den Ästen
        f, d = Z.uniform(500, 1500), Z.uniform(.012, .04)
        streuen(x, np.sin(2 * np.pi * f * zeit(d)) * huelle(int(R * d), .001, d * .3), Z.random() * s, Z.uniform(.05, .3))
    schreiben("waldregen_schleife", x, .4)


def rudel():
    """Bellen in drei Größen, Knurren, Winseln, Raufen, Fressen. Dazu die Glocke von weit her und ein Loser."""
    def laut(s, tief, hoch, rau, form, atem=.12):
        t = zeit(s)
        u = t / s
        f = tief + (hoch - tief) * np.sin(np.pi * np.clip(u * 1.5, 0, 1)) ** .7
        f *= 1 + rau * .06 * band(rausch(s), 20, 90) / .1
        ph = 2 * np.pi * np.cumsum(f) / R
        x = sum(np.sin(ph * k + k) * (np.exp(-((f * k - form) / (form * .55)) ** 2) + .1 / k) for k in range(1, 14))
        x = norm(x * (1 + rau * band(rausch(s), 30, 140) * 3), 1) + atem * norm(band(rausch(s), form, form * 4), 1)
        return x * np.minimum(1, t / .012) * np.minimum(1, (s - t) / (s * .55)) ** 1.5

    for name, s, tief, hoch, rau, form in (("bellen_tief", .3, 130, 265, .9, 620), ("bellen_hell", .2, 260, 520, .5, 1050), ("bellen_jung", .15, 420, 800, .3, 1500)):
        x = np.concatenate([laut(s, tief, hoch, rau, form), np.zeros(int(R * .12))])
        n = int(R * .055)
        x[n:] += .22 * x[:-n]                                       # Hall zwischen den Hütten
        schreiben(name, x, .5)
    s = 1.5
    t = zeit(s)
    zug = np.sin(2 * np.pi * 27 * t + 2.5 * np.sin(2 * np.pi * 1.1 * t))
    x = norm(band(np.sign(zug) * (.6 + .4 * band(rausch(s), 30, 120) * 4) + .5 * rausch(s), 85, 520, .5) * (.55 + .45 * np.maximum(0, zug)), 1)
    schreiben("knurren", x * np.sin(np.pi * t / s) ** .7, .5)
    s = .75
    t = zeit(s)
    f = 1250 - 480 * (t / s) ** 1.4 + 40 * np.sin(2 * np.pi * 9 * t)
    ph = 2 * np.pi * np.cumsum(f) / R
    schreiben("winseln", (np.sin(ph) + .3 * np.sin(2 * ph)) * np.sin(np.pi * t / s) ** 1.2 + .03 * band(rausch(s), 1500, 5000), .22)
    s = 1.3
    x = np.zeros(int(R * s))
    for k, (d, a, b, form) in enumerate(((.24, 180, 380, 800), (.16, 330, 640, 1200), (.26, 150, 330, 700), (.14, 380, 720, 1400), (.22, 170, 420, 900))):
        streuen(x, laut(d, a, b, 1.0, form, .3), .05 + k * .21 + Z.uniform(0, .05), Z.uniform(.7, 1))
    schreiben("raufen", x, .5)
    s = .5
    x = np.zeros(int(R * s))
    for k in range(4):
        n = int(R * .07)
        streuen(x, norm(band(Z.standard_normal(n), 320, 2600, .5), 1) * huelle(n, .008, .02), .04 + k * .11, Z.uniform(.5, 1))
    schreiben("schmatzen", x, .26)

    x = np.concatenate([glocke(174.6, 5.0), np.zeros(int(R * 2.0))])  # dieselbe Glocke wie in der Stadt, von weit her
    fern = np.zeros(len(x))
    for k in range(9):
        n = int(R * (.02 + .19 * k + .03 * Z.random()))
        fern[n:] += band(x, 90, 900 - 70 * k, .5)[:len(x) - n] * .72 ** k
    schreiben("glocke_fern", fern * np.linspace(1, 0, len(fern)) ** .4, .4)
    s = 1.6                                                         # ein Loser wird straff
    t = zeit(s)
    f = 96 + 210 * (1 - np.exp(-t * 3.2))
    ph = 2 * np.pi * np.cumsum(f) / R
    x = sum(np.sin(ph * k * (1 + .002 * k)) / k ** 1.3 for k in range(1, 8)) * np.minimum(1, t / .02) * np.exp(-t * 1.5)
    schreiben("loser_greift", x, .5)


if __name__ == "__main__":
    schleifen()
    einzeln()
    fenstermusik()
    neubau()
    strecken()
    strasse()
    land()
    tiere()
    lager()
    rudel()
