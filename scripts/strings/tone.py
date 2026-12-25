"""Bereitet einzelne Aufnahmen auf: stimmen, angleichen, Schleife legen."""
import os, re, struct
import numpy as np

RATE = 44100
NOTE = {'C': 0, 'D': 2, 'E': 4, 'F': 5, 'G': 7, 'A': 9, 'B': 11}


def wav(path):
    b = open(path, 'rb').read()
    at, form, data = 12, None, b''
    while at + 8 <= len(b):
        kind, size = b[at:at + 4], struct.unpack('<I', b[at + 4:at + 8])[0]
        body = b[at + 8:at + 8 + size]
        if kind == b'fmt ':
            form = struct.unpack('<HHIIHH', body[:16])
        if kind == b'data':
            data = body
        at += 8 + size + size % 2
    _, ch, rate, _, _, bits = form
    if bits == 24:
        a = np.frombuffer(data[:len(data) // 3 * 3], np.uint8).reshape(-1, 3).astype(np.int32)
        x = ((a[:, 0] << 8 | a[:, 1] << 16 | a[:, 2] << 24) >> 8) / 2**23
    elif bits == 16:
        x = np.frombuffer(data[:len(data) // 2 * 2], '<i2') / 2**15
    else:
        raise ValueError(f'{path}: {bits} Bit')
    assert rate == RATE, path
    x = x[:len(x) // ch * ch].reshape(-1, ch)
    return np.repeat(x, 2, 1) if ch == 1 else x[:, :2]


def named(path):
    m = re.search(r'_([A-G])(#?)(\d)(_|$)', os.path.basename(path)[:-4])
    return 12 * (int(m[3]) + 1) + NOTE[m[1]] + bool(m[2])


def smooth(e, n):
    w = np.hanning(n + 2)[1:-1]
    return np.convolve(np.pad(e, n, 'edge'), w / w.sum(), 'same')[n:-n]


HOP = 441


def level(m, n=882):
    p = np.convolve(m * m, np.ones(n) / n, 'same')[::HOP]
    return np.sqrt(np.maximum(p, 1e-14))


def cut_low(x, hertz):
    f = np.fft.rfft(x, axis=0)
    k = np.fft.rfftfreq(len(x), 1 / RATE)
    f *= (1 / np.sqrt(1 + (hertz / np.maximum(k, 1e-3))**8))[:, None]
    return np.fft.irfft(f, len(x), axis=0)


def near(y, midi, wide=1.0):
    """Tonhöhe nahe einer bekannten, durch Autokorrelation, und ihre Klarheit."""
    n = len(y)
    r = np.fft.irfft(abs(np.fft.rfft(y * np.hanning(n), 2 * n))**2)[:n]
    w = np.fft.irfft(abs(np.fft.rfft(np.hanning(n), 2 * n))**2)[:n]
    r = r / np.maximum(w, w[0] * 1e-3)
    t = RATE / (440 * 2**((midi - 69) / 12))
    k = max(1, min(6, int(n * .45 / t)))
    lo, hi = int(k * t * 2**(-wide / 12)), int(k * t * 2**(wide / 12)) + 2
    i = lo + int(np.argmax(r[lo:hi]))
    a, b, c = r[i - 1:i + 2]
    d = (a - c) / (2 * (a - 2 * b + c)) if a - 2 * b + c else 0
    d = min(max(d, -1), 1)
    return 69 + 12 * np.log2(RATE * k / (i + d) / 440), b / r[0]


def octave(paths):
    """Oktaven zwischen Namen und Klang, für einen ganzen Satz gleich.

    Teiltöne auf Vielfachen von f0/2 entscheiden, ob der Ton tiefer liegt."""
    votes = []
    for p in paths:
        m = wav(p).mean(1)
        e = level(m)
        at = int(np.argmax(smooth(e, 9))) * HOP
        y = m[at:at + 16384]
        if len(y) < 8192:
            continue
        s = abs(np.fft.rfft(y * np.hanning(len(y)), 131072))
        best = []
        for o in (-1, 0, 1, 2):
            f = 440 * 2**((named(p) + 12 * o - 69) / 12)
            if f < 38 or f > 4500:
                continue
            q = [s[int(h * f * .985 / RATE * 131072):int(h * f * 1.015 / RATE * 131072) + 2].max() for h in range(1, 11) if h * f < 12000]
            z = [s[int((h - .5) * f * .985 / RATE * 131072):int((h - .5) * f * 1.015 / RATE * 131072) + 2].max() for h in range(1, 11) if h * f < 12000]
            q, z = np.log(np.array(q) + 1e-9), np.log(np.array(z) + 1e-9)
            best.append((np.mean(q - z), o))
        votes.append(max(best)[1])
    return max(set(votes), key=votes.count), votes


def track(m, midi, a, b):
    n = int(max(4096, 9 * RATE / (440 * 2**((midi - 69) / 12))))
    got = [near(m[i:i + n], midi) for i in range(a, b - n, max(n // 3, (b - a) // 60))]
    got = np.array(got or [near(m[a:b], midi)])
    good = got[got[:, 1] > .5] if (got[:, 1] > .5).sum() > 2 else got
    return float(np.median(good[:, 0])), good[:, 0], float(np.median(got[:, 1]))


def weighted(x):
    """Grobe Ohrgewichtung: Bass leiser, Präsenz etwas lauter."""
    f = np.fft.rfft(x, axis=0)
    k = np.fft.rfftfreq(len(x), 1 / RATE)
    g = k**2 / (k**2 + 90**2) * np.sqrt((1 + (k / 1500)**2) / (1 + (k / 1500)**2 / 2.5))
    return np.fft.irfft(f * g[:, None], len(x), axis=0)


def loop(x, a, b):
    """Schleife mit eingerechneter Überblendung. Gibt Beginn und Ende."""
    m = x.mean(1)
    w = int(min(.35 * RATE, (b - a) * .2))
    low, high = a + w, b - int(max(1.2 * RATE, (b - a) * .35))
    if high <= low:
        low, high = a + w, max(a + w + 1, b - int(.5 * (b - a)))
    end = m[b - w:b]
    # Übereinstimmung an jeder möglichen Stelle über die schnelle Faltung.
    y = m[low - w:high]
    n = 1 << int(np.ceil(np.log2(len(y) + w)))
    c = np.fft.irfft(np.fft.rfft(y, n) * np.conj(np.fft.rfft(end, n)), n)[:high - low]
    p = np.concatenate([[0], np.cumsum(y * y)])
    c = c / np.sqrt((p[w:w + len(c)] - p[:len(c)]) * (end @ end) + 1e-12)
    # Bei gleicher Güte gewinnt die längere Schleife.
    c2 = c - np.linspace(0, .06, len(c))
    s = low + int(np.argmax(c2))
    good = float(c[s - low])
    t = np.linspace(0, 1, w)[:, None]
    u, v = np.cos(t * np.pi / 2), np.sin(t * np.pi / 2)
    k = np.sqrt(u * u + v * v + 2 * max(good, 0) * u * v)
    x = x.copy()
    x[b - w:b] = (x[b - w:b] * u + x[s - w:s] * v) / k
    return x, s, b, good


def held(x, midi, calm=.6, aim=.1, most=7., tuned=False):
    x = cut_low(x, 440 * 2**((midi - 69) / 12) * .5)
    m = x.mean(1)
    e = level(m)
    body = np.sort(e)[-max(20, int(len(e) * .55)):]
    usual = float(np.median(body))
    on = max(0, int(np.argmax(e > usual * .06)) - 1)
    s = smooth(e, 9)
    first = int(np.argmax(s > usual * .75))
    last = len(s) - int(np.argmax(s[::-1] > usual * .6))
    # Langsame Schwankungen glätten, Vibrato bleibt.
    slow = smooth(e, 61)
    g = np.clip((usual / np.maximum(slow, usual * .1))**calm, .5, 2.)
    g[:first] = g[first]
    g[last:] = g[last - 1]
    g = np.interp(np.arange(len(x)), np.arange(len(g)) * HOP, smooth(g, 21))
    x = x * g[:, None]
    a, b = first * HOP, last * HOP
    pitch, all_, clear = track(x.mean(1), midi, a + (b - a) // 10, b - (b - a) // 10)
    # Klar gemessen zählt die Messung, auch wenn der Ton weit daneben lag.
    if tuned or not (abs(pitch - midi) <= (.9 if clear >= .8 else .35 if clear >= .6 else 0)):
        pitch = midi  # Zu geräuschhaft zum Messen, dann gilt der Name.
    y = weighted(x[a:b])
    x = x * (aim / np.sqrt(np.mean(y * y)))
    tail = x[b:b + int(1.4 * RATE)].copy()
    n = min(len(tail), 8820)
    if n:
        tail[-n:] *= np.linspace(1, 0, n)[:, None]
    b = min(b - int(.05 * RATE), a + int(most * RATE))
    x, s0, b, good = loop(x, a + (b - a) // 6, b)
    x = x[on * HOP:b + 4].copy()
    x[-4:] = x[s0 - on * HOP:s0 - on * HOP + 4]
    n = 220
    x[:n] *= np.linspace(0, 1, n)[:, None]
    return dict(x=x, root=pitch, body=a - on * HOP, cycle=(s0 - on * HOP, b - s0), tail=tail, fit=good, clear=clear,
                wave=float(np.std(all_ - np.median(all_)) * 100), length=(b - on * HOP) / RATE)


def struck(x, midi, most=2.4, aim=.16):
    x = cut_low(x, 440 * 2**((midi - 69) / 12) * .5)
    m = x.mean(1)
    e = level(m, 220)
    top = e.max()
    fine = np.abs(m)
    on = max(0, int(np.argmax(fine > fine.max() * .06)) - 130)
    quiet = np.nonzero(e > top * .004)[0][-1] * HOP
    end = min(len(x), quiet, on + int(most * RATE))
    x = x[on:end].copy()
    n = min(len(x) // 3, 6600)
    x[-n:] *= (np.linspace(1, 0, n)**2)[:, None]
    x[:44] *= np.linspace(0, 1, 44)[:, None]
    p = int(np.argmax(level(x.mean(1), 440)))
    a = p * HOP + 400
    pitch, _, clear = track(x.mean(1), midi, a, min(len(x), a + int(.35 * RATE)))
    if not (abs(pitch - midi) <= (.6 if clear >= .92 else .25 if clear >= .85 else 0)):
        pitch = midi
    y = weighted(x[:int(.3 * RATE)])
    x = x * (aim / np.sqrt(np.mean(np.sort((y * y).ravel())[-13230:])))
    x = x * min(1, .95 / abs(x).max())
    return dict(x=x, root=pitch, body=p * HOP, cycle=(0, 0), tail=None, fit=1., clear=clear, wave=0., length=len(x) / RATE)
