"""Baut gebiete/gebirge.tscn. Alle Höhen kommen aus dem Profil: h(x) sagt, wo dort der Boden ist."""
from szene import *
import eishalle

BREITE = 14740
s = Szene("Gebirge", musik="musik_gebirge", musik_nach=6.0, raum=0, palette=Roh("PAL"), breite=BREITE, umgebungston="gebirge_schleife", umgebung_db=-5.0,
          schritt_ton="schritt_schnee", danach="tal", hereinlaufen=True, frei=True)
s.wurzel[1]["palette"] = s.e("Resource", "res://daten/farben/gebirge.tres")

# ---------------------------------------------------------------- Profil
SCHLUCHT = 84                                   # so tief sind die Rinnen unter den Schneebrücken
WIESE = [(-120, 200), (250, 200), (330, 188), (470, 160), (540, 156), (862, 156), (930, 144), (1040, 112), (1130, 104)]
SCHNEE = [(1130, 104), (1131, 78), (1210, 74), (1300, 70), (1302, 42), (1420, 34), (1560, -8), (1660, -14), (1662, -42), (1790, -48), (1930, -84), (2060, -88), (2200, -120), (2300, -124)]
ort = list(SCHNEE)


def rinne(x, b=94, tief=SCHLUCHT, nachher=0):
    """Senkrecht hinunter und drüben wieder hinauf."""
    y = ort[-1][1]
    ort.extend([(x, y), (x + 1, y + tief), (x + b - 1, y + tief), (x + b, y - nachher)])
    return y


R1 = rinne(2420); ort += [(2600, R1), (2700, R1 - 22), (2702, R1 - 50), (2830, R1 - 54)]
R2 = rinne(2960); WAND = 8 * 30                                  # die Felswand, an der die Ziegen hinaufgehen
ort += [(3418, R2), (3419, R2 - WAND)]
H2 = R2 - WAND
ort += [(3420, H2), (3880, H2)]                 # die warme Höhle
ort += [(3960, H2), (4010, H2), (4240, H2 - 66), (4300, H2 - 68), (4392, H2 - 48)]
KANTE = H2 - 48
ort += [(4400, KANTE), (4401, KANTE + 112), (4503, KANTE + 112), (4504, KANTE), (4600, KANTE - 4), (4760, KANTE - 54), (4860, KANTE - 60)]
FELD = KANTE - 60
ort += [(5760, FELD), (5900, FELD - 34), (6020, FELD - 38), (6400, FELD - 38)]
H3 = FELD - 38
# Durch den Berg: die Eishalle, siehe eishalle.py
HALLE = 6450
ort += [(HALLE + x, H3 + y) for x, y in eishalle.BODEN]
H4 = H3 - eishalle.HOCH
HALLE_AUS = HALLE + eishalle.BREIT
ort += [(8300, H4 - 14), (8420, H4 - 62), (8560, H4 - 66), (8562, H4 - 94), (8700, H4 - 100), (8860, H4 - 156), (8980, H4 - 160), (9100, H4 - 164)]
G1 = H4 - 164
ort += [(9360, G1 + 104), (9490, G1 + 112), (9540, G1 + 108), (9600, G1 + 92), (9640, G1 + 92), (9900, G1 + 92)]   # Rutschbahn, dann die Eishöhle
E1 = G1 + 92
ort += [(9980, E1 - 10), (9982, E1 - 38), (10100, E1 - 44), (10102, E1 - 72), (10220, E1 - 78), (10360, E1 - 142), (10500, E1 - 148), (10660, E1 - 212), (10800, E1 - 224),
        (10920, E1 - 262), (11000, E1 - 268), (11220, E1 - 268)]
TOP = E1 - 268
ort += [(11300, TOP + 14), (11700, TOP + 214), (11800, TOP + 226), (11860, TOP + 214), (11920, TOP + 212)]
# Die lange Bahn: Unterwegs sind zwei Spalten. Mit Schwung kommt er darüber.
ort += [(12400, TOP + 452), (12450, TOP + 456)]
SPALTEN = []
for von, breit, tiefer in ((12460, 76, 16), (13500, 88, 18)):
    if SPALTEN: ort += [(12760, SPALTEN[0][2] + 126), (12840, SPALTEN[0][2] + 134), (12910, SPALTEN[0][2] + 122), (12970, SPALTEN[0][2] + 122), (13440, SPALTEN[0][2] + 356), (13490, SPALTEN[0][2] + 360)]
    o = ort[-1][1]
    ort += [(von, o), (von + 1, o + SCHLUCHT), (von + breit - 1, o + SCHLUCHT), (von + breit, o + tiefer)]
    SPALTEN.append((von + breit / 2, o, o + tiefer, breit))
