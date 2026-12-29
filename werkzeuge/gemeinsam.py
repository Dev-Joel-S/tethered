"""Gemeinsame Helfer für die Platzhalter-Werkzeuge."""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image

WURZEL = Path(__file__).resolve().parent.parent
GRAFIK = WURZEL / "assets" / "grafik"
SOUNDS = WURZEL / "assets" / "sounds"
CUTSCENES = WURZEL / "assets" / "cutscenes"
SCHRIFT = WURZEL / "assets" / "schrift"

# Vorhandene Dateien bleiben unangetastet, außer man ruft das Skript mit --neu auf.
# Mit Namen dahinter werden nur diese neu erzeugt:  python3 figuren.py --neu hauptperson
NEU = "--neu" in sys.argv
NUR = [a for a in sys.argv[1:] if not a.startswith("--")]


def darf(pfad: Path) -> bool:
    if NUR and not any(pfad.stem == n or pfad.stem.startswith(n + "_") for n in NUR):
        return False
    if pfad.exists() and not NEU:
        print("behalten:", pfad.relative_to(WURZEL))
        return False
    pfad.parent.mkdir(parents=True, exist_ok=True)
    return True


def speichern(bild: Image.Image, pfad: Path) -> None:
    if darf(pfad):
        bild.save(pfad, optimize=True)
        print("erzeugt:", pfad.relative_to(WURZEL), bild.size)


def entroeten(bild: Image.Image, hoechstens: int = 30) -> Image.Image:
    """Rot gehört dem Faden. Was zu weit ins Rote geht, wird gelber."""
    bild = bild.convert("RGBA")
    bild.putdata([(r, max(g, r - hoechstens), b, a) if r - max(g, b) > hoechstens else (r, g, b, a) for r, g, b, a in bild.getdata()])
    return bild


def speichern_json(daten, pfad: Path) -> None:
    if darf(pfad):
        pfad.write_text(json.dumps(daten, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")


def hexfarbe(h: str):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def verkleinern(gross: Image.Image, faktor: int, schwelle: float = 0.45) -> Image.Image:
    """Rechnet ein großes Bild auf harte Pixel herunter: Mehrheitsfarbe je Block."""
    a = np.asarray(gross.convert("RGBA"))
    h, b = a.shape[0] // faktor, a.shape[1] // faktor
    deck = a[..., 3] > 127
    flach = a[..., :3].astype(np.uint32)
    schluessel = (flach[..., 0] << 16) | (flach[..., 1] << 8) | flach[..., 2]
    farben = np.unique(schluessel[deck]) if deck.any() else np.array([], dtype=np.uint32)
    zaehler = np.zeros((len(farben), h, b), dtype=np.int32)
    for i, f in enumerate(farben):
        maske = (deck & (schluessel == f)).reshape(h, faktor, b, faktor)
        zaehler[i] = maske.sum(axis=(1, 3))
    aus = np.zeros((h, b, 4), dtype=np.uint8)
    if len(farben):
        summe = zaehler.sum(axis=0)
        beste = farben[zaehler.argmax(axis=0)]
        aus[..., 0] = (beste >> 16) & 255
        aus[..., 1] = (beste >> 8) & 255
        aus[..., 2] = beste & 255
        aus[..., 3] = np.where(summe >= schwelle * faktor * faktor, 255, 0)
        aus[aus[..., 3] == 0] = 0
    return Image.fromarray(aus, "RGBA")
