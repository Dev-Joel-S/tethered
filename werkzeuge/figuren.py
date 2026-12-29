"""Zeichnet die Figuren als Platzhalter-Blätter (PNG) samt Bilddaten (JSON).

Jede Figur ist eine Gliederpuppe. Winkel in Grad: 0 zeigt nach unten, positiv nach vorn.
Der Ursprung jedes Bildes sind die Füße. Im JSON stehen je Bild Scheitel und Hand.
"""
import math

import numpy as np
from PIL import Image, ImageDraw

from gemeinsam import GRAFIK, darf, hexfarbe, speichern, speichern_json, verkleinern

S = 8  # Überabtastung
RASTER = (0, 0)  # Lage des Kopfes in seinem Pixel

GRUND = dict(lean=0, kopf=0, tv=0, th=0, kv=0, kh=0, av=8, ah=-6, ev=12, eh=10,
             dx=0, dy=0, saum=0, boden=True,
             flug=0,    # so hoch schwebt er gerade über dem Boden
             dreh=0)    # Kopf: 0 nach vorn, 0.5 zum Betrachter, 1 über die Schulter


def pose(**k):
    p = dict(GRUND)
    p.update(k)
    return p


def misch(a, b, t):
    return {k: (a[k] + (b[k] - a[k]) * t if not isinstance(a[k], bool) else a[k]) for k in a}


def folge(schluessel, n):
    """Verteilt n Bilder gleichmäßig über Schlüsselposen."""
    aus = []
    for i in range(n):
        x = i / max(1, n - 1) * (len(schluessel) - 1)
        j = min(int(x), len(schluessel) - 2)
        t = x - j
        t = t * t * (3 - 2 * t)
        aus.append(misch(schluessel[j], schluessel[j + 1], t))
    return aus


def richtung(winkel, laenge):
    w = math.radians(winkel)
    return math.sin(w) * laenge, math.cos(w) * laenge


def schattiere(im, haut=()):
    """Macht aus flachen Farben eine Figur: putzt den Umriss, legt oben eine helle und unten eine dunkle Kante an.
    Das Licht kommt von oben und nie von der Seite, weil die Bilder im Spiel gespiegelt werden."""
    a = np.array(im)
    deck = a[..., 3] > 0
    rand = np.pad(deck, 1)
    oben, unten, links, rechts = rand[:-2, 1:-1], rand[2:, 1:-1], rand[1:-1, :-2], rand[1:-1, 2:]
    nachbarn = oben.astype(int) + unten + links + rechts
    schraeg = rand[:-2, :-2].astype(int) + rand[:-2, 2:] + rand[2:, :-2] + rand[2:, 2:]
    a[deck & (nachbarn == 0) & (schraeg <= 1)] = 0                    # einzelne Pixel, die nirgends hängen
    for y, x in zip(*np.where(~deck & (nachbarn == 4))):              # Löcher von einem Pixel
        a[y, x] = a[y, x - 1]
    deck = a[..., 3] > 0
    rand = np.pad(deck, 1)
    oben, unten = rand[:-2, 1:-1], rand[2:, 1:-1]
    farbe = a[..., :3].astype(float)
    ist_haut = np.zeros(deck.shape, bool)
    for h in haut:
        ist_haut |= (a[..., :3] == h).all(axis=-1)
    hell = deck & ~oben & unten & ~ist_haut
    dunkel = deck & ~unten & oben & ~ist_haut
    farbe[hell] += (255 - farbe[hell]) * .09
    farbe[dunkel] *= .84
    a[..., :3] = np.clip(farbe, 0, 255)
    return Image.fromarray(a, "RGBA")


