"""Prüft, dass nur der Faden rot ist: Grafiken, Farbpaletten und Farbwerte in Szenen und Skripten."""
import re
import sys

import numpy as np
from PIL import Image

from gemeinsam import WURZEL

GRENZE = 0.14                       # ab hier behandelt die Nachbearbeitung eine Farbe als Faden
ERLAUBT = {"faden/faden.gd", "cutscenes/faden_nah.gd", "assets/grafik/icon.png"}
schlecht = 0


def melde(wo, was):
    global schlecht
    schlecht += 1
    print("ROT:", wo, was)


bilder = [p for p in (WURZEL / "assets").rglob("*.png") if str(p.relative_to(WURZEL)) not in ERLAUBT]
for p in bilder:
    a = np.asarray(Image.open(p).convert("RGBA")).astype(float) / 255
    rot = (a[..., 0] - np.maximum(a[..., 1], a[..., 2])) * (a[..., 3] > .1)
    if rot.max() > GRENZE:
        melde(p.relative_to(WURZEL), f"{int((rot > GRENZE).sum())} Pixel, Spitze {rot.max():.2f}")

texte = [p for e in ("tres", "tscn", "gd") for p in WURZEL.rglob("*." + e)
         if ".godot" not in p.parts and "tests" not in p.parts and str(p.relative_to(WURZEL)) not in ERLAUBT]
for p in texte:
    for r, g, b in re.findall(r"Color\(([\d.]+), ([\d.]+), ([\d.]+)", p.read_text(encoding="utf-8")):
        if float(r) - max(float(g), float(b)) > GRENZE:
            melde(p.relative_to(WURZEL), (r, g, b))

print(f"{len(bilder)} Bilder und {len(texte)} Dateien geprüft, {schlecht} Treffer")
sys.exit(1 if schlecht else 0)
