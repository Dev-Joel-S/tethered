"""Der Boden in der Eishalle im Gebirge, vom Eingang aus gemessen. Den brauchen die Szene und das Bild."""
BREIT = 1780
TIEF = 84
# Zwei Löcher im glatten Eis
LOECHER = ((860, 58), (1010, 62))
BODEN = [(0, 0), (330, 0), (470, -34), (560, -36), (760, -36)]
for von, breit in LOECHER:
    BODEN += [(von, -36), (von + 1, -36 + TIEF), (von + breit - 1, -36 + TIEF), (von + breit, -36)]
BODEN += [(1190, -36), (1300, -74), (1420, -78), (1560, -78), (1680, -104), (BREIT, -106)]
HOCH = 106


def boden(x, ohne_loecher=False):
    p = [q for q in BODEN if not ohne_loecher or q[1] <= 0]
    for (a, b), (c, d) in zip(p, p[1:]):
        if a <= x <= c:
            return b + (d - b) * (x - a) / max(1, c - a)
    return p[-1][1]
