"""Baut gebiete/tal.tscn, das grüne Tal zwischen den Bergen. h(x) sagt, wo der Boden ist."""
from szene import *

BREITE = 10700
s = Szene("Tal", musik="musik_tal", musik_nach=3.0, raum=0, palette=Roh("PAL"), breite=BREITE, umgebungston="tal_schleife", umgebung_db=-5.0,
          schritt_ton="schritt_gras", danach="ende", hereinlaufen=True, frei=True)
s.wurzel[1]["palette"] = s.e("Resource", "res://daten/farben/tal.tres")

# ---------------------------------------------------------------- Profil
SEE = 237
KUHLE = (2380, 2456, 238, 294)
BACH = (3010, 3560)
WASSER = 247
GRUND = 262
PROFIL = [(-160, 176), (140, 178), (300, 196), (470, 202), (700, 224), (1000, 232), (1300, 230), (1700, 238), (2100, 236), (KUHLE[0] - 1, KUHLE[2]), (KUHLE[0], KUHLE[3]), (KUHLE[1], KUHLE[3]), (KUHLE[1] + 1, KUHLE[2]),
          (2700, 236), (2960, 240), (BACH[0], 246), (BACH[0] + 36, GRUND), (BACH[1] - 36, GRUND), (BACH[1], 246), (3620, 240), (3900, 230), (4200, 226), (4600, 230), (4640, 232),
          (4700, 264), (4790, 340), (4930, 404), (5180, 416), (5520, 412), (5700, 372), (5800, 280), (5850, 234), (5900, 228), (6300, 224), (6700, 218), (6920, 210),
          (7100, 196), (7360, 104), (7460, 98), (7740, -8), (7860, -14), (8180, -146), (8300, -152), (8600, -276), (8720, -282), (8960, -286), (9010, -314), (9140, -318), (9190, -346), (9420, -352), (9760, -392),
          (9900, -394), (9950, -424), (10240, -430), (BREITE + 200, -520)]


def h(x):
    for (a, b), (c, d) in zip(PROFIL, PROFIL[1:]):
        if a <= x < c: return b + (d - b) * (x - a) / (c - a)
    return PROFIL[-1][1]


s.n("Boden", "Boden", z_index=-6, profil=P(*PROFIL), tiefe=420, kante=1, saat=91, farbe=F("#4c5f4a"), licht=F("#8ed05c"), farbe_rechts=F("#5c6a72"), licht_rechts=F("#b7d6a2"), wandel=V(7300, 8400))

# ---------------------------------------------------------------- Hintergrund
H = "Hintergrund"
s.n("Wolken", "Ebene", H, scroll_scale=V(.05, .06), textur=s.t("land/wolken"), rolle=0, versatz=V(0, -30))
s.n("Gipfel", "Ebene", H, scroll_scale=V(.07, .06), textur=s.t("gebirge/gipfel"), rolle=0, versatz=V(0, -34))
s.n("Haenge", "Ebene", H, scroll_scale=V(.2, .16), textur=s.t("tal/haenge"), rolle=0, versatz=V(0, -4))
s.n("Wiesen", "Ebene", H, scroll_scale=V(.46, .34), textur=s.t("tal/wiesen"), rolle=0, versatz=V(0, 0))
s.n("Schweben", "Schwebeteilchen", "Vordergrund", anzahl=24, drift=V(-3, -2.5), farbe=F("#fff6c0", .55))

s.bild("Felstor", "tal/felstor", 60, 214, 12)
s.bild("Felstor2", "tal/felstor", 10, 200, -5)


def bild(x, n, z=-3, sp=False, tief=4): return s.bild("Bild#", n, x, h(x), z, spiegel=sp, tief=tief)
def gras(von, bis, n="gras_hinten", z=-2): s.n("Gras#", "Gras", z_index=z, textur=s.t(f"land/{n}"), von=von, bis=bis, tiefer=2.0, weicht=z > 0)