o = ort[-1][1]
ort += [(13960, o + 186), (14100, o + 202)]
UNTEN = o + 202
XE = 14100
GRUEN = [(XE - 60, UNTEN - 60 * 16 / 140), (XE, UNTEN), (XE + 140, UNTEN + 18), (XE + 340, UNTEN + 34), (BREITE + 200, UNTEN + 44)]
print("Höhle2", H2, "Feld", FELD, "Höhle3", H3, "Grat", G1, "Eis", E1, "Gipfel", TOP, "unten", UNTEN)
ALLES = WIESE + ort[1:] + GRUEN[2:]


def h(x):
    for (a, b), (c, d) in zip(ALLES, ALLES[1:]):
        if a <= x < c: return b + (d - b) * (x - a) / (c - a)
    return ALLES[-1][1]


s.n("Wiese", "Boden", z_index=-6, profil=P(*WIESE), tiefe=300, kante=1, saat=71, farbe=F("#4a5648"), licht=F("#8fae62"), farbe_rechts=F("#4d566c"), licht_rechts=F("#8b9a94"), wandel=V(860, 1120))
s.n("Schnee", "Boden", z_index=-6, profil=P(*ort), tiefe=300, kante=4, kahl=P((3458, 3842), (6056, 6364), (HALLE + 14, HALLE_AUS - 14), (9656, 9884)), saat=72, farbe=F("#4d566c"), licht=F("#8b97ad"))
s.n("Tal", "Boden", z_index=-6, profil=P(*GRUEN), tiefe=300, kante=1, saat=73, fransen=56.0, farbe=F("#4d566c"), licht=F("#8b97ad"), farbe_rechts=F("#4d5c4c"), licht_rechts=F("#8fbf62"), wandel=V(XE, XE + 200))

# ---------------------------------------------------------------- Hintergrund
H = "Hintergrund"
s.n("Fern", "Ebene", H, scroll_scale=V(.03, .012), textur=s.t("gebirge/fern"), rolle=0)
s.n("Gipfel", "Ebene", H, scroll_scale=V(.07, .03), textur=s.t("gebirge/gipfel"), rolle=0)
s.n("Panorama", "Ebene", H, scroll_scale=V(.05, .05), textur=s.t("gebirge/panorama"), rolle=0, versatz=V(0, 24), visible=False)
s.n("Wolkenmeer", "Ebene", H, scroll_scale=V(.13, .07), textur=s.t("gebirge/wolkenmeer"), rolle=0, versatz=V(0, -6))
s.n("Zaehne", "Ebene", H, scroll_scale=V(.3, .12), textur=s.t("gebirge/zaehne"), rolle=0, versatz=V(0, 14))
s.n("Schweben", "Schwebeteilchen", "Vordergrund", anzahl=12, drift=V(-9, 5), farbe=F("#ffffff", .5))


def fels(x, n, z=-3, sp=False, **k): return s.bild("Fels#", f"gebirge/{n}", x, h(x), z, spiegel=sp, tief=5, **k)
def baum(x, n, z=-5, sp=False): s.bild("Arve#", f"gebirge/arve{n}", x, h(x), z, spiegel=sp, tief=4)
def busch(x, n, z=-2, sp=False): s.bild("Latsche#", f"gebirge/latsche{n}", x, h(x), z, spiegel=sp, tief=4)


