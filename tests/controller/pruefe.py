"""Prüft Switch-Controller ohne Switch-Controller.

Baut die Attrappe, startet das Spiel damit und drückt jeden Knopf. Braucht Linux, gcc und das Recht, in /dev/input
Geräteknoten anzulegen, also am besten einen Container:

    sudo python3 tests/controller/pruefe.py
"""
import os
import struct
import subprocess
import sys
import tempfile
import threading
import time

HIER = os.path.dirname(os.path.abspath(__file__))
KNOPF = dict(SOUTH=0x130, EAST=0x131, NORTH=0x133, WEST=0x134, Z=0x135, TL=0x136, TR=0x137, TL2=0x138, TR2=0x139,
             SELECT=0x13a, START=0x13b, MODE=0x13c, THUMBL=0x13d, THUMBR=0x13e, UP=0x220, DOWN=0x221, LEFT=0x222,
             RIGHT=0x223)
ACHSE = dict(X=0, Y=1, RX=3, RY=4, HX=16, HY=17)
PRO, LINKS, RECHTS, PAAR, XBOX = range(100, 105)

SPRUNG, GRIFF = "springen bestaetigen menue_ok", "hochziehen"
ER_QUER = {"links": "links", "rechts": "rechts", "hoch": GRIFF, "runter": "ducken"}
KATZE = {"links": "katze_links", "rechts": "katze_rechts", "runter": "katze_ducken", "sprung": "menue_ok katze_springen",
         "machen": "katze_machen"}

# Ein Joy-Con-Paar, wie es sich ohne den Kernel-Treiber meldet, mit SL am linken als zweitem Paddel (hier: Z).
PAAR_MIT_PADDEL = ("060000007e0500000820000000000000,Nintendo Switch Joy-Con (L/R),a:b0,b:b1,back:b9,dpdown:b15,"
                   "dpleft:b16,dpright:b17,dpup:b14,leftx:a0,lefty:a1,paddle2:b4,rightx:a2,righty:a3,start:b10,x:b3,"
                   "y:b2,platform:Linux,")


class Spiel:
    def __init__(self, pads, fragen=False, umgebung=None):
        self.ordner = tempfile.mkdtemp()
        os.makedirs("/dev/input", exist_ok=True)
        self.fifo, self.knoten, self.zeilen = {}, [], []
        for p in pads:
            os.mkfifo(f"{self.ordner}/event{p}")
            self.fifo[p] = os.open(f"{self.ordner}/event{p}", os.O_RDWR | os.O_NONBLOCK)
            if not os.path.exists(f"/dev/input/event{p}"):
                os.mknod(f"/dev/input/event{p}", 0o020666, os.makedev(13, p))
                self.knoten.append(f"/dev/input/event{p}")
        befehl = ["godot", "--headless", "--path", f"{HIER}/../..", "res://tests/controller/probe.tscn", "--"]
        self.lauf = subprocess.Popen(
            befehl + (["--fragen"] if fragen else []), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
            env={**os.environ, "LD_PRELOAD": f"{HIER}/attrappe.so", "ATTRAPPE": self.ordner, **(umgebung or {})})
        threading.Thread(target=self._lesen, daemon=True).start()
        for _ in range(150):
            if "BEREIT" in self.zeilen:
                break
            time.sleep(.1)

    def _lesen(self):
        for zeile in self.lauf.stdout:
            self.zeilen.append(zeile.rstrip())

    def _melden(self, pad, art, code, wert):
        ereignis = struct.pack("llHHi", 0, 0, art, code, wert) + struct.pack("llHHi", 0, 0, 0, 0, 0)
        os.write(self.fifo[pad], ereignis)

    def druck(self, pad, was):
        """Drückt und lässt los. Zurück kommt, welche Aktionen das ausgelöst hat."""
        if was in KNOPF:
            an, aus = (1, KNOPF[was], 1), (1, KNOPF[was], 0)
        else:
            voll = 1 if was[0] == "H" else 32767
            an, aus = (3, ACHSE[was[:-1]], voll if was[-1] == "+" else -voll), (3, ACHSE[was[:-1]], 0)
        ab = len(self.zeilen)
        self._melden(pad, *an)
        time.sleep(.09)
        self._melden(pad, *aus)
        time.sleep(.09)
        return " ".join(z[3:] for z in self.zeilen[ab:] if z.startswith("AN ") and z != "AN ")

    def zu(self):
        self.lauf.terminate()
        self.lauf.wait()
        for f in self.fifo.values():
            os.close(f)
        for k in self.knoten:
            os.remove(k)