def klein(name, tex, bilder, x, z=3, **k):
    b, hh = s.groesse(tex); b //= bilder
    s.n(name, "Kleinigkeit", position=V(x, h(x) + 1), z_index=z, texture=s.t(tex), centered=False, offset=V(-(b // 2), -hh), hframes=bilder, **k)


for x, n, sp in ((230, "tal/stein1", 0), (420, "tal/stein2", 1), (1240, "tal/stein2", 0), (2300, "tal/stein2", 0), (2620, "tal/stein1", 1), (3690, "tal/stein2", 1), (4560, "tal/stein2", 0), (5990, "tal/stein1", 0), (6540, "tal/stein2", 1), (7000, "tal/stein1", 1), (7410, "tal/stein2", 0), (7800, "tal/stein1", 0), (8240, "tal/stein2", 1), (8800, "tal/stein1", 1), (9330, "tal/stein2", 0), (9830, "tal/stein1", 0), (10120, "tal/stein2", 1)): bild(x, n, sp=bool(sp))
for von, bis, n, z in ((360, 2370, "gras_hinten", -2), (2470, 2990, "gras_hinten", -2), (3590, 4636, "gras_hinten", -2), (5866, 7060, "gras_hinten", -2), (620, 980, "gras_vorn", 12), (1900, 2200, "gras_vorn", 12), (4200, 4500, "gras_vorn", 12), (5930, 6560, "gras_vorn", 12), (6580, 7060, "bueschel3", 3), (7360, 7460, "bueschel2", 3), (7740, 7860, "bueschel2", 3), (8740, 8940, "bueschel2", 3), (9430, 9560, "bueschel2", 3)): gras(von, bis, n, z)
import random
z = random.Random(8)
NICHT = [(KUHLE[0] - 40, KUHLE[1] + 40), (BACH[0] - 10, BACH[1] + 10), (3900, 4130), (4630, 5860)]
x = 480
while x < 7800:
    x += z.uniform(16, 74) * (1 if x < 6900 else 2.4)
    if not any(a < x < b for a, b in NICHT):
        klein("Blume#", f"tal/blume{z.randrange(5) + 1}", 8, round(x), z=z.choice((-1, 3, 3)), weite=26.0, tempo=11.0, bleibt=True)
for i, (x, n) in enumerate(((820, 9), (1900, 6), (4400, 8), (6050, 10), (6750, 6))):
    s.n("Falter#", "Schmetterlinge", position=V(x, h(x) - 6), z_index=13, anzahl=n, weite=150.0)

# ---------------------------------------------------------------- Obst
HAENGT = {1: ((-34, -66), (-14, -58), (8, -72), (30, -64), (14, -56)), 2: ((-36, -72), (-12, -66), (10, -78), (32, -70), (-22, -84)), 3: ((-34, -58), (-10, -64), (12, -56), (34, -62), (2, -76))}
for x, n in ((1420, 1), (1590, 1), (1800, 2), (6240, 3), (6410, 2), (6550, 3)):
    s.n("Obstbaum#", "Obstbaum", position=V(x, h(x)), z_index=-1, textur=s.t(f"tal/obstbaum{n}"), sorte=n - 1, fruechte=P(*[Punkt(*p) for p in HAENGT[n]]))

# ---------------------------------------------------------------- Der Bach mit den Steinen
s.n("Bach", "Wasser", position=V(BACH[0] - 4, WASSER), z_index=8, groesse=V(BACH[1] - BACH[0] + 8, 34), farbe=F("#3f9fb8"), klar=.5, watbar=True, fliesst=9.0)
STEINE = []
for i in range(8):
    x = BACH[0] + 66 + i * 60
    n = i % 3 + 1
    b, hh = s.groesse(f"tal/klangstein{n}")
    oben = WASSER - 5 - (i % 2) * 2
    s.n("Klangstein#", "Hindernis", position=V(x, oben + hh), z_index=2, textur=s.t(f"tal/klangstein{n}"), formen=R((-b // 2 + 3, -hh + 1, b - 6, hh - 1)))
    STEINE.append((x, oben + 1))
s.n("Klangsteine", "Klangsteine", z_index=9, steine=P(*STEINE))
for x in (3040, 3524): s.n("Schilf#", "Gras", z_index=-1, textur=s.t("land/schilf"), von=x - 26, bis=x + 26, tiefer=2.0, weicht=False)
s.n("Ente1", "Ente", "Figuren", position=V(3300, WASSER), z_index=7, wo=V(3090, 3480))
s.n("Koerper", "Koerper", "Figuren/Ente1", blattname="ente")

# ---------------------------------------------------------------- Der große Baum
BAUM = 4030
s.bild("Riese", "tal/riese", BAUM, h(BAUM), -4, tief=5)
s.bild("Moosbett", "tal/moosbett", BAUM + 62, h(BAUM + 62), -1, tief=3)
s.n("Bett1", "Schlafplatz", position=V(BAUM + 62, h(BAUM + 62)), polster=5, breite=34, tuer_offen=48, tuer_zu=0)
s.bild("Tuer", "sumpf/matte", 48, 1, -3, eltern="Welt/Bett1", visible=False)
s.n("Wuermchen", "Gluehwuermchen", z_index=20, plaetze=P((BAUM - 150, 176), (BAUM + 20, 168), (BAUM + 190, 176), (BAUM + 420, 180)), anzahl=46)

# Die Äste, einer über dem anderen. Links geht es bequem hinauf, rechts genauso wieder herunter.
KRONE = -52
def zweig(n, x, y, sp, z=-3):
    n += "l" if sp else ""
    b, hh = s.groesse(f"tal/{n}")
    s.n("Zweig#", "Hindernis", position=V(x, y - 12 + hh), z_index=z, textur=s.t(f"tal/{n}"), formen=R((-b // 2, 12 - hh, b, 5)), einweg=True)
for i, y in enumerate(range(200, KRONE + 14, -28)):
    lang = i % 2
    zweig(f"zweig{lang + 1}", BAUM - 20 - (56 if lang else 39), y, True)
for i, y in enumerate(range(182, KRONE + 20, -36)):
    lang = (i + 1) % 2
    zweig(f"zweig{lang + 1}", BAUM + 5 + (56 if lang else 39), y, False)
zweig("ausguck", BAUM + 24, KRONE, False)

# ---------------------------------------------------------------- Der warme See
TIEF = 440
s.n("See", "Wasser", position=V(4634, SEE), z_index=13, groesse=V(1224, TIEF - SEE), farbe=F("#38b0b4"), klar=.5, unruhe=.8, watbar=True, tief=True, blau=True)
SEEPROFIL = [(4600, h(4600))] + [p for p in PROFIL if 4600 < p[0] < 5900] + [(5899, h(5899))]
s.n("Seewand", "Sprite2D", position=V(4630, SEE), z_index=-7, texture=s.t("tal/seewand"), centered=False)
s.n("Seegrund", "Boden", z_index=14, profil=P(*SEEPROFIL), tiefe=300, kante=1, saat=91, farbe=F("#4c5f4a"), licht=F("#8ed05c"))
BOGEN = 5260
s.n("Felsbogen", "Hindernis", position=V(BOGEN, 146 + 284), z_index=1, textur=s.t("tal/felsbogen"), formen=R((-150, -200, 104, 102), (56, -200, 94, 102), (-120, -262, 230, 126)))
s.n("Luft", "Luftblase", position=V(BOGEN - 40, 296), groesse=V(88, 20))
z = random.Random(21)
for i, x in enumerate((4860, 4930, 5010, 5090, 5400, 5470, 5560, 5640)):
    s.n("Tang#", "Tang", position=V(x, h(x) + 2), z_index=2, anzahl=9, breite=30.0, hoehe=float(30 + i * 17 % 38), farbe=F(("#6fbf7a", "#58a886", "#a6cf6a")[i % 3]))
for x, y, n, f in ((4960, 330, 22, "#f5d76a"), (5120, 372, 16, "#9aa6f0"), (5520, 330, 26, "#e0c25c")):
    s.n("Schwarm#", "Schwarm", position=V(x, y), z_index=3, anzahl=n, heim=Roh("Rect2(-60, -26, 120, 52)"), farbe=F(f))
s.n("Leuchten", "Meeresleuchten", z_index=15)

# ---------------------------------------------------------------- Über den Wolken
for i in range(2):
    s.n("Wolkenmeer#", "Sprite2D", extra=' groups=["wolkenmeer"]', z_index=-9 + i, texture=s.t("tal/wolkenmeer"), centered=False, region_enabled=True, region_rect=Roh("Rect2(0, 0, 2160, 190)"), texture_repeat=2, visible=False)
for x, n in ((9250, 2), (9620, 1), (9700, 2), (10080, 1)):          # Brocken, über die er muss
    b, hh = s.groesse(f"tal/stein{n}")
    s.n("Brocken#", "Hindernis", position=V(x, h(x) + 8), z_index=-1, textur=s.t(f"tal/stein{n}"), formen=R((-b // 2 + 8, 6 - hh, b - 16, hh - 6)) if n == 2 else R((-b // 2 + 6, -26, b - 12, 26), (-b // 2 + 24, -46, b - 50, 24)))
s.bild("Moosbett2", "tal/moosbett", 8880, h(8880), -1, tief=3)
s.n("Bett2", "Schlafplatz", position=V(8880, h(8880)), polster=5, breite=34, tuer_offen=48, tuer_zu=0)
s.bild("Tuer", "sumpf/matte", 48, 1, -3, eltern="Welt/Bett2", visible=False)

# ---------------------------------------------------------------- Tiere
s.bild("Kuhle", "tal/kuhle", 2418, KUHLE[3] + 8, -7)
s.n("Hauptperson", None, "Figuren", extra=' index="0"', position=V(16, h(16)))
s.n("Kitz", "Kitz", "Figuren", position=V(2418, KUHLE[3]), z_index=1, kuhle=V4(*KUHLE), ast=2226.0, bis=7040.0, see=V4(4652, 5838, SEE + 7, 0), verstecke=Roh("PackedFloat32Array(6200, 5990, 6440)"), spielt_ab=5960.0)
s.n("Koerper", "Koerper", "Figuren/Kitz", blattname="ziege_jung")
s.n("Murmeltiere", "Murmeltiere", "Figuren", position=V(4420, h(4420)), z_index=2, plaetze=Roh("PackedVector2Array(" + ", ".join(f"{a}, {h(4420 + a) - h(4420) + 2:g}" for a in (-44, -6, 36, 70)) + ")"))
for i, x in enumerate((1080, 2780, 6820)): s.n(f"Hase{i + 1}", szene="figuren/hase.tscn", eltern="Figuren", position=V(x, h(x)))
for i, (name, blatt, x) in enumerate((("Ziege1", "ziege_braun", 6640), ("Ziege2", "ziege_grau", 6730))):
    weg = [(x, h(x)), (x + 60, h(x + 60)), (x + 130, h(x + 130))]
    s.n(name, "Ziege", "Figuren", position=V(*weg[0]), blattname=blatt, weg=P(*weg), scheu=-52.0)
    s.n("Koerper", "Koerper", f"Figuren/{name}", blattname=blatt)

# ---------------------------------------------------------------- Der Weg nach oben
z = random.Random(12)
for x in (7100, 7145, 7200, 7250, 7305, 7385, 7430, 7510, 7580, 7660):
    n = z.randrange(3) + 1
    b, hh = s.groesse(f"tal/ranke{n}")
    s.n("Ranke#", "Sprite2D", extra=' groups=["waechst"]', position=V(x, h(x) + 6), z_index=z.choice((-1, 12)), texture=s.t(f"tal/ranke{n}"), centered=False, offset=V(-(b // 12), -hh), hframes=6, flip_h=bool(z.randrange(2)))
s.n("Tageslauf", "Tageslauf", ".", erster_platz=Roh('NodePath("../Welt/Bett1")'), szenenname="tal")
s.n("Ablauf", "Tal", ".", wolken=V4(8000, 8330, 8480, 8720), sitzplatz=float(BAUM + 24), ausguck=V4(BAUM - 60, BAUM + 110, KRONE + 6, 0), oben_ab=8000.0)
if __name__ == "__main__":
    s.schreibe("gebiete/tal.tscn")
