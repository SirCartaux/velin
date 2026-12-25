#!/usr/bin/env python3
"""Lädt die Aufnahmen für Vélins Streicher nach `.tools/klang`, rund 1,5 GB.

Quellen: VSCO 2 Community Edition (CC0 1.0) und die Musical Instrument
Samples der University of Iowa (frei für jede Verwendung). Ein Abbruch
schadet nicht, der nächste Aufruf setzt fort.
"""
import hashlib, json, os, re, subprocess, sys, urllib.parse
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HOME = os.path.join(ROOT, '.tools/klang')
TREE = 'https://api.github.com/repos/sgossner/VSCO-2-CE/git/trees/master?recursive=1'
RAW = 'https://raw.githubusercontent.com/sgossner/VSCO-2-CE/master/'
IOWA = 'https://theremin.music.uiowa.edu/'
PAGES = ('MISviolin2012.html', 'MISViola2012.html', 'MISCello2012.html', 'MISdoublebass2012.html')


def get(url):
    own = subprocess.run(['curl', '-fsSL', '-m', '60', '-A', 'generic-client', url], capture_output=True, text=True, errors='replace')
    return own.stdout


def jobs():
    for e in json.loads(get(TREE))['tree']:
        p = e['path']
        sound = p.startswith('Strings/') and '/Harp' not in p and p.lower().endswith('.wav')
        text = p.lower() in ('license', 'license.txt', 'license.md', 'readme.txt', 'readme.md')
        if e['type'] == 'blob' and (sound or text) and '..' not in p:
            yield RAW + urllib.parse.quote(p), os.path.join(HOME, 'vsco', p), e['size'], e['sha']
    for page in PAGES:
        links = {urllib.parse.urljoin(IOWA + page, l) for l in re.findall(r'href="([^"]+mono\.1644\.1\.zip)"', get(IOWA + page), re.I)}
        for link in sorted(links):
            yield urllib.parse.quote(link, safe=':/%'), os.path.join(HOME, 'iowa', os.path.basename(link)), None, None


def load(job):
    url, to, size, sha = job
    os.makedirs(os.path.dirname(to), exist_ok=True)
    if os.path.exists(to) and (size is None or os.path.getsize(to) == size):
        return None
    own = subprocess.run(['curl', '-fsSL', '--retry', '4', '-A', 'generic-client', '-o', to + '.part', url], capture_output=True, text=True)
    if own.returncode:
        return f'{url}: {own.stderr.strip()[:120]}'
    if sha:
        data = open(to + '.part', 'rb').read()
        if hashlib.sha1(b'blob %d\0' % len(data) + data).hexdigest() != sha:
            return url + ': falsche Prüfsumme'
    os.replace(to + '.part', to)


if __name__ == '__main__':
    todo = list(jobs())
    with ThreadPoolExecutor(6) as crew:
        bad = [x for x in crew.map(load, todo) if x]
    print(f'{len(todo)} Dateien, {len(bad)} Fehler', *bad[:10], sep='\n')
    sys.exit(bool(bad))
