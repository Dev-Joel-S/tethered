"""Bausteine für Musik und Klangwelten: Stereo, 44,1 kHz, mit gerechnetem Raum.

Alles, was im Kreis läuft (Filter, Hall, Einstreuen), ist am Ende einer Schleife nahtlos.
Geschrieben wird OGG über ffmpeg, kurze Töne als WAV.
"""
import subprocess
import wave

import numpy as np

from gemeinsam import SOUNDS, WURZEL, darf

R = 44100


class Zufall:
    """Jeder Klang bekommt seinen eigenen Zufall. So bleibt er gleich, wenn sich ein anderer ändert."""

    def __init__(self, name):
        self.z = np.random.default_rng([ord(b) for b in name])

    def __call__(self, a=0.0, b=1.0):
        return float(self.z.uniform(a, b))

    def rausch(self, s):
        return self.z.standard_normal(int(R * s))

    def wahl(self, liste):
        return liste[int(self.z.integers(len(liste)))]


def zeit(s):
    return np.arange(int(R * s)) / R


def band(x, tief, hoch, weich=0.35):
    """Bandfilter im Frequenzbereich, kreisförmig."""
    lf = np.log2(np.maximum(np.fft.rfftfreq(x.shape[-1], 1 / R), 1.0))
    a = 1 / (1 + np.exp(np.clip(-(lf - np.log2(tief)) / weich * 4, -60, 60)))
    b = 1 / (1 + np.exp(np.clip((lf - np.log2(hoch)) / weich * 4, -60, 60)))
    return np.fft.irfft(np.fft.rfft(x) * a * b, x.shape[-1])


def norm(x, spitze=1.0):
    return x / (np.abs(x).max() + 1e-9) * spitze


def huelle(n, an, ab):
    t = np.arange(n) / R
    return np.minimum(1, t / max(an, 1e-4)) * np.exp(-np.maximum(0, t - an) / ab)


def bogen(n, an, aus):
    """Weich hinein und weich hinaus, in Sekunden."""
    t = np.arange(n) / R
    e = np.clip(np.minimum(t / max(an, 1e-4), (n / R - t) / max(aus, 1e-4)), 0, 1)
    return np.sin(e * np.pi / 2) ** 2


def verlauf(z, s, wellen=(1, 2, 3, 5, 8)):
    """Langsame Schwankung zwischen 0 und 1, die nach s Sekunden wieder von vorn beginnt."""
    t = zeit(s) / s
    x = sum(np.sin(2 * np.pi * (n * t + z())) / n ** .5 for n in wellen)
    return (x - x.min()) / (x.max() - x.min())


def leer(s):
    return np.zeros((2, int(R * s)))


def streuen(ziel, x, wann, laut=1.0, seite=0.0):
    """Mischt x hinein, was hinten übersteht, kommt vorn wieder. seite: -1 links, 1 rechts."""
    n = ziel.shape[1]
    i = (int(wann * R) + np.arange(x.shape[-1])) % n
    w = (np.clip(seite, -1, 1) + 1) * np.pi / 4
    if x.ndim == 1:
        x = np.stack([x * np.cos(w), x * np.sin(w)]) * 1.2
    np.add.at(ziel[0], i, x[0] * laut)
    np.add.at(ziel[1], i, x[1] * laut)


def raum(x, z, dauer, nass, tief=120, hoch=5200, vorher=.018):
    """Hall aus ausklingendem Rauschen. Hohes verklingt schneller. Läuft im Kreis."""
    n = x.shape[1]
    m = min(n, int(R * dauer * 1.4))
    t = np.arange(m) / R
    aus = np.zeros_like(x)
    for k in (0, 1):
        ir = np.zeros(n)
        grenzen = np.geomspace(tief, hoch, 6)
        for i in range(5):
            r = band(z.z.standard_normal(m), grenzen[i], grenzen[i + 1], .5)
            ir[:m] += r * np.exp(-6.9 * t / (dauer * (1.15 - .17 * i))) * .8 ** i
        ir = np.roll(ir, int(vorher * R))
        ir /= np.sqrt((ir ** 2).sum())
        aus[k] = np.fft.irfft(np.fft.rfft(x[k]) * np.fft.rfft(ir), n)
    mitte = aus.mean(axis=0)
    return x * (1 - .35 * nass) + nass * (aus * .8 + mitte * .2)


def leiern(x, z, wie_sehr, s=None):
    """Wie ein altes Band: Die Tonhöhe schwankt ein wenig. Läuft im Kreis."""
    n = x.shape[1]
    t = np.arange(n) / R
    d = n / R
    weg = sum(a * np.sin(2 * np.pi * (round(f * d) / d * t + z())) for f, a in ((.31, 1), (.83, .4), (3.1, .05)))
    wo = (np.arange(n) + weg * wie_sehr * R * .001) % n
    i = wo.astype(int)
    f = wo - i
    return x[:, i] * (1 - f) + x[:, (i + 1) % n] * f


