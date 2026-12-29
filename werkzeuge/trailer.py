#!/usr/bin/env python3
"""Dreht und schneidet den Trailer. Alles darin ist das echte Spiel, gespielt von tests/trailer.gd.

python3 werkzeuge/trailer.py drehen            alle Einstellungen, je zwei zugleich (braucht xvfb-run und ffmpeg)
python3 werkzeuge/trailer.py drehen see floss  nur diese
python3 werkzeuge/trailer.py schneiden         macht daraus doku/tethered_trailer.mp4 und doku/trailer.webp
python3 werkzeuge/trailer.py --klein …         dasselbe in klein, zum Probieren. Es bleibt alles in builds/

Die einzelnen Filme liegen in builds/trailer/ und kommen nicht ins Projekt.
"""

import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

WURZEL = Path(__file__).resolve().parent.parent
KLEIN = "--klein" in sys.argv
FILME = WURZEL / "builds" / ("trailer_klein" if KLEIN else "trailer")
B, H = (480, 270) if KLEIN else (1920, 1080)
RATE = 48000

# Einstellung, von, bis (Sekunden in der Einstellung) und was damit passiert:
#   auf, zu: so lange aus dem Schwarz und ins Schwarz.   nah: (x, y) mittlerer Punkt auf 480x270, doppelt so groß.
#   marke: daran hängt die Musik.   ton: leiser oder lauter in dB.
SCHNITT = [
    ("morgen", 0.5, 3.5, {"auf": 0.5, "marke": "anfang"}),
    ("wiese", 1.0, 3.4, {}),
    ("wald", 0.8, 3.0, {}),
    ("stamm", 2.0, 4.2, {}),
    ("nebel", 0.8, 2.8, {}),
    ("klippe", 0.5, 3.4, {"marke": "klippe"}),
    ("klippe", 5.3, 8.7, {}),
    ("klippe", 9.9, 13.6, {}),
    ("klippe", 14.95, 20.3, {"zu": 0.05}),
    ("schwarz", 0.0, 0.9, {}),
    ("titel", 0.6, 4.6, {"auf": 0.9, "zu": 0.7, "marke": "titel"}),
    ("strasse", 0.8, 2.8, {"auf": 0.5, "marke": "stadt"}),
    ("nachbarin", 4.75, 7.8, {"nah": (332, 150)}),
    ("huette", 2.6, 4.8, {"auf": 0.3, "marke": "fluss"}),
    ("floss", 1.6, 4.4, {}),
    ("hunde", -0.6, 2.4, {"marke": "gefahr"}),
    ("glocke", 0.0, 3.0, {}),
    ("jaeger", -0.65, 1.55, {"nah": (232, 150)}),
    ("schwarz", 0.0, 0.5, {}),
    ("tier", 1.9, 4.9, {"auf": 0.4}),
    ("see", 17.75, 27.4, {"marke": "see"}),
    ("see", 27.4, 31.2, {"nah": (250, 170)}),
    ("see", 31.2, 42.6, {"zu": 2.2}),
    ("schwarz", 0.0, 1.8, {"marke": "ende"}),
    ("schluss", 0.0, 4.2, {}),
]
# Stück, Marke, ab welcher Sekunde des Stücks, dB, einblenden, wie lange es dauert, ausblenden
# Ohne Sekunde zählt sie von der Marke "see" zurück: Dort muss das Stück genau zum Bild passen.
MUSIK = [
    ("musik_aufbruch", "anfang", 4.0, -3.0, 0.6, 12.5, 4.0),
    ("schluss", "titel", 0.0, -5.0, 0.05, 4.4, 1.2),
    ("musik_stadt", "stadt", 0.0, -2.0, 0.6, 5.4, 1.0),
    ("frisson", "fluss", None, 0.0, 0.02, 42.6, 0.3),
    ("glocke_fern", "ende", 0.0, -9.0, 0.01, 6.6, 3.0),
]
# Diese Stellen des fertigen Trailers kommen in das bewegte Bild für die README.
VORSCHAU = [(1.0, 2.6), (13.2, 14.6), (22.9, 24.9), (29.3, 30.9), (32.8, 34.0), (43.0, 45.0), (48.4, 50.2), (65.0, 67.2), (71.6, 73.6), (82.0, 84.6)]
# Über dem leisen Anfang des Stücks sollen die Geräusche nicht zu laut stehen.
ENDUNG = {"frisson": ".mp3", "glocke_fern": ".wav"}
STILLER = {"huette": -5.0, "floss": -5.0, "tier": -5.0, "see": -5.0}


