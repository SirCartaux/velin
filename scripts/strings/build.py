#!/usr/bin/env python3
"""Baut Vélins Streicherbibliothek aus den Aufnahmen in `.tools/klang`.

Aufruf: python3 -I scripts/strings/build.py [Zieldatei]
Braucht numpy. Die Quellen lädt `scripts/strings/fetch.py`.
"""
import glob, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import iowa
import pack
import tone

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
VSCO = os.path.join(ROOT, '.tools/klang/vsco/Strings')
IOWA = os.path.join(ROOT, '.tools/klang/iowa')
FORCE = {'pp': 0, 'mf': 1, 'ff': 2}
# Einzelne Instrumente aus trockenen Aufnahmen ohne Vibrato
SOLO = {'violin-2': 'Violin', 'viola': 'Viola', 'cello': 'Cello'}
# Satz → Art → Ordner, Kennzeichen der lauten Schicht
SETS = {
    'violins': {'held': ('Violin Section/susVib', '_v2'), 'tremolo': ('Violin Section/Trem', '_v2'),
                'short': ('Violin Section/Spic', '_v2'), 'plucked': ('Violin Section/Pizz', '_v2')},
    'violas': {'held': ('Viola Section/susvib', '_v2'), 'tremolo': ('Viola Section/trem', '_v2'),
               'short': ('Viola Section/spic', '_v2'), 'plucked': ('Viola Section/pizz', '_v2')},
    'cellos': {'held': ('Cello Section/susvib', '_v3'), 'tremolo': ('Cello Section/trem', '_v2'),
               'short': ('Cello Section/spic', '_v2'), 'plucked': ('Cello Section/pizzT', '_v2')},
    'violin': {'held': ('Solo Violin/Arco Vib', '_f'), 'tremolo': ('Solo Violin/Trem', '_v2'),
               'short': ('Solo Violin/spic', '_v2'), 'plucked': ('Solo Violin/Pizz', '_f')},
    'bass': {'held': ('Solo Contrabass/SusVib', '_v3'), 'tremolo': ('Solo Contrabass/Trem', '_v2'),
             'short': ('Solo Contrabass/Spic', '_v3'), 'plucked': ('Solo Contrabass/Pizz', '_v3')},
}


def finish(t):
    x = t.pop('x')
    t['frames'], t['code'], t['peak'] = len(x), pack.wave(x), float(abs(x).max())
    tail = t.pop('tail')
    if tail is not None and len(tail) > 4410:
        n = 441
        tail[:n] *= np.linspace(0, 1, n)[:, None]
        t['rest'] = dict(root=t['root'], frames=len(tail), body=0, cycle=(0, 0), code=pack.wave(tail))
    return t


def prepare(job):
    name, kind, path, loud, midi = job
    x = tone.wav(path)
    if kind == 'held':
        t = tone.held(x, midi)
    elif kind == 'tremolo':
        t = tone.held(x, midi, calm=.35, most=5.5, tuned=True)
        t['tail'] = None
    else:
        t = tone.struck(x, midi)
    return name, kind, loud, finish(t), os.path.basename(path)


def archive(instrument, bow):
    return iowa.best(iowa.runs(f'{IOWA}/{instrument}.{bow}.mono.1644.1.zip'), instrument)


