"""Die Musik. Jedes Gebiet hat ein eigenes, leises Stück mit viel Luft darin.

Sie begleitet Orte, nie eine Person: kein Thema für jemanden, kein Einsatz auf ein Ereignis.
Zwischen zwei Durchläufen ist lange Stille, siehe spiel/klang.rs.
Aufruf:  python3 musik.py  oder  python3 musik.py --neu musik_wald
"""
import sys
from concurrent.futures import ProcessPoolExecutor

from klangbau import *


def spiele(ziel, z, was, wann, noten, laut=.5, seite=None, **p):
    for i, note in enumerate(noten.split()):
        if note != "-":
            streuen(ziel, was(z, note, laut=laut * z(.88, 1.08), **p), wann + i * z(0, .02))


def folge(ziel, z, was, schlag, text, laut=.5, von=0.0, wackeln=.03, **p):
    """Noten der Reihe nach. "D4:2" heißt zwei Schläge, "-:3" drei Schläge Pause, "D4+F4" zusammen."""
    t = von
    for wort in text.split():
        noten, _, wie_lang = wort.partition(":")
        d = float(wie_lang or 1) * schlag
        for note in noten.split("+"):
            if note != "-":
                extra = {"dauer": d * 1.05} if was in (klavier, streicher, pfeife) else {}
                if was is glas:
                    extra = {"dauer": d * 1.6}
                streuen(ziel, was(z, note, laut=laut * z(.85, 1.1), **extra, **p), max(0, t + z(-wackeln, wackeln)))
        t += d
    return t


def musik_aufbruch(z):
    """Ein gewöhnlicher Morgen in der Stadt, hell und ohne Eile."""
    x = leer(92)
    s = 1.18
    akkorde = [("D3 A3", "D3 A3 E4 F#4"), ("G2 D3", "G2 D3 B3 F#4"), ("B2 F#3", "B2 F#3 A3 D4"), ("A2 E3", "A2 E3 B3 D4"),
               ("G2 D3", "G2 D3 A3 B3"), ("E3 B3", "E3 B3 D4 G4"), ("A2 E3", "A2 E3 C#4 G4"), ("D3 A3", "D3 A3 D4 E4")] * 2
    for i, (tief, gebrochen) in enumerate(akkorde):
        wann = .4 + i * 4 * s
        if wann > 80:
            break
        streuen(x, flaeche(z, tief.split() + [gebrochen.split()[2]], 4 * s + 4, hell=620, an=2.2, aus=3.6), max(0, wann - .8), .42)
        muster = (0, 1, 2, 3) if i % 2 == 0 else (0, 2, 1, 3)
        for k, m in enumerate(muster):
            if z() < .9:
                note = gebrochen.split()[m]
                streuen(x, klavier(z, note, 3.2, z(.34, .46)), wann + k * s * .98 + z(-.02, .03), .8, z(-.2, .2))
    folge(x, z, klavier, s, "-:8 F#5:3 E5:1 D5:4 -:2 A4:2 B4:4 -:4 D5:2 E5:2 B4:4 -:2 A4:6 -:4 F#5:2 G5:1 F#5:1 E5:4 -:2 D5:2 B4:6 -:2 A4:8", .4, .4)
    return raum(leiern(x, z, .5), z, 2.6, .42), -29


def musik_wald(z):
    """Unter den Bäumen, kurz vor der Dämmerung."""
    x = leer(104)
    for i, a in enumerate((["D2", "A2"], ["D2", "A2", "F3"], ["Bb1", "F2", "D3"], ["C2", "G2", "E3"], ["D2", "A2", "E3"], ["G2", "D3", "Bb3"], ["A1", "E2", "C3"], ["D2", "A2"])):
        streuen(x, flaeche(z, a, 17, hell=360, an=5, aus=6), i * 12.4, .8)
    t = 14.0
    for note, d, nach in (("A3", 7, None), ("F3", 6, None), ("G3", 7, "F3"), ("E3", 8, None), ("D3", 9, None), ("-", 6, None), ("C4", 6, None), ("Bb3", 7, "A3"), ("G3", 6, None), ("A3", 9, None)):
        if note != "-":
            streuen(x, streicher(z, note, d + 1.6, .5, an=1.6, aus=2.2, hell=700, nach=nach), t, .55, z(-.4, .4))
        t += d
    folge(x, z, klavier, 1.55, "-:4 D4:3 E4:2 F4:5 -:6 A3:2 C4:2 D4:6 -:5 F4:2 E4:2 C4:6 -:4 D4:3 A3:7 -:3 E4:2 D4:8", .34, 3, dumpf=1.7)
    return raum(leiern(x, z, 1.0), z, 4.2, .62, hoch=3600), -30