def teile(name):
    return [(ab, bis) for n, ab, bis, _ in SCHNITT if n == name]


def drehe(name):
    """Ein Lauf des Spiels. Für jeden Teil kommt ein Film heraus, dazu der Ton des ganzen Laufs."""
    FILME.mkdir(parents=True, exist_ok=True)
    roh = FILME / f"{name}_ton.avi"
    stuecke = ";".join(f"{a},{b}" for a, b in teile(name))
    lauf = subprocess.run(
        ["xvfb-run", "-a", "-s", f"-screen 0 {B + 200}x{H + 200}x24", "godot", "--path", str(WURZEL), "--resolution", f"{B}x{H}",
         "--fixed-fps", "60", "--write-movie", str(roh), "res://tests/trailer.tscn", "--", f"--bild={name}",
         f"--teile={stuecke}", f"--ziel={FILME / name}", f"--groesse={B}x{H}"],
        capture_output=True, text=True, timeout=1500)
    aus = lauf.stdout + lauf.stderr
    (FILME / f"{name}.log").write_text(aus)
    if "FILM fertig" not in aus or "SCRIPT ERROR" in aus or "[panic" in aus:
        return f"{name}: FEHLER, siehe {FILME / (name + '.log')}"
    if f"FILM Größe {B}x{H}" not in aus:
        return f"{name}: FEHLER, das Fenster war kleiner als {B}x{H}"
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(roh), "-vn", str(FILME / f"{name}.wav")], check=True)
    roh.unlink()
    return f"{name}: {', '.join(f'{b - a:.1f}' for a, b in teile(name))} s"


