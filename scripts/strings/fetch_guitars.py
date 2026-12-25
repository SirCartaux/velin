#!/usr/bin/env python3
"""Lädt die Aufnahmen für Vélins Gitarren nach `.tools/klang`, rund 0,8 GB.

Quellen: Shinyguitar von Karoryfer Samples und die FSBS Electric Guitar von
FreePats (beide CC0 1.0), die Gitarre der Musical Instrument Samples der
University of Iowa (frei für jede Verwendung). Ein Abbruch schadet nicht, der
nächste Aufruf setzt fort.
"""
import json, os, subprocess, sys, urllib.parse
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch import HOME, IOWA, get, load

REPO = 'sfzinstruments/karoryfer.shinyguitar'
PACKS = (
    ('https://github.com/freepats/electric-guitar-FSBS-direct/releases/download/2022-09-11/'
     'EGuitarFSBS-direct-SFZ+FLAC-20220911.7z', 'freepats/direct'),
    (IOWA + 'sound%20files/MIS/Piano_Other/guitar/Guitar.mono.1644.1.zip', 'iowa-guitar/files'),
)


def jobs():
    for e in json.loads(get(f'https://api.github.com/repos/{REPO}/git/trees/HEAD?recursive=1'))['tree']:
        p = e['path']
        wanted = p.lower().endswith(('.wav', '.sfz', '.txt')) or p == 'LICENSE'
        if e['type'] == 'blob' and wanted and '..' not in p:
            url = f'https://raw.githubusercontent.com/{REPO}/HEAD/' + urllib.parse.quote(p)
            yield url, os.path.join(HOME, 'shinyguitar', p), e['size'], e['sha']


def pack(job):
    """Lädt ein Archiv und packt es in einen eigenen Ordner."""
    url, name = job
    home = os.path.join(HOME, name)
    if os.path.isdir(home):
        return None
    file = home + '.archiv'
    if bad := load((url, file, None, None)):
        return bad
    os.makedirs(home + '.neu', exist_ok=True)
    own = subprocess.run(['bsdtar', '-xf', file, '-C', home + '.neu'], capture_output=True, text=True)
    if own.returncode:
        return f'{name}: {own.stderr.strip()[:120]}'
    os.rename(home + '.neu', home)
    os.remove(file)
    return None


if __name__ == '__main__':
    todo = list(jobs())
    with ThreadPoolExecutor(6) as crew:
        packs = crew.map(pack, PACKS)
        bad = [x for x in crew.map(load, todo) if x] + [x for x in packs if x]
    print(f'{len(todo) + len(PACKS)} Dateien, {len(bad)} Fehler', *bad[:10], sep='\n')
    sys.exit(bool(bad))