def musik_leere(z):
    """Kein Ort. Töne ohne Anfang, die sich aneinander reiben."""
    x = leer(96)
    for i, a in enumerate((["A1", "E2"], ["A1", "F2"], ["G1", "D2"], ["A1", "E2"])):
        streuen(x, flaeche(z, a, 30, hell=240, an=10, aus=11), i * 24, .8)
    t = 0.0
    for note in "E5 B4 C5 A4 - G5 E5 F5 B4 - A5 E5 D5 A4 - C5".split():
        if note != "-":
            streuen(x, glas(z, note, z(10, 14), .3), t, .7, z(-.8, .8))
            if z() < .5:
                streuen(x, glas(z, note, z(8, 11), .16), t + z(2, 4), .7, z(-.8, .8))
        t += 6.0
    return raum(x, z, 6.5, .85, hoch=4200), -31


def musik_forst(z):
    """Regen auf Blättern und ein Klavier, das irgendwo weit weg stehen könnte."""
    x = leer(98)
    for i, a in enumerate((["E2", "B2", "G3"], ["C2", "G2", "E3"], ["A1", "E2", "C3"], ["B1", "F#2", "D3"], ["E2", "B2", "F#3"], ["C2", "G2", "D3"], ["G2", "D3", "B3"], ["E2", "B2"])):
        streuen(x, flaeche(z, a, 16, hell=420, an=4.5, aus=5.5), i * 12, .62)
    folge(x, z, klavier, 1.32, "-:2 B4:1 G4:5 -:2 A4:1 F#4:5 -:3 G4:1 E4:4 D4:4 -:4 B4:1 D5:3 G4:4 -:3 F#4:1 G4:4 -:4 E4:2 F#4:2 B3:6 -:2 G4:1 E4:7", .36, 2, dumpf=1.4)
    folge(x, z, klavier, 1.32, "E3:8 C3:8 A2:8 B2:8 E3:8 C3:8 G2:8 E2:8", .3, 2, dumpf=1.8)
    return raum(leiern(x, z, .8), z, 3.4, .55, hoch=4200), -30


def musik_verfall(z):
    """Eine Spieluhr, die lange im Regen lag. Ein paar Zungen fehlen, die anderen sind verstimmt."""
    x = leer(100)
    for i, a in enumerate((["C2", "G2"], ["Ab1", "Eb2"], ["F2", "C3"], ["G1", "D2"], ["C2", "G2", "Eb3"], ["Ab1", "Eb2", "C3"], ["Bb1", "F2"], ["C2", "G2"])):
        streuen(x, flaeche(z, a, 17, hell=300, an=5, aus=6), i * 12.2, .8)
    lied = "G4 C5 Eb5 D5 C5 - G4 - Ab4 C5 Eb5 F5 - Eb5 - - D5 G5 Eb5 C5 D5 - B4 - C5 - - G4 - - - -".split()
    krumm = {n: z(-34, 22) for n in set(lied)}
    fehlt = {"F5"}
    t = 6.0
    for runde in range(3):
        for k, note in enumerate(lied):
            schlag = .78 + .02 * runde + .05 * np.sin(k * .5)
            if note != "-" and note not in fehlt and z() > .1 + .08 * runde:
                streuen(x, zunge(z, note, z(.2, .34), krumm[note]), t, 1, .25)
            elif note != "-":
                n = int(R * .05)          # nur das Klicken der Walze
                streuen(x, norm(band(z.z.standard_normal(n), 900, 3800) * huelle(n, .001, .008)) * .03, t, 1, .25)
            t += schlag
        t += 4.5
    return raum(leiern(x, z, 3.0), z, 3.2, .55, hoch=5000), -31


def musik_haeuser(z):
    """Leere Zimmer. Tiefe Saiten, die nirgends ankommen."""
    x = leer(96)
    for i, a in enumerate((["B1", "F#2"], ["B1", "G2"], ["A1", "E2"], ["Bb1", "F2"], ["B1", "F#2"], ["G1", "D2"])):
        streuen(x, flaeche(z, a, 21, hell=230, an=7, aus=8), i * 16, .85)
    t = 5.0
    for a, b, d in (("D3", "C#3", 9), ("F#3", "F3", 8), ("G3", None, 7), ("C#3", "D3", 10), ("E3", "Eb3", 9), ("F#3", None, 8), ("D3", "B2", 11)):
        streuen(x, streicher(z, a, d + 2, .5, an=2.4, aus=3.2, hell=560, nach=b), t, .6, z(-.6, .6))
        if z() < .6:
            streuen(x, streicher(z, "B2", d, .3, an=3, aus=3, hell=420), t + 2, .5, z(-.6, .6))
        t += d + z(2.0, 4.0)
    for wann, note in ((21, "F#5"), (49, "G5"), (76, "C#5")):
        streuen(x, klavier(z, note, 4, .22, dumpf=1.4), wann, .8, z(-.5, .5))
    return raum(x, z, 4.6, .7, hoch=3400), -31


