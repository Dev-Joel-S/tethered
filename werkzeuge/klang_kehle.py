"""Womit Tiere und Menschen klingen: Stimmlippen, Atem und ein Maul, das auf- und zugeht. Dazu Dinge, die man anschlägt."""
from klangbau import *


def kurve(n, *punkte):
    """Weiche Linie durch (Zeit 0 bis 1, Wert)."""
    x, y = zip(*punkte)
    u = np.linspace(0, 1, n)
    grob = np.interp(u, x, y)
    m = max(3, n // 24) | 1
    fenster = np.hanning(m + 2)[1:-1]
    return np.convolve(np.pad(grob, m // 2, mode="edge"), fenster / fenster.sum(), "valid")


def zittern(z, n, tief, hoch):
    """Unruhe zwischen zwei Frequenzen, im Mittel so groß wie 1."""
    x = band(z.z.standard_normal(n), tief, hoch, .5)
    return x / (x.std() + 1e-9)


def hohlraum(x, f, breit):
    """Ein Hohlraum im Maul. Seine Tonhöhe f darf sich beim Klingen bewegen."""
    n = len(x)
    f = np.broadcast_to(np.asarray(f, float), (n,))
    r = np.exp(-np.pi * np.broadcast_to(np.asarray(breit, float), (n,)) / R)
    b = (2 * r * np.cos(2 * np.pi * np.minimum(f, R * .46) / R)).tolist()
    c = (r * r).tolist()
    e = (x * (1 - r)).tolist()
    y = [0.0] * n
    y1 = y2 = 0.0
    for i in range(n):
        y0 = e[i] + b[i] * y1 - c[i] * y2
        y[i] = y0
        y2, y1 = y1, y0
    return np.array(y)


def kehle(z, f, maul, hauch=.1, rau=.1, offen=.6, doppelt=0.0, unruhe=.008):
    """f ist der Verlauf der Tonhöhe, maul eine Liste aus (Frequenz, Breite, Stärke).

    rau: Jeder Stoß der Stimmlippen ist anders stark. doppelt: Jeder zweite ist schwächer, das kratzt."""
    n, viel = len(f), 4
    f = f * (1 + unruhe * zittern(z, n, 4, 40) + rau * .02 * zittern(z, n, 30, 180))
    ph = np.cumsum(np.repeat(f, viel)) / (R * viel)
    nummer = ph.astype(int)
    p = ph - nummer
    stark = np.maximum(.05, 1 + rau * .5 * z.z.standard_normal(nummer[-1] + 2)) * (1 - doppelt * (np.arange(nummer[-1] + 2) % 2))
    te = offen * .72
    puls = np.where(p < te, .5 - .5 * np.cos(np.pi * p / te), np.where(p < offen, np.cos(np.pi / 2 * (p - te) / (offen - te)), 0)) * stark[nummer]
    stoss = np.diff(puls, prepend=0)
    # Erst fein rechnen, dann ausdünnen. Sonst knistert es wie aus einer alten Spielkonsole.
    stoss = np.fft.irfft(np.fft.rfft(stoss)[:n // 2 + 1], n)
    stoss /= stoss.std() + 1e-9
    luft = z.z.standard_normal(n) * (.35 + .65 * puls[::viel] / (puls.max() + 1e-9))
    quelle = stoss + hauch * 2.2 * luft
    y = sum(g * (-1) ** k * hohlraum(quelle, fr, b) * (np.mean(fr) / 700) ** .3 for k, (fr, b, g) in enumerate(maul))
    return norm(y + .06 * band(quelle, 100, 9000))


def pfeifen(z, f, laut, hauch=.05, obertoene=(.12, .04)):
    """Ein gepfiffener Ton: fast rein, aber nie ganz ruhig, und die Luft hört man mit."""
    n = len(f)
    f = f * (1 + .0035 * zittern(z, n, 5, 60))
    ph = 2 * np.pi * np.cumsum(f) / R
    y = np.sin(ph) + sum(a * np.sin((k + 2) * ph + k) for k, a in enumerate(obertoene))
    y *= 1 + .1 * zittern(z, n, 12, 90)
    luft = hohlraum(z.z.standard_normal(n), f, 420)
    return (y + hauch * 4 * luft / (luft.std() + 1e-9) * .5) * laut


def draussen(x, z, nass=.2, nach=.35, hoch=4200):
    """Vom Boden kommt der Ton zurück, dann von allem, was herumsteht."""
    n = len(x) + int(R * nach)
    aus = np.pad(x, (0, n - len(x)))
    ir = np.zeros(int(R * nach))
    ir[int(R * z(.004, .007))] = .55
    t = np.arange(len(ir)) / R
    rest = band(z.z.standard_normal(len(ir)), 250, hoch, .5) * np.exp(-t / (nach * .2)) * np.clip((t - .008) / .012, 0, 1)
    ir += rest / (np.sqrt((rest ** 2).sum()) + 1e-9) * .8
    m = 2 ** int(np.ceil(np.log2(n + len(ir))))
    return aus + nass * np.fft.irfft(np.fft.rfft(aus, m) * np.fft.rfft(ir, m), m)[:n]


def anschlag(z, s, f, toene, hart=.5, klick=.2, streu=.004):
    """Etwas wird angeschlagen. toene: (Vielfaches, Stärke, Nachklang in Sekunden).

    Jeder Eigenton ist doppelt und ein wenig verstimmt, wie bei allem, was nicht ganz rund ist."""
    t = zeit(s)
    y = np.zeros(len(t))
    for m, a, ab in toene:
        g = f * m
        if g > 15000:
            continue
        for d in (-1, 1):
            y += a * z(.7, 1.3) * np.sin(2 * np.pi * g * (1 + d * streu * z(.2, 1)) * t + z(0, 6.28)) * np.exp(-t / (ab * z(.8, 1.2)))
    y *= np.minimum(1, t / (.0002 + .0016 * (1 - hart)))
    n = min(len(t), int(R * .03))
    stoss = band(z.z.standard_normal(n), 500, 3000 + 7000 * hart) * huelle(n, .0003, .0015 + .003 * (1 - hart))
    y[:n] += klick * norm(stoss) * np.abs(y).max()
    return y


def platte_toene(z, viele, bis, nach, daempfung=.6):
    """Die vielen Eigentöne eines Blechs. Je höher, desto dichter und kürzer."""
    aus = []
    for k in range(viele):
        m = 1 + (bis - 1) * ((k + z(0, .8)) / viele) ** 1.25
        aus.append((m, z(.3, 1) * m ** -.55, nach * m ** -daempfung * z(.6, 1.3)))
    return aus


def lege(ziel, y, wann, laut=1.0):
    i = max(0, int(wann * R))
    m = min(len(y), len(ziel) - i)
    if m > 0:
        ziel[i:i + m] += y[:m] * laut
    return ziel


def blase(z, f, laut=1.0):
    """Eine Luftblase im Wasser. Kleine klingen hoch und kurz, und jede steigt im Ton ein wenig."""
    ab = 1 / (.13 * f + .0072 * f ** 1.5) * 9
    t = zeit(min(.35, ab * 6))
    return np.sin(2 * np.pi * (f * t + f * z(.3, 2.2) * t ** 2)) * huelle(len(t), .0008, ab) * laut


def wassertropfen(z, s, dicht, tief, hoch, form=None):
    x = np.zeros(int(R * s))
    for _ in range(int(s * dicht)):
        w = z(0, s)
        f = np.exp(z(np.log(tief), np.log(hoch)))
        lege(x, blase(z, f, z(.1, 1) ** 2 * (400 / f) ** .3 * (1 if form is None else form(w / s))), w)
    return x