class Puppe:
    def __init__(self, farben, groesse=1.0, kleid="mantel", kopf="wirr", breite=48, hoehe=48,
                 bein=13.0, rumpf=9.5, arm=10.0, dicke=1.0, mantel=6.0, extra=None):
        self.f = {k: hexfarbe(v) for k, v in farben.items()}
        self.g = groesse
        self.kleid, self.kopfart = kleid, kopf
        self.b, self.h = breite, hoehe
        self.bein, self.rumpf, self.arm = bein * groesse, rumpf * groesse, arm * groesse
        self.dicke = dicke
        self.mantel = mantel * groesse
        self.extra = extra

    def gelenke(self, p):
        o = self.bein / 2
        a = self.arm / 2
        hx, hy = p["dx"], p["dy"]
        g = {"huefte": (hx, hy)}
        rx, ry = richtung(180 - p["lean"], self.rumpf)
        g["schulter"] = (hx + rx, hy + ry)
        kx, ky = richtung(180 - p["lean"] - p["kopf"], 4.0 * self.g ** 0.6)
        g["kopf"] = (g["schulter"][0] + kx, g["schulter"][1] + ky)
        for s, t, k in (("v", "tv", "kv"), ("h", "th", "kh")):
            x, y = richtung(p[t], o)
            g["knie" + s] = (hx + x, hy + y)
            x, y = richtung(p[t] - p[k], o)
            g["fuss" + s] = (g["knie" + s][0] + x, g["knie" + s][1] + y)
        for s, t, k in (("v", "av", "ev"), ("h", "ah", "eh")):
            sx, sy = g["schulter"]
            ex, ey = richtung(180 - p["lean"], -1.0)
            sx, sy = sx + ex, sy + ey
            x, y = richtung(p[t], a)
            g["ell" + s] = (sx + x, sy + y)
            x, y = richtung(p[t] + p[k], a)
            g["hand" + s] = (g["ell" + s][0] + x, g["ell" + s][1] + y)
            g["achsel" + s] = (sx, sy)
        return g

    def bild(self, p, zusatz=None):
        g = self.gelenke(p)
        r = 1.35 * self.dicke
        if p["boden"]:
            tief = max(max(g[n][1] for n in ("fussv", "fussh", "kniev", "knieh", "huefte")) + r,
                       g["schulter"][1] + 2.0, g["kopf"][1] + 2.8)
        else:
            tief = self.bein + r
        ox, oy = self.b / 2, self.h - 2 - tief - p["flug"]
        g = {k: (x + ox, y + oy) for k, (x, y) in g.items()}
        # Kopf, Rumpf und Arme sitzen immer gleich im Pixelraster. Sonst sähen Haare und Mantel in jedem Bild anders
        # aus, und in Bewegung verschmiert das. Verschoben wird höchstens um einen halben Pixel.
        ruck = [round(w - z) + z - w for w, z in zip(g["kopf"], RASTER)]
        g = {k: (x, y) if k.startswith(("knie", "fuss")) else (x + ruck[0], y + ruck[1]) for k, (x, y) in g.items()}
        im = Image.new("RGBA", (self.b * S, self.h * S), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)

        def glied(a, b, w, f):
            (x1, y1), (x2, y2) = a, b
            d.line([x1 * S, y1 * S, x2 * S, y2 * S], fill=f, width=max(1, int(w * 2 * S)))
            for x, y in (a, b):
                d.ellipse([(x - w) * S, (y - w) * S, (x + w) * S, (y + w) * S], fill=f)

        def flaeche(punkte, f):
            d.polygon([(x * S, y * S) for x, y in punkte], fill=f)

        def kreis(x, y, rx, f, ry=None):
            ry = rx if ry is None else ry
            d.ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S], fill=f)

        F = self.f
        # hinterer Arm
        glied(g["achselh"], g["ellh"], 1.15 * self.dicke, F["stoff_dunkel"])
        glied(g["ellh"], g["handh"], 1.0 * self.dicke, F["stoff_dunkel"])
        kreis(*(round(w) for w in g["handh"]), 1.0, F["haut_dunkel"])
        # Beine
        for s, hose, schuh in (("h", F["hose_dunkel"], F["schuh"]), ("v", F["hose"], F["schuh"])):
            glied(g["huefte"], g["knie" + s], r, hose)
            glied(g["knie" + s], g["fuss" + s], r * 0.88, hose)
            fx, fy = g["fuss" + s]
            sx, sy = fx - g["knie" + s][0], fy - g["knie" + s][1]
            n = math.hypot(sx, sy) or 1
            vx, vy = sy / n, -sx / n
            if vx < -0.2:
                vx, vy = -vx, -vy
            glied((fx, fy), (fx + vx * 1.5, fy + vy * 1.5), 1.1, schuh)
        # Rumpf
        sx, sy = g["schulter"]
        hx, hy = g["huefte"]
        ax, ay = (hx - sx) / self.rumpf, (hy - sy) / self.rumpf
        qx, qy = -ay, ax   # quer zum Rumpf, zeigt nach hinten bei aufrechter Haltung
        if qx > 0 and abs(ay) > 0.3:
            qx, qy = -qx, -qy
        w = 2.5 * self.dicke
        lang = self.mantel
        if self.kleid in ("mantel", "rock", "fetzen"):
            m = (p["tv"] + p["th"]) / 2
            weit = {"mantel": 3.1, "rock": 4.4, "fetzen": 3.8}[self.kleid] * self.dicke
            spreiz = abs(p["tv"] - p["th"]) / 90
            zx, zy = richtung(m * 0.8 + p["saum"], lang)
            u = (hx + zx, hy + zy)
            ecken = [(sx - qx * w * 0.7, sy - qy * w * 0.7), (sx + qx * w, sy + qy * w),
                     (hx + qx * w * 1.05, hy + qy * w * 1.05),
                     (u[0] + qx * weit * (1 + spreiz), u[1] + qy * weit),
                     (u[0] - qx * weit * (1 + spreiz * 0.7), u[1] - qy * weit),
                     (hx - qx * w * 0.95, hy - qy * w * 0.95)]
            if self.kleid == "fetzen":
                e3, e4 = ecken[3], ecken[4]
                zacken = []
                for i in range(1, 6):
                    t = i / 6
                    lng = (-2.6 if i % 2 else 1.2)
                    zacken.append((e3[0] + (e4[0] - e3[0]) * t + ax * lng,
                                   e3[1] + (e4[1] - e3[1]) * t + ay * lng))
                ecken[4:4] = zacken
            tief = tuple(int(u * .62 + v * .38) for u, v in zip(F["stoff"], F["stoff_dunkel"]))
            unten = F["rock"] if self.kleid == "rock" and "rock" in F else tief
            flaeche(ecken, unten)
            if self.kleid == "mantel":     # Der Mantel liegt über den Schenkeln, auch wenn ein Knie hochkommt.
                for s in ("h", "v"):
                    t = richtung(p["t" + s], self.bein / 2 * .82)
                    glied((hx, hy), (hx + t[0], hy + t[1]), r * 1.1, unten)
            flaeche([ecken[0], ecken[1], (hx + qx * w * 1.05, hy + qy * w * 1.05),
                     (hx - qx * w * 0.95, hy - qy * w * 0.95)], F["stoff"])
        else:
            glied((sx, sy), (hx, hy), w * 0.95, F["stoff"])
        glied((sx + ax * 0.6, sy + ay * 0.6), (sx + ax * 1.6, sy + ay * 1.6), w * 0.92, F["stoff"])
        if "schuerze" in F:
            flaeche([(sx + ax * 3 - qx * 2.6, sy + ay * 3 - qy * 2.6), (sx + ax * 3 - qx * 0.2, sy + ay * 3 - qy * 0.2),
                     (hx + ax * 5 - qx * 0.4, hy + ay * 5 - qy * 0.4), (hx + ax * 5 - qx * 3.6, hy + ay * 5 - qy * 3.6)],
                    F["schuerze"])
        # Kopf
        kx, ky = g["kopf"]
        nx, ny = kx - sx, ky - sy
        n = math.hypot(nx, ny) or 1
        schief = math.degrees(math.atan2(nx, -ny))
        schief = math.radians(0 if abs(schief) <= 12 else round(schief / 6) * 6)
        nx, ny = math.sin(schief), -math.cos(schief)   # Richtung Scheitel, nur in groben Stufen
        wohin = 1 - 2 * p["dreh"]
        vx, vy = -ny * wohin, nx * wohin  # Richtung Gesicht
        def k(vor, hoch):
            return kx + vx * vor + nx * hoch, ky + vy * vor + ny * hoch
        kr = 2.95 * self.g ** 0.35
        glied((sx, sy), (kx, ky), 1.2, F["haut_dunkel"])
        kreis(kx, ky, kr, F["haut"])
        self._kopf(d, k, kr, F, kreis, flaeche)
        if "kragen" in F:
            a, b = (sx + nx * 0.6 + vx * 2.2, sy + ny * 0.6 + vy * 2.2), (sx + nx * 0.6 - vx * 2.4, sy + ny * 0.6 - vy * 2.4)
            glied(a, b, 0.95, F["kragen"])
        if zusatz:
            zusatz(d, g, glied, flaeche, kreis, F, "vor_arm")
        # vorderer Arm
        glied(g["achselv"], g["ellv"], 1.25 * self.dicke, F["arm"])
        glied(g["ellv"], g["handv"], 1.05 * self.dicke, F["arm"])
        kreis(*(round(w) for w in g["handv"]), 1.05, F["haut"])
        if zusatz:
            zusatz(d, g, glied, flaeche, kreis, F, "vorn")
        klein = schattiere(verkleinern(im, S), (F["haut"], F["haut_dunkel"]))
        sch = k(0, kr + 0.6)
        daten = {"kopf": [round(sch[0] - self.b / 2, 1), round(sch[1] - (self.h - 2), 1)],
                 "hand": [round(g["handv"][0] - self.b / 2, 1), round(g["handv"][1] - (self.h - 2), 1)]}
        return klein, daten

    def _kopf(self, d, k, kr, F, kreis, flaeche):
        art = self.kopfart
        h = F["haar"]
        def haube(vorn=0.9):
            x, y = k(-1.3, 1.0)
            kreis(x, y, kr * 0.82, h)
            flaeche([k(-kr, -0.8), k(-kr * 0.9, kr), k(vorn * 2.4, kr + 0.4), k(vorn * 2.6, 1.7), k(-0.2, 1.5), k(-1.0, -1.4)], h)
        if art == "wirr":
            haube()
            for v, hh in ((-2.9, 2.6), (-1.0, 4.4), (1.4, 4.2), (3.3, 2.6), (-3.9, 0.3)):
                flaeche([k(v * 0.55 - 0.9, hh * 0.5), k(v * 0.55 + 0.9, hh * 0.5), k(v, hh)], h)
        elif art == "kurz":
            haube(0.7)
        elif art == "dutt":
            haube(0.8)
            x, y = k(-3.1, 2.0)
            kreis(x, y, 1.5, h)
        elif art == "lang":
            haube()
            flaeche([k(-3.2, 1.5), k(-0.8, 1.0), k(-1.4, -5.0), k(-4.0, -4.6)], h)
        elif art == "zopf":
            haube()
            flaeche([k(-2.6, 2.0), k(-2.0, 0.4), k(-5.2, -3.0), k(-5.6, -1.8)], h)
        elif art == "glatze":
            flaeche([k(-3.2, 0.8), k(-1.0, 0.6), k(-0.8, -1.8), k(-3.0, -1.6)], h)
        elif art == "wild":
            haube()
            for v, hh in ((-5.4, 2.2), (-3.6, 4.8), (-0.6, 5.6), (2.4, 5.0), (4.6, 2.8), (-5.8, -1.4), (-5.0, -4.6), (-3.0, -6.0)):
                flaeche([k(v * 0.4 - 1.2, hh * 0.35 + 0.4), k(v * 0.4 + 1.2, hh * 0.35 - 0.4), k(v, hh)], h)
            flaeche([k(0.6, -1.4), k(2.9, -1.0), k(1.8, -5.0)], h)
        if art in ("kurz", "dutt", "glatze", "zopf", "lang", "wirr") and "hut" in F:
            flaeche([k(-kr * 1.05, 1.1), k(kr * 1.05, 1.1), k(kr * 0.9, kr + 1.9), k(-kr * 0.9, kr + 1.9)], F["hut"])
            if F.get("krempe"):
                flaeche([k(-kr * 1.7, 0.7), k(kr * 1.75, 0.7), k(kr * 1.75, 1.8), k(-kr * 1.7, 1.8)], F["krempe"])
            else:
                flaeche([k(0, 0.8), k(kr * 1.75, 0.6), k(kr * 1.6, 1.6), k(0, 2.0)], F["hut"])
        if "tuch" in F:
            x, y = k(-0.8, 0.5)
            kreis(x, y, kr * 1.08, F["tuch"])
            flaeche([k(-0.8, -kr), k(0.9, -kr), k(1.4, -0.2), k(1.2, 1.4), k(2.2, 1.6), k(1.2, kr + 0.7), k(-2, kr)], F["tuch"])
            x, y = k(1.7, -0.4)
            kreis(x, y, 1.3, F["haut"])
        if "bart" in F:
            flaeche([k(0.4, -0.6), k(2.9, -0.7), k(2.2, -4.0), k(0.4, -3.0)], F["bart"])


# ---------------------------------------------------------------- Bewegungen

