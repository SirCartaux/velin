#!/usr/bin/env python3
"""Baut Vélins Bläserbibliothek aus den Aufnahmen in `.tools/klang`.

Aufruf: python3 -I scripts/strings/build_winds.py [Zieldatei]
Braucht numpy und ffmpeg. Die Quellen lädt `scripts/strings/fetch_winds.py`.
"""
import glob, os, re, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from concurrent.futures import ProcessPoolExecutor
import numpy as np
import iowa
import pack
import tone
from build import finish

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
KLANG = os.path.join(ROOT, '.tools/klang')
FORCE = {'pp': 0, 'mf': 1, 'ff': 2}
REED = 'vcsl/Aerophones/Reed Aerophones'
# Satz → Art → Ordner einer Aufnahme mit eigenem Raum
FILES = {
    'flute-2': {'held': 'vsco/Woodwinds/Flute/susvib', 'short': 'vsco/Woodwinds/Flute/stac'},
    'piccolo': {'held': 'vsco/Woodwinds/Piccolo/Sus', 'short': 'vsco/Woodwinds/Piccolo/Stac'},
    'oboe': {'held': 'vsco/Woodwinds/Oboe/Vib', 'short': 'vsco/Woodwinds/Oboe/Stacc'},
    'clarinet': {'held': 'vsco/Woodwinds/Clarinet/susLong', 'short': 'vsco/Woodwinds/Clarinet/stac'},
    'bassoon': {'held': 'vsco/Woodwinds/Bassoon/vib', 'short': 'vsco/Woodwinds/Bassoon/stac'},
    'tenor-sax': {'held': REED + '/Tenor Saxophone/Non-Vibrato', 'short': REED + '/Tenor Saxophone/Staccato'},
    'horn': {'held': 'vsco/Brass/F Horn/sus', 'short': 'vsco/Brass/F Horn/stac', 'muted': 'vsco/Brass/F Horn/mute'},
    'trumpet': {'held': 'vsco/Brass/Trumpet/sus', 'short': 'vsco/Brass/Trumpet/stac',
                'muted': 'vsco/Brass/Trumpet/straightM-sus'},
    'trombone': {'held': 'vsco/Brass/Tenor Trombone/sus', 'short': 'vsco/Brass/Tenor Trombone/stac'},
    'tuba': {'held': 'vsco/Brass/Tuba/sus', 'short': 'vsco/Brass/Tuba/stac'},
}
# Satz → Ordner der trockenen Tonreihen, gewünschte Spielweise, Vibrato beim Spielen
ROWS = {
    'flute': ('flute', 'vib', 0), 'alto-flute': ('altoflute', '', 0), 'bass-flute': ('bassflute', '', 0),
    'oboe-2': ('oboe', '', 1), 'eb-clarinet': ('Ebclarinet', '', 0), 'clarinet-2': ('Bbclarinet', '', 0),
    'bass-clarinet': ('bassclarinet', '', 0), 'bassoon-2': ('bassoon', '', 1),
    'soprano-sax': ('sopranosaxophone', 'vib', 0), 'alto-sax': ('altosaxophone', 'vib', 0),
    'horn-2': ('Frenchhorn', '', 0), 'trumpet-2': ('Bbtrumpet', 'novib', 0),
    'trombone-2': ('tenortrombone', '', 0), 'bass-trombone': ('basstrombone', '', 0),
}
# Tiefe Töne, die es mit Vibrato nicht gibt
BELOW = {'bassoon': 'vsco/Woodwinds/Bassoon/sus'}
# Saxophone aus einzelnen Dateien, die Tasten nennt die Klangbeschreibung
LISTED = {'alto-sax-2': 'Alto', 'tenor-sax-2': 'Tenor', 'baritone-sax': 'Baritone'}
MTG = os.path.join(KLANG, 'mtg/MTG Solo Saxophones')


def layer_of(path):
    m = re.search(r'_vl?(\d)(?=_|\.)', os.path.basename(path))
    return int(m[1]) if m else 1