def lautheit(x):
    """Wie laut es sich anfühlt: tiefe Töne zählen weniger. In dB."""
    y = band(np.atleast_2d(x), 180, 9000, .9)
    return 10 * np.log10((y ** 2).mean() * 1.0 + 1e-12)


def pegeln(x, db, spitze=.82):
    x = x - x.mean(axis=-1, keepdims=True)
    x = x * 10 ** ((db - lautheit(x)) / 20)
    hoch = np.abs(x).max()
    if hoch > spitze:
        x = np.tanh(x / hoch * 1.25) / np.tanh(1.25) * spitze
    return x


def ogg(name, x, db, guete=4):
    pfad = SOUNDS / f"{name}.ogg"
    if not darf(pfad):
        return
    x = pegeln(np.atleast_2d(x), db)
    roh = (np.clip(x.T, -1, 1) * 32767).astype("<i2").tobytes()
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "s16le", "-ar", str(R), "-ac", str(x.shape[0]), "-i", "-",
                    "-map_metadata", "-1", "-fflags", "+bitexact", "-flags:a", "+bitexact",
                    "-c:a", "libvorbis", "-q:a", str(guete), str(pfad)], input=roh, check=True)
    print("erzeugt:", pfad.relative_to(WURZEL), f"{x.shape[1] / R:.1f}s", f"{pfad.stat().st_size // 1024} KB", flush=True)