def gehzyklus(n=12, weite=27, knie=44, lean=5, arme=26, flug=0.0, beugen=9, armknick=22, kopf=0, **fest):
    """Ein ganzer Doppelschritt. Wo ein Fuß aufsetzt, steht "tritt": beim Gehen vorn, beim Rennen unter dem Körper."""
    aus = []
    auf = n // 4 + (n // 6 if flug else 0)
    for i in range(n):
        f = 2 * math.pi * i / n
        s, c = math.sin(f), math.cos(f)
        hebt = math.cos(f + .45)     # Das Bein knickt schon ein, wenn es noch hinten ist, und streckt sich früh.
        p = pose(tv=weite * s, th=-weite * s,
                 kv=6 + knie * max(0, hebt) ** 1.2 + beugen * 2 * max(0, -c) * max(0, s),
                 kh=6 + knie * max(0, -hebt) ** 1.2 + beugen * 2 * max(0, c) * max(0, -s),
                 av=-arme * s, ah=arme * s, ev=armknick, eh=armknick,
                 lean=lean + 1.5 * abs(s), kopf=kopf - 1.5 * abs(c), saum=-8 * abs(c),
                 flug=flug * max(0, math.sin(2 * (f + .55)) * -1), tritt=i in (auf, auf + n // 2))
        p.update(fest)
        aus.append(p)
    return aus


def gang(tempo, dauer, trag=.3, n=24, hub=5.0, huefte=11.6, wippen=.7, lean=6, arme=30, armknick=45, kopf=0,
         bein=13.0, schwach=None, reich=7.6, **fest):
    """Ein Doppelschritt, bei dem die Füße nicht rutschen: Solange einer den Boden berührt, wandert er genau so schnell
    nach hinten, wie der Körper vorankommt. tempo in Pixeln je Sekunde, dauer in Sekunden, trag ist der Anteil, den ein
    Fuß am Boden ist. Unter .5 sind dazwischen beide in der Luft.
    schwach: (Beginn und Anteil des hinteren Beins, zusätzliche Neigung). Dann trägt das vordere nur kurz."""
    o = bein / 2
    vorlauf = .125
    zweites, trag2, beugen = schwach or (.5, trag, 0)
    aus = []

    def fuss(f, d):
        a = min(reich, tempo * d * dauer / 2)
        if f < d:
            return a - 2 * a * f / d, 0.0
        t = (f - d) / (1 - d)
        weich = t * t * (3 - 2 * t)
        # Erst schwingt die Ferse hinten hoch, dann kommt das Bein flach nach vorn.
        return -a + 2 * a * (weich * .75 + t * .25), hub * math.sin(math.pi * t ** .75)

    def beinwinkel(x, y):
        weit = min(math.hypot(x, y), bein - .05)
        k = 2 * math.acos(weit / bein)
        return math.degrees(math.atan2(x, y) + k / 2), math.degrees(k)

    for i in range(n):
        f = (i / n - vorlauf) % 1
        g = (f - zweites) % 1
        hoch = huefte - wippen * math.cos(4 * math.pi * (f - trag / 2))
        last = max(0, math.sin(math.pi * f / trag)) if schwach and f < trag else 0
        hoch -= last * beugen * .06
        (xv, yv), (xh, yh) = fuss(f, trag), fuss(g, trag2)
        tv, kv = beinwinkel(xv, hoch - yv)
        th, kh = beinwinkel(xh, hoch - yh)
        w = math.cos(2 * math.pi * f)
        p = pose(boden=False, dy=bein - hoch, tv=tv, kv=kv, th=th, kh=kh, av=-arme * w, ah=arme * w, ev=armknick, eh=armknick,
                 lean=lean + beugen * last, kopf=kopf, saum=-5, tritt=i in (round(vorlauf * n), round((vorlauf + zweites) * n)))
        p.update(fest)
        aus.append(p)
    return aus


def stehen(n=6, **fest):
    aus = []
    for i in range(n):
        a = math.sin(2 * math.pi * i / n)
        p = pose(lean=1 + 0.8 * a, tv=4, th=-5, kv=2, kh=1, av=4 + 2 * a, ah=-5 - 2 * a, ev=10 + 3 * a, eh=10,
                 saum=2 * math.sin(2 * math.pi * i / n + 1))
        p.update(fest)
        aus.append(p)
    return aus


LIEGEN = pose(lean=87, kopf=8, tv=-84, th=-93, kv=4, kh=12, av=66, ah=112, ev=18, eh=30)
STUETZ = pose(lean=62, kopf=20, tv=-38, th=-52, kv=50, kh=36, av=6, ah=14, ev=4, eh=2)
KNIEN = pose(lean=22, kopf=26, tv=2, th=-6, kv=88, kh=82, av=14, ah=4, ev=16, eh=14)
KNIE_KOPF = pose(lean=17, kopf=16, tv=2, th=-6, kv=88, kh=82, av=122, ah=6, ev=66, eh=14)
KNIE_HAND = pose(lean=15, kopf=24, tv=2, th=-6, kv=88, kh=82, av=44, ah=6, ev=52, eh=16)
KNIE_HAND2 = pose(lean=17, kopf=28, tv=2, th=-6, kv=88, kh=82, av=40, ah=6, ev=50, eh=16)
KNIE_AUF = pose(lean=20, kopf=26, tv=2, th=-6, kv=88, kh=82, av=48, ah=6, ev=30, eh=16)
HALBKNIE = pose(lean=30, kopf=8, tv=78, th=-4, kv=80, kh=84, av=36, ah=4, ev=20, eh=16)
STEH = pose(lean=8, kopf=6, tv=5, th=-6, kv=6, kh=4, av=10, ah=-4, ev=8, eh=12)
HOCKE = pose(lean=38, kopf=-14, tv=82, th=52, kv=112, kh=104, av=34, ah=20, ev=26, eh=30)
KRAGEN = pose(lean=4, kopf=10, tv=5, th=-6, kv=4, kh=3, av=58, ah=52, ev=104, eh=108)
HANG = pose(lean=2, kopf=-12, tv=5, th=-9, kv=8, kh=16, av=174, ah=166, ev=4, eh=8, boden=False)


def hauptperson_bewegungen():
    hang = [dict(HANG, tv=5 + 4 * math.sin(i * math.pi / 2), th=-9 - 4 * math.sin(i * math.pi / 2 + .6),
                 lean=2 + 1.5 * math.sin(i * math.pi / 2)) for i in range(4)]
    zug = folge([HANG, dict(HANG, av=150, ev=62, ah=146, eh=66, tv=16, kv=34, th=4, kh=30, lean=6, kopf=-18),
                 dict(HANG, av=128, ev=112, ah=124, eh=116, tv=34, kv=60, th=10, kh=40, lean=10, kopf=-22)], 6)
    ast = [dict(HANG, av=176, ah=120 + 6 * math.sin(i * math.pi / 2), eh=30, lean=-5 + 2 * math.sin(i * math.pi / 2),
                tv=10 + 7 * math.sin(i * math.pi / 2), th=-12) for i in range(4)]
    hoch = [zug[2], pose(lean=44, kopf=-24, tv=24, th=-12, kv=52, kh=44, av=26, ah=20, ev=10, eh=10),
            pose(lean=52, kopf=-26, tv=62, th=8, kv=96, kh=70, av=12, ah=8, ev=6, eh=6), HOCKE,
            misch(HOCKE, STEH, .55)]
    # An der Leiter greift er über Kreuz: linke Hand und rechter Fuß, dann umgekehrt.
    leiter = []
    for i in range(6):
        w = math.sin(2 * math.pi * i / 6)
        leiter.append(pose(boden=False, lean=7, kopf=-8, av=136 + 24 * w, ev=34 - 20 * w, ah=136 - 24 * w, eh=34 + 20 * w,
                           tv=44 - 22 * w, kv=62 - 26 * w, th=44 + 22 * w, kh=62 + 26 * w))
    rutsch = [pose(lean=-24, kopf=14, tv=52, th=30, kv=16, kh=44, av=-62, ah=104, ev=16, eh=20),
              pose(lean=-34, kopf=20, tv=62, th=42, kv=20, kh=40, av=-74, ah=116, ev=12, eh=26)]
    # Schwimmen: Arme nach vorn, dann ziehen sie in einem Bogen nach hinten, während die Beine zusammenschlagen.
    def zug_im_wasser(i, n, lean, kopf, tief):
        w = 2 * math.pi * i / n
        zieht = .5 - .5 * math.cos(w)                         # 0 vorn gestreckt, 1 an der Hüfte
        tritt = max(0, math.sin(w + .5))
        return pose(boden=False, lean=lean, kopf=kopf, av=112 - 96 * zieht, ev=8 + 46 * math.sin(math.pi * zieht) ** 2,
                    ah=100 - 90 * zieht, eh=12 + 46 * math.sin(math.pi * zieht) ** 2, tv=-lean + 8 + 34 * tritt, kv=10 + 62 * tritt,
                    th=-lean - 10 + 26 * tritt, kh=14 + 58 * tritt, dy=tief, saum=-lean * .7)
    schwimmen = [zug_im_wasser(i, 14, 60 + 4 * math.sin(2 * math.pi * i / 14), -48, 1.5 * math.sin(2 * math.pi * i / 14)) for i in range(14)]
    tauchen = [zug_im_wasser(i, 14, 82, -16, -4 + 1.5 * math.sin(2 * math.pi * i / 14 + 1)) for i in range(14)]
    treten = [pose(boden=False, lean=9 + 2 * math.sin(w), kopf=-6, av=70 + 22 * math.sin(w), ev=24, ah=-58 - 20 * math.sin(w), eh=18,
                   tv=30 + 24 * math.sin(w), kv=52 - 22 * math.sin(w), th=-4 - 24 * math.sin(w), kh=46 + 20 * math.sin(w), saum=12)
              for w in (2 * math.pi * i / 10 for i in range(10))]
    treiben = [pose(boden=False, lean=34 + 3 * math.sin(w), kopf=-14, av=74 + 12 * math.sin(w), ev=30, ah=-20 - 12 * math.sin(w), eh=26,
                    tv=-14 + 9 * math.sin(w), kv=34, th=-40 - 9 * math.sin(w), kh=30, saum=-16 + 6 * math.sin(w), dy=-2)
               for w in (2 * math.pi * i / 10 for i in range(10))]
    lehnt = dict(STEH, lean=22, kopf=10, tv=8, th=-10, kv=4, av=78, ev=16, ah=70, eh=20)
    return {
        "stehen": (stehen(), 5, True),
        "schwimmen": (schwimmen, 13, True),
        "tauchen": (tauchen, 14, True),
        "wasser_treten": (treten, 9, True),
        "treiben": (treiben, 7, True),
        # Eine Planke auf der Schulter: Beide Hände halten sie fest, die Beine gehen darunter weiter.
        "tragen": ([dict(p, av=118, ev=78, ah=104, eh=92, lean=5) for p in gang(60, .66, .36, hub=3.4, huefte=11.8, wippen=.5, lean=5, arme=0, armknick=0, kopf=4)],
                   24 / .66, True),
        "tragen_stehen": ([dict(STEH, av=118, ev=78, ah=104, eh=92, lean=3 + .5 * math.sin(2 * math.pi * i / 6), kopf=4) for i in range(6)], 4, True),
        # Eine Stange bis auf den Grund: vorn einstechen, sich daran nach hinten drücken, herausziehen.
        "staken": (folge([pose(lean=2, kopf=4, tv=14, th=-12, kv=8, kh=8, av=112, ev=30, ah=62, eh=54),
                          pose(lean=10, kopf=6, tv=20, th=-16, kv=16, kh=10, av=92, ev=26, ah=44, eh=60),
                          pose(lean=24, kopf=-6, tv=30, th=-24, kv=34, kh=12, av=46, ev=34, ah=-6, eh=62),
                          pose(lean=30, kopf=-10, tv=34, th=-28, kv=42, kh=14, av=14, ev=40, ah=-34, eh=58),
                          pose(lean=12, kopf=0, tv=18, th=-14, kv=18, kh=8, av=64, ev=52, ah=24, eh=70),
                          pose(lean=2, kopf=4, tv=14, th=-12, kv=8, kh=8, av=112, ev=30, ah=62, eh=54)], 14), 14 / 1.15, False),
        "lehnen": ([dict(lehnt, lean=22 + .8 * math.sin(2 * math.pi * i / 6)) for i in range(6)], 5, True),
        "blasen": ([dict(lehnt, lean=22 + 8 * t, kopf=10 + 12 * t) for t in (.5, 1, 1, .9, .6, .2)], 10, False),
        # Das Tempo hier muss zu figuren/hauptperson.rs passen, siehe dort bild_waehlen.
        "laufen": (gang(78, .60, .30, hub=4.2), 24 / .60, True),
        "rennen": (gang(117, .52, .25, hub=8, huefte=11.8, wippen=1.1, lean=15, arme=48, armknick=74, kopf=-6), 24 / .52, True),
        "laufen_schwer": (gang(50, .70, .45, hub=3, huefte=11.8, wippen=.4, lean=17, arme=17, armknick=22, kopf=10), 24 / .70, True),
        "humpeln": (gang(44, .72, .33, hub=2.6, huefte=11.7, wippen=.3, lean=12, arme=8, armknick=10, kopf=6,
                         schwach=(.36, .60, 9)), 24 / .72, True),
        "humpeln_leicht": (gang(60, .64, .32, hub=3.6, huefte=11.7, wippen=.5, lean=8, arme=20, armknick=24, kopf=3,
                                schwach=(.44, .44, 4)), 24 / .64, True),
        "stehen_verletzt": (stehen(lean=11, kopf=12, tv=9, kv=3, th=-6, kh=14, av=20, ev=4), 3, True),
        "sprung": (folge([pose(lean=13, kopf=-8, tv=34, th=-34, kv=40, kh=10, av=88, ah=-52, ev=26, eh=16, saum=-10),
                          pose(lean=8, kopf=-4, tv=42, th=-20, kv=58, kh=34, av=64, ah=-44, ev=34, eh=22, saum=-4),
                          pose(lean=3, kopf=2, tv=36, th=-2, kv=62, kh=50, av=52, ah=-34, ev=32, eh=26, saum=6)], 4), 11, False),
        "fall": ([pose(lean=-3 - a, kopf=6, tv=26 - 4 * a, th=-12 - 4 * a, kv=36 - 4 * a, kh=30 + 6 * a, av=98 + 10 * a,
                       ah=-84 - 8 * a, ev=16 - 4 * a, eh=20 - 4 * a, saum=14 + 5 * a) for a in (0, .6, 1, .4)], 9, True),
        "landen": ([misch(HOCKE, STEH, t) for t in (.38, .3, .62, .86)], 16, False),
        "bremsen": ([pose(lean=-13 - a, kopf=8, tv=38, th=2, kv=6, kh=46, av=46 + 5 * a, ah=-46 - 4 * a, ev=30, eh=24, saum=14 + 3 * a)
                     for a in (0, 1)], 9, True),
        "umsehen": ([pose(lean=1 - 3 * t, tv=4, th=-5, kv=2, kh=1, av=4 + 4 * t, ah=-5, ev=10 + 8 * t, eh=10, dreh=t,
                          kopf=-4 * t) for t in (0, .5, 1, 1, 1, 1, 1, 1, .5, 0)], 6, False),
        "kragen_richten": (folge([STEH, KRAGEN, dict(KRAGEN, av=66, ah=60, lean=7, kopf=12), KRAGEN,
                                  dict(KRAGEN, av=64, ah=58, lean=6, kopf=14), KRAGEN, STEH], 15), 9, False),
        "ducken": ([HOCKE], 4, False),
        "schleichen": ([dict(misch(dict(HOCKE, tv=88, th=26, kv=112, kh=100), dict(HOCKE, tv=48, th=74, kv=102, kh=116),
                                   .5 - .5 * math.cos(2 * math.pi * i / 8)), tritt=i % 4 == 0) for i in range(8)], 12, True),
        "haengen": (hang, 4, True),
        "zug": (zug, 8, False),
        "ast": (ast, 5, True),
        "klettern": (leiter, 8, True),
        "hochziehen": (hoch, 10, False),
        "rutschen": (rutsch, 8, True),
        "liegen": ([LIEGEN], 1, False),
        "aufwachen": (folge([LIEGEN, dict(LIEGEN, lean=82, kopf=-6, av=40), STUETZ, KNIEN], 9), 4, False),
        "kopf_fassen": (folge([KNIEN, KNIE_KOPF, dict(KNIE_KOPF, av=126, ev=72, lean=19), KNIE_KOPF], 7), 5, False),
        "faden_halten": (folge([KNIE_KOPF, KNIE_HAND, KNIE_HAND2, KNIE_HAND], 6), 4, False),
        "fallen_lassen": (folge([KNIE_HAND, KNIE_AUF, dict(KNIE_AUF, kopf=34)], 4), 5, False),
        "aufstehen": (folge([KNIEN, HALBKNIE, misch(HALBKNIE, STEH, .6), STEH], 8), 7, False),
        "gestossen": (folge([pose(lean=-20, tv=30, th=10, av=60, ah=70, ev=20, eh=20, kopf=16),
                             pose(lean=-58, kopf=26, tv=74, th=60, kv=30, kh=46, av=-10, ah=50, ev=8, eh=26),
                             pose(lean=-76, kopf=30, tv=84, th=74, kv=42, kh=70, av=-24, ah=-16, ev=10, eh=12)], 5), 14, False),
        "hochkommen": (folge([pose(lean=-76, kopf=30, tv=84, th=74, kv=42, kh=70, av=-24, ah=-16, ev=10, eh=12),
                              pose(lean=-30, kopf=20, tv=96, th=84, kv=96, kh=110, av=-40, ah=-20, ev=6, eh=16),
                              HOCKE, STEH], 8), 9, False),
        "schieben": (gang(30, .84, .55, hub=2.6, huefte=11.2, wippen=-.2, lean=27, kopf=-10, av=62, ah=56, ev=12, eh=16), 24 / .84, True),
    }


def von_hinten(farbe, sitzt, wehen=0.0, breite=48, hoehe=48):
    """Die Hauptperson von hinten. sitzt: 0 steht, 1 sitzt auf einer Bank, deren Lehne davor liegt."""
    F = {k: hexfarbe(v) for k, v in farbe.items()}
    im = Image.new("RGBA", (breite * S, hoehe * S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    ox, oy = breite / 2, hoehe - 2

    def flaeche(p, f):
        d.polygon([((x + ox) * S, (y + oy) * S) for x, y in p], fill=f)

    def glied(a, b, w, f):
        p = [((x + ox) * S, (y + oy) * S) for x, y in (a, b)]
        d.line([p[0], p[1]], fill=f, width=int(w * 2 * S))
        for x, y in p:
            d.ellipse([x - w * S, y - w * S, x + w * S, y + w * S], fill=f)

    t = sitzt
    huefte, schulter = -13.8 + 4.2 * t, -23.2 + 4.0 * t
    kopf = schulter - 4.6
    if t < .9:
        for x in (-1.9, 1.9):
            glied((x, huefte), (x * 1.05, -1.6), 1.3, F["hose_dunkel" if x < 0 else "hose"])
            glied((x - .4, -1), (x + .4, -1), 1.05, F["schuh"])
    for s in (-1, 1):
        ellbogen = (s * (4.3 + .7 * t), schulter + 5.2)
        glied((s * 3.1, schulter + .8), ellbogen, 1.25, F["stoff_dunkel"])
        glied(ellbogen, (s * (4.4 - 1.6 * t), schulter + 9.6 - 1.4 * t), 1.1, F["stoff_dunkel"])
        if t < .5:
            glied((s * 4.4, schulter + 10.2), (s * 4.4, schulter + 10.3), 1.0, F["haut"])
    saum = huefte + 6.2 - 4.0 * t
    flaeche([(-3.4, schulter - .4), (3.4, schulter - .4), (3.7, huefte), (4.4, saum), (-4.4, saum), (-3.7, huefte)], F["stoff"])
    flaeche([(-.35, huefte - 1), (.35, huefte - 1), (.5, saum), (-.5, saum)], F["stoff_dunkel"])
    flaeche([(-3.0, schulter + .6), (3.0, schulter + .6), (2.2, schulter - .9), (-2.2, schulter - .9)], F["stoff"])
    glied((0, schulter), (0, kopf), 1.25, F["haut_dunkel"])
    glied((-2.0, schulter - .4), (2.0, schulter - .4), .95, F["kragen"])
    d.ellipse([(ox - 3.0) * S, (oy + kopf - 3.0) * S, (ox + 3.0) * S, (oy + kopf + 2.6) * S], fill=F["haar"])
    for x, h in ((-3.3, 1.9), (-1.7, 4.1), (.5, 4.5), (2.4, 3.3), (3.5, 1.0)):
        flaeche([(x * .6 - 1, kopf - h * .4), (x * .6 + 1, kopf - h * .4), (x + wehen, kopf - h)], F["haar"])
    daten = {"kopf": [0.0, round(kopf - 3.6, 1)], "hand": [round(4.4 - 1.6 * t, 1), round(schulter + 9.6, 1)]}
    return schattiere(verkleinern(im, S), (F["haut"], F["haut_dunkel"])), daten


# ---------------------------------------------------------------- Requisiten

def besen(d, g, glied, flaeche, kreis, F, wann):
    if wann != "vor_arm":
        return
    (x1, y1), (x2, y2) = g["handh"], g["handv"]
    dx, dy = x2 - x1, y2 - y1
    n = math.hypot(dx, dy) or 1
    dx, dy = dx / n, dy / n
    if dy < 0:
        dx, dy = -dx, -dy
    a = (x1 - dx * 5, y1 - dy * 5)
    unten = 46
    t = (unten - 2.5 - y2) / max(.3, dy)
    b = (x2 + dx * t, unten - 2.5)
    glied(a, b, .55, F["holz"])
    flaeche([(b[0] - 1.2, b[1] - 1), (b[0] + 1.2, b[1] - 1), (b[0] + 3, unten), (b[0] - 2.6, unten)], F["borsten"])


def tasche(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vorn":
        x, y = g["handv"]
        flaeche([(x - 2.8, y + 1.5), (x + 2.8, y + 1.5), (x + 3.3, y + 7), (x - 3.3, y + 7)], F["tasche"])
        glied((x - 1.6, y + 1.6), (x, y), .5, F["tasche"])
        glied((x + 1.6, y + 1.6), (x, y), .5, F["tasche"])


def koffer(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vorn":
        x, y = g["handv"]
        flaeche([(x - 4, y + 1), (x + 4, y + 1), (x + 4, y + 6.4), (x - 4, y + 6.4)], F["tasche"])


def zeitung(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vorn":
        x, y = g["handv"]
        flaeche([(x - .6, y - 5.4), (x + 2.2, y - 6.2), (x + 2.6, y + 2.4), (x - .2, y + 3)], F["papier"])
        flaeche([(x + .7, y - 5.8), (x + 1.4, y - 6), (x + 1.8, y + 2.6), (x + 1.1, y + 2.8)], F["papier_dunkel"])


def stock(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        x, y = g["handv"]
        glied((x, y - 1), (x + 1.2, 45.4), .55, F["holz"])


def ballon(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        x, y = g["handv"]
        glied((x, y), (x + 1.5, y - 17), .32, F["schnur"])
        kreis(x + 1.7, y - 20.5, 3.6, F["ballon"], 4.3)
        kreis(x + .7, y - 22, 1.0, F["ballon_hell"], 1.3)


def kiste(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        x, y = g["handv"]
        flaeche([(x - 1, y - 4), (x + 7, y - 4), (x + 7, y + 1.6), (x - 1, y + 1.6)], F["holz"])
        for i in range(3):
            kreis(x + .8 + i * 2.4, y - 4.6, 1.3, F["obst"])


def angel(d, g, glied, flaeche, kreis, F, wann):
    """Rute nach schräg oben. Die Schnur ist ein eigenes Bild, weil sie bis unter die Straße reicht."""
    if wann == "vor_arm":
        x, y = g["handv"]
        glied((x - 3, y + 1.6), (x + 12, y - 6.4), .55, F["holz"])
        glied((x + 12, y - 6.4), (x + 27, y - 12), .4, F["holz"])


def laken(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        x, y = g["handv"]
        flaeche([(x - 3.4, y), (x + 3.4, y - .4), (x + 3.0, y + 10), (x - 2.6, y + 11)], F["papier"])
        flaeche([(x + 1.2, y), (x + 3.4, y - .4), (x + 3.0, y + 10), (x + 1.6, y + 10.2)], F["papier_dunkel"])


def loeffel(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        x, y = g["handv"]
        glied((x - 1, y - 2), (x + 4, y + 6), .5, F["holz"])


def schale(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        x, y = g["handh"]
        flaeche([(x - 2, y - 2), (x + 5, y - 2), (x + 4, y + 1.4), (x - 1, y + 1.4)], F["holz"])


def rohr(d, g, glied, flaeche, kreis, F, wann):
    if wann == "vor_arm":
        (ex, ey), (x, y) = g["ellv"], g["handv"]
        dx, dy = x - ex, y - ey
        n = math.hypot(dx, dy) or 1
        dx, dy = dx / n, dy / n
        qx, qy = dy, -dx
        glied((x - qx * 2.5, y - qy * 2.5), (x + qx * 10 + dx * 3, y + qy * 10 + dy * 3), .7, F["metall"])


def fegen(n=6, lean=12):
    aus = []
    for i in range(n):
        s = math.sin(2 * math.pi * i / n)
        aus.append(pose(lean=lean + 3 * s, kopf=12, tv=10, th=-10, kv=8, kh=4, av=34 + 14 * s, ah=52 + 12 * s,
                        ev=6, eh=48))
    return aus


def sitzen(n=4, **k):
    aus = []
    for i in range(n):
        s = math.sin(2 * math.pi * i / n)
        p = pose(lean=-4 + s, tv=84, th=78, kv=84, kh=80, av=30, ah=22, ev=58 + 2 * s, eh=64, kopf=10)
        p.update(k)
        aus.append(p)
    return aus


def reden(n=6, **k):
    aus = []
    for i in range(n):
        s = math.sin(2 * math.pi * i / n)
        c = math.sin(4 * math.pi * i / n)
        p = pose(lean=2 + s, kopf=3 * c, tv=5, th=-6, kv=3, kh=2, av=22 + 10 * s, ev=62 + 18 * c, ah=-4, eh=16)
        p.update(k)
        aus.append(p)
    return aus


# ---------------------------------------------------------------- Blätter

# Wer etwas in der Hand hat, das man ihm wegnehmen kann, braucht jedes Bild auch mit leeren Händen.
LEER = {"kehrer", "haendler", "zeitungsmann", "frau_tasche", "frau_korb", "mann_koffer", "alter_mann", "kind"}


def blatt(name, puppe, bewegungen):
    """bewegungen: name -> (posen, fps, schleife[, zusatz]). Eine Pose darf auch ein fertiges (Bild, Daten) sein."""
    if name in LEER:
        dinge, puppe.extra = puppe.extra, None
        blatt(name + "_leer", puppe, {bn: (*bew[:3], None) for bn, bew in bewegungen.items()})
        puppe.extra = dinge
    ziel = GRAFIK / "figuren" / f"{name}.png"
    alle, info = [], {"breite": puppe.b, "hoehe": puppe.h, "fuss": 2, "bewegungen": {}}
    for bn, bew in bewegungen.items():
        posen, fps, schleife = bew[:3]
        zusatz = bew[3] if len(bew) > 3 else puppe.extra
        bilder = [p if isinstance(p, tuple) else puppe.bild(p, zusatz) for p in posen]
        info["bewegungen"][bn] = {"zeile": len(alle), "bilder": len(bilder), "fps": fps, "schleife": schleife,
                                  "kopf": [b[1]["kopf"] for b in bilder], "hand": [b[1]["hand"] for b in bilder]}
        schritte = [i for i, p in enumerate(posen) if isinstance(p, dict) and p.get("tritt")]
        if schritte:
            info["bewegungen"][bn]["schritte"] = schritte
        alle.append([b[0] for b in bilder])
    spalten = max(len(z) for z in alle)
    im = Image.new("RGBA", (spalten * puppe.b, len(alle) * puppe.h), (0, 0, 0, 0))
    for y, z in enumerate(alle):
        for x, b in enumerate(z):
            im.paste(b, (x * puppe.b, y * puppe.h))
    speichern(im, ziel)
    speichern_json(info, ziel.with_suffix(".json"))


SCHWARZ = "#141a22"


def farben(stoff, arm, dunkel, hose, hose_dunkel, haar, haut="#b9b6b0", haut_dunkel="#8f8f8e", schuh=SCHWARZ, **mehr):
    return dict(stoff=stoff, arm=arm, stoff_dunkel=dunkel, hose=hose, hose_dunkel=hose_dunkel, haar=haar,
                haut=haut, haut_dunkel=haut_dunkel, schuh=schuh, **mehr)


def hauptperson():
    f = farben("#2b3a4e", "#34465c", "#1d2836", "#1c232d", "#151b23", "#1b2028", haut="#c4c6c8",
               haut_dunkel="#8d949b", kragen="#8fa0ad", holz="#a59a7b")
    b = hauptperson_bewegungen()
    b["hinsetzen"] = ([von_hinten(f, t) for t in (0, 0, .3, .75, 1)], 6, False)
    b["sitzen"] = ([von_hinten(f, 1, w) for w in (0, .5, 1.1, .6)], 1.6, True)
    # Auf dem Rücken des alten Tiers. Er geht mit jedem Schritt mit, im Stehen und im Sitzen, und kann nach oben sehen.
    def steht_mit(w, hoch=0.0):
        s = math.sin(w)
        return dict(STEH, lean=5 + 2.8 * s - 7 * hoch, kopf=5 - 1.6 * s - 30 * hoch, tv=9 + 1.5 * s, th=-9 + 1.5 * s, kv=9 + 3 * math.cos(w),
                    kh=8 - 3 * math.cos(w), av=12 + 6 * math.sin(w + .9), ah=-8 + 5 * math.sin(w + .9), ev=14, eh=16)

    def sitzt_mit(w, hoch=0.0):
        s = math.sin(w)
        return pose(lean=14 + 2.8 * s - 24 * hoch, kopf=4 - 1.6 * s - 26 * hoch, tv=126, th=117, kv=80, kh=74, av=46 - 2 * hoch,
                    ev=34 - 10 * hoch, ah=40 - 84 * hoch, eh=40 - 32 * hoch, saum=20, flug=-2)
    kreis = [2 * math.pi * i / 12 for i in range(12)]
    b["schwanken"] = ([steht_mit(w) for w in kreis], 7, True)
    b["steh_aufblicken"] = ([steht_mit(0, t) for t in (.1, .35, .7, .92, 1)], 7, False)
    b["steh_hochsehen"] = ([steht_mit(w, 1) for w in kreis], 7, True)
    b["hinhocken"] = (folge([steht_mit(0), HOCKE, dict(HOCKE, lean=24, kopf=2, tv=104, th=84, kv=104, kh=96, ah=-20), sitzt_mit(0)], 9), 9, False)
    b["sitzfahrt"] = ([sitzt_mit(w) for w in kreis], 7, True)
    b["aufblicken"] = ([sitzt_mit(0, t) for t in (.08, .3, .62, .88, 1, 1)], 7, False)
    b["hochsehen"] = ([sitzt_mit(w, 1) for w in kreis], 7, True)
    # Am Feuer und wenn er etwas in die Hand nimmt.
    hin = pose(lean=20, kopf=4, tv=10, th=-8, kv=10, kh=6, av=58, ah=-4, ev=14, eh=18)
    tief = dict(HOCKE, lean=50, kopf=-4, av=26, ev=8, ah=30, eh=30)
    blasen = dict(HOCKE, lean=54, kopf=-26, av=40, ev=10, ah=34, eh=12)
    holen = dict(blasen, lean=47, kopf=-30)
    b["greifen"] = (folge([STEH, hin, hin, STEH], 7), 13, False)
    b["pfluecken"] = (folge([STEH, HOCKE, tief, tief, HOCKE, STEH], 10), 12, False)
    b["pusten"] = (folge([STEH, HOCKE, holen, blasen, blasen, holen, blasen, blasen, HOCKE, STEH], 22), 8, False)
    warm = [dict(p, lean=12 + math.sin(i * math.pi / 2), kopf=14, av=52, ah=46, ev=26, eh=30) for i, p in enumerate(sitzen(4))]
    b["am_feuer"] = (warm, 2.5, True)
    b["ruehren"] = ([dict(warm[0], lean=20 + 2 * math.sin(i * math.pi / 4), av=66 + 8 * math.cos(i * math.pi / 4),
                          ev=16 + 12 * math.sin(i * math.pi / 4)) for i in range(8)], 9, True, loeffel)
    loeffeln = folge([dict(warm[0], av=34, ev=62, ah=40, eh=70, kopf=18), dict(warm[0], av=52, ev=108, ah=40, eh=70, kopf=8),
                      dict(warm[0], av=52, ev=108, ah=40, eh=70, kopf=4), dict(warm[0], av=34, ev=62, ah=40, eh=70, kopf=18)], 10)
    b["essen"] = (loeffeln, 8, True, schale)
    blatt("hauptperson", Puppe(f, mantel=6.5), b)


def npcs():
    def grund(lean=2, **k):
        return {"stehen": (stehen(lean=lean), 4.5, True), "laufen": (gehzyklus(lean=lean + 2), 12, True),
                "reden": (reden(lean=lean), 6, True), **k}

    # die Nachbarin
    f = farben("#b08d3c", "#bd9a48", "#836a30", "#4d5560", "#3b424c", "#a9adb0", rock="#2f6b6e",
               papier="#d5d9d6", papier_dunkel="#aeb8b8")
    p = Puppe(f, .94, "rock", "dutt", mantel=9.5)
    waesche = [pose(lean=2 + 2 * math.sin(i * math.pi / 3), kopf=-16, tv=5, th=-6, av=136 + 10 * math.sin(i * math.pi / 3),
                    ah=140 - 8 * math.sin(i * math.pi / 3), ev=18, eh=16) for i in range(6)]
    blatt("nachbarin", p, grund(9, waesche=(waesche, 4, True)))

    f = farben("#3f6a58", "#4a7865", "#2d4d40", "#33463f", "#27362f", "#4a443c", hut="#36584a",
               holz="#8a7a55", borsten="#a8955a")
    p = Puppe(f, 1.02, "jacke", "kurz")
    blatt("kehrer", p, grund(6, fegen=(fegen(), 5, True, besen)))

    f = farben("#2c7a80", "#358990", "#20595e", "#3a4450", "#2c343e", "#4a4038", tuch="#c2a24a", rock="#2c7a80",
               tasche="#9a8450")
    p = Puppe(f, .97, "rock", "kurz", mantel=7.5, extra=tasche)
    blatt("frau_tasche", p, grund(4))

    f = farben("#66703f", "#737e49", "#4b532f", "#4a4a42", "#393a35", "#8d8c84", hut="#4d5533", krempe="#434a2d",
               papier="#cfd3cc", papier_dunkel="#9aa29c")
    p = Puppe(f, 1.0, "jacke", "kurz")
    blatt("zeitungsmann", p, grund(3, sitzen=(sitzen(av=38, ev=74, ah=40, eh=70), 2, True, zeitung),
                                   aufsehen=(sitzen(kopf=-10, av=24, ev=46), 2, True, zeitung)))

    f = farben("#4f83a8", "#5b92b8", "#3a617d", "#58604a", "#454b3a", "#6b5a3c", schnur="#aab2b4", ballon="#d9b63f",
               ballon_hell="#efd987")
    p = Puppe(f, .68, "jacke", "wirr", dicke=.86, hoehe=56, extra=ballon)
    blatt("kind", p, {"stehen": (stehen(av=96, ev=40), 4, True), "laufen": (gehzyklus(weite=32, av=92, ev=40), 16.5, True),
                      "reden": (reden(av=96, ev=40), 6, True)})

    ballkind()
    am_kanal()

    f = farben("#5a5f86", "#686e97", "#434766", "#3b4152", "#2e3341", "#54483a")
    p = Puppe(f, .98, "mantel", "lang", mantel=8)
    blatt("mutter", p, grund(2))

    f = farben("#7d7a6a", "#8a8777", "#5d5b50", "#57564e", "#45443e", "#c3c6c4", bart="#c3c6c4", hut="#5a5f52",
               holz="#7d6d4a")
    p = Puppe(f, .95, "mantel", "kurz", mantel=5.5, extra=stock)
    streuen = [pose(lean=14, kopf=14, tv=6, th=-6, kv=8, kh=6, av=40 + 26 * math.sin(i * math.pi / 3), ev=30, ah=8, eh=10)
               for i in range(6)]
    blatt("alter_mann", p, grund(12, streuen=(streuen, 3, True, None)))

    f = farben("#7b8f9a", "#8a9ea9", "#5b6b75", "#3d4852", "#303942", "#3d3830", schuerze="#d2c48c", holz="#8f7a4e",
               obst="#c9b13c")
    p = Puppe(f, 1.05, "jacke", "glatze", dicke=1.15)
    raeumen = [misch(pose(lean=34, kopf=-4, tv=40, th=4, kv=48, kh=28, av=46, ah=50, ev=22, eh=18),
                     pose(lean=2, tv=6, th=-6, kv=4, kh=3, av=40, ah=44, ev=52, eh=48),
                     .5 - .5 * math.cos(2 * math.pi * i / 8)) for i in range(8)]
    blatt("haendler", p, grund(2, raeumen=(raeumen, 4, True, kiste)))

    f = farben("#3b4a78", "#465789", "#2b3658", "#2f3646", "#252b38", "#3a342c", hut="#2d3757", krempe="#28304c",
               tasche="#6d5f42")
    p = Puppe(f, 1.04, "mantel", "kurz", mantel=8.5, extra=koffer)
    blatt("mann_koffer", p, grund(3))

    f = farben("#8d9a3f", "#9dab4b", "#69732f", "#46607a", "#374c61", "#2f2a24")
    p = Puppe(f, .99, "jacke", "zopf")
    blatt("junge_frau", p, grund(1))

    f = farben("#4e8f7a", "#5a9f89", "#3a6b5b", "#4b4f63", "#3b3e4e", "#7a6a45")
    p = Puppe(f, 1.03, "jacke", "wirr")
    blatt("junger_mann", p, grund(3))

    f = farben("#8c8f86", "#9b9e95", "#696c64", "#4c5562", "#3a424d", "#39322b", hut="#3f6f78", krempe="#335b63")
    p = Puppe(f, .97, "mantel", "lang", mantel=8)
    blatt("passantin", p, grund(4))

    f = farben("#4d6b7a", "#5a7a8a", "#3a5260", "#3b3f45", "#2d3035", "#8b8674", hut="#6f6a4c", krempe="#5a563d")
    p = Puppe(f, 1.06, "mantel", "kurz", mantel=6.5)
    blatt("passant", p, grund(7))


def am_kanal():
    """Die Leute im linken Teil der Straße."""
    f = farben("#5d6a4a", "#6b7956", "#454f37", "#46505a", "#353e47", "#9a978c", hut="#77704a", krempe="#5f593a",
               holz="#8a7a55")
    p = Puppe(f, 1.0, "jacke", "kurz", breite=96, extra=angel)
    still = [pose(lean=-3 + a, tv=84, th=78, kv=84, kh=80, av=52, ah=46, ev=34, eh=40, kopf=12) for a in (0, .4, .8, .4)]
    blatt("angler", p, {"stehen": (still, 2, True), "sitzen": (still, 2, True), "laufen": (still, 2, True),
                        "reden": (still, 2, True)})

    f = farben("#6f8f9f", "#7d9dac", "#546d7a", "#5a5148", "#463f38", "#7a6238", rock="#7a8a4a", tuch="#d2c48c",
               tasche="#8a7a4a")
    p = Puppe(f, .95, "rock", "kurz", mantel=8, extra=tasche)
    blatt("frau_korb", p, {"stehen": (stehen(lean=5), 3, True), "laufen": (gehzyklus(lean=7), 12, True),
                           "reden": (reden(lean=5), 6, True)})

    f = farben("#7a6f94", "#887da2", "#5c5371", "#3f4a52", "#303a41", "#4a3f30", kragen="#c9b46a")
    p = Puppe(f, 1.01, "jacke", "wirr")
    blatt("student", p, {"stehen": (stehen(lean=2), 3, True), "laufen": (gehzyklus(lean=4, weite=30), 13.5, True),
                         "reden": (reden(lean=2), 6, True)})


def vor_dem_amt():
    """Vier Leute, die vor einer Tür anstehen. Jeder rüttelt einmal daran und stellt sich wieder hinten an."""
    ran = pose(lean=9, kopf=-2, tv=9, th=-9, kv=8, kh=5, av=62, ah=4, ev=16, eh=12)
    zieht = pose(lean=-3, kopf=2, tv=14, th=-6, kv=12, kh=8, av=58, ah=6, ev=42, eh=14)
    ruetteln = folge([pose(lean=2, tv=5, th=-5, av=8, ah=-6, ev=12, eh=12), ran, zieht, ran, zieht, ran, ran, pose(lean=2, tv=5, th=-5, av=8, ah=-6, ev=12, eh=12)], 16)
    warten = [pose(lean=2 + .8 * math.sin(i * math.pi / 3), kopf=(0, 0, 8, 14, 8, 0)[i], tv=5, th=-6, kv=4, kh=3, av=6, ah=-4, ev=14, eh=12) for i in range(6)]
    for name, f, groesse, art, mehr in (
            ("amt_hut", farben("#6d6a58", "#7a7764", "#524f42", "#414750", "#31363e", "#4a4238", hut="#59604a", krempe="#454b3a"), 1.05, ("mantel", "kurz"), dict(mantel=8)),
            ("amt_tuch", farben("#8a7398", "#987fa6", "#675572", "#454a58", "#353a46", "#8f8d86", tuch="#c9bd8e", rock="#5d6b7d"), .94, ("rock", "dutt"), dict(mantel=8.5)),
            ("amt_jacke", farben("#5b86a0", "#6894ae", "#446578", "#4a4a3e", "#393a31", "#57482f"), 1.0, ("jacke", "glatze"), dict(dicke=1.1)),
            ("amt_tasche", farben("#7f9460", "#8ca26c", "#5f7048", "#4b4d62", "#3a3c4e", "#3a322a", tasche="#6e5c3c"), .98, ("jacke", "zopf"), dict(extra=tasche))):
        blatt(name, Puppe(f, groesse, *art, **mehr), {"stehen": (warten, 2.4, True), "laufen": (gehzyklus(lean=6, weite=24), 10.5, True),
                                                      "reden": (reden(lean=3), 6, True), "ruetteln": (ruetteln, 9, False)})


def am_automaten():
    """Einer mit einem Tick: zweimal klopfen, einmal umdrehen, aufstampfen. Danach wartet er, ob etwas kommt."""
    ruhig = pose(lean=2, tv=5, th=-6, av=8, ah=-5, ev=14, eh=12)
    hin, dran = pose(lean=5, tv=7, th=-7, av=68, ah=-4, ev=46, eh=14), pose(lean=9, tv=8, th=-8, av=82, ah=-4, ev=10, eh=14)
    klopfen = folge([ruhig, hin], 2) + [dran, hin, dran, hin] + folge([hin, ruhig], 2)
    hoch, unten = pose(lean=3, tv=44, th=-4, kv=74, kh=4, av=16, ah=-14, ev=24, eh=18), pose(lean=7, tv=12, th=-7, kv=8, kh=8, av=-6, ah=10, ev=18, eh=18)
    stampfen = folge([ruhig, hoch], 3) + [unten, unten, ruhig]
    tief = pose(lean=62, kopf=-24, tv=42, th=10, kv=66, kh=52, av=22, ah=-30, ev=8, eh=30)
    buecken = folge([ruhig, tief], 4) + [tief, tief, tief] + folge([tief, ruhig], 4)
    warten = [pose(lean=5 + .8 * math.sin(i * math.pi / 3), kopf=(10, 14, 16, 16, 12, 10)[i], tv=5, th=-6, kv=4, kh=3, av=10, ah=-5, ev=30, eh=14) for i in range(6)]
    f = farben("#9c7a41", "#ac8950", "#77592c", "#46505a", "#363f49", "#5d5a52", kragen="#d2c9a8")
    p = Puppe(f, 1.02, "jacke", "glatze", dicke=1.05)
    blatt("automat_mann", p, {"stehen": (warten, 3, True), "laufen": (gehzyklus(lean=6, weite=22), 11, True), "reden": (reden(lean=3), 6, True),
                              "klopfen": (klopfen, 9, False), "stampfen": (stampfen, 11, False), "buecken": (buecken, 11, False)})


def ballkind():
    """Wirft einen Ball hoch und fängt ihn. Ohne Ball sieht es genauso aus."""
    f = farben("#5f9a78", "#6da987", "#437257", "#5b6378", "#474e60", "#3f3427")
    p = Puppe(f, .7, "jacke", "kurz", dicke=.88)
    unten = pose(lean=7, kopf=4, tv=9, th=-9, kv=10, kh=6, av=44, ah=34, ev=42, eh=44)
    tief = pose(lean=18, kopf=-4, tv=26, th=4, kv=48, kh=34, av=30, ah=22, ev=26, eh=26)
    hoch = pose(lean=-4, kopf=-26, tv=6, th=-8, kv=2, kh=2, av=158, ah=150, ev=8, eh=8)
    warten = pose(lean=-3, kopf=-32, tv=8, th=-10, kv=4, kh=3, av=112, ah=102, ev=34, eh=36)
    fangen = pose(lean=2, kopf=-12, tv=8, th=-9, kv=8, kh=5, av=84, ah=74, ev=44, eh=46)
    werfen = folge([unten, tief], 3) + [misch(tief, hoch, .55), hoch, misch(hoch, warten, .6), warten, warten, warten,
                                        misch(warten, fangen, .7), misch(fangen, unten, .55)]
    strecken = [pose(lean=19 + a, kopf=-20 - a, tv=30, th=-26, kv=22, kh=6, av=74 + a, ah=-36, ev=4, eh=22)
                for a in (0, 1.5, 3, 1)]
    schauen = folge([unten, pose(lean=15, kopf=30, tv=8, th=-7, kv=8, kh=5, av=16, ah=6, ev=14, eh=14)], 4)
    blatt("ballkind", p, {"stehen": (stehen(av=14, ev=20), 4, True), "laufen": (gehzyklus(weite=30), 13.5, True),
                          "reden": (reden(), 6, True), "werfen": (werfen, 8, True),
                          "rennen": (gehzyklus(weite=42, knie=62, lean=15, arme=38, armknick=40, kopf=-6, flug=1.2, beugen=16), 21, True),
                          "strecken": (strecken, 7, True), "schauen": (schauen, 6, False)})


def werferkinder():
    """Zwei, die sich einen Ball zuwerfen."""
    bereit = pose(lean=5, kopf=-4, tv=10, th=-9, kv=10, kh=6, av=58, ah=48, ev=40, eh=44)
    wippen = pose(lean=7, kopf=-4, tv=13, th=-7, kv=17, kh=12, av=54, ah=44, ev=42, eh=46)
    ausholen = pose(lean=-7, kopf=-8, tv=16, th=-6, kv=10, kh=12, av=128, ah=112, ev=52, eh=50)
    wurf = pose(lean=15, kopf=-12, tv=24, th=-16, kv=14, kh=4, av=98, ah=88, ev=6, eh=10)
    fang = pose(lean=-2, kopf=-10, tv=9, th=-10, kv=12, kh=8, av=92, ah=82, ev=34, eh=38)
    for name, f, art in (
            ("kind_zopf", farben("#c2a24a", "#d0b05a", "#94793a", "#4a5f7a", "#394b62", "#6b4f33"), ("jacke", "zopf")),
            ("kind_muetze", farben("#5b6f9a", "#6a7eaa", "#465678", "#6a6350", "#544e3f", "#a08a58", hut="#4f7f86"), ("jacke", "kurz"))):
        p = Puppe(f, .72 if name == "kind_zopf" else .66, *art, dicke=.88)
        blatt(name, p, {"stehen": (stehen(av=14, ev=20), 4, True), "laufen": (gehzyklus(weite=30), 13.5, True),
                        "reden": (reden(), 6, True), "bereit": (folge([bereit, wippen], 3), 5, True),
                        "zuwerfen": ([bereit, misch(bereit, ausholen, .6), ausholen, misch(ausholen, wurf, .6), wurf, wurf,
                                      misch(wurf, bereit, .6)], 9, False),
                        "fangen": ([fang, misch(fang, wippen, .6), wippen, bereit], 9, False)})


def verrueckter():
    f = farben("#5b6653", "#68745f", "#434b3d", "#4a4a40", "#38382f", "#7c8173", haut="#b8bcae", haut_dunkel="#8a8f82",
               metall="#8d9a9c")
    p = Puppe(f, 1.08, "fetzen", "wild", breite=64, hoehe=56, mantel=7.5, arm=12.5, extra=rohr)
    lauf = gehzyklus(weite=44, knie=70, lean=32, arme=58, kopf=-24, armknick=34, flug=2.2, beugen=18)
    zucken = [pose(lean=22 + a, kopf=k, tv=12, th=-12, kv=26, kh=22, av=20 + b, ah=30 - b, ev=20, eh=40)
              for a, k, b in ((0, -10, 0), (3, -14, 8), (-2, 14, -6), (1, -20, 12), (0, 6, 2), (4, -12, -9))]
    aus = pose(lean=-6, kopf=-6, tv=28, th=-22, kv=18, kh=20, av=-150, ah=60, ev=20, eh=40)
    mitte = pose(lean=22, kopf=-16, tv=40, th=-30, kv=34, kh=14, av=110, ah=-20, ev=10, eh=30)
    unten = pose(lean=46, kopf=-30, tv=48, th=-34, kv=44, kh=12, av=34, ah=-50, ev=6, eh=24)
    schlag = folge([zucken[0], aus], 3) + [mitte, unten, unten]
    tritt = folge([pose(lean=6, tv=-34, th=6, kv=70, kh=14, av=60, ah=-40, ev=30, eh=30),
                   pose(lean=-22, kopf=10, tv=92, th=-4, kv=6, kh=12, av=-50, ah=60, ev=20, eh=30)], 4)
    kauern = [pose(lean=58 + 2 * math.sin(i * math.pi / 2), kopf=-34, tv=96, th=72, kv=128, kh=120, av=40, ah=30,
                   ev=16, eh=20) for i in range(4)]
    schlurf = [dict(q, lean=q["lean"] + (4 if i in (3, 4, 5) else 0), ah=18, eh=30)
               for i, q in enumerate(gehzyklus(weite=20, knie=30, lean=27, arme=16, kopf=-20))]
    blatt("verrueckter", p, {"schlurfen": (schlurf, 10.5, True), "zucken": (zucken, 9, True), "rennen": (lauf, 24, True), "schlagen": (schlag, 14, False),
                             "treten": (tritt, 14, False), "kauern": (kauern, 5, True),
                             "sprung": ([pose(lean=18, tv=58, th=-40, kv=60, kh=50, av=140, ah=120, ev=20, eh=30, kopf=-14)], 5, False)})


if __name__ == "__main__":
    hauptperson()
    npcs()
    werferkinder()
    vor_dem_amt()
    am_automaten()
    verrueckter()
