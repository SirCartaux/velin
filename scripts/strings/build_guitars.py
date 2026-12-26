#!/usr/bin/env python3
"""Baut Vélins Gitarren aus den Aufnahmen in `.tools/klang`.

Aufruf: python3 -I scripts/strings/build_guitars.py [Zieldatei]
Braucht numpy und ffmpeg. Die Quellen lädt `scripts/strings/fetch_guitars.py`.

Jeder Ton ist eine einzelne gezupfte Saite in mehreren Stärken und Fassungen,
dazu gedämpfte Anschläge je Saite und das Geräusch beim Loslassen. Akkorde
entstehen erst im Spieler, Saite für Saite.
"""
import glob, os, re, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import iowa
import pack
import tone
from build_winds import opened

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
KLANG = os.path.join(ROOT, '.tools/klang')
SHINY = os.path.join(KLANG, 'shinyguitar/Samples')
FENDER = os.path.join(KLANG, 'freepats/direct/*/samples/bridge')
NYLON = os.path.join(KLANG, 'iowa-guitar/files/1644mono')
# Leere Saiten von der tiefsten an
OPEN = (40, 45, 50, 55, 59, 64)
FORCE = {'pp': 0, 'mf': 1, 'ff': 2}
RATE = tone.RATE
# Lautsprecher und Klangregler eines klaren Röhrenverstärkers, Hertz und dB
AMP = ((30, -26), (55, -12), (80, -2), (110, 2.5), (180, 2), (320, 0), (500, -2.5), (800, -2.5), (1300, 0),
       (2100, 3), (3000, 5), (3800, 5), (4800, 1), (6000, -7), (8000, -22), (12000, -45), (20000, -60))