def wav(name, x, spitze=.5):
    pfad = SOUNDS / f"{name}.wav"
    if not darf(pfad):
        return
    x = norm(x, spitze)
    if not name.endswith("_schleife"):
        n = min(len(x) // 4, 400)
        x[-n:] *= np.linspace(1, 0, n)
    with wave.open(str(pfad), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(R)
        w.writeframes((x * 32767).astype("<i2").tobytes())
    print("erzeugt:", pfad.relative_to(WURZEL), f"{len(x) / R:.2f}s", flush=True)


# ---------------------------------------------------------------- Instrumente

NAMEN = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def hz(note):
    """Aus "F#3" oder "Bb2" wird die Frequenz."""
    halb = NAMEN[note[0]] + 12 * (int(note[-1]) + 1) + note.count("#") - note[1:].count("b")
    return 440 * 2 ** ((halb - 69) / 12)


def klavier(z, note, dauer=3.0, laut=.6, dumpf=1.0):
    """Ein Klavier mit Filz auf den Hämmern: weich, wenig Obertöne, zwei leicht verstimmte Saiten."""
    f = hz(note)
    s = min(7.0, dauer + 1.2)
    t = zeit(s)
    x = np.zeros((2, len(t)))
    steif = 2.2e-4 * (f / 220) ** 1.2
    for k in range(1, 15):
        fk = k * f * np.sqrt(1 + steif * k * k)
        if fk > 7500:
            break
        a = k ** -1.15 * np.exp(-(k - 1) / (1.6 + 5 * laut / dumpf) * (f / 260) ** .35)
        ab = (.42 + .16 * k) * (f / 200) ** .55
        for d, w in ((.9997, .62), (1.0004, .38)):
            ph = z() * 6.28
            ton = np.sin(2 * np.pi * fk * d * t + ph) * (.75 * np.exp(-ab * 2.1 * t) + .25 * np.exp(-ab * .5 * t))
            seite = .5 + .22 * np.sin(k * 1.7 + 3 * w)
            x[0] += ton * a * w * (1 - seite)
            x[1] += ton * a * w * seite
    n = int(R * .09)
    filz = band(z.z.standard_normal(n), 130, 720, .5) * huelle(n, .004, .016)
    x[:, :n] += norm(filz) * .1 * (.4 + laut)
    x *= np.minimum(1, t / (.003 + .008 * (1 - laut)))
    x *= np.where(t > dauer, np.exp(-(t - dauer) / .22), 1)
    return x * laut


def flaeche(z, noten, dauer, hell=700, an=3.0, aus=4.0, stimmen=5):
    """Viele leicht verstimmte Stimmen, die langsam auf- und zugehen."""
    t = zeit(dauer)
    n = len(t)
    x = np.zeros((2, n))
    atem = .6 + .4 * np.sin(np.pi * t / dauer) ** 1.4
    for note in noten:
        f0 = hz(note)
        for _ in range(stimmen):
            f = f0 * 2 ** (z(-7, 7) / 1200)
            ph = 2 * np.pi * f * t + z(.6, 1.6) * np.sin(2 * np.pi * z(.08, .22) * t + z() * 6.28) + z() * 6.28
            y = np.zeros(n)
            for k in range(1, 12):
                if f * k > 5200:
                    break
                y += np.sin(ph * k + z() * 6.28) / k * np.exp(-np.maximum(0, f * k / (hell * atem) - .6) * .9)
            seite = z(.15, .85)
            x[0] += y * np.cos(seite * np.pi / 2)
            x[1] += y * np.sin(seite * np.pi / 2)
    return x / (len(noten) ** .5 * stimmen ** .5) * bogen(n, an, aus) * .17


def streicher(z, note, dauer, laut=.6, an=.9, aus=1.4, hell=1100, nach=None):
    """Eine einzelne Saite unter dem Bogen, mit spätem Vibrato. nach: Dorthin rutscht sie am Ende."""
    f = hz(note)
    t = zeit(dauer)
    n = len(t)
    zieh = np.zeros(n) if nach is None else np.log2(hz(nach) / f) * np.clip((t / dauer - .45) / .4, 0, 1) ** 1.6
    vib = .0045 * np.clip((t - .7) / 1.6, 0, 1) * np.sin(2 * np.pi * (5.0 + z(-.3, .3)) * t + z() * 6)
    zittern = np.interp(t, np.linspace(0, dauer, max(4, int(dauer * 9))), z.z.standard_normal(max(4, int(dauer * 9)))) * .0012
    x = np.zeros((2, n))
    druck = bogen(n, an, aus) * (.86 + .14 * np.sin(2 * np.pi * .21 * t + z() * 6))
    for d in (-.0014, .0011):
        ph = 2 * np.pi * np.cumsum(f * 2 ** zieh * (1 + d + vib + zittern)) / R
        for k in range(1, 18):
            fk = f * k
            if fk > 6500:
                break
            holz = 1 + .9 * np.exp(-((fk - 290) / 90) ** 2) + .8 * np.exp(-((fk - 520) / 140) ** 2) + .5 * np.exp(-((fk - 1150) / 300) ** 2)
            a = holz / k ** 1.05 * np.exp(-fk / hell * .55)
            y = np.sin(ph * k + k * 1.3) * a * druck ** (1 + .06 * k)
            x[0 if d < 0 else 1] += y * .7
            x[1 if d < 0 else 0] += y * .3
    haar = band(z.z.standard_normal(n), 900, 3800, .6) * druck * .012
    return (x + haar) * laut * .4


def glas(z, note, dauer, laut=.5):
    """Ein nasser Finger auf einem Glasrand."""
    f = hz(note)
    t = zeit(dauer)
    n = len(t)
    x = np.zeros((2, n))
    for k, a in ((1, 1), (2.003, .22), (3.01, .07), (4.95, .025)):
        for seite in (0, 1):
            beben = 1 + .16 * np.sin(2 * np.pi * z(2.6, 4.4) * t + z() * 6) * np.clip(t / 2, 0, 1)
            x[seite] += np.sin(2 * np.pi * f * k * (1 + z(-.0008, .0008)) * t + z() * 6) * a * beben
    return x * bogen(n, min(1.6, dauer * .3), min(3.5, dauer * .5)) * laut * .5


def zunge(z, note, laut=.5, verstimmt=0.0):
    """Eine kleine Metallzunge wie in einer Spieluhr."""
    f = hz(note) * 2 ** (verstimmt / 1200)
    t = zeit(3.4)
    x = np.zeros((2, len(t)))
    for k, a, ab in ((1, 1, 1.5), (2.0, .16, 2.6), (5.41, .22, 6.5), (9.8, .06, 14)):
        if f * k > 9000:
            continue
        y = np.sin(2 * np.pi * f * k * t + z() * 6) * a * np.exp(-ab * t * (f / 500) ** .4)
        s = z(.3, .7)
        x[0] += y * (1 - s) * 2
        x[1] += y * s * 2
    n = int(R * .02)
    x[:, :n] += norm(band(z.z.standard_normal(n), 1800, 5200) * huelle(n, .001, .003)) * .12
    return x * laut * .4


def pfeife(z, note, dauer, laut=.4):
    """Eine gedackte Orgelpfeife. Ganz gleichmäßig, nichts bebt."""
    f = hz(note)
    t = zeit(dauer)
    n = len(t)
    y = sum(np.sin(2 * np.pi * f * k * t + k) * a for k, a in ((1, 1), (2, .1), (3, .22), (5, .05)) if f * k < 8000)
    luft = band(z.z.standard_normal(n), f * 1.5, f * 5, .5) * .02
    y = (y + luft) * bogen(n, .05, .16)
    return np.stack([y, np.roll(y, int(R * .0004))]) * laut * .34


def zupfer(z, note, laut=.5, ab=.5):
    """Eine gezupfte Saite, trocken und kurz."""
    f = hz(note)
    t = zeit(min(2.4, ab * 5))
    y = sum(np.sin(2 * np.pi * f * k * t + z() * 6) * np.sin(np.pi * k * .19) / k * np.exp(-t / ab * (1 + .32 * k)) for k in range(1, 14) if f * k < 7000)
    return y * np.minimum(1, t / .002) * laut * .7