def named(path):
    m = re.search(r'_([A-G])(#?)(\d)(?=_|\.)', os.path.basename(path))
    return 12 * (int(m[3]) + 1) + tone.NOTE[m[1]] + bool(m[2])


def opened(path, channels=2):
    """Aufnahme in unserer Rate, gleich in welcher Form sie vorliegt."""
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', path, '-ac', str(channels), '-ar', str(tone.RATE), '-f', 'f32le', '-'],
                         capture_output=True, check=True).stdout
    x = np.frombuffer(raw, '<f4').astype(float)
    return x if channels == 1 else x.reshape(-1, channels)


def octave(paths):
    """Wie `tone.octave`, für alle Schreibweisen der Dateinamen."""
    tone.named, tone.wav = named, opened
    return tone.octave(paths)[0]


def flat(t):
    """Kurze und gedämpfte Töne brauchen keinen eigenen Ausklang."""
    t['tail'] = None
    return t


def recorded(job):
    name, kind, path, layer, midi = job
    x = opened(path)
    if kind == 'short':
        t = tone.struck(x, midi)
    else:
        t = tone.held(x, midi, calm=.45, most=5.)
        if kind == 'muted':
            t = flat(t)
    return name, [(kind, layer, 0, finish(t))]


def spit(x):
    """Kurzer Ton aus dem Beginn eines langen, mit weichem Ende."""
    e = tone.level(x, 220)
    on = max(0, int(np.argmax(e > np.median(e[e > e.max() * .2]) * .08)) * tone.HOP - 200)
    y = x[on:on + int(.42 * tone.RATE)].copy()
    t = np.arange(len(y)) / tone.RATE
    return y * np.where(t < .11, 1, np.exp(-(t - .11) / .035)) * np.minimum(1, t / .002)


def dry(name, x, midi, layer, plain, answer, out):
    """Trockener Ton im kleinen Saal, dazu ein kurzer daraus."""
    t = tone.held(iowa.placed(x, answer), midi, calm=.45, most=5.)
    if midi % 3:
        flat(t)
    t = finish(t)
    out.append(('held', layer, plain, t))
    if 'rest' in t:
        out.append(('tail', layer, plain, t['rest']))
    if layer:
        out.append(('short', layer - 1, 0, finish(tone.struck(iowa.placed(spit(x), answer), midi))))


def rows(job):
    name, path, force, low, high, plain = job
    answer, out, seen = iowa.room(), [], {}
    for midi, _, _, x in iowa.cut(opened(path, 1), low, high, force, '', False):
        # Bei mehreren Fassungen zählt die längste.
        if midi not in seen or len(x) > len(seen[midi]):
            seen[midi] = x
    for midi, x in sorted(seen.items()):
        # Jede zweite Taste genügt, weiter wird kein Ton versetzt.
        if midi % 2 and (midi - 1 in seen or midi + 1 in seen) and low < midi < high:
            continue
        dry(name, x, midi, FORCE[force], plain, answer, out)
    return name, out, (os.path.basename(path), low, high, sorted(seen))


def listed(job):
    name, path, midi, layer = job
    out = []
    dry(name, opened(path, 1), midi, layer, 1, iowa.room(), out)
    return name, out


def mapped(title):
    """Taste und Lautstärke jeder Datei aus der Klangbeschreibung."""
    found = {}
    for path in glob.glob(f'{MTG}/Data/{title[:3].lower()}_[pmf]_rr1.txt'):
        for part in open(path).read().split('<region>')[1:]:
            file = re.search(r'sample=(\w+_([pmf])_\d+)\.', part)
            tune = re.search(r'tune=(-?\d+)', part)
            # Weit verstimmt heißt, dass hier eine Nachbartaste aushilft.
            if not tune or abs(int(tune[1])) < 60:
                key = int(re.search(r'\bkey=(\d+)', part)[1])
                found[os.path.join(MTG, 'Samples', file[1] + '.flac')] = (key, 'pmf'.index(file[2]))
    if len(found) < 20:
        sys.exit(f'{title}: nur {len(found)} Tasten in der Klangbeschreibung')
    layers = sorted({l for _, l in found.values()})
    return [(p, m, layers.index(l)) for p, (m, l) in sorted(found.items()) if m % 2 == 0]


