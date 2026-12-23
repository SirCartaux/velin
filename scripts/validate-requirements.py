#!/usr/bin/env python3
"""Validiert das Anforderungsregister gegen den festgelegten Registervertrag."""

from __future__ import annotations

import csv
from collections import Counter
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
REGISTER = ROOT / "REQUIREMENTS.tsv"

ALLOWED_STATUSES = {"OPEN", "IN_PROGRESS", "IMPLEMENTED", "VERIFIED", "BLOCKED"}
FINAL_MODULES = {
    "velin-time",
    "velin-model",
    "velin-document",
    "velin-command",
    "velin-instruments",
    "velin-tuning",
    "velin-notation",
    "velin-layout",
    "velin-render",
    "velin-playback",
    "velin-audio",
    "velin-midi",
    "velin-format",
    "velin-extensions",
    "velin-session",
    "velin-accessibility",
    "velin-external",
    "velin-testkit",
    "velin-bench",
    "velin-ui-bridge",
    "velin-cli",
    "apps/velin-desktop",
    "release-tooling",
}
EXPECTED_COLUMNS = [
    "id",
    "title",
    "description",
    "module",
    "status",
    "tests",
    "test_result",
    "limitations",
    "source",
    "spec_ref",
    "kind",
]


def fail(message: str) -> None:
    print(f"FEHLER: {message}", file=sys.stderr)


def main() -> int:
    with REGISTER.open(encoding="utf-8", newline="") as stream:
        reader = csv.DictReader(stream, delimiter="\t")
        if reader.fieldnames != EXPECTED_COLUMNS:
            fail(f"Spalten weichen ab: {reader.fieldnames!r}")
            return 1
        rows = list(reader)

    ids = [row["id"] for row in rows]
    if len(ids) != len(set(ids)):
        fail("Doppelte Anforderungs-ID")
        return 1

    by_kind = Counter(row["kind"] for row in rows)
    by_status = Counter(row["status"] for row in rows)

    matrix = [row for row in rows if row["kind"] == "matrix"]
    expected_matrix = [f"MS-{index:03d}" for index in range(1, 361)]
    if [row["id"] for row in matrix] != expected_matrix:
        fail("Die 360 Matrixfälle sind nicht lückenlos als MS-001 bis MS-360 erfasst")
        return 1

    expected_families = {
        "acceptance": 29,
        "spec": 111,
        "stage": 9,
        "inventory-control": 5,
        "inventory": 1185,
    }
    for kind, expected in expected_families.items():
        if by_kind[kind] != expected:
            fail(f"Familie {kind}: erwartet {expected}, gefunden {by_kind[kind]}")
            return 1

    if by_kind["matrix"] != 360 or len(rows) != 1699:
        fail(f"Unerwartete Gesamtzahl: {len(rows)} Zeilen")
        return 1

    ms_prefix = Counter(row["id"].split("-", 1)[0] for row in matrix)
    if ms_prefix != Counter({"MS": 360}):
        fail("Matrix-IDs haben ein unerwartetes Präfix")
        return 1

    for row in rows:
        required = [
            "id",
            "title",
            "description",
            "module",
            "status",
            "tests",
            "test_result",
            "limitations",
        ]
        if any(not row[field].strip() for field in required):
            fail(f"{row['id']}: leeres Pflichtfeld")
            return 1
        if row["status"] not in ALLOWED_STATUSES:
            fail(f"{row['id']}: ungültiger Status {row['status']!r}")
            return 1
        modules = [part.strip() for part in row["module"].split(";") if part.strip()]
        if not modules or any(module not in FINAL_MODULES for module in modules):
            fail(f"{row['id']}: unbekanntes Modul in {row['module']!r}")
            return 1
        if row["kind"] == "matrix" and len(modules) != 1:
            fail(f"{row['id']}: Matrixfall muss genau ein Modul besitzen")
            return 1
        if row["status"] == "VERIFIED" and (
            not row["test_result"].strip() or "nicht ausgeführt" in row["test_result"]
        ):
            fail(f"{row['id']}: VERIFIED ohne dokumentierten Test")
            return 1

    if len(matrix) != 360:
        fail("Nicht alle Matrixfälle vorhanden")
        return 1

    print(f"Anforderungen gesamt: {len(rows)}")
    print(f"Matrixfälle: {len(matrix)} (MS-001 bis MS-360, je genau ein Modul)")
    print("Familien:", ", ".join(f"{kind}={count}" for kind, count in sorted(by_kind.items())))
    print("Status:", ", ".join(f"{status}={count}" for status, count in sorted(by_status.items())))
    print("Matrix-Modulverteilung:")
    for module, count in sorted(Counter(row["module"] for row in matrix).items()):
        print(f"  {module:22} {count:3}")

    if len(FINAL_MODULES) != 23:
        fail("Die finale Modulmenge wurde unerwartet verändert")
        return 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