def shaped(x, points):
    """Klangregelung ohne Vorschwingen, als kürzeste mögliche Antwort."""
    n = 8192
    k = np.maximum(np.fft.rfftfreq(n, 1 / RATE), 10)
    hertz, gain = zip(*points)
    log = np.interp(np.log(k), np.log(hertz), gain) * np.log(10) / 20
    fold = np.fft.irfft(log, n)
    fold[1:n // 2] *= 2
    fold[n // 2 + 1:] = 0
    answer = np.fft.irfft(np.exp(np.fft.rfft(fold)), n)[:4096]
    size = 1 << int(np.ceil(np.log2(len(x) + len(answer))))
    return np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(answer, size), size)[:len(x)]


def driven(x, much):
    """Endstufe am Rand des klaren Bereichs: wenige, vor allem gerade
    Obertöne und ein kaum hörbar gehaltener Ausklang."""
    n = len(x)
    size = 1 << int(np.ceil(np.log2(n)))
    f = np.fft.rfft(x, size)
    fine = np.fft.irfft(np.concatenate([f, np.zeros(3 * size // 2)]), 4 * size) * 4
    top = np.sort(np.abs(fine))[-400]
    y = fine / top * much
    y = np.tanh(y + .12) - np.tanh(.12)
    out = np.fft.irfft(np.fft.rfft(y)[:size // 2 + 1], size)[:n] / 4
    return out - out.mean()


def amplified(x):
    return shaped(driven(tone.cut_low(x[:, None], 55)[:, 0], .42), AMP)


def plucked(x, midi, most):
    """Eine Saite, die frei ausklingt."""
    t = tone.struck(x[:, None], midi, most=most)
    return finish(t)


def finish(t):
    x = t.pop('x')[:, 0]
    t.pop('tail', None)
    # Unter −66 dB klingt nichts mehr, das spart Platz.
    e = tone.level(x)
    last = int(np.flatnonzero(e > e.max() * 5e-4)[-1] + 1) * tone.HOP
    if last < len(x) - RATE // 4:
        x = x[:last].copy()
        n = min(len(x) // 3, RATE // 5)
        x[-n:] *= np.linspace(1, 0, n)**2
    t['frames'], t['code'], t['mono'] = len(x), pack.wave(x), 1
    return t


def knock(x, root, aim):
    """Gedämpfter Anschlag oder Griffgeräusch ohne feste Tonhöhe."""
    on = max(0, int(np.argmax(np.abs(x) > np.abs(x).max() * .05)) - 60)
    x = x[on:].copy()
    x[:30] *= np.linspace(0, 1, 30)
    n = len(x) // 3
    x[-n:] *= np.linspace(1, 0, n)**2
    loud = np.sqrt(np.mean(np.sort(tone.weighted(x[:, None])[:, 0]**2)[-6615:]))
    x *= min(aim / loud, .95 / np.abs(x).max())
    return finish(dict(x=x[:, None], root=root, body=0, cycle=(0, 0)))


def named(path):
    m = re.match(r'([a-g])([b#]?)(\d)_', os.path.basename(path).lower())
    return 12 * (int(m[3]) + 1) + tone.NOTE[m[1].upper()] + {'': 0, 'b': -1, '#': 1}[m[2]]


def single(job):
    name, kind, path, layer, root, amp = job
    x = opened(path, 1)
    if amp:
        x = amplified(x[:int(11 * RATE)])
    if kind == 'plucked':
        # Der Dateiname nennt die Saite von der tiefsten an, Vélin zählt umgekehrt.
        string = re.search(r'_s([1-6])_', os.path.basename(path))
        return name, [(kind, layer, 7 - int(string[1]) if string else 0, plucked(x, root, 8.))], os.path.basename(path)
    return name, [(kind, layer, 0, knock(x, root, .13 if kind == 'dead' else .03))], os.path.basename(path)


def rows(job):
    """Einzelne Töne aus einer Tonreihe auf einer Saite."""
    name, path, force, string, low, high = job
    out, seen = [], {}
    # Das Rumpeln unterhalb der tiefsten Saite überdeckt in den Pausen
    # sogar einzelne Anschläge. Vor dem Schnitt entfernen, sonst geraten
    # Ausklänge des vorigen Bundes als eigene Töne in die Bibliothek.
    clean = shaped(opened(path, 1), ((15, -72), (30, -42), (50, -12), (74, 0)))
    for midi, _, _, x in iowa.cut(clean, low, high, force, string, True):
        if midi not in seen or len(x) > len(seen[midi]):
            seen[midi] = x
    for midi, x in sorted(seen.items()):
        out.append((midi, plucked(x, midi, 6.)))
    # Wo die Messung unsicher war, gilt die Verstimmung der übrigen Töne.
    off = [t['root'] - midi for midi, t in out if t['root'] != midi]
    for midi, t in out:
        if t['root'] == midi and off:
            t['root'] = midi + float(np.median(off))
    number = 1 if string == 'sul_E' else 6 - 'EADGB'.index(string[-1])
    return name, [('plucked', FORCE[force], number, t) for _, t in out], f'{os.path.basename(path)} {sorted(seen)}'


def plan():
    jobs = []
    for side, name in (('acoustic', 'guitar-steel'), ('electric', 'guitar-clean')):
        if side == 'acoustic':
            for p in sorted(glob.glob(f'{SHINY}/{side}/*_vl?_rr[123]_*.wav')):
                jobs.append((single, (name, 'plucked', p, int(re.search(r'_vl(\d)', p)[1]) - 1, named(p), False)))
        for p in sorted(glob.glob(f'{SHINY}/{side}/mute_string?_rr*.wav')):
            string = int(re.search(r'string(\d)', p)[1]) - 1
            jobs.append((single, (name, 'dead', p, 0, OPEN[string], side == 'electric')))
        for p in sorted(glob.glob(f'{SHINY}/{side}/*_release_rr[123]_*.wav')):
            jobs.append((single, (name, 'lift', p, 0, named(p), side == 'electric')))
    for p in sorted(glob.glob(FENDER + '/*.flac')):
        jobs.append((single, ('guitar-clean', 'plucked', p, 0 if '_soft_' in p else 1, named(p), True)))
    for p in sorted(glob.glob(NYLON + '/*.aif')):
        m = re.match(r'Guitar\.(pp|mf|ff)\.(sul_?[A-Z])\.([A-G]b?\d)((?:[A-G]b?\d)?)\.', os.path.basename(p))
        low = iowa.key(m[3])
        high = iowa.key(m[4]) if m[4] else low
        jobs.append((rows, ('guitar-nylon', p, m[1], m[2], low, high)))
    # Die klassische Gitarre leiht sich die Geräusche der akustischen.
    for kind, own in (('dead', 'mute_string?_rr*'), ('lift', '*_release_rr[123]_*')):
        for p in sorted(glob.glob(f'{SHINY}/acoustic/{own}.wav')):
            root = OPEN[int(re.search(r'string(\d)', p)[1]) - 1] if kind == 'dead' else named(p)
            jobs.append((soft, ('guitar-nylon', kind, p, root)))
    return jobs


def soft(job):
    """Nylonsaiten klappern dunkler als Stahl."""
    name, kind, path, root = job
    x = shaped(opened(path, 1), ((30, 0), (1200, 0), (2500, -6), (5000, -16), (12000, -30)))
    return name, [(kind, 0, 0, knock(x, root, .11 if kind == 'dead' else .02))], os.path.basename(path)


def main():
    out = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith('-') else os.path.join(KLANG, 'velin-guitars.bank')
    begin = time.time()
    jobs = plan()
    sets = {name: [] for name in ('guitar-steel', 'guitar-clean', 'guitar-nylon')}
    with ProcessPoolExecutor(5) as crew:
        for work in [crew.submit(f, a) for f, a in jobs]:
            name, tones, text = work.result()
            sets[name] += tones
            if '-v' in sys.argv:
                print(name, text, *(f"{t['root']:.2f}" for *_, t in tones))
    size = pack.write(out, sets)
    for name, tones in sets.items():
        keys = sorted(t['root'] for k, _, _, t in tones if k == 'plucked')
        if not keys:
            sys.exit(f'{name}: Es fehlen Aufnahmen. Zuerst scripts/strings/fetch_guitars.py ausführen.')
        print(f"{name}: {len(tones)} Aufnahmen, {len(keys)} Saitentöne von {keys[0]:.1f} bis {keys[-1]:.1f} in "
              f"{len({l for k, l, _, _ in tones if k == 'plucked'})} Schichten, "
              f"{sum(t['frames'] for *_, t in tones) * 2 / 1e6:.0f} MB im Speicher, "
              f"{sum(len(t['code']) for *_, t in tones) / 1e6:.0f} MB in der Datei")
    print(f'{size / 1e6:.0f} MB in {time.time() - begin:.0f} s: {out}')


if __name__ == '__main__':
    main()