def musik_stadt(z):
    """Alles greift ineinander. Kein Ton ist zu früh oder zu spät, und genau so geht es immer weiter."""
    s = .75
    takte = 28
    x = leer(s * 4 * takte)
    harmonie = ["F2 C4 F4 A4", "D2 A3 D4 F4", "Bb1 Bb3 D4 F4", "C2 G3 C4 E4", "F2 C4 F4 A4", "A2 C4 E4 A4", "Bb1 Bb3 D4 G4"] * 4
    for i, a in enumerate(harmonie):
        bass, *oben = a.split()
        wann = i * 4 * s
        streuen(x, pfeife(z, bass.replace("1", "2") if "1" in bass else bass, 4 * s * .98, .42), wann)
        for k in range(8):                                  # immer dieselben acht Zupfer
            streuen(x, zupfer(z, oben[(0, 1, 2, 1, 0, 1, 2, 1)[k]], .3 if k % 4 else .4, .22), wann + k * s / 2, 1, -.45 + .9 * (k % 2))
        if i % 14 >= 7:
            for k, note in enumerate(oben):
                streuen(x, pfeife(z, note, 4 * s * .98, .15), wann, 1, (-.5, 0, .5)[k])
    oben = "A4:4 F4:4 G4:4 E4:2 G4:2 F4:4 E4:4 D4:4"
    for r in (1, 3):
        folge(x, z, pfeife, s, oben, .2, r * 7 * 4 * s, wackeln=0)
    return raum(x, z, 1.9, .3, hoch=5200), -30


def musik_neubau(z):
    """Hier war noch niemand. Einzelne Töne, und dazwischen hört man, wie groß es ist."""
    x = leer(94)
    folge(x, z, klavier, 1.9, "-:1 E4+B4:5 -:1 F#4:4 C#5:3 -:3 G#4+B4:4 -:2 E5:4 D#5:3 -:3 B3+F#4:5 -:1 C#5:2 B4:6", .42, 0)
    folge(x, z, klavier, 1.9, "-:3 E2:9 -:2 A2:9 -:2 C#3:8 -:2 E2:9", .34, 0, dumpf=1.6)
    for wann, note in ((20, "B5"), (43, "E6"), (66, "G#5")):
        streuen(x, glas(z, note, 9, .22), wann, .8, z(-.8, .8))
    return raum(x, z, 5.2, .75, hoch=6000), -31


def musik_land(z):
    """Weit, warm, unfertig."""
    x = leer(112)
    for i, a in enumerate((["G2", "D3", "A3"], ["E2", "B2", "G3"], ["C2", "G2", "D3"], ["D2", "A2", "F#3"], ["G2", "D3", "B3"], ["B1", "F#2", "D3"], ["C2", "G2", "E3"], ["G2", "D3", "A3"])):
        streuen(x, flaeche(z, a, 19, hell=640, an=5, aus=6.5), i * 14, .72)
    t = 9.0
    for note, d in (("D4", 5), ("E4", 3), ("B3", 8), ("-", 4), ("G4", 5), ("F#4", 3), ("D4", 9), ("-", 5), ("A3", 4), ("B3", 4), ("D4", 5), ("E4", 9), ("-", 5), ("D4", 5), ("B3", 4), ("G3", 12)):
        if note != "-":
            streuen(x, streicher(z, note, d + 1.8, .5, an=1.2, aus=2.2, hell=1000), t, .5, -.25)
        t += d
    folge(x, z, klavier, 1.45, "-:12 G3:2 D4:2 A4:4 -:6 E4:2 B4:6 -:5 C4:2 G4:2 D5:5 -:6 F#4:2 A4:6 -:4 B4:2 D5:6 -:3 G3:2 D4:2 G4:6", .34, 0)
    return raum(leiern(x, z, .4), z, 4.0, .55, hoch=4800), -29


