#!/usr/bin/env python3
"""Schreibt `tests/fixtures/probe-strings.bank` aus reinen Tönen."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import pack

RATE = 44100


def tone(midi, loud, frames, cycle):
    f = 440 * 2**((midi - 69) / 12)
    if cycle:
        # Ganze Schwingungen in der Schleife, damit sie nahtlos schließt.
        f = round(f * cycle[1] / RATE) * RATE / cycle[1]
    t = np.arange(frames) / RATE
    x = .15 * np.sin(2 * np.pi * f * t) + (.05 * np.sin(4 * np.pi * f * t) if loud else 0)
    x *= np.minimum(1, t / .02)
    if not cycle:
        x *= np.exp(-6 * t) * np.minimum(1, (t[-1] - t) / .01)
    return dict(root=69 + 12 * np.log2(f / 440), frames=frames, body=2205 if cycle else 0, cycle=cycle or (0, 0),
                code=pack.wave(np.stack([x, .9 * x], 1)))


tones = []
for midi in (60, 64):
    for loud in (0, 1):
        tones.append(('held', loud, 0, tone(midi, loud, 17644, (8820, 8820))))
        tones.append(('tail', loud, 0, dict(tone(midi, loud, 4410, None), root=tones[-1][3]['root'])))
        for kind in ('short', 'plucked'):
            tones.append((kind, loud, 0, tone(midi, loud, 6615, None)))
    tones.append(('tremolo', 0, 0, tone(midi, 0, 17644, (8820, 8820))))
root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
print(pack.write(os.path.join(root, 'tests/fixtures/probe-strings.bank'), {'probe': tones}))
