#!/usr/bin/env python3
"""Lädt die Aufnahmen für Vélins Bläser nach `.tools/klang`, rund 3 GB.

Quellen: VSCO 2 Community Edition und Versilian Community Sample Library
(beide CC0 1.0), die Musical Instrument Samples der University of Iowa (frei
für jede Verwendung) und MTG Solo Saxophones (CC BY 4.0, mit Nennung). Ein
Abbruch schadet nicht, der nächste Aufruf setzt fort.
"""
import json, os, re, sys, urllib.parse
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch import HOME, IOWA, get, load

REPOS = (
    ('sgossner/VSCO-2-CE', 'vsco', ('Brass/', 'Woodwinds/')),
    ('sgossner/VCSL', 'vcsl', ('Aerophones/Reed Aerophones/',)),
    ('sfzinstruments/MTG.SoloSax', 'mtg', ('MTG Solo Saxophones/',)),
)
PAGES = ('flute altoflute bassflute oboe Ebclarinet Bbclarinet bassclarinet bassoon sopranosaxophone '
         'altosaxophone Frenchhorn Bbtrumpet tenortrombone basstrombone tuba').split()


def jobs():
    for repo, home, wanted in REPOS:
        for e in json.loads(get(f'https://api.github.com/repos/{repo}/git/trees/master?recursive=1'))['tree']:
            p = e['path']
            sound = p.startswith(wanted) and p.lower().endswith(('.wav', '.flac', '.sfz', '.txt'))
            text = p.lower() in ('license', 'license.txt', 'license.md', 'readme.txt', 'readme.md')
            if e['type'] == 'blob' and (sound or text) and '..' not in p:
                url = f'https://raw.githubusercontent.com/{repo}/master/' + urllib.parse.quote(p)
                yield url, os.path.join(HOME, home, p), e['size'], e['sha']
    for name in PAGES:
        page = f'{IOWA}MIS{name}.html'
        links = {urllib.parse.urljoin(page, l) for l in re.findall(r'href="([^"]+\.aiff?)"', get(page), re.I)}
        if not links:
            sys.exit(f'{page}: keine Aufnahmen gefunden')
        for link in sorted(links):
            file = os.path.basename(urllib.parse.unquote(link)).replace(' ', '')
            yield urllib.parse.quote(link, safe=':/%'), os.path.join(HOME, 'iowa-winds', name, file), None, None


if __name__ == '__main__':
    todo = list(jobs())
    with ThreadPoolExecutor(6) as crew:
        bad = [x for x in crew.map(load, todo) if x]
    print(f'{len(todo)} Dateien, {len(bad)} Fehler', *bad[:10], sep='\n')
    sys.exit(bool(bad))