def musik_sumpf(z):
    """Viel Luft, tiefe Pfeifen und einzelne gezupfte Töne wie Tropfen. Nach der Mitte kommt eine Stimme dazu."""
    s = 204
    x = leer(s)
    klang = (["D2", "A2", "E3"], ["Bb1", "F2", "D3"], ["G1", "D2", "Bb2"], ["A1", "E2", "C3"], ["D2", "A2", "F3"], ["F1", "C2", "A2"],
             ["Bb1", "F2", "C3"], ["G1", "D2", "A2"], ["D2", "A2", "E3"], ["E2", "B2", "G3"], ["C2", "G2", "E3"], ["A1", "E2", "B2"])
    for i, a in enumerate(klang):
        streuen(x, flaeche(z, a, 23, hell=430, an=6, aus=8), i * 17, .8)
    toene = ("D4", "E4", "F4", "A4", "C5", "D5", "E5", "A5")
    t = 7.0
    while t < s - 12:                                                # Tropfen, die sich nie ganz einigen
        wo = z(-.7, .7)
        for k in range(int(z(1, 4))):
            streuen(x, zupfer(z, z.wahl(toene), z(.16, .34), z(.35, .7)), t + k * z(.4, .8), .5, wo)
        t += z(3.2, 7.5)
    folge(x, z, pfeife, 1.6, "-:12 D3:5 -:2 F3:3 E3:7 -:6 A2:6 -:2 C3:3 D3:8 -:7", .32)
    folge(x, z, glas, 1.6, "-:26 A4:4 -:3 G4:3 E4:6 -:9 D4:4 F4:3 E4:8 -:12 A4:4 C5:3 B4:3 G4:7", .2)
    folge(x, z, streicher, 1.7, "-:58 D4:4 E4:2 F4:3 A4:6 -:3 G4:3 F4:2 D4:8 -:4 C4:3 E4:3 D4:9", .36, hell=820)
    folge(x, z, klavier, 1.7, "-:70 D3:3 A3:3 E4:5 -:5 C3:3 G3:3 E4:6 -:5 A2:3 E3:3 B3:7", .3, dumpf=1.7)
    return raum(leiern(x, z, .6), z, 5.2, .62, hoch=4000), -30