def quer(pad, links):
    """Was ein einzelner, quer gehaltener Joy-Con auslösen muss, als Stellen am Gerät."""
    if links:
        return {"links": "Y-", "rechts": "Y+", "hoch": "X+", "runter": "X-", "unten": "LEFT", "rechts_k": "DOWN",
                "links_k": "UP", "oben": "RIGHT"}
    return {"links": "RY+", "rechts": "RY-", "hoch": "RX-", "runter": "RX+", "unten": "EAST", "rechts_k": "NORTH",
            "links_k": "SOUTH", "oben": "WEST"}


def erwarte_quer(pad, links, katze):
    o = quer(pad, links)
    stick = KATZE if katze else ER_QUER
    soll = {(pad, o["links"]): stick["links"], (pad, o["rechts"]): stick["rechts"], (pad, o["runter"]): stick["runter"]}
    soll[(pad, o["hoch"])] = "" if katze else GRIFF
    for k in ("unten", "rechts_k"):
        soll[(pad, o[k])] = KATZE["sprung"] if katze else SPRUNG
    for k in ("links_k", "oben"):
        soll[(pad, o[k])] = KATZE["machen"] if katze else GRIFF
    return soll


def erwarte_ganz(pad, tasten, katze=False):
    sprung, griff = (KATZE["sprung"], KATZE["machen"]) if katze else (SPRUNG, GRIFF)
    st = {**KATZE, "hoch": ""} if katze else ER_QUER
    soll = {"SOUTH": sprung, "EAST": sprung, "WEST": griff, "NORTH": griff, "START": "pause", "SELECT": "pause",
            "X-": st["links"], "X+": st["rechts"], "Y-": st["hoch"], "Y+": st["runter"]}
    soll.update(dict(zip(tasten, (st["links"], st["rechts"], st["hoch"], st["runter"]))))
    return {(pad, k): v for k, v in soll.items()}


def pruefe(name, pads, soll, melder=None, umgebung=None):
    spiel, fehler = Spiel(pads, melder is not None, umgebung), []
    if sum(z.startswith("PAD ") for z in spiel.zeilen) != len(pads):
        fehler.append(f"nicht alle erkannt: {[z for z in spiel.zeilen if z.startswith('PAD')]}")
    if melder is not None:
        if "FRAGT true" not in spiel.zeilen:
            fehler.append("das Menü fragt nicht nach der zweiten Person")
        spiel.druck(*melder)
        if "ZUZWEIT true offen true" not in spiel.zeilen and "ZUZWEIT true offen false" not in spiel.zeilen:
            fehler.append("die zweite Person kommt nicht dazu")
    for (pad, was), erwartet in soll.items():
        ist = spiel.druck(pad, was)
        if ist != erwartet:
            fehler.append(f"{pad} {was}: „{ist}“ statt „{erwartet}“")
    fehler += [z for z in spiel.zeilen if "ERROR" in z or "panic" in z]
    spiel.zu()
    print(f"{name}: {len(soll)} Knöpfe, {len(fehler)} Fehler")
    for f in fehler:
        print("  FEHLER", f)
    return len(fehler)


HUT, KREUZ = ("HX-", "HX+", "HY-", "HY+"), ("LEFT", "RIGHT", "UP", "DOWN")
FAELLE = {
    "pro": ("Pro Controller", [PRO], erwarte_ganz(PRO, HUT)),
    "paar": ("Joy-Con-Paar", [PAAR], erwarte_ganz(PAAR, KREUZ)),
    "einzeln": ("Linker und rechter Joy-Con einzeln", [LINKS, RECHTS],
                {**erwarte_quer(LINKS, True, False), **erwarte_quer(RECHTS, False, False), (LINKS, "SELECT"): "pause",
                 (RECHTS, "START"): "pause"}),
    "zwei": ("Zu zweit mit zwei Joy-Cons, die Katze hat den linken", [LINKS, RECHTS],
             {**erwarte_quer(LINKS, True, True), **erwarte_quer(RECHTS, False, False)}, (LINKS, "DOWN")),
    "gemischt": ("Zu zweit mit Pro Controller und Xbox, die Katze hat den Pro Controller", [PRO, XBOX],
                 {**erwarte_ganz(PRO, HUT, True), (XBOX, "SOUTH"): SPRUNG, (XBOX, "X+"): "rechts"}, (PRO, "SOUTH")),
    "geteilt": ("Ein Paar geteilt, die Katze hat die linke Hälfte", [PAAR],
                {**erwarte_quer(PAAR, True, True), **erwarte_quer(PAAR, False, False)}, (PAAR, "Z"),
                {"SDL_GAMECONTROLLERCONFIG": PAAR_MIT_PADDEL}),
}

if __name__ == "__main__":
    ziel = f"{HIER}/attrappe.so"
    subprocess.run(["gcc", "-shared", "-fPIC", "-O1", "-w", "-o", ziel, f"{HIER}/attrappe.c", "-ldl"], check=True)
    welche = sys.argv[1:] or FAELLE
    sys.exit(min(1, sum(pruefe(*FAELLE[f]) for f in welche)))