def ton(pfad):
    """Beide Kanäle als Zahlen, egal in welchem Format die Datei ist."""
    roh = subprocess.run(["ffmpeg", "-v", "error", "-i", str(pfad), "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(roh, np.float32).reshape(-1, 2).astype(np.float64)


def huelle(laenge, auf, zu):
    h = np.ones(laenge)
    a, z = max(1, int(auf * RATE)), max(1, int(zu * RATE))
    h[:a] *= np.sin(np.linspace(0, np.pi / 2, a))[:laenge]
    h[-z:] *= np.cos(np.linspace(0, np.pi / 2, z))[-laenge:]
    return h[:, None]


def mische(gesamt, marken, beginn):
    mix = np.zeros((int((gesamt + 1.0) * RATE), 2))
    zaehler = {}
    for (name, ab, bis, was), los in zip(SCHNITT, beginn):
        if name == "schwarz":
            continue
        i = zaehler[name] = zaehler.get(name, -1) + 1
        log = (FILME / f"{name}.log").read_text()
        bild = int(re.search(rf"FILM {i} ab (\d+)", log)[1])
        # Ein bisschen länger als das Bild, damit die Geräusche ineinander übergehen und nicht abreißen.
        ueber = 0.12
        spur = ton(FILME / f"{name}.wav")
        von = max(0, int((bild / 60 - ueber) * RATE))
        stueck = spur[von:von + int((bis - ab + 2 * ueber) * RATE)]
        stueck = stueck * huelle(len(stueck), max(ueber * 2, was.get("auf", 0)), max(ueber * 2, was.get("zu", 0)))
        stelle = int((los - ueber) * RATE)
        if stelle < 0:
            stueck, stelle = stueck[-stelle:], 0
        stueck = stueck[:len(mix) - stelle]
        mix[stelle:stelle + len(stueck)] += stueck * 10 ** ((was.get("ton", 0.0) + STILLER.get(name, 0.0)) / 20)
    for datei, marke, ab, db, auf, dauer, zu in MUSIK:
        if ab is None:
            # In der Szene beginnt das Stück bei 24 s, und das Bild vom See bei 17,75 s.
            ab = 24.0 + 17.75 - (marken["see"] - marken[marke])
        stueck = ton(WURZEL / f"assets/sounds/{datei}{ENDUNG.get(datei, '.ogg')}")[int(ab * RATE):int((ab + dauer) * RATE)]
        stelle = int(marken[marke] * RATE)
        stueck = stueck[:len(mix) - stelle]
        mix[stelle:stelle + len(stueck)] += stueck * huelle(len(stueck), auf, zu) * 10 ** (db / 20)
    return mix[:int(gesamt * RATE)]


def schneide():
    beginn, marken, zeit = [], {}, 0.0
    for name, ab, bis, was in SCHNITT:
        beginn.append(zeit)
        if "marke" in was:
            marken[was["marke"]] = zeit
        zeit += round((bis - ab) * 60) / 60
    print(f"{zeit:.1f} s, Marken: " + ", ".join(f"{k} {v:.2f}" for k, v in marken.items()))
    eingaben, filter_, zaehler = [], [], {}
    for k, (name, ab, bis, was) in enumerate(SCHNITT):
        dauer = round((bis - ab) * 60) / 60
        if name == "schwarz":
            eingaben += ["-f", "lavfi", "-t", f"{dauer:.4f}", "-i", f"color=black:s={B}x{H}:r=60"]
        else:
            i = zaehler[name] = zaehler.get(name, -1) + 1
            eingaben += ["-i", str(FILME / f"{name}_{i}.mkv")]
        f = [f"[{k}:v]setpts=PTS-STARTPTS"]
        if "nah" in was:
            f_ = B // 480
            x, y = (min(max(int((m - g / 4) * f_), 0), int(g / 2 * f_)) for m, g in zip(was["nah"], (480, 270)))
            f.append(f"crop={B // 2}:{H // 2}:{x}:{y},scale={B}:{H}:flags=neighbor")
        if "auf" in was:
            f.append(f"fade=in:st=0:d={was['auf']}")
        if "zu" in was:
            f.append(f"fade=out:st={dauer - was['zu']:.3f}:d={was['zu']}")
        f.append(f"format=yuv444p,setsar=1[v{k}]")
        filter_.append(",".join(f))
    filter_.append("".join(f"[v{k}]" for k in range(len(SCHNITT))) + f"concat=n={len(SCHNITT)}:v=1:a=0,format=yuv420p[v]")
    mix = mische(zeit, marken, beginn)
    print(f"Spitze {20 * np.log10(np.abs(mix).max()):.1f} dB")
    (FILME / "ton.f32").write_bytes(mix.astype(np.float32).tobytes())
    ziel = FILME / "tethered_trailer.mp4" if KLEIN else WURZEL / "doku/tethered_trailer.mp4"
    subprocess.run(["ffmpeg", "-v", "error", "-y", *eingaben, "-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", str(FILME / "ton.f32"),
                    "-filter_complex", ";".join(filter_), "-map", "[v]", "-map", f"{len(SCHNITT)}:a", "-af", "alimiter=level_in=1.5:limit=0.89:attack=3:release=120:level=false", "-c:v", "libx264", "-preset",
                    "veryfast" if KLEIN else "slow", "-crf", "25", "-tune", "animation", "-c:a", "aac", "-b:a", "256k", "-movflags",
                    "+faststart", "-shortest", str(ziel)], check=True)
    print(f"{ziel} {ziel.stat().st_size / 1e6:.1f} MB")
    vorschau(ziel)


def vorschau(film):
    """Ein kurzes Bild ohne Ton für die README. GitHub spielt dort nur Bilder ab, keine Filme."""
    wo = "+".join(f"between(t,{a},{b})" for a, b in VORSCHAU)
    ziel = FILME / "trailer.webp" if KLEIN else WURZEL / "doku/trailer.webp"
    # Jedes Bild ganz: Sonst bleiben beim Wechsel Reste vom vorigen stehen.
    with tempfile.TemporaryDirectory() as ordner:
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(film), "-vf",
                        f"select='{wo}',setpts=N/60/TB,fps=12,scale=800:450:flags=area", f"{ordner}/%04d.png"], check=True)
        bilder = [Image.open(p).convert("RGB") for p in sorted(Path(ordner).glob("*.png"))]
        bilder[0].save(ziel, save_all=True, append_images=bilder[1:], duration=83, loop=0, quality=60, method=3, kmin=1, kmax=1)
    print(f"{ziel} {ziel.stat().st_size / 1e6:.1f} MB")


def main():
    worte = [a for a in sys.argv[1:] if not a.startswith("--")]
    if worte and worte[0] == "drehen":
        alle = [n for n in dict.fromkeys(s[0] for s in SCHNITT) if n != "schwarz"]
        with ThreadPoolExecutor(4 if KLEIN else 2) as viele:
            for meldung in viele.map(drehe, worte[1:] or alle):
                print(meldung, flush=True)
    elif worte and worte[0] == "schneiden":
        schneide()
    else:
        print(__doc__)


if __name__ == "__main__":
    main()