def musik_getragen(z):
    """Langsam wie große Schritte. Zwei Akkorde wiegen hin und her, darüber eine einfache Melodie."""
    s = 128
    x = leer(s)
    for i in range(16):
        a = (["G1", "D2", "B2"], ["C2", "G2", "E3"], ["E2", "B2", "G3"], ["D2", "A2", "F#3"])[i // 2 % 4]
        streuen(x, flaeche(z, a, 12.5, hell=560, an=3.6, aus=5), i * 8, .8)
        for k in range(4):                                           # der Schritt
            streuen(x, zupfer(z, a[0], .34 if k % 2 == 0 else .22, .9), i * 8 + k * 2, .55, -.15 if k % 2 else .15)
    folge(x, z, streicher, 2.0, "-:4 D4:2 E4:1 G4:3 -:1 F#4:1 E4:2 B3:4 -:2 C4:2 D4:1 E4:3 D4:1 B3:1 A3:5 -:2 D4:2 E4:1 G4:2 A4:2 B4:4 -:1 A4:1 G4:2 E4:3 D4:2 G4:6", .42, hell=1000)
    folge(x, z, klavier, 1.0, "-:32 " + "G3:1 D4:1 B4:2 -:4 G3:1 E4:1 C5:2 -:4 " * 3 + "E3:1 B3:1 G4:2 -:4 D3:1 A3:1 F#4:2 -:4 " * 2, .28, dumpf=1.5)
    return raum(leiern(x, z, .35), z, 4.4, .56, hoch=4600), -28


def musik_versunken(z):
    """Dieselben Akkorde und dieselbe Melodie wie in seiner Stadt, nur viel älter: halb so schnell, von Glas und
    Klavier gespielt, und die acht Zupfer finden sich nicht mehr zusammen. Es ist hell hier, nicht traurig."""
    s = 1.55
    harmonie = ["F2 C4 F4 A4", "D2 A3 D4 F4", "Bb1 Bb3 D4 F4", "C2 G3 C4 E4", "F2 C4 F4 A4", "A2 C4 E4 A4", "Bb1 Bb3 D4 G4"]
    takte = 38
    x = leer(s * 4 * takte)
    for i in range(takte - 1):
        bass, *oben = harmonie[i % 7].split()
        wann = i * 4 * s
        streuen(x, flaeche(z, [bass, oben[0], oben[1]], 4 * s + 5, hell=620 + 90 * (i % 4), an=2.6, aus=4.5), wann, .62)
        dicht = (.34, .62, .85, .5)[i // 7 % 4]                      # mal fehlen viele Töne, mal wenige
        for k in range(8):
            if z() < dicht:
                was, extra = (zupfer, {"ab": z(.4, .8)}) if z() < .6 else (glas, {"dauer": 3.4})
                streuen(x, was(z, oben[(0, 1, 2, 1, 0, 1, 2, 1)[k]], laut=z(.14, .3), **extra), wann + k * s / 2 + z(-.09, .22), .7, -.6 + 1.2 * (k % 2))
        if i % 14 >= 9:
            streuen(x, streicher(z, oben[2], 4 * s, .16, hell=900), wann, .7, .3)
    lied = "A4:4 F4:4 G4:4 E4:2 G4:2 F4:4 E4:4 D4:4"
    folge(x, z, glas, s, lied, .3, 7 * 4 * s, wackeln=.06)
    folge(x, z, klavier, s, lied.replace("4:", "3:"), .4, 14 * 4 * s, wackeln=.05, dumpf=1.5)
    folge(x, z, streicher, s, "C4:6 A3:6 Bb3:8 G3:4 -:4", .3, 21 * 4 * s, hell=800)
    folge(x, z, klavier, s, "A4:4 F4:4 G4:4 E4:2 G4:2 F4:6 -:2 C5:4", .34, 28 * 4 * s, wackeln=.05, dumpf=1.3)
    folge(x, z, glas, s, "-:2 A5:2 -:2 F5:4 -:2 G5:2 -:3 E5:3 -:2 D5:6", .16, 28 * 4 * s, wackeln=.08)
    return raum(leiern(x, z, .8), z, 5.4, .6, hoch=4600), -29


def musik_gebirge(z):
    """Unten einzelne Klaviertöne in viel Raum. Es steigt mit ihm: Nach und nach kommen Streicher dazu, in der Mitte
    verschwindet fast alles im Rauschen, und danach ist es weit und hell."""
    s = 1.7
    x = leer(272)
    akkorde = ["D2 A2 F#3", "B1 F#2 D3", "G1 D2 B2", "A1 E2 C#3", "D2 A2 E3", "F#1 C#2 A2", "G1 D2 B2", "E2 B2 G3"]
    for i in range(17):
        a = akkorde[i % 8].split()
        wann = i * 15.2
        leise = .25 if 7 <= i <= 9 else 1
        streuen(x, flaeche(z, a, 21, hell=360 + 34 * i, an=5, aus=7), wann, .7 * max(.4, leise))
        if i > 3:
            streuen(x, streicher(z, a[2], 14, .3 * leise, an=4, aus=5, hell=760 + 30 * i), wann, .6, .35)
        if i > 10:
            streuen(x, streicher(z, a[1], 14, .34, an=4, aus=5, hell=900), wann, .6, -.35)
            streuen(x, flaeche(z, [a[2]], 18, hell=1500, an=6, aus=6), wann, .16)
    folge(x, z, klavier, s, "-:4 A3:2 D4:2 F#4:5 -:3 E4:2 D4:2 B3:6 -:4 D4:2 G4:2 A4:5 -:3 F#4:3 E4:6 -:3 A3:2 D4:2 A4:4 G4:2 F#4:6", .4, 0)
    folge(x, z, glas, s, "-:3 F#5:4 -:7 A5:3 -:6 E5:5 -:8 D5:4", .13, 48 * s, wackeln=.09)
    folge(x, z, streicher, s, "A4:4 F#4:2 G4:2 E4:6 -:2 F#4:3 D4:3 B3:7 -:2 D4:3 E4:3 F#4:4 A4:5 -:1 B4:4 A4:2 F#4:3 E4:3 D4:8", .46, 168, hell=1250)
    folge(x, z, klavier, s, "D4:1 A4:1 D5:4 -:4 C#4:1 A4:1 E5:4 -:4 B3:1 G4:1 D5:4 -:4 A3:1 F#4:1 A4:5 -:4 " * 2, .3, 172)
    return raum(leiern(x, z, .35), z, 6.2, .66, hoch=5200), -29


def musik_tal(z):
    """Warm und freundlich, im Dreiertakt. Beim ersten Mal ist jede Wiederholung noch etwas voller, danach bleibt sie
    gleich. Es fehlt nichts, und nichts kommt mehr dazu."""
    s = .62
    lied = ["G3 B3 D4 G4", "C3 E4 G4 C5", "G3 B3 D4 B4", "D3 A3 F#4 A4", "E3 B3 G4 B4", "C3 G3 E4 G4", "A2 E3 C4 E4", "D3 A3 D4 F#4"]
    melodie = "D5:2 B4:1 C5:2 E5:1 D5:3 A4:3 G4:2 B4:1 C5:2 B4:1 A4:3 F#4:3"
    x = leer(24 * s * 16 + 14)
    for runde in range(16):
        ab = runde * 24 * s
        for i, a in enumerate(lied):
            bass, *oben = a.split()
            wann = ab + i * 3 * s
            streuen(x, zupfer(z, bass, .4, .9), wann, .7, -.2)
            for k in (1, 2):
                streuen(x, zupfer(z, oben[(k + i) % 3], z(.2, .28), .55), wann + k * s + z(-.02, .02), .7, .25)
            if runde > 1:
                streuen(x, flaeche(z, [bass, oben[0], oben[1]], 3 * s + 2.4, hell=700, an=.9, aus=2), wann, .3)
        if runde % 2 or runde < 1:
            folge(x, z, klavier, s, melodie, .3, ab)
        if runde > 3 and runde % 4 in (0, 1):
            folge(x, z, pfeife, s, melodie, .2, ab)
        if runde > 5 and runde % 4 in (2, 3):
            folge(x, z, streicher, s, "D4:6 E4:6 G4:6 F#4:6", .26, ab, hell=900)
    return raum(leiern(x, z, .3), z, 3.0, .45, hoch=5200), -28


def musik_bleiben(z):
    """Wer bleibt. Dieselbe Melodie, immer langsamer, bis nur noch ein Ton übrig ist, der niemandem fehlt."""
    x = leer(74)
    streuen(x, flaeche(z, ["G2", "D3", "B3"], 60, hell=520, an=8, aus=20), 0, .8)
    toene = "D5 B4 C5 E5 D5 A4 G4 B4 C5 B4 A4 G4 D4 G4".split()
    t, schritt = 3.0, 1.3
    for n in toene:
        streuen(x, klavier(z, n, 7.0, .34, 1.4), t, .7, z(-.2, .2))
        t += schritt
        schritt *= 1.16
    y = raum(x, z, 5.5, .62, hoch=4200)
    y[:, -int(R * 12):] *= np.linspace(1, 0, int(R * 12)) ** 1.4
    return y, -29


def kasten_schleife(z):
    """Aus dem Spielkasten: kleine Metallzungen auf einer Walze. Läuft nahtlos und eiert ein wenig."""
    s = .235
    x = leer(64 * s)
    oben = ("G4 B4 D5 G5 - D5 B4 - A4 C5 E5 A5 - E5 C5 - B4 D5 G5 B5 - G5 D5 - C5 A4 F#4 D4 - F#4 A4 - "
            "G4 B4 D5 G5 - A5 G5 - E5 C5 G4 E5 - D5 C5 - B4 G4 D5 B4 A4 F#4 C5 A4 G4 - D4 - G4 - - -").split()
    unten = "G3 D4 A3 E4 G3 D4 D3 A3 G3 D4 C4 G3 D4 D3 G3 G3".split()
    for i, note in enumerate(oben):
        if note != "-":
            streuen(x, zunge(z, note, z(.3, .4), z(-.004, .004)), i * s + z(0, .012), 1, .15)
    for i, note in enumerate(unten):
        streuen(x, zunge(z, note, .3, .003), i * 4 * s, 1, -.2)
    return raum(leiern(x, z, .5), z, .7, .16), -24


def rauschen(z, s, tief, hoch, wellen):
    """Wind oder Wasser, das an- und abschwillt und ohne Naht von vorne anfängt."""
    x = leer(s)
    n = x.shape[1]
    roh = band(z.z.standard_normal(n), tief, hoch)
    roh = norm(roh) * (.35 + .65 * (.5 - .5 * np.cos(2 * np.pi * wellen * np.arange(n) / n)) ** 1.5)
    rand = int(R * .5)
    roh[:rand] *= np.linspace(0, 1, rand)
    roh[-rand:] *= np.linspace(1, 0, rand)
    x[0] += roh
    x[1] += np.roll(roh, int(R * .013))
    return x


def traum_schirme_schleife(z):
    """Regen, und keiner weiß, wer wer ist."""
    s = .62
    x = leer(48 * s)
    for i, a in enumerate((["C3", "G3", "D4"], ["D3", "A3", "F#4"], ["E3", "B3", "G4"], ["C3", "G3", "F#4"])):
        streuen(x, flaeche(z, a, 12 * s + 3, hell=900, an=2.4, aus=3.2), i * 12 * s, .42)
    folge(x, z, klavier, s, "G4 B4 F#5 - E5 - D5 - B4 G4 - - A4 D5 F#5 - A5 - G5 F#5 D5 - - - B4 E5 G5 - F#5 - E5 B4 - G4 - - F#4 B4 D5 - E5 - D5 - - B4 - -", .3, 0, dumpf=.8)
    for wann, note in ((5, "B5"), (17, "D6"), (29, "F#6"), (41, "B5")):
        streuen(x, glas(z, note, 5, .16), wann * s, .8, z(-.7, .7))
    return raum(leiern(x, z, .6), z, 3.2, .5, hoch=6000), -27


def traum_bahn_schleife(z):
    """Zwei Töne, die sich zu nah kommen und wieder auseinandergehen."""
    s = 30.0
    x = leer(s) + .5 * rauschen(z, s, 300, 1500, 3)
    for i, a in enumerate((["A2", "E3"], ["F2", "C3"], ["D2", "A2"], ["E2", "B2"])):
        streuen(x, flaeche(z, a, 10, hell=360, an=3, aus=3.5), i * 7.5, .7)
    for wann, a, b in ((1, "E4", "F4"), (8.5, "C4", "G4"), (16, "A3", "Bb3"), (23.5, "B3", "E4")):
        streuen(x, streicher(z, a, 5.4, .4, an=1.6, aus=2, hell=800), wann, .5, -.35)
        streuen(x, streicher(z, b, 4.8, .4, an=1.8, aus=2, hell=800), wann + .5, .5, .35)
    for wann, note in ((4.5, "E6"), (13, "C6"), (21, "A5"), (27.5, "B5")):
        streuen(x, glas(z, note, 4, .13), wann, .8, z(-.8, .8))
    return raum(x, z, 3.0, .45, hoch=4200), -29


def traum_band_schleife(z):
    """Schwer und gleichmäßig wie eine Maschine, und dann geht es von vorne los."""
    s = .84
    x = leer(40 * s)
    for i in range(20):
        streuen(x, zupfer(z, ("D2", "A2")[i % 2], .5, .5), i * 2 * s + z(0, .02), 1, 0)
        if i % 2:
            streuen(x, zupfer(z, "D3", .26, .3), i * 2 * s + s, 1, .25)
    folge(x, z, pfeife, s, "D3:2 E3:2 F3:2 G3:2 A3:2 C4:2 D4:4 -:4 D3:2 F3:2 G3:2 A3:2 C4:2 E4:2 F4:3 E4:1 D4:4", .34, 0)
    for i, a in enumerate((["D2", "A2"], ["F2", "C3"], ["G2", "D3"], ["D2", "A2"])):
        streuen(x, flaeche(z, a, 10 * s + 2.5, hell=420, an=2, aus=2.6), i * 10 * s, .5)
    return raum(leiern(x, z, .7), z, 2.4, .35, hoch=4200), -27


def traum_nummer_schleife(z):
    """Jeder Ton kommt nach der Hälfte der Zeit, die noch bleibt. Der letzte kommt nie."""
    halb = 15.0
    x = leer(2 * halb)
    for runde, noten in enumerate(("E3 B3 E4 F#4 G4 B4 C5 D#5 E5", "E3 A3 C4 E4 F#4 A4 B4 C5 D#5")):
        rest = halb
        for k, note in enumerate(noten.split()):
            streuen(x, klavier(z, note, max(1.2, rest * .6), .42 - .03 * k, dumpf=1.5), runde * halb + halb - rest, .9, -.3 + .07 * k)
            rest /= 2
    for i, a in enumerate((["E2", "B2"], ["C2", "G2"])):
        streuen(x, flaeche(z, a, halb + 4, hell=260, an=5, aus=5.5), i * halb, .7)
    return raum(x, z, 4.4, .6, hoch=3400), -30


def traum_zimmer_schleife(z):
    """Sieben Töne. In jeder Runde wird einer ausgetauscht, bis keiner mehr von vorhin da ist."""
    s = .52
    alt, neu = "D4 F#4 A4 B4 A4 F#4 E4".split(), "B3 E4 G4 A4 F#4 D4 D4".split()
    folge_ = (3, 1, 5, 0, 6, 2, 4)
    x = leer(8 * 9 * s) + .55 * rauschen(z, 8 * 9 * s, 180, 900, 8)
    lied = list(alt)
    for runde in range(8):
        von = runde * 9 * s
        for k, note in enumerate(lied):
            streuen(x, klavier(z, note, 2.2, z(.3, .38)), von + k * s + z(0, .02), .9, -.2 + .06 * k)
        for k, note in enumerate(("D3", "A3", "D3") if runde % 2 == 0 else ("G2", "D3", "A2")):
            streuen(x, zupfer(z, note, .3, .5), von + 3 * k * s, 1, .2)
        if runde < 7:
            lied[folge_[runde]] = neu[folge_[runde]]
    return raum(leiern(x, z, .5), z, 2.6, .4, hoch=4600), -27


def traum_treppe_schleife(z):
    """Kaufhausmusik. Die Leiter geht hinauf, und jedes Mal fängt sie einen Ton höher an, bis sie wieder unten ist."""
    s = .44
    leiter = "C4 D4 E4 F4 G4 A4 B4 C5 D5 E5 F5 G5".split()
    x = leer(48 * 4 * s) + .4 * rauschen(z, 48 * 4 * s, 220, 700, 6)
    baesse = "C3 A2 F2 G2 C3 A2 D3 G2".split()
    for t in range(48):
        von = t * 4 * s
        b = baesse[t % 8] if t % 2 == 0 else baesse[(t + 1) % 8]
        streuen(x, zupfer(z, b, .34, .5), von, 1, -.1)
        if t % 6 < 4:
            for k in range(4):
                streuen(x, klavier(z, leiter[min(11, t % 6 + k + (t // 6) % 5)], 1.4, z(.24, .32)), von + k * s + z(0, .015), .8, .15)
    return raum(leiern(x, z, .7), z, 2.2, .4, hoch=4200), -27


def traum_koffer_schleife(z):
    """Zwei Töne, die nicht zusammenpassen wollen, und dann doch einmal."""
    s = .6
    x = leer(16 * 6 * s) + .5 * rauschen(z, 16 * 6 * s, 160, 800, 8)
    unten = "G2 D3 E3 B2 C3 G2 A2 D3".split()
    oben = ("B4 D5 G4", "A4 F#4", "G4 B4 E5", "D5", "E4 G4 C5", "B4 G4", "C5 A4 E4", "D5 F#4 A4")
    for t in range(16):
        von = t * 6 * s
        for k, h in enumerate((0, 3)):
            streuen(x, zupfer(z, unten[t % 8], .3, .55), von + h * s, .9, .2)
        for k, note in enumerate(oben[(t * 3) % 8].split()):
            streuen(x, klavier(z, note, 2.4, z(.28, .36)), von + (k * 2 + (1 if t % 4 == 3 else 0)) * s + z(0, .03), .85, -.2 + .15 * k)
    return raum(leiern(x, z, .5), z, 2.8, .45, hoch=4600), -27


def schluss(z):
    """Nach dem letzten Bild. Ein Akkord, der stehen bleibt."""
    x = leer(14)
    streuen(x, flaeche(z, ["A1", "E2", "B2", "C#3"], 13, hell=420, an=1.4, aus=8), 0, .9)
    spiele(x, z, klavier, .1, "A2 E3 B3", .5, dauer=6)
    spiele(x, z, klavier, 2.4, "C#4", .4, dauer=6)
    spiele(x, z, klavier, 4.8, "E4 B4", .32, dauer=6)
    x[:, -int(R * 3):] *= np.linspace(1, 0, int(R * 3)) ** 1.5
    y = raum(x, z, 3.6, .6)
    y[:, -int(R * 1.5):] *= np.linspace(1, 0, int(R * 1.5))
    return y, -27


STUECKE = [musik_aufbruch, musik_wald, musik_leere, musik_forst, musik_verfall, musik_haeuser, musik_stadt, musik_neubau, musik_land, musik_sumpf, musik_versunken, musik_gebirge, musik_tal, musik_bleiben, musik_getragen, kasten_schleife, schluss,
           traum_schirme_schleife, traum_bahn_schleife, traum_band_schleife, traum_nummer_schleife, traum_zimmer_schleife, traum_treppe_schleife, traum_koffer_schleife]


# Die neueren Stücke sind länger und feiner gespeichert.
NEU = ("musik_sumpf", "musik_versunken", "musik_getragen", "musik_gebirge", "musik_tal", "musik_bleiben")


def eins(i):
    was = STUECKE[i]
    if not darf(SOUNDS / f"{was.__name__}.ogg"):
        return
    x, db = was(Zufall(was.__name__))
    if was.__name__.startswith("musik_"):
        x = x * bogen(x.shape[1], .4, 5.0)
    ogg(was.__name__, x, db, guete=6 if was.__name__ in NEU else 4)


if __name__ == "__main__":
    with ProcessPoolExecutor(4) as p:
        list(p.map(eins, range(len(STUECKE))))
