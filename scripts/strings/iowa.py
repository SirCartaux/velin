"""Schneidet die Tonreihen der University of Iowa in einzelne Töne."""
import re, struct, zipfile
import numpy as np
import tone

RATE = tone.RATE
OPEN = {'Violin': (55, 62, 69, 76), 'Viola': (48, 55, 62, 69), 'Cello': (36, 43, 50, 57), 'Bass': (28, 33, 38, 43)}


def aiff(b):
    at = 12
    while at + 8 <= len(b):
        kind, size = b[at:at + 4], struct.unpack('>I', b[at + 4:at + 8])[0]
        body = b[at + 8:at + 8 + size]
        if kind == b'COMM':
            ch, _, bits = struct.unpack('>hIh', body[:8])
            power, whole = struct.unpack('>HQ', body[8:18])
            assert (ch, bits, whole / 2**63 * 2**(power - 16383)) == (1, 16, RATE)
        if kind == b'SSND':
            data = body[8:]
        at += 8 + size + size % 2
    return np.frombuffer(data[:len(data) // 2 * 2], '>i2') / 2**15


def slowed(x):
    """Die Bratsche liegt mit 96 kHz vor, im Kopf der Dateien steht 44,1 kHz."""
    n = 1 << int(np.ceil(np.log2(len(x))))
    m = int(round(n * RATE / 96000))
    return np.fft.irfft(np.fft.rfft(x, n)[:m // 2 + 1], m)[:int(len(x) * RATE / 96000)] * m / n


def key(text):
    m = re.match(r'([A-G])(b?)(\d)$', text)
    return 12 * (int(m[3]) + 1) + tone.NOTE[m[1]] - bool(m[2])


def pitch(y, low, high):
    """Grundton zwischen zwei Tasten: die kürzeste gute Periode."""
    n = len(y)
    r = np.fft.irfft(abs(np.fft.rfft(y * np.hanning(n), 2 * n))**2)[:n]
    w = np.fft.irfft(abs(np.fft.rfft(np.hanning(n), 2 * n))**2)[:n]
    r = r / np.maximum(w, w[0] * 1e-3) / (r[0] / w[0])
    a = int(RATE / (440 * 2**((high + .7 - 69) / 12)))
    b = int(RATE / (440 * 2**((low - .7 - 69) / 12))) + 2
    own = r[a:b]
    peaks = np.flatnonzero((own[1:-1] >= own[:-2]) & (own[1:-1] >= own[2:])) + 1
    if not len(peaks) or own[peaks].max() < .5:
        return None
    good = peaks[own[peaks] > .88 * own[peaks].max()]
    lag = a + int(good[0])
    return 69 + 12 * np.log2(RATE / lag / 440), float(r[lag])


def runs(path):
    """Alle Töne eines Archivs als (Taste, Stärke, Saite, Aufnahme)."""
    with zipfile.ZipFile(path) as z:
        for name in sorted(z.namelist()):
            m = re.match(r'(\w+)\.(arco|pizz)\.(.*)\.([A-G]b?\d)((?:[A-G]b?\d)?)\.mono\.aiff?$', name)
            if not m:
                continue
            force = re.search(r'pp|mf|ff', m[3])[0]
            string = re.search(r'sul([A-Z])', m[3])[1]
            low = key(m[4])
            high = key(m[5]) if m[5] else low
            x = aiff(z.read(name))
            yield from cut(slowed(x) if m[1] == 'Viola' else x, min(low, high), max(low, high), force, string, m[2] == 'pizz')


def cut(m, low, high, force, string, plucked):
    e = tone.level(m)
    d = 20 * np.log10(e + 1e-9)
    # Digitale Stille zwischen den Tönen zählt nicht als Grundrauschen.
    real = d[d > -110]
    floor, top = np.percentile(real, 8), np.percentile(real, 97)
    on = d > max(min(floor + 14, top - 14), top - 25)
    on = np.convolve(on, np.ones(9), 'same') > 4
    edge = np.flatnonzero(np.diff(np.concatenate([[0], on.astype(int), [0]])))
    quiet = max(floor + 6, top - 42)
    for a, b in zip(edge[::2], edge[1::2]):
        # Leiser Beginn und Ausklang gehören dazu.
        inner = a
        while a > 0 and inner - a < 60 and d[a - 1] > quiet:
            a -= 1
        while b < len(d) and d[b] > quiet and d[b] <= d[b - 1] + 3:
            b += 1
        least = 12 if plucked else 120
        if b - a < least or d[a:b].max() < top - 16:
            continue
        first = inner * tone.HOP + int(.08 * RATE) if plucked else (inner + b) // 2 * tone.HOP - RATE // 4
        part = m[first:first + min(int(.5 * RATE), (b - a) * tone.HOP)]
        if len(part) < 2048:
            continue
        got = pitch(part, low, high)
        if not got or got[1] < .6 or abs(got[0] - round(got[0])) > .45:
            continue
        if plucked:
            # Der Ton beginnt an seinem lautesten Punkt, davor liegt Griffgeräusch.
            a = max(a, a + int(np.argmax(d[a:b])) - 5)
        begin = max(0, a * tone.HOP - 1500)
        yield round(got[0]), force, string, m[begin:min(len(m), (b + 6) * tone.HOP)]


def best(tones, instrument):
    """Je Taste und Stärke die Saite, die man in tiefer Lage greift."""
    names = {'Violin': 'GDAE', 'Viola': 'CGDA', 'Cello': 'CGDA', 'Bass': 'EADG'}[instrument]
    found = {}
    for midi, force, string, x in tones:
        base = OPEN[instrument][names.index(string)] if string in names else 24
        # Leere Saiten klingen ohne Vibrato, deshalb lieber gegriffen.
        cost = midi - base if midi > base else 6
        # Auf derselben Saite zählt der deutlichere Ton.
        found.setdefault((midi, force), []).append((cost, -float(np.sqrt(np.mean(x**2))), x))
    return {k: [x for *_, x in sorted(v, key=lambda t: t[:2])] for k, v in found.items()}


def room(seed=3, wide=.5):
    """Kleiner Saal: frühe Rückwürfe und ein dichter, dunkler Nachklang."""
    r = np.random.default_rng(seed)
    n = int(1.1 * RATE)
    t = np.arange(n) / RATE
    out = np.zeros((n, 2))
    for side in (0, 1):
        noise = r.standard_normal(n) * np.exp(-6.9 * t / .95)
        f = np.fft.rfft(noise)
        k = np.fft.rfftfreq(n, 1 / RATE)
        f *= 1 / np.sqrt(1 + (k / 3200)**2) * k**2 / (k**2 + 150**2)
        late = np.fft.irfft(f, n) * np.minimum(1, np.maximum(0, t - .012) / .03)
        out[:, side] = late / np.sqrt((late**2).sum()) * .42
        for at in np.sort(r.uniform(.006, .05, 9)):
            out[int(at * RATE), side] += r.choice((-1, 1)) * .16 * np.exp(-at / .035)
        out[0, side] = 1
    middle = out.mean(1, keepdims=True)
    return middle + (out - middle) * wide * 2


def placed(x, answer):
    """Trockene Aufnahme in einem Raum."""
    n = len(x) + len(answer)
    size = 1 << int(np.ceil(np.log2(n)))
    x = x if x.ndim == 2 else np.stack([x, x], 1)
    return np.fft.irfft(np.fft.rfft(x, size, axis=0) * np.fft.rfft(answer, size, axis=0), size, axis=0)[:n]


def bounce(x, seed):
    """Springender Bogen aus einem kräftig begonnenen Ton."""
    r = np.random.default_rng(seed)
    e = tone.level(x, 220)
    on = max(0, int(np.argmax(e > e.max() * .08)) * tone.HOP - 200)
    y = x[on:on + int(.5 * RATE)].copy()
    t = np.arange(len(y)) / RATE
    hold = r.uniform(.075, .095)
    return y * np.where(t < hold, 1, np.exp(-(t - hold) / .055)) * np.minimum(1, t / .002)


def tremble(x, seed, seconds=5.2):
    """Schnelle Wechselstriche aus einem gehaltenen Ton."""
    r = np.random.default_rng(seed)
    e = tone.level(x)
    good = np.flatnonzero(e > np.median(e[e > e.max() * .2]) * .7) * tone.HOP
    a, b = good[0] + int(.12 * RATE), good[-1] - int(.25 * RATE)
    out = np.zeros(int(seconds * RATE))
    at, up = 0, 0
    while at < len(out):
        n = int(RATE / 12.5 * r.uniform(.9, 1.1))
        m = int(n * 1.35)
        s = r.integers(a, max(a + 1, b - m))
        y = x[s:s + m] * np.sin(np.linspace(0, np.pi, m))**.6 * (1 if up else .86) * r.uniform(.9, 1.08)
        # Am Umkehrpunkt kratzt der Bogen kurz.
        k = min(len(y), 500)
        y[:k] += np.diff(x[s:s + k + 1])[:k] * 1.2 * np.linspace(1, 0, k)
        y = y[:len(out) - at]
        out[at:at + len(y)] += y
        at += n
        up ^= 1
    return out


def shifted(x, cents):
    """Aufnahme um wenige Hundertstel oder einen Halbton versetzt."""
    step = 2**(cents / 1200)
    at = np.arange(0, len(x) - 2, step)
    return np.stack([np.interp(at, np.arange(len(x)), x[:, c]) for c in range(x.shape[1])], 1)