def solo(job):
    """Ein Soloinstrument: gestrichen, gezupft, springend und als Tremolo."""
    name, part = job
    instrument, answer, out = SOLO[name], iowa.room(), []
    if part == 'pizz':
        for (midi, force), takes in archive(instrument, 'pizz').items():
            for x in takes[:1]:
                t = tone.struck(iowa.placed(x, answer), midi)
                out.append(('plucked', FORCE[force], 0, finish(t)))
        return name, out
    found = archive(instrument, 'arco')
    for i, ((midi, force), takes) in enumerate(sorted(found.items())):
        x = takes[0]
        # Jede zweite Taste genügt, weiter wird kein Ton versetzt.
        if midi % 2 == 0 and (midi - 1, force) in found:
            continue
        if part == 'arco':
            t = tone.held(iowa.placed(x, answer), midi)
            if midi % 4 != 1:
                t['tail'] = None
            t = finish(t)
            out.append(('held', FORCE[force], 1, t))
            if 'rest' in t:
                out.append(('tail', FORCE[force], 1, t['rest']))
        elif force != 'pp':
            t = tone.struck(iowa.placed(iowa.bounce(x, i), answer), midi)
            out.append(('short', FORCE[force] - 1, 0, finish(t)))
            if midi % 4 != 1 and len(x) > 1.2 * tone.RATE:
                t = tone.held(iowa.placed(iowa.tremble(x, i), answer), midi, calm=.35, most=4., tuned=True)
                t['tail'] = None
                out.append(('tremolo', FORCE[force] - 1, 0, finish(t)))
    return name, out


def steady(x, midi, seconds, cents, sway, r):
    """Verlängert einen Ton auf eine feste Dauer, dazu Vibrato und Stimmung."""
    t = tone.held(x, midi)
    y, (at, size) = t['x'][:-4], t['cycle']
    while len(y) < (seconds + 1) * tone.RATE:
        y = np.concatenate([y, y[at:at + size]])
    n = int(seconds * tone.RATE)
    time = np.arange(n) / tone.RATE
    wave = sway * np.minimum(1, time / .6) * np.sin(2 * np.pi * r.uniform(4.6, 5.4) * time + r.uniform(0, 6))
    step = 2**((100 * (midi - t['root']) + cents + wave) / 1200)
    at = np.minimum(np.cumsum(step) - step[0], len(y) - 2)
    y = np.stack([np.interp(at, np.arange(len(y)), y[:, c]) for c in (0, 1)], 1)
    k = int(.45 * tone.RATE)
    y[-k:] *= np.exp(-5 * np.linspace(0, 1, k))[:, None]
    return y


def together(players, r, late, wide=.4):
    """Mischt Spieler, die nie ganz zugleich beginnen und nebeneinander stehen."""
    n = max(len(p) for p in players) + int(late * tone.RATE) + 1
    out = np.zeros((n, 2))
    for i, y in enumerate(players):
        at = 0 if i == 0 else int(r.uniform(.15, 1) * late * tone.RATE)
        pan = wide * (2 * i / max(1, len(players) - 1) - 1)
        out[at:at + len(y)] += y * [1 - pan, 1 + pan] * r.uniform(.8, 1)
    return out