def plan():
    """Alle Arbeiten als (Funktion, Auftrag)."""
    jobs = []
    for name, kinds in FILES.items():
        for kind, folder in kinds.items():
            paths = sorted(glob.glob(f'{KLANG}/{folder}/*.wav'))
            if not paths:
                sys.exit(f'Es fehlt {folder}. Zuerst scripts/strings/fetch_winds.py ausführen.')
            if kind == 'held' and name in BELOW:
                least = min(map(named, paths)) - 1
                paths += [p for p in sorted(glob.glob(f'{KLANG}/{BELOW[name]}/*.wav')) if named(p) < least]
            count = {}
            for p in paths:
                count.setdefault(layer_of(p), set()).add(named(p))
            # Eine Stufe mit wenigen Tasten würde die Farbe springen lassen.
            most = max(map(len, count.values()))
            layers = sorted(l for l, keys in count.items() if len(keys) >= .5 * most)
            paths = [p for p in paths if layer_of(p) in layers]
            by = 12 * octave(paths[::max(1, len(paths) // 9)])
            used = {}
            for p in paths:
                spot = (named(p), layer_of(p))
                used[spot] = used.get(spot, 0) + 1
                # Lange Töne einmal, kurze in höchstens zwei Fassungen.
                if used[spot] <= (2 if kind == 'short' else 1):
                    jobs.append((recorded, (name, kind, p, layers.index(layer_of(p)), named(p) + by)))
    for name, (folder, way, plain) in ROWS.items():
        for p in sorted(glob.glob(f'{KLANG}/iowa-winds/{folder}/*.aif*')):
            file = os.path.basename(p).replace('%20', '').replace(' ', '')
            own = re.search(r'\.(pp|mf|ff)\.([A-G]b?\d)((?:[A-G]b?\d)?)\.aiff?$', file)
            low = file.lower()
            vib = 'novib' if 'novib' in low or 'nonvib' in low else 'vib' if 'vib' in low else ''
            if not own or (way and vib != way):
                continue
            low = iowa.key(own[2])
            high = iowa.key(own[3]) if own[3] else low
            jobs.append((rows, (name, p, own[1], min(low, high), max(low, high), plain)))
    for name, title in LISTED.items():
        jobs += [(listed, (name, *own)) for own in mapped(title)]
    return jobs


def main():
    out = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith('-') else os.path.join(KLANG, 'velin-winds.bank')
    begin = time.time()
    jobs = plan()
    sets = {name: [] for name in [*FILES, *ROWS, *LISTED]}
    with ProcessPoolExecutor(5) as crew:
        for work in [crew.submit(f, a) for f, a in jobs]:
            name, tones, *more = work.result()
            sets[name] += tones
            if more and '-v' in sys.argv:
                print(*more[0])
    empty = [n for n, t in sets.items() if not t]
    if empty:
        sys.exit(f'Ohne Aufnahmen: {empty}')
    size = pack.write(out, sets)
    for name, tones in sets.items():
        keys = sorted(t['root'] for k, _, _, t in tones if k == 'held')
        layers = len({l for k, l, _, _ in tones if k == 'held'})
        print(f"{name}: {len(tones)} Aufnahmen, lang {len(keys)} von {keys[0]:.1f} bis {keys[-1]:.1f} in {layers} Schichten, "
              f"{sum(t['frames'] for *_, t in tones) * 4 / 1e6:.0f} MB im Speicher, "
              f"{sum(len(t['code']) for *_, t in tones) / 1e6:.0f} MB in der Datei")
    print(f'{size / 1e6:.0f} MB in {time.time() - begin:.0f} s: {out}')


if __name__ == '__main__':
    main()
