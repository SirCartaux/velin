"""Packt aufbereitete Töne verlustfrei in Vélins eigenes Klangformat."""
import struct
import numpy as np

BLOCK = 4096


def rice(part):
    """Ein Block: fester Prädiktor der Ordnung 0–3 und Rice-Kode."""
    best = None
    d = part.astype(np.int64)
    for order in range(4):
        r = d if order == 0 else np.diff(d, order, prepend=np.zeros(order, np.int64))
        cost = np.abs(r).sum()
        if best is None or cost < best[0]:
            best = (cost, order, r)
    cost, order, r = best
    u = np.where(r >= 0, 2 * r, -2 * r - 1)
    k0 = int(max(0, np.log2(max(u.mean(), 1e-9)))) if u.any() else 0
    k = min(range(max(0, k0 - 2), k0 + 3), key=lambda k: int((u >> k).sum()) + len(u) * (k + 1))
    q = u >> k
    # Je Wert q Einsen, eine Null und k Bits.
    ends = np.cumsum(q + 1 + k)
    starts = ends - (q + 1 + k)
    bits = np.zeros(int(ends[-1]), np.uint8)
    flag = np.zeros(int(ends[-1]) + 1, np.int32)
    np.add.at(flag, starts, 1)
    np.add.at(flag, starts + q, -1)
    bits[:] = np.cumsum(flag)[:-1]
    for i in range(k):
        bits[starts + q + 1 + i] = (u >> (k - 1 - i)) & 1
    return struct.pack('<BBI', order, k, (len(bits) + 7) // 8) + np.packbits(bits).tobytes()


def wave(x):
    """Stereoaufnahme als Mitte und Seite, mit leichtem Rauschen gerundet.
    Eine Aufnahme mit einem Kanal hat nur die Mitte."""
    noise = np.random.default_rng(1)
    y = x * 32767 + noise.random(x.shape) - noise.random(x.shape)
    y = np.clip(np.round(y), -32768, 32767).astype(np.int64)
    if y.ndim == 1:
        return b''.join(rice(y[at:at + BLOCK]) for at in range(0, len(y), BLOCK))
    side = y[:, 0] - y[:, 1]
    mid = (y[:, 0] + y[:, 1]) >> 1
    out = []
    for at in range(0, len(y), BLOCK):
        out.append(rice(mid[at:at + BLOCK]))
        out.append(rice(side[at:at + BLOCK]))
    return b''.join(out)


KIND = {'held': 0, 'plucked': 1, 'short': 2, 'tremolo': 3, 'tail': 4, 'muted': 5, 'dead': 6, 'lift': 7}


def write(path, sets):
    """`sets`: Name → Liste aus (Art, Schicht, ohne Vibrato, Ton)."""
    head, blob = [], []
    at = 0
    head.append(struct.pack('<I', len(sets)))
    for name, tones in sets.items():
        own = name.encode()
        head.append(struct.pack('<B', len(own)) + own + struct.pack('<I', len(tones)))
        for kind, layer, plain, t in tones:
            data = t['code']
            head.append(struct.pack('<BBBBfIIIIQI', KIND[kind], layer, plain, t.get('mono', 0), t['root'], t['frames'], t['body'],
                                    t['cycle'][0], t['cycle'][1], at, len(data)))
            blob.append(data)
            at += len(data)
    head = b''.join(head)
    with open(path, 'wb') as f:
        f.write(b'VELSTR01' + struct.pack('<I', len(head)) + head)
        for b in blob:
            f.write(b)
    return at