def ensemble(job):
    """Kontrabassgruppe aus unabhängigen Einzelspielern beider Quellen."""
    kind, keys = job
    r = np.random.default_rng(keys[0] * 7 + len(kind))
    answer, out = iowa.room(5), []
    folder, mark = SETS['bass'][kind]
    paths = sorted(glob.glob(f'{VSCO}/{folder}/*.wav'))
    by = 12 * tone.octave(paths[::max(1, len(paths) // 9)])[0]
    own = {}
    for p in paths:
        own.setdefault((tone.named(p) + by, mark in os.path.basename(p)), []).append(p)

    def near(midi, loud, count):
        """Die nächsten Aufnahmen des Solobasses, versetzt auf die Taste."""
        found = sorted((abs(k - midi), k, i, p) for (k, l), ps in own.items() if l == loud for i, p in enumerate(ps))
        return [(k, tone.wav(p)) for d, k, _, p in found[:count] if d <= 4]

    dry = archive('Bass', 'pizz' if kind == 'plucked' else 'arco') if kind in ('held', 'plucked') else {}

    def other(midi, force):
        for k in (midi, midi - 1, midi + 1, midi + 2):
            for x in dry.get((k, force), [])[:1]:
                yield k, x

    for midi in keys:
        for force, loud, layer in (('pp', 0, 0), ('mf', 1, 1), ('ff', 1, 2)) if dry else (('', 0, 0), ('', 1, 1)):
            players = []
            if kind == 'held':
                for k, x in list(other(midi, force))[:3]:
                    y = steady(iowa.placed(x, answer), k, 6, 100 * (midi - k) + r.uniform(-7, 7), 7, r)
                    players.append(y)
                for k, x in near(midi, loud, 2):
                    players.append(steady(x, k, 6, 100 * (midi - k) + r.uniform(-7, 7), 0, r))
            else:
                for k, x in list(other(midi, force))[:3]:
                    t = tone.struck(iowa.placed(x, answer), k)
                    players.append(iowa.shifted(t['x'], 100 * (midi - t['root']) + r.uniform(-6, 6)))
                for k, x in near(midi, loud, 2 if dry else 5):
                    if kind == 'tremolo':
                        players.append(steady(x, k, 6, 100 * (midi - k) + r.uniform(-6, 6), 0, r))
                    else:
                        t = tone.struck(x, k)
                        players.append(iowa.shifted(t['x'], 100 * (midi - t['root']) + r.uniform(-6, 6)))
            if len(players) < 2:
                continue
            order = r.permutation(len(players))
            x = together([players[i] for i in order], r, .03 if kind == 'held' else .014)
            if kind in ('held', 'tremolo'):
                t = tone.held(x, midi, calm=.5, most=5.5, tuned=True)
                if kind == 'tremolo':
                    t['tail'] = None
            else:
                t = tone.struck(x, midi)
                t['root'] = midi
            t = finish(t)
            out.append((kind, layer, 0, t))
            if 'rest' in t:
                out.append(('tail', layer, 0, t['rest']))
    return 'basses', out


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, '.tools/klang/velin-strings.bank')
    begin, jobs = time.time(), []
    with ProcessPoolExecutor(5) as crew:
        shifts = {}
        for name, kinds in SETS.items():
            for kind, (folder, mark) in kinds.items():
                paths = sorted(glob.glob(f'{VSCO}/{folder}/*.wav'))
                if not paths:
                    sys.exit(f'Es fehlt {folder}. Zuerst scripts/strings/fetch.py ausführen.')
                shifts[name, kind] = (paths, mark, crew.submit(tone.octave, paths[::max(1, len(paths) // 9)]))
        for (name, kind), (paths, mark, shift) in shifts.items():
            by = 12 * shift.result()[0]
            jobs += [(name, kind, p, int(mark in os.path.basename(p)), tone.named(p) + by) for p in paths]
        sets = {name: [] for name in [*SETS, *SOLO, 'basses']}
        more = [crew.submit(solo, (n, p)) for n in SOLO for p in ('arco', 'pizz', 'short')]
        keys = list(range(24, 69, 2))
        more += [crew.submit(ensemble, (k, keys[i::4])) for k in ('held', 'plucked', 'short', 'tremolo') for i in range(4)]
        for name, kind, loud, t, file in crew.map(prepare, jobs, chunksize=2):
            sets[name].append((kind, loud, 0, t))
            if 'rest' in t:
                sets[name].append(('tail', loud, 0, t['rest']))
            if '-v' in sys.argv:
                print(f"{name:8} {file:36} {kind:8} {loud} {t['root']:7.2f} {t['length']:5.1f}s Passung {t['fit']:.2f}")
        for job in more:
            name, tones = job.result()
            sets[name] += tones
    size = pack.write(out, sets)
    for name, tones in sets.items():
        frames = sum(t['frames'] for *_, t in tones)
        print(f"{name}: {len(tones)} Aufnahmen, {frames * 4 / 1e6:.0f} MB im Speicher, "
              f"{sum(len(t['code']) for *_, t in tones) / 1e6:.0f} MB in der Datei")
    print(f'{size / 1e6:.0f} MB in {time.time() - begin:.0f} s: {out}')


if __name__ == '__main__':
    main()