def sims(x, y, n=1, **k):
    """Eine Felsleiste, durch die man von unten hindurchspringen kann. y ist ihre Oberkante."""
    b, hh = s.groesse(f"gebirge/sims{n}")
    s.n("Sims#", "Hindernis", position=V(x, y + hh), z_index=1, textur=s.t(f"gebirge/sims{n}"), formen=R((-b // 2 + 2, -hh, b - 4, 7)), einweg=True, **k)


# ---------------------------------------------------------------- 1. Aufstieg
for x, n, sp in ((60, 1, 0), (170, 3, 0), (300, 2, 1), (980, 3, 1), (1080, 1, 0), (1240, 2, 0), (1370, 1, 1), (1520, 2, 1), (1730, 2, 0), (1880, 1, 0), (2110, 2, 1)): baum(x, n, sp=bool(sp))
for x, n in ((230, 1), (430, 3), (905, 2), (1170, 1), (1460, 2), (1620, 3), (1830, 2), (2240, 1)): busch(x, n)
for x, n, sp in ((390, "fels4", 0), (1090, "fels2", 0), (1590, "fels1", 1), (2020, "fels2", 1), (2330, "fels4", 0)): fels(x, n, sp=bool(sp))


def hoehle(n, x, licht=None):
    b, hh = s.groesse(f"gebirge/hoehle{n}_innen")
    y = h(x)
    s.bild(f"Hoehle{n}", f"gebirge/hoehle{n}_innen", x, y, -4, tief=3)
    raum = Roh(f"Rect2({x - b // 2 + 14}, {y - 74:g}, {b - 28}, 78)")
    s.n(f"Wand{n}", "Vorderwand", position=V(x, y), z_index=14, texture=s.t(f"gebirge/hoehle{n}_vorn"), centered=False, offset=V(-(b // 2), -hh + 3), raum=raum, dauer=.5)
    s.n(f"RaumHoehle{n}", "Klangraum", position=V(x - b // 2 + 14, y - 74), bereich=Roh(f"Rect2(0, 0, {b - 28}, 78)"), raum=4)
    return (x - b // 2 + 8, y - 80, b - 16, 86)


def bett(n, x):
    s.n(f"Bett{n}", "Schlafplatz", position=V(x, h(x)), polster=5, breite=32, tuer_offen=48, tuer_zu=0)
    s.bild("Tuer", "sumpf/matte", 48, 1, -3, eltern=f"Welt/Bett{n}", visible=False)
    s.bild(f"Lager{n}", "sumpf/schilfbett", x, h(x) + 1, -1)


HOEHLEN = [hoehle(1, 700), hoehle(2, 3650), hoehle(3, 6210), hoehle(4, 9770)]
bett(1, 730)

# ---------------------------------------------------------------- 2. Felsband
# Unten die Schneebrücke, oben die Leisten, auf denen die Ziegen gehen.
for x, y in ((2467, R1), (3007, R2)):
    s.n("Bruecke#", "Bruch", position=V(x, y), z_index=2, textur=s.t("gebirge/schneebruecke"), breite=94.0, tiefe=70.0, haelt=1.0, ueberstand=1.0, ton="schnee_rutscht")
    sims(x - 58, y - 30, 2); sims(x + 26, y - 38, 3)
    s.bild("Spalte#", "gebirge/spaltwand1", x, y + SCHLUCHT + 9, -7)
    # Und so kommt er aus der Rinne wieder heraus, nach beiden Seiten.
    sims(x - 14, y + 56, 1); sims(x + 16, y + 28, 1)
for x, n, sp in ((2560, "fels1", 0), (2780, "fels2", 1), (3120, "fels4", 0), (3915, "fels4", 1), (4270, "fels4", 0), (4560, "fels2", 0)): fels(x, n, sp=bool(sp))
for x, n in ((2650, 2), (2880, 1), (3130, 3)): busch(x, n)
for x in (2350, 2900): s.bild("Zahn#", "gebirge/zahn", x, h(x), -7, tief=6)

# Die Ziegenwand. In jeder Reihe hält nur eine Leiste, die andere ist bloß Schnee. Die Ziegen wissen, welche.
HAELT = (0, 1, 1, 0, 1, 0, 1)
STUFEN = []
for k, wo in enumerate(HAELT):
    y = R2 - 30 * (k + 1)
    xx = (3268, 3362)
    sims(xx[wo], y, 1)
    s.n("Schneesims#", "Bruch", position=V(xx[1 - wo], y), z_index=1, textur=s.t("gebirge/schneesims1"), breite=60.0, tiefe=40.0, haelt=.3, ueberstand=0.0, einweg=True, ton="schnee_rutscht")
    STUFEN.append((xx[wo], y))
s.bild("Zahn#", "gebirge/zahn", 3190, R2, -7, tief=6)

# Die warme Quelle
s.bild("Quelle", "gebirge/quelle", 3740, H2, 1, tief=12)
s.n("Dampf", "Dampf", position=V(3740, H2), z_index=6, breite=96.0)
bett(2, 3560)

# Der Schneeball und die Spalte
s.n("Schneeball", "Schneeball", position=V(3985, H2 - 5), z_index=3, wo=V(3905, 4498), spalte=Roh(f"Vector3(4400, 4504, {KANTE})"))
s.bild("Spalte#", "gebirge/spaltwand2", 4452, KANTE + 121, -7)
sims(4432, KANTE + 84, 1); sims(4442, KANTE + 56, 1); sims(4430, KANTE + 28, 1)

# ---------------------------------------------------------------- 3. Schneefeld
s.bild("Zahn#", "gebirge/zahn", 5260, h(5260), -5, tief=6)
fels(5310, "fels1", -3)
for x, n in ((4700, "fels4"), (5880, "fels2")): fels(x, n)
for x, n in ((5930, 1), (5968, 3)): busch(x, n)
s.n("Feuerplatz", "Feuerplatz", position=V(6250, H3), z_index=2, holz=P((-300, h(5950) - H3), (90, 0)))
bett(3, 6130)
s.bild("Schilder", "gebirge/holz", 6090, H3, -2)

# ---------------------------------------------------------------- Die Eishalle
b, hh = s.groesse("gebirge/eishalle_innen")
s.bild("Eishalle", "gebirge/eishalle_innen", HALLE + b // 2, H3, -7, tief=60)
HALLENRAUM = (HALLE + 34, H3 - 260, b - 68, 360)
s.n("Hallenwand", "Vorderwand", position=V(HALLE + b // 2, H3), z_index=14, texture=s.t("gebirge/eishalle_vorn"), centered=False, offset=V(-(b // 2), -hh + 60), raum=Roh(f"Rect2({', '.join(f'{q:g}' for q in HALLENRAUM)})"), dauer=.7)
s.n("RaumEishalle", "Klangraum", position=V(HALLE + 34, H3 - 260), bereich=Roh(f"Rect2(0, 0, {b - 68}, 360)"), raum=4)
for i, x in enumerate((372, 806, 1340)):
    s.n("Eiswand#", "Eiswand", position=V(HALLE + x, h(HALLE + x) + 1), z_index=6)
for von, breit in eishalle.LOECHER:
    o = H3 - 36
    m = HALLE + von + breit // 2
    sims(m - 8, o + 57, 1); sims(m + 6, o + 29, 1)
for x, n in ((96, "fels4"), (1240, "fels2")): fels(HALLE + x, n)
s.n("Stock1", "Stock", position=V(6302, H3 - 1), z_index=5, textur=s.t("innen/stock"), flamme=s.t("innen/flamme"))

# ---------------------------------------------------------------- 4. Grat
DECKUNG = []


def vordach(x, n=3):
    """Eine Platte auf zwei Steinen. Darunter sieht ihn von oben niemand."""
    y = h(x)
    b, hh = s.groesse(f"gebirge/sims{n}")
    s.bild("Stuetze#", "gebirge/fels2", x - 26, y, -4, tief=4)
    s.bild("Stuetze#", "gebirge/fels4", x + 34, y, -4, tief=4)
    s.n("Platte#", "Hindernis", position=V(x, y - 46 + hh), z_index=4, textur=s.t(f"gebirge/sims{n}"), formen=R((-b // 2 + 4, -hh, b - 8, 7)), einweg=True)
    DECKUNG.append((x - b // 2 - 2, y - 44, b + 4, 50))


for x in (8650, 9020, 9550, 10180, 10580): vordach(x)
DECKUNG += [HOEHLEN[3], HALLENRAUM]
for x, n, sp in ((8360, "fels1", 0), (8780, "fels4", 0), (8910, "fels2", 1), (10040, "fels4", 1), (10440, "fels1", 0), (10860, "fels4", 0)): fels(x, n, sp=bool(sp))
for x in (8500, 9070, 10300): s.bild("Zahn#", "gebirge/zahn", x, h(x), -7, tief=6)
s.bild("Horst", "gebirge/horst", 10760, h(10760), -2, tief=4)
s.bild("Horstfels", "gebirge/fels3", 10760, h(10760), -4, tief=6)
s.n("Vogel", "GrosserVogel", "Figuren", position=V(8800, -1000), z_index=16, wo=V(8460, 10880), deckung=R(*DECKUNG))
s.n("Koerper", "Koerper", "Figuren/Vogel", blattname="grosser_vogel_fern")
# Eiszapfen, die klingen, wenn er sie streift
for i, x in enumerate((9686, 9718, 9746, 9790, 9820, 9852)):
    s.n("Zapfen#", "Kleinigkeit", position=V(x, E1 - 70 + (i % 3) * 3), z_index=3, texture=s.t("gebirge/zapfen"), centered=False, offset=V(-16, 0), hframes=10, weite=9.0, stelle=V(0, 40),
        tempo=10.0, ton="schimmern", ton_db=-15.0, ton_hoehe=(1.0, 1.19, 1.33, 1.5, 1.68, 2.0)[i])

# ---------------------------------------------------------------- 5. Gipfel, 6. Abstieg
fels(11050, "fels4", -3)
s.bild("Gipfelstein", "gebirge/zahn", 11180, h(11180), -4, tief=8)
for x, o, u, b in SPALTEN:
    s.bild("Spalte#", "gebirge/spaltwand1", x, o + SCHLUCHT + 9, -7)
    sims(x - 12, o + 57, 1); sims(x + 10, o + 32, 1)
for x, n, sp in ((11830, "fels2", 0), (11890, "fels4", 1), (12880, "fels2", 1), (XE - 30, "fels1", 0), (XE + 400, "fels4", 0)): fels(x, n, sp=bool(sp))
for x, n, sp in ((12930, 2, 0), (13990, 2, 1), (XE + 20, 2, 0), (XE + 130, 1, 1), (XE + 320, 3, 0), (XE + 450, 1, 0), (XE + 550, 2, 1), (XE + 620, 3, 1)): baum(x, n, sp=bool(sp))
for x, n in ((12860, 1), (14030, 2), (XE + 60, 3), (XE + 270, 1), (XE + 380, 2)): busch(x, n)
s.bild("Unterstand", "sumpf/unterstand", XE + 210, h(XE + 210) + 2, 2)
bett(4, XE + 210)

# ---------------------------------------------------------------- Tiere
WEG = []; SPRUNG = []


def geh(*xs): WEG.extend((x, h(x)) for x in xs)
def spring(x, y): SPRUNG.append(len(WEG) - 1); WEG.append((x, y))


def weg(versatz=0):
    WEG.clear(); SPRUNG.clear()
    v = versatz
    geh(520 + v, 1118); spring(1146, h(1146)); geh(1290); spring(1318, h(1318)); geh(1646); spring(1676, h(1676)); geh(1980 + v, 2330 + v)
    for x, y in ((2467, R1), (3007, R2)):
        geh(x - 86); spring(x - 62, y - 30); WEG.append((x - 26, y - 30)); spring(x + 6, y - 38); WEG.append((x + 72, y - 38)); spring(x + 106, h(x + 106))
        if x < 2900: geh(2688); spring(2718, h(2718)); geh(2800 + v)
    # Und die Wand hinauf, Leiste um Leiste
    geh(3230)
    for x, y in STUFEN: spring(x - 8, y); WEG.append((x + 8, y))
    spring(3440, H2); geh(3452)
    return P(*WEG), Roh("PackedInt32Array(" + ", ".join(map(str, SPRUNG)) + ")")


def ziege(name, blatt, versatz, weg_, spr, wo, **k):
    s.n(name, "Ziege", "Figuren", position=V(*wo), blattname=blatt, weg=weg_, spruenge=spr, **k)
    s.n("Koerper", "Koerper", f"Figuren/{name}", blattname=blatt)


HP = s.n("Hauptperson", None, "Figuren", extra=' index="0"', position=V(16, 200))
UNTER = Roh("PackedFloat32Array(8650, 9020, 9550, 10180, 10580)")
for name, blatt, v, scheu in (("Ziege1", "ziege_braun", 0, 0.0), ("Ziege2", "ziege_grau", 34, 26.0), ("Ziege3", "ziege_jung", -22, 8.0)):
    w, p = weg(v)
    ziege(name, blatt, v, w, p, WEG[0], scheu=scheu)
for name, blatt, v, scheu in (("Ziege4", "ziege_grau", 0, 6.0), ("Ziege5", "ziege_braun", 40, 34.0), ("Ziege6", "ziege_jung", 18, 20.0)):
    WEG.clear(); SPRUNG.clear()
    geh(8440 + v, 8540); spring(8582, h(8582)); geh(8790 + v, 9050 + v, 9400 + v, 9590, 9920 + v // 2, 9968); spring(9998, h(9998)); geh(10088); spring(10118, h(10118)); geh(10320 + v, 10700 + v, 10810 + v)
    ziege(name, blatt, v, P(*WEG), Roh("PackedInt32Array(" + ", ".join(map(str, SPRUNG)) + ")"), WEG[0], scheu=scheu, unterstand=UNTER)
for x, wo in ((1840, ((-34, 0), (0, 0), (40, 0))), (8890, ((-30, 0), (8, 0), (52, 0)))):
    s.n("Murmeltiere#", "Murmeltiere", "Figuren", position=V(x, h(x)), z_index=2, plaetze=Roh("PackedVector2Array(" + ", ".join(f"{a}, {h(x + a) - h(x) + 2:g}" for a, _ in wo) + ")"))
s.n("Hase1", szene="figuren/hase.tscn", eltern="Figuren", position=V(2170, h(2170)))
s.n("Hase2", szene="figuren/hase.tscn", eltern="Figuren", position=V(XE + 100, h(XE + 100)))


def klein(name, tex, bilder, x, z=4, y=None, **k):
    b, hh = s.groesse(tex); b //= bilder
    s.n(name, "Kleinigkeit", position=V(x, (h(x) if y is None else y) + 1), z_index=z, texture=s.t(tex), centered=False, offset=V(-(b // 2), -hh), hframes=bilder, **k)


for i, x in enumerate((350, 1010, XE + 90, XE + 300, XE + 500)): klein("Enzian#", "gebirge/enzian", 9, x, weite=18.0, tempo=8.0, bleibt=True)
for i, x in enumerate((1410, 2660, 3890, 12850)): klein("Edelweiss#", "gebirge/edelweiss", 9, x, weite=16.0, tempo=7.0, bleibt=True)
s.bild("Feder", "gebirge/feder", 10810, h(10810) + 1, 3)
s.n("Spuren", "Schneespuren", z_index=-1, wo=P((1134, 3444), (3866, 6038), (6388, HALLE), (HALLE_AUS, 9636), (9906, XE)))
SCHATTEN = [(x - 46, h(x) - 60, 92, 66) for x in (2560, 5300, 8360, 8910, 10440)] + [(x - 60, y - 60, 120, 66) for x, y in ((8650, h(8650)), (9020, h(9020)), (9550, h(9550)), (10180, h(10180)), (10580, h(10580)))] \
    + [(2420, R1 + 6, 94, 90), (2960, R2 + 6, 94, 90), (4400, KANTE + 8, 104, 110), (3230, H2, 190, WAND + 6)]
s.n("Kaelte", "Kaelte", wo=V(1150, XE), hoehlen=R(*HOEHLEN, HALLENRAUM), windschatten=R(*SCHATTEN))
s.n("Tageslauf", "Tageslauf", ".", erster_platz=Roh('NodePath("../Welt/Bett1")'), szenenname="gebirge")
s.n("Ablauf", "Gebirge", ".", zeiten=P((0, .74), (3400, .82), (6200, .9), (9800, .955), (11100, .995), (XE + 600, 1.05)), sturm=V4(4560, 5000, 5800, 6500), irre=V(4980, 5640),
    boeen=P((1250, 2300), (2560, 2940), (8300, 9600), (9950, 11000)), dunkel=V4(HALLE, HALLE + 120, HALLE_AUS - 120, HALLE_AUS), aussicht=V(10700, 11700), fels=P((-200, 1130), (XE, 14000)))
if __name__ == "__main__":
    s.schreibe("gebiete/gebirge.tscn")
