"""Zeichnet, was zu den Strecken mit Rätseln gehört: Stamm und Bach im Wald, Kabel und Pfütze im Verfallsviertel,
Keller, Steg und Leitern bei den Häusern, die Last am Kran im Neubau. Kein Rot, das gehört dem Faden.
"""
import math
import random

from PIL import Image

from gebaeude import Blatt, bretter, c, schattieren
from gemeinsam import GRAFIK, speichern
from neubau import HOLZ, HOLZ_DUNKEL, STAHL


def ab(name, bl, schatten=None):
    speichern(schattieren(bl.im, *schatten) if schatten else bl.im, GRAFIK / f"{name}.png")


# ------------------------------------------------------------------ Wald

def wald():
    z = random.Random(21)
    D, M, L = (17, 22, 28, 255), (27, 34, 42, 255), (52, 62, 72, 255)

    bl = Blatt(196, 26)                                     # Stamm über der Schlucht, die Oberkante ist fast gerade
    for x in range(6, 190):
        oben = 4 + round(1.1 * math.sin(x * .07) + .6 * math.sin(x * .23))
        dick = 13 - round(3 * x / 196) + round(math.sin(x * .11))
        bl.kasten(x, oben, 1, dick, D)
        bl.kasten(x, oben, 1, 1, L if z.random() < .75 else M)
        if z.random() < .3:
            bl.kasten(x, oben + z.randint(3, 8), z.randint(1, 3), 1, M)
    for x, l, w in ((38, 9, -60), (96, 8, -115), (150, 10, -70)):   # Aststümpfe nach unten und oben
        r = math.radians(w)
        bl.linie([(x, 14), (x + math.cos(r) * -l, 14 - math.sin(r) * l)], D, 3)
    bl.oval(7, 10, 4, 6, M)
    bl.oval(7, 10, 2, 4, L)
    bl.oval(7, 10, 1, 2, M)
    for x in (52, 118, 133):                                # Moos
        for k in range(z.randint(5, 9)):
            bl.linie([(x + k, 5), (x + k, 3 - z.randint(0, 2))], M)
    ab("wald/bruecke", bl)

    b, h = 150, 12                                          # Bach, vier Bilder nebeneinander
    aus = Image.new("RGBA", (b * 4, h), (0, 0, 0, 0))
    glanz = [(z.randint(4, b - 16), z.randint(1, h - 3), z.randint(4, 12)) for _ in range(20)]
    for k in range(4):
        bl = Blatt(b, h)
        bl.kasten(0, 1, b, h - 1, (31, 40, 50, 255))
        bl.kasten(0, 0, b, 1, (74, 88, 100, 255))
        for i, (x, y, l) in enumerate(glanz):
            v = (x + k * (3 if y < 5 else 2) + i) % (b - l)
            bl.kasten(v, y, l if (i + k) % 4 else l // 2, 1, (104, 120, 133, 255) if y < 5 else (62, 75, 87, 255))
        aus.paste(bl.im, (k * b, 0))
    speichern(aus, GRAFIK / "wald/bach.png")


# ------------------------------------------------------------------ Verfallsviertel

def verfall():
    z = random.Random(34)
    bl = Blatt(96, 7)                                       # Pfütze
    bl.oval(48, 4, 46, 2, c("#39454a"))
    bl.oval(48, 4, 43, 1, c("#5d6f76"))
    for x, l in ((14, 9), (34, 5), (52, 14), (76, 7)):
        bl.kasten(x, 3 + z.randint(0, 1), l, 1, c("#93a5a8"))
    ab("verfall/pfuetze", bl)

    # Loses Kabel: vom Mastkopf herunter, das Ende pendelt über dem Wasser. Der Ursprung ist oben links.
    bl = Blatt(206, 146)
    punkte = []
    for i in range(41):
        t = i / 40
        x = 2 + 196 * t ** .8
        y = 2 + 40 * math.sin(math.pi * t * .62) ** 1.4 + 100 * t ** 5
        punkte.append((x, y))
    bl.linie(punkte, c("#20262a"), 2)
    x, y = punkte[-1]
    bl.linie([(x, y - 4), (x, y + 2)], c("#a08d50"), 1)
    ab("verfall/kabel", bl)

    aus = Image.new("RGBA", (28, 22), (0, 0, 0, 0))         # Sicherungskasten: heil, durchgebrannt
    for k in (0, 1):
        bl = Blatt(14, 22)
        bl.kasten(1, 2, 12, 18, c("#6d7b74"))
        bl.kasten(1, 2, 12, 1, c("#97a69c"))
        bl.kasten(2, 4, 10, 14, c("#4c5853"))
        bl.kasten(5, 0, 4, 2, c("#3d4643"))
        bl.kasten(5, 20, 4, 2, c("#3d4643"))
        if k == 0:
            bl.flaeche([(8, 5), (4, 11), (7, 11), (5, 16), (10, 9), (7, 9)], c("#e2cf6a"))
        else:
            bl.kasten(3, 5, 8, 12, c("#1c2120"))
            for _ in range(9):
                bl.kasten(2 + z.randint(0, 9), 4 + z.randint(0, 13), 1, z.randint(1, 3), c("#2b302d"))
            bl.linie([(3, 5), (6, 9), (4, 12)], c("#8d9a94"))
        aus.paste(bl.im, (k * 14, 0))
    speichern(aus, GRAFIK / "verfall/sicherung.png")

    for n, f in (("dose", "#93a19c"), ("dose2", "#a59a68")):
        bl = Blatt(6, 8)
        bl.kasten(0, 0, 6, 8, c(f))
        bl.kasten(0, 0, 6, 1, c(f, 1.25))
        bl.kasten(0, 3, 6, 2, c(f, .72))
        bl.kasten(5, 1, 1, 7, c(f, .7))
        ab(f"verfall/{n}", bl)

    bl = Blatt(40, 30)                                      # Betonklotz, an dem der Bus hängen bleibt
    bl.flaeche([(8, 2), (32, 2), (37, 29), (3, 29)], c("#8b9088"))
    bl.flaeche([(8, 2), (32, 2), (33, 7), (7, 7)], c("#a4a99f"))
    bl.linie([(20, 3), (17, 12), (21, 18), (18, 29)], c("#5e635d"))
    bl.kasten(5, 20, 9, 3, c("#6f746d"))
    ab("verfall/klotz", bl, (1.05, .75))


# ------------------------------------------------------------------ Verlassene Häuser

def sprosse(name, holm, tritt, b=13):
    bl = Blatt(b, 8)
    bl.kasten(0, 0, 2, 8, c(holm))
    bl.kasten(b - 2, 0, 2, 8, c(holm, .8))
    bl.kasten(0, 3, b, 2, c(tritt))
    bl.kasten(1, 5, b - 2, 1, c(tritt, .6))
    ab(name, bl)


def haeuser():
    z = random.Random(55)
    for nr in (1, 2):                                       # morsche Bretter
        bl = Blatt(54, 11)
        bretter(bl, z, 0, 1, 54, 6, "#8d8468", True)
        bl.kasten(0, 1, 54, 1, c("#b0a684"))
        for x in (5, 47):
            bl.kasten(x, 7, 4, 3, c("#5b5544"))
            bl.kasten(x + 1, 2, 1, 1, c("#3a382f"))
        for _ in range(3):
            x = z.randint(12, 40)
            bl.kasten(x, 1, z.randint(2, 4), z.randint(1, 3), c("#4d4839"))
        bl.linie([(26, 1), (28, 4), (26, 7)], c("#3a382f"))
        ab(f"haeuser/steg{nr}", bl)

    sprosse("haeuser/sprosse", "#7d8780", "#949e96")

    bl = Blatt(38, 30)                                      # schwere Kiste im Keller
    bretter(bl, z, 0, 0, 38, 30, "#857a5a", True)
    for x in (0, 34):
        bl.kasten(x, 0, 4, 30, c("#6c6249"))
    bl.kasten(0, 0, 38, 2, c("#a89c74"))
    bl.linie([(4, 27), (33, 3)], c("#6c6249"), 3)
    ab("haeuser/kellerkiste", bl, (1.05, .72))

    # Kellerwand. Ziegel mit Putzresten, unten feucht, oben hell, wo die Straße offen ist.
    b, h = 792, 92
    bl = Blatt(b, h)
    bl.kasten(0, 0, b, h, c("#2b3436"))
    for y in range(0, h, 6):
        for x in range(-(y // 6 % 2) * 7, b, 14):
            if z.random() < .93:
                bl.kasten(x + 1, y + 1, 13, 5, c("#3b4748", z.uniform(.78, 1.12)))
    for _ in range(9):                                      # Putz
        x, y, l, hh = z.randint(0, b), z.randint(0, 40), z.randint(26, 70), z.randint(12, 30)
        bl.flaeche([(x, y), (x + l, y + z.randint(-4, 4)), (x + l - 8, y + hh), (x + 9, y + hh + z.randint(-3, 5))],
                   c("#4a5754", z.uniform(.85, 1.05)))
    for x in (212, 402, 566):                               # Stützen
        bl.kasten(x, 0, 14, h, c("#4b5653"))
        bl.kasten(x, 0, 2, h, c("#63706b"))
        bl.kasten(x - 3, 0, 20, 5, c("#56625e"))
    for x in (300, 480):                                    # zugemauerte Bögen
        bl.oval(x + 22, 44, 23, 20, c("#1d2426"))
        bl.kasten(x, 44, 46, h - 44, c("#1d2426"))
        for y in range(46, h, 6):
            for k in range(0, 46, 12):
                if z.random() < .8:
                    bl.kasten(x + k + (y // 6 % 2) * 4, y, 10, 5, c("#2e3839", z.uniform(.8, 1.1)))
    for x in range(b):                                      # Nässe
        l = 7 + 5 * math.sin(x * .05) + z.uniform(0, 4)
        bl.kasten(x, h - l, 1, l, c("#232b2d"))
    ab("haeuser/kellerwand", bl)

    bl = Blatt(330, 12)                                     # Rohr unter der Decke, das Loch ist in der Mitte
    bl.kasten(0, 3, 330, 6, c("#6a7672"))
    bl.kasten(0, 3, 330, 1, c("#8e9b95"))
    bl.kasten(0, 8, 330, 1, c("#454f4c"))
    for x in (8, 78, 142, 184, 250, 316):
        bl.kasten(x, 1, 6, 10, c("#78857f"))
        bl.kasten(x, 1, 6, 1, c("#a0ada6"))
    bl.kasten(162, 7, 6, 2, c("#1b2021"))
    bl.kasten(160, 9, 2, 1, c("#8f9b95"))
    bl.kasten(168, 9, 2, 1, c("#8f9b95"))
    ab("haeuser/rohr", bl)

    for nr, breit in ((1, 34), (2, 28)):                    # abgebrochener Straßenrand, ragt über die Grube
        bl = Blatt(breit, 20)
        bl.flaeche([(0, 0), (breit - 6, 0), (breit - 1, 4), (breit - 12, 8), (breit - 16, 14), (0, 19)], c("#262f31"))
        bl.kasten(0, 0, breit - 6, 1, c("#73807a"))
        for k in range(4):
            x = z.randint(4, breit - 12)
            bl.linie([(x, 9), (x + z.randint(-2, 4), 17)], c("#59645f"))
        ab(f"haeuser/bruchkante{nr}", bl)

    bl = Blatt(52, 17)                                      # Schutt
    for _ in range(26):
        x = z.randint(1, 44)
        hoch = 15 * (1 - abs(x - 23) / 30)
        y = 17 - z.uniform(0, hoch)
        g = z.randint(4, 9)
        bl.flaeche([(x, y), (x + g, y - z.randint(0, 3)), (x + g + 1, y + g * .6), (x - 1, y + g * .7)],
                   c("#5f6b66", z.uniform(.55, 1.1)))
    ab("haeuser/schutt", bl)

    bl = Blatt(56, 30)                                      # Absperrung vor der Grube
    for x in (6, 46):
        bl.linie([(x, 8), (x - 4, 29)], c("#5f6964"), 2)
        bl.linie([(x + 1, 8), (x + 5, 29)], c("#5f6964"), 2)
    bl.kasten(0, 5, 56, 8, c("#c9c8b4"))
    for x in range(-6, 56, 14):
        bl.flaeche([(max(0, x), 12), (max(0, x + 6), 5), (min(55, x + 13), 5), (min(55, x + 7), 12)], c("#b0a045"))
    bl.kasten(0, 5, 56, 1, c("#e2e1cd"))
    ab("haeuser/absperrung", bl, (1.0, .85))

    bl = Blatt(9, 7)                                        # Kellerlampe im Gitter
    bl.kasten(1, 0, 7, 2, c("#5f6b66"))
    bl.oval(4, 3, 3, 3, c("#e4d68c"))
    bl.linie([(4, 1), (4, 6)], c("#5f6b66"))
    ab("haeuser/kellerlampe", bl)


def strasse():
    """Die Straße, in der er dreimal ankommt: Torhaus, Spiegel, Käfig mit Vogel, Zettel und die Tür am Ende."""
    z = random.Random(131)
    b, h, frei = 110, 226, 62                               # Torhaus, unten offen
    bl = Blatt(b, h)
    oben = h - frei
    bl.kasten(0, 0, b, oben, c("#5b6765"))
    for y in range(0, oben, 5):
        for x in range(-(y // 5 % 2) * 6, b, 12):
            if z.random() < .3:
                bl.kasten(x, y, 11, 4, c("#5b6765", z.uniform(.86, 1.06)))
    for _ in range(5):
        x, y = z.randint(6, 80), z.randint(20, oben - 34)
        bl.oval(x + 9, y + 7, z.randint(7, 12), z.randint(4, 8), c("#6f6453", z.uniform(.8, .95)))
    for y in (46, 98):                                      # blinde Fenster
        for x in (20, 74):
            bl.kasten(x - 1, y - 1, 18, 26, c("#7d8883"))
            bl.kasten(x, y, 16, 24, c("#48524f"))
            for k in range(0, 24, 5):
                bl.kasten(x, y + k, 16, 1, c("#3d4644"))
    bl.kasten(0, oben - 7, b, 7, c("#6c7773"))
    bl.kasten(0, oben - 7, b, 1, c("#8a958f"))
    bl.kasten(0, oben, b, frei, c("#12181a"))
    for y in range(oben + 1, h, 5):                         # Durchgang, in der Mitte am dunkelsten
        for x in range(-(y // 5 % 2) * 5, b, 10):
            rand = max(0, abs(x + 5 - b / 2) / (b / 2) - .25)
            if z.random() < .9:
                bl.kasten(max(x, 0), y, 9, 4, c("#46514e", .34 + .62 * rand * z.uniform(.85, 1.1)))
    for x in (0, b - 6):
        bl.kasten(x, oben, 6, frei, c("#68736f"))
        bl.kasten(x, oben, 1, frei, c("#87928c"))
        for y in range(oben + 4, h, 9):
            bl.kasten(x, y, 6, 1, c("#515b58"))
    ab("haeuser/torhaus", bl)

    bl = Blatt(34, 50)                                      # Spiegel, der auf der Straße steht
    bl.linie([(4, 49), (7, 40)], c("#5d4f38"), 2)
    bl.linie([(29, 49), (26, 40)], c("#5d4f38"), 2)
    bl.kasten(1, 0, 32, 47, c("#8d7850"))
    bl.kasten(1, 0, 32, 1, c("#b8a274"))
    bl.kasten(1, 0, 1, 47, c("#b8a274"))
    bl.kasten(4, 3, 26, 41, c("#2c3a40"))
    for y in range(41):
        bl.kasten(4, 3 + y, 26, 1, c("#5f7780", 1.0 - .55 * y / 41))
    for x, l in ((8, 15), (13, 7)):
        bl.linie([(4 + x, 4), (4, 4 + x)], c("#90a7ab", .95), 2 if l > 10 else 1)
    bl.linie([(29, 27), (24, 32), (26, 37), (21, 43)], c("#a9bcbd"))
    bl.linie([(24, 32), (18, 30)], c("#8ea3a6"))
    ab("haeuser/spiegel", bl)

    aus = Image.new("RGBA", (22 * 2, 34), (0, 0, 0, 0))     # Käfig an einem Haken: zu und offen
    for k in range(2):
        bl = Blatt(22, 34)
        E, H = c("#3a4342"), c("#a89c6a")
        bl.linie([(0, 1), (11, 1)], E, 2)
        bl.linie([(0, 9), (7, 2)], E)
        bl.linie([(11, 2), (11, 8)], E)
        for x in (4, 7, 11, 15, 18):
            if k == 1 and x in (15,):
                continue
            bl.linie([(x, 14), (x, 30)], H)
        bl.linie([(4, 14), (6, 10), (11, 8), (16, 10), (18, 14)], H)
        bl.linie([(7, 14), (11, 9), (15, 14)], c("#8a7f55"))
        bl.kasten(3, 30, 17, 2, c("#c2b680"))
        bl.kasten(4, 21, 15, 1, c("#8a7f55"))
        if k == 1:                                          # das Türchen steht offen
            for x in (19, 21):
                bl.linie([(x, 18), (x, 28)], c("#c2b680"))
            bl.kasten(19, 18, 3, 1, c("#c2b680"))
            bl.kasten(19, 28, 3, 1, c("#c2b680"))
        aus.paste(bl.im, (22 * k, 0))
    speichern(aus, GRAFIK / "haeuser/kaefig.png")

    # Vogel: sitzt, schaut sich um, duckt sich, Flügel oben, Flügel unten
    G, D, W, S = c("#d8c25e"), c("#9c8a3c"), c("#efe3a4"), c("#23292b")
    aus = Image.new("RGBA", (11 * 5, 10), (0, 0, 0, 0))
    for k in range(5):
        bl = Blatt(11, 10)
        t = 1 if k == 2 else 0
        if k < 3:
            bl.oval(5, 6 + t, 2, 2, G)
            bl.kasten(4, 7 + t, 3, 1, W)
            bl.kasten(1, 7 + t, 3, 1, D)
            bl.kasten(3, 5 + t, 3, 2, D)
            kopf = 7 if k != 1 else 5
            bl.kasten(kopf - 1, 2 + t, 3, 3, G)
            bl.im.putpixel((kopf if k == 1 else kopf + 1, 3 + t), S)
            bl.im.putpixel((kopf + 2 if k != 1 else kopf - 2, 4 + t), c("#bfa04a"))
            if t == 0:
                bl.kasten(5, 9, 1, 1, c("#8a6d3a"))
        else:
            bl.oval(5, 5, 3, 1, G)
            bl.kasten(8, 3, 2, 2, G)
            bl.im.putpixel((9, 3), S)
            bl.kasten(0, 5, 3, 1, D)
            bl.flaeche([(4, 4), (3, 0), (6, 4)] if k == 3 else [(4, 6), (3, 9), (6, 6)], D)
        aus.paste(bl.im, (11 * k, 0))
    speichern(aus, GRAFIK / "haeuser/vogel.png")

    aus = Image.new("RGBA", (14 * 3, 18), (0, 0, 0, 0))     # Zettel: ausgeblichenes Bild, leer, nur noch der helle Fleck
    for k in range(3):
        bl = Blatt(14, 18)
        if k < 2:
            bl.kasten(1, 1, 12, 16, c("#cfcdb9" if k == 0 else "#dad9cc"))
            bl.kasten(1, 16, 12, 1, c("#a5a492"))
            bl.im.putpixel((7, 1), c("#4c5452"))
        if k == 0:
            bl.kasten(4, 3, 6, 7, c("#aeb1a4"))
            bl.kasten(6, 4, 3, 3, c("#979c91"))
            bl.kasten(5, 8, 5, 2, c("#979c91"))
            for y, l in ((11, 8), (13, 6), (15, 7)):
                bl.kasten(3, y, l, 1, c("#b2b1a0"))
        if k == 2:
            bl.kasten(1, 1, 12, 16, (232, 226, 190, 62))
            bl.im.putpixel((7, 1), c("#4c5452"))
        aus.paste(bl.im, (14 * k, 0))
    speichern(aus, GRAFIK / "haeuser/zettel.png")

    # Tür im letzten Torhaus. Sie geht zu ihm hin auf, nach links. Der Rahmen steht am rechten Rand.
    b, h = 40, 60
    aus = Image.new("RGBA", (b * 5, h), (0, 0, 0, 0))
    for k, l in enumerate((3, 9, 17, 25, 31)):
        bl = Blatt(b, h)
        x = b - 5 - l
        for i in range(l):
            zug = round(3 * (1 - i / max(1, l - 1)) * min(1, l / 20))   # das freie Ende ist näher, also etwas größer
            bl.kasten(x + i, 6 - zug, 1, 54 + zug, c("#6d5a3c", .82 + .22 * ((x + i) % 6 > 0)))
        if l > 12:
            for y in (13, 36):
                bl.kasten(x + 4, y, l - 8, 16, c("#584830"))
                bl.kasten(x + 4, y, l - 8, 1, c("#463925"))
            bl.kasten(x + 2, 33, 2, 2, c("#c2b680"))
        elif l > 5:
            bl.kasten(x + 1, 33, 1, 2, c("#c2b680"))
        bl.kasten(b - 5, 2, 5, 58, c("#7b8680"))
        bl.kasten(b - 5, 2, 1, 58, c("#98a39c"))
        aus.paste(bl.im, (b * k, 0))
    speichern(aus, GRAFIK / "haeuser/tuer.png")


# ------------------------------------------------------------------ Neubau

def neubau():
    z = random.Random(89)
    bl = Blatt(52, 12)                                      # Palette am Kran
    bl.kasten(0, 0, 52, 4, c(HOLZ))
    bl.kasten(0, 0, 52, 1, c(HOLZ, 1.2))
    for x in range(8, 52, 9):
        bl.kasten(x, 0, 1, 4, c(HOLZ_DUNKEL, .8))
    for x in (2, 23, 44):
        bl.kasten(x, 4, 6, 5, c(HOLZ_DUNKEL))
    bl.kasten(0, 9, 52, 2, c(HOLZ_DUNKEL, .9))
    ab("neubau/last", bl)

    sprosse("neubau/sprosse", STAHL, "#90a2a9")

    bl = Blatt(212, 160)                                    # Kranbrücke über der Lücke, sie steht auf beiden Dächern
    for x in (2, 204):
        bl.kasten(x, 8, 6, 152, c("#b5953f"))
        bl.kasten(x, 8, 1, 152, c("#d2b45a"))
        for y in range(24, 150, 26):
            bl.linie([(x + 1, y), (x + 4, y + 13)], c("#8b7436"))
    bl.kasten(0, 0, 212, 8, c("#b5953f"))
    bl.kasten(0, 0, 212, 1, c("#d9bd66"))
    for x in range(6, 206, 12):
        bl.linie([(x, 1), (x + 6, 6), (x + 12, 1)], c("#8b7436"))
    bl.linie([(8, 34), (32, 8)], c("#a08638"), 3)
    bl.linie([(203, 34), (179, 8)], c("#a08638"), 3)
    ab("neubau/portal", bl)

    bl = Blatt(124, 12)                                     # Stahlträger
    bl.kasten(0, 0, 124, 3, c("#8fa0a6"))
    bl.kasten(0, 0, 124, 1, c("#b6c4c6"))
    bl.kasten(0, 3, 124, 5, c(STAHL, .85))
    bl.kasten(0, 8, 124, 3, c("#7d8e95"))
    for x in range(6, 124, 16):
        bl.kasten(x, 5, 2, 1, c("#aebcbf"))
    ab("neubau/traeger", bl)


if __name__ == "__main__":
    wald()
    verfall()
    haeuser()
    strasse()
    neubau()
