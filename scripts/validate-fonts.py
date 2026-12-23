#!/usr/bin/env python3
"""Prüft die gebündelten Referenzschriften gegen V04 und ihre Lizenzen."""

from __future__ import annotations

import hashlib
import struct
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
FONT_DIR = ROOT / "resources" / "fonts"

FONTS = [
    {
        "file": "Inter-Variable.ttf",
        "family": "Inter",
        "version": "Version 4.001",
        "sha256": "29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031",
        "license": "OFL-Inter.txt",
    },
    {
        "file": "SourceSerif4-Variable.ttf",
        "family": "Source Serif 4",
        "version": "Version 4.004",
        "sha256": "97b2d4da6e3cb494b5a1e66ae176914d852ccabef49e0c02c0df25f3e39aca0b",
        "license": "OFL-SourceSerif4.txt",
    },
    {
        "file": "Bravura.otf",
        "family": "Bravura",
        "version": "Version 1.482",
        "sha256": "cdf0f893ee1fdb64b7f6713d71ee0dcfc349c0ac01429a8e451b01a9e79f5f3b",
        "license": "OFL-Bravura.txt",
    },
]


def fail(message: str) -> None:
    print(f"FEHLER: {message}", file=sys.stderr)


def name_table(data: bytes) -> dict[int, str]:
    sfnt = data[:4]
    if sfnt not in (b"\x00\x01\x00\x00", b"OTTO", b"true"):
        raise ValueError("kein unterstützter TrueType-/OpenType-Container")
    table_count = struct.unpack_from(">H", data, 4)[0]
    tables: dict[str, tuple[int, int]] = {}
    for index in range(table_count):
        tag, _checksum, offset, length = struct.unpack_from(">4sIII", data, 12 + 16 * index)
        tables[tag.decode("latin1")] = (offset, length)
    if "name" not in tables:
        raise ValueError("name-Tabelle fehlt")
    offset, _length = tables["name"]
    count, string_offset = struct.unpack_from(">HH", data, offset + 2)
    names: dict[int, str] = {}
    for index in range(count):
        platform, encoding, _language, name_id, length, string_index = struct.unpack_from(
            ">HHHHHH", data, offset + 6 + 12 * index
        )
        raw = data[
            offset + string_offset + string_index : offset
            + string_offset
            + string_index
            + length
        ]
        try:
            if platform in (0, 3):
                text = raw.decode("utf-16-be")
            elif platform == 1 and encoding == 0:
                text = raw.decode("mac_roman")
            else:
                continue
        except UnicodeError:
            continue
        names.setdefault(name_id, text)
    return names


def main() -> int:
    for spec in FONTS:
        path = FONT_DIR / spec["file"]
        if not path.is_file():
            fail(f"{spec['file']} fehlt")
            return 1
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if digest != spec["sha256"]:
            fail(f"{spec['file']}: SHA-256 abweichend: {digest}")
            return 1
        names = name_table(path.read_bytes())
        if names.get(1) != spec["family"] or not names.get(5, "").startswith(spec["version"]):
            fail(
                f"{spec['file']}: Familie/Version abweichend: "
                f"{names.get(1)!r} / {names.get(5)!r}"
            )
            return 1
        license_path = FONT_DIR / spec["license"]
        if not license_path.is_file():
            fail(f"{spec['license']} fehlt")
            return 1
        license_text = license_path.read_text(encoding="utf-8")
        if "SIL Open Font License, Version 1.1" not in license_text:
            fail(f"{spec['license']}: OFL-1.1-Text fehlt")
            return 1
        print(
            f"OK  {spec['file']:28} {spec['family']:16} "
            f"{spec['version']:13} {digest[:16]}…"
        )

    print(f"{len(FONTS)} Schriften: Hash, Familie, Version und OFL 1.1 geprüft.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
