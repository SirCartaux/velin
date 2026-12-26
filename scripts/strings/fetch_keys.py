#!/usr/bin/env python3
"""Lädt nur die Anschläge von VSCO 2 CE (CC0), keine Demos oder Programme."""
import hashlib
import json
import os
import sys
import urllib.parse
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch import HOME, get, load

REV = '52ceb8232052f43e60090dbdccc6eff7d0252ac2'
SOURCE = 'https://raw.githubusercontent.com/sgossner/VSCO-2-CE/' + REV + '/'
FOLDERS = {'piano': 'Keys/Upright Nr1', 'harp': 'Strings/Harp',
           'marimba': 'Percussion/Marimba', 'xylophone': 'Percussion/Xylo',
           'glockenspiel': 'Percussion/Glock'}


def jobs():
    url = 'https://api.github.com/repos/sgossner/VSCO-2-CE/git/trees/' + REV + '?recursive=1'
    tree = json.loads(get(url))
    if tree['sha'] != REV or tree['truncated']:
        raise ValueError('Unvollständiges oder unerwartetes Verzeichnis')
    for item in tree['tree']:
        path = item['path']
        if os.path.dirname(path) in FOLDERS.values() and path.endswith('.wav'):
            yield (SOURCE + urllib.parse.quote(path), os.path.join(HOME, 'vsco', path),
                   item['size'], item['sha'])


def checked(job):
    _, path, size, sha = job
    error = load(job)
    if error:
        return error
    with open(path, 'rb') as f:
        data = f.read()
    if len(data) != size or hashlib.sha1(b'blob %d\0' % size + data).hexdigest() != sha:
        return f'{path}: lokale Aufnahme weicht von der Quelle ab'


if __name__ == '__main__':
    todo = list(jobs())
    if len(todo) != 126:
        sys.exit(f'{len(todo)} statt 126 Aufnahmen')
    with ThreadPoolExecutor(5) as pool:
        bad = [error for error in pool.map(checked, todo) if error]
    print(f'{len(todo)} Aufnahmen, {len(bad)} Fehler', *bad[:10], sep='\n')
    sys.exit(bool(bad))
