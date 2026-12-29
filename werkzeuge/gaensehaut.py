"""Schneidet das Stück für den See zurecht. Die Vorlage hat der Auftraggeber beigesteuert (vorlagen/frisson.mp3).

Gebraucht wird der Teil ab Sekunde 24: zwanzig Sekunden Anlauf, vier Sekunden Stille, dann der Akkord.
Der Anlauf ist im Original so leise, dass man ihn auf einem Laptop kaum hört, deshalb ist er hier etwas angehoben.
"""
import subprocess

from klangbau import *

VON, STILLE, AKKORD, BIS = 24.0, 43.4, 47.9, 66.0

if darf(SOUNDS / "gaensehaut.ogg"):
    roh = subprocess.run(["ffmpeg", "-v", "error", "-i", str(WURZEL / "werkzeuge/vorlagen/frisson.mp3"), "-ac", "2", "-ar", str(R), "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    x = np.frombuffer(roh, np.float32).reshape(-1, 2).T[:, int(VON * R):int(BIS * R)].copy()
    t = VON + np.arange(x.shape[1]) / R
    db = np.interp(t, [VON, VON + 8, STILLE, STILLE + 1.5, AKKORD - .4, AKKORD], [11, 11, 9, 3, 3, -2])
    x *= 10 ** (db / 20) * np.interp(t, [VON, VON + 1.5, BIS - 1.2, BIS], [0, 1, 1, 0])
    s = np.abs(x).max()
    print("Spitze", round(float(s), 2))
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-f", "f32le", "-ar", str(R), "-ac", "2", "-i", "-", "-map_metadata", "-1",
                    "-fflags", "+bitexact", "-flags:a", "+bitexact", "-c:a", "libvorbis", "-q:a", "7", str(SOUNDS / "gaensehaut.ogg")],
                   input=x.T.astype("<f4").tobytes(), check=True)
