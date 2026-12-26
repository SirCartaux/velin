#!/usr/bin/env python3
"""Baut Anschläge aus VSCO 2 CE. Zuerst fetch_keys.py ausführen. Braucht NumPy."""
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pack
import tone
from fetch_keys import FOLDERS, HOME

RATE = tone.RATE
# Die Stabspiele bezeichnen das mittlere C als C3, die Saiten als C4.
OCTAVE = {'piano': 0, 'harp': 0, 'marimba': 12, 'xylophone': 12, 'glockenspiel': 12}
EXPECTED = {'piano': 79, 'harp': 23, 'marimba': 10, 'xylophone': 8, 'glockenspiel': 6}


def tuned(x, midi):
    """Stimmung aus den ersten kräftigen Teiltönen. Bei den tiefen Saiten
    ist oft erst der dritte oder vierte Teilton deutlich zu hören."""
    y = x[500:RATE]
    n = 262144
    spectrum = np.linalg.norm(np.fft.rfft(y * np.hanning(len(y))[:, None], n, axis=0), axis=1)
    first = 440 * 2**((midi - 69) / 12) * n / RATE
    best = None
    for harmonic in range(1, 7 if midi < 60 else 3):
        at = harmonic * first
        lo, hi = int(.973 * at), int(1.027 * at)
        k = lo + int(np.argmax(spectrum[lo:hi + 1]))
        left, top, right = spectrum[k - 1:k + 2]
        delta = (right - left) / max(1e-12, 2 * (2 * top - left - right))
        root = midi + 12 * np.log2((k + np.clip(delta, -.5, .5)) / at)
        # Bevorzugt den Grundton, hohe Teiltöne sind etwas gespreizt.
        score = top / np.sqrt(harmonic)
        if best is None or score > best[0]:
            best = (score, root)
    if abs(best[1] - midi) > .42 or best[0] < .025 * spectrum.max():
        raise ValueError(f'Unsichere Stimmung {midi}: {best}')
    return best[1]


def prepare(job):
    name, path = job
    midi = tone.named(str(path)) + OCTAVE[name]
    piano = name == 'piano'
    layer = {'pp': 0, 'mf': 1, 'f': 2}[path.stem.split('_')[2]] if piano else 0
    x = tone.wav(path)
    # Luft- und Trittschall abschwächen, die Transiente stehen lassen.
    hz = 440 * 2**((midi - 69) / 12)
    x = tone.cut_low(x, min(240, hz * .55))
    level = np.max(abs(x), axis=1)
    on = max(0, int(np.argmax(level > level.max() * .045)) - 110)
    x = x[on:]
    root = tuned(x, midi)
    # Stereomikrofone am Klavier löschen sich in einigen Lagen aus.
    # Für die Tastenposition im Spieler eine phasenfeste Einzelspur verwenden.
    if piano:
        x = x[:, :1]
    elif np.corrcoef(x[:RATE].T)[0, 1] < -.25:
        x[:, 1] *= -1
    # Ganze Ausklänge ohne Schleife. Den langen Bass weich in die
    # Raumstille führen. Die pp-Schicht braucht weniger Speicher.
    limit = (8.5 if layer else 6.) if piano else 9.
    x = x[:int(limit * RATE)].copy()
    envelope = np.max(abs(x[:len(x) // 441 * 441].reshape(-1, 441, x.shape[1])), axis=(1, 2))
    stop = (np.flatnonzero(envelope > envelope.max() * .002)[-1] + 8) * 441
    x = x[:stop]
    fade = min(len(x) // 4, RATE)
    x[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade))[:, None]**2
    x[:32] *= np.linspace(0, 1, 32)[:, None]
    # Pegel über den Anschlag und das erste Nachschwingen. Keine Kompression.
    body = x[:RATE // 3]
    ear = tone.weighted(body)
    rms = np.sqrt(np.mean(.75 * ear**2 + .25 * body**2))
    aim = {'piano': .083, 'harp': .085, 'marimba': .077, 'xylophone': .069, 'glockenspiel': .048}
    x *= min(aim[name] / rms, .54 / abs(x).max())
    code = pack.wave(x[:, 0] if piano else x)
    return name, ('plucked', layer, 0, dict(root=root, body=0, cycle=(0, 0),
                                           frames=len(x), mono=int(piano), code=code))


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(HOME) / 'velin-keys.bank'
    sets = {name: [] for name in FOLDERS}
    jobs = []
    for name, folder in FOLDERS.items():
        paths = sorted((Path(HOME) / 'vsco' / folder).glob('*.wav'))
        if len(paths) != EXPECTED[name]:
            sys.exit(f'{name}: {len(paths)} Aufnahmen. Zuerst fetch_keys.py ausführen.')
        jobs.extend((name, p) for p in paths)
    with ProcessPoolExecutor(4) as pool:
        for name, take in pool.map(prepare, jobs):
            sets[name].append(take)
    for name, takes in sets.items():
        size = sum(t['frames'] * (2 if t['mono'] else 4) for *_, t in takes)
        print(f'{name}: {len(takes)} Aufnahmen, {size / 2**20:.1f} MiB entpackt')
    temp = out.with_suffix('.bank.tmp')
    pack.write(temp, sets)
    temp.replace(out)
    print(out, out.stat().st_size)


if __name__ == '__main__':
    main()
