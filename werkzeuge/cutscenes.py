"""Platzhalterbilder für die Cutscenes. Gezeichnete Bilder ersetzen sie unter gleichem Namen."""
import math
import random

import numpy as np
from PIL import Image, ImageDraw

import figuren as fig
from gemeinsam import CUTSCENES, hexfarbe, speichern, verkleinern

BAYER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + .5) / 16


def verlauf(b, h, oben, unten, stufen=13):
    y = np.linspace(0, 1, h)[:, None] * np.ones((1, b))
    m = np.tile(BAYER, (h // 4 + 1, b // 4 + 1))[:h, :b] - .5
    v = np.clip(np.floor(y * stufen + m + .5) / stufen, 0, 1)[..., None]
    a, c = np.array(hexfarbe(oben)), np.array(hexfarbe(unten))
    return Image.fromarray((a + (c - a) * v).astype(np.uint8), "RGB").convert("RGBA")


def striche(d, z, b, h, n, f, l=(20, 90)):
    for _ in range(n):
        x, y = z.uniform(0, b), z.uniform(-20, h)
        d.line([(x, y), (x, y + z.uniform(*l))], fill=f)


def wand(d, z, x0, h, f, hell, seite=1):
    pts = []
    x = x0
    for y in range(-10, h + 20, 9):
        x += z.uniform(-7, 7) + (x0 - x) * .12
        pts.append((x, y))
    rand = [(-10, h + 20), (-10, -10)] if seite > 0 else [(2000, h + 20), (2000, -10)]
    d.polygon(pts + rand, fill=f)
    for i in range(len(pts) - 1):
        if z.random() < .6:
            d.line([pts[i], pts[i + 1]], fill=hell)
    for _ in range(h // 6):
        x, y = z.uniform(0, x0 - 10) if seite > 0 else z.uniform(x0 + 10, 480), z.uniform(0, h)
        d.line([(x, y), (x + z.uniform(-5, 5), y + z.uniform(6, 26))], fill=hell)


def puppe_gross(p, faktor):
    hauptperson = fig.Puppe(fig.farben("#2b3a4e", "#34465c", "#1d2836", "#1c232d", "#151b23", "#1b2028", haut="#c4c6c8",
                                haut_dunkel="#8d949b", kragen="#8fa0ad"), mantel=6.5, breite=64, hoehe=64)
    alt = fig.S
    echt = fig.verkleinern
    fig.verkleinern = lambda im, s, schwelle=.45: echt(im, alt // faktor, schwelle)
    try:
        bild, daten = hauptperson.bild(p)
    finally:
        fig.verkleinern = echt
    k = daten["kopf"]
    return bild, (round((k[0] + 32) * faktor), round((k[1] + 62) * faktor))


def sturz():
    o = CUTSCENES / "sturz"
    z = random.Random(21)
    NEBEL, TIEF, D, L = "#a9b6bf", "#56636e", (15, 20, 26, 255), (46, 57, 67, 255)

    # 1 Die Hand verliert den Ast
    im = verlauf(480, 270, "#aebac3", "#8794a0")
    d = ImageDraw.Draw(im)
    wand(d, z, 96, 270, D, L)
    gr = Image.new("RGBA", (480 * 4, 270 * 4), (0, 0, 0, 0))
    g = ImageDraw.Draw(gr)
    def dick(pts, w, f):
        pts = [(x * 4, y * 4) for x, y in pts]
        g.line(pts, fill=f, width=int(w * 4), joint="curve")
        for x, y in pts:
            g.ellipse([x - w * 2, y - w * 2, x + w * 2, y + w * 2], fill=f)
    dick([(70, 62), (130, 70), (190, 74)], 25, D)                     # Stumpf
    for i in range(9):
        y = 63 + i * 3
        g.polygon([(186 * 4, y * 4), (186 * 4, (y + 4) * 4), ((206 + z.uniform(0, 34)) * 4, (y + z.uniform(-3, 4)) * 4)], fill=(118, 126, 130, 255) if i % 2 else D)
    dick([(268, 96), (330, 122), (410, 170), (500, 214)], 23, D)      # abgebrochenes Stück
    for i in range(8):
        y = 86 + i * 3
        g.polygon([((272 - i) * 4, y * 4), ((272 - i) * 4, (y + 4) * 4), ((250 - z.uniform(0, 26)) * 4, (y + z.uniform(-6, 3)) * 4)], fill=(118, 126, 130, 255) if i % 2 else D)
    dick([(330, 122), (352, 88), (366, 60)], 7, D)
    dick([(400, 166), (440, 150), (470, 118)], 6, D)
    H, HD, A = hexfarbe("#c4c6c8"), hexfarbe("#8d949b"), hexfarbe("#34465c")
    dick([(258, 290), (250, 232), (246, 196)], 32, A)                 # Ärmel
    dick([(246, 206), (244, 188)], 20, HD)
    dick([(243, 182), (240, 166)], 25, H)                             # Handfläche
    for pts, w in (([(231, 160), (220, 138), (216, 122)], 6.4), ([(238, 154), (232, 128), (231, 108)], 6.8),
                   ([(246, 154), (246, 126), (249, 106)], 6.8), ([(252, 160), (259, 136), (265, 120)], 6),
                   ([(231, 180), (214, 172), (204, 158)], 6.6)):
        dick(pts, w + 1.4, HD)
        dick(pts, w, H)
    im.alpha_composite(verkleinern(gr, 4))
    for _ in range(38):
        x, y = z.uniform(180, 330), z.uniform(40, 220)
        d.line([(x, y), (x + z.uniform(-4, 4), y + z.uniform(1, 5))], fill=D)
    speichern(im, o / "01_ast.png")

    # 2 Freier Fall: hoher Hintergrund, die Figur liegt als eigene Ebene darüber
    im = verlauf(480, 1100, "#aebac3", "#4d5a66", 30)
    d = ImageDraw.Draw(im)
    wand(d, z, 104, 1100, D, L)
    striche(d, z, 480, 1100, 60, (168, 180, 189, 255))
    speichern(im, o / "02_fall.png")

    klein, _ = puppe_gross(fig.pose(lean=-34, kopf=20, tv=52, th=22, kv=34, kh=50, av=142, ah=112, ev=20, eh=26, saum=30), 2)
    speichern(klein, o / "02_figur.png")

    # 3 Näher: Er fällt rücklings, der Blick geht nach oben
    im = verlauf(480, 760, "#8e9ca8", "#46525e", 22)
    d = ImageDraw.Draw(im)
    wand(d, z, 40, 760, D, L)
    striche(d, z, 480, 760, 70, (130, 144, 155, 255), (30, 140))
    speichern(im, o / "03_naeher.png")
    gross, k3 = puppe_gross(fig.pose(lean=-20, kopf=6, tv=46, th=16, kv=30, kh=56, av=128, ah=96, ev=24, eh=30, saum=26), 4)
    speichern(gross, o / "03_figur.png")

    # 4 Der Ruck: Der Faden hält ihn, der Körper hängt daran
    im = verlauf(480, 420, "#7c8a96", "#3d4853", 16)
    d = ImageDraw.Draw(im)
    wand(d, z, 30, 420, D, L)
    striche(d, z, 480, 420, 26, (112, 126, 137, 255), (8, 30))
    speichern(im, o / "04_ruck.png")
    gross, k4 = puppe_gross(fig.pose(lean=5, kopf=-10, tv=-14, th=-30, kv=14, kh=26, av=-42, ah=-58, ev=8, eh=6, saum=-24), 4)
    speichern(gross, o / "04_figur.png")

    # 5 Der Faden ganz nah: nur Nebel, der Faden liegt als eigene Ebene darüber
    im = verlauf(480, 270, "#76848f", "#55626d", 9)
    d = ImageDraw.Draw(im)
    speichern(im, o / "05_nah.png")

    # 6 Von oben: Er fällt weg
    im = verlauf(480, 270, "#6b7883", "#6b7883", 2)
    d = ImageDraw.Draw(im)
    for r, f in ((250, "#66737e"), (190, "#5b6872"), (140, "#4f5b65"), (95, "#424d57"), (56, "#353f48")):
        pts = [(240 + math.cos(w / 40 * 6.283) * r * z.uniform(.93, 1.07) * 1.15, 135 + math.sin(w / 40 * 6.283) * r * z.uniform(.93, 1.07)) for w in range(40)]
        d.polygon(pts, fill=hexfarbe(f) + (255,))
    for _ in range(70):
        w, r = z.uniform(0, 6.283), z.uniform(90, 260)
        l = z.uniform(6, 26)
        d.line([(240 + math.cos(w) * r * 1.15, 135 + math.sin(w) * r), (240 + math.cos(w) * (r + l) * 1.15, 135 + math.sin(w) * (r + l))], fill=(134, 147, 157, 255))
    speichern(im, o / "06_oben.png")
    von_oben = Image.new("RGBA", (64 * 4, 64 * 4), (0, 0, 0, 0))   # Figur von oben, ausgebreitet
    g = ImageDraw.Draw(von_oben)
    def l2(pts, w, f):
        g.line([(x * 4, y * 4) for x, y in pts], fill=f, width=int(w * 4), joint="curve")
        for x, y in pts:
            g.ellipse([x * 4 - w * 2, y * 4 - w * 2, x * 4 + w * 2, y * 4 + w * 2], fill=f)
    M, MD, HO, HA = map(hexfarbe, ("#2b3a4e", "#1d2836", "#151b23", "#1b2028"))
    l2([(30, 40), (24, 50), (22, 60)], 5, HO)
    l2([(35, 40), (42, 48), (47, 57)], 5, HO)
    g.polygon([(x * 4, y * 4) for x, y in ((24, 18), (40, 18), (43, 44), (32, 47), (21, 44))], fill=M)
    l2([(26, 21), (14, 16), (5, 8)], 5, hexfarbe("#34465c"))
    l2([(38, 21), (50, 18), (60, 12)], 5, hexfarbe("#34465c"))
    l2([(5, 8), (4, 7)], 3.4, H)
    l2([(60, 12), (61, 11)], 3.4, H)
    l2([(32, 15), (32, 14)], 10, HA)
    l2([(32, 17), (32, 17.5)], 7, H)
    speichern(verkleinern(von_oben, 4), o / "06_figur.png")
    print("Köpfe:", k3, k4)


if __name__ == "__main__":
    sturz()
