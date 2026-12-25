#!/usr/bin/env python3
"""Prüft die Lizenzen der aufgelösten Cargo-Abhängigkeiten.

Die Prüfung ist absichtlich auf eine kleine, reviewte Allowlist begrenzt.
Eine neue Lizenz oder eine unbekannte Ausdrucksform muss bewusst geprüft und
hier aufgenommen werden. Build-Werkzeuge und Qt werden separat in
THIRD_PARTY.md bewertet.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
ALLOWED_EXPRESSIONS = {
    "MIT OR Apache-2.0",
    "MIT/Apache-2.0",
    "MIT",
    "Unlicense OR MIT",
    # ogg: Behälter der Aufnahmen in SF3-Dateien, mit GPL-3.0 vereinbar.
    "BSD-3-Clause",
    "(MIT OR Apache-2.0) AND Unicode-3.0",
    # r-efi: zielabhängige Transitivität von getrandom; die MIT-/Apache-Option
    # ist mit GPL-3.0-or-later vereinbar.
    "MIT OR Apache-2.0 OR LGPL-2.1-or-later",
    # ZIP-/Deflate-Kette für das native .velin-Paket (Etappe 3). Alle
    # Ausdrucksformen bieten mindestens eine GPL-kompatible Option.
    "Apache-2.0 OR MIT",
    "0BSD OR MIT OR Apache-2.0",
    "MIT OR Zlib OR Apache-2.0",
    "Zlib OR Apache-2.0 OR MIT",
}
EXPECTED_WORKSPACE_LICENSE = "GPL-3.0-or-later"


def cargo_environment() -> dict[str, str]:
    environment = os.environ.copy()
    local_rustup = ROOT / ".tools" / "rustup"
    local_cargo = ROOT / ".tools" / "cargo"
    if local_rustup.is_dir():
        environment["RUSTUP_HOME"] = str(local_rustup)
        environment["CARGO_HOME"] = str(local_cargo)
    return environment


def main() -> int:
    result = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=ROOT,
        env=cargo_environment(),
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        print(result.stderr, file=sys.stderr)
        return result.returncode

    metadata = json.loads(result.stdout)
    members = set(metadata["workspace_members"])
    packages = metadata["packages"]

    workspace_packages = [package for package in packages if package["id"] in members]
    external_packages = [package for package in packages if package["id"] not in members]

    failed = False
    print("Workspace-Pakete:")
    for package in sorted(workspace_packages, key=lambda item: item["name"]):
        license_expression = (package.get("license") or "").strip()
        status = "OK" if license_expression == EXPECTED_WORKSPACE_LICENSE else "FEHLER"
        print(f"  {status:6} {package['name']:22} {package['version']:9} {license_expression}")
        if status != "OK":
            failed = True

    print("\nExterne Cargo-Abhängigkeiten:")
    for package in sorted(external_packages, key=lambda item: (item["name"], item["version"])):
        license_expression = (package.get("license") or "").strip()
        status = "OK" if license_expression in ALLOWED_EXPRESSIONS else "FEHLER"
        print(
            f"  {status:6} {package['name']:22} {package['version']:9} "
            f"{license_expression or '<fehlt>'}"
        )
        if status != "OK":
            failed = True

    if failed:
        print(
            "\nLizenzprüfung fehlgeschlagen. Unbekannte Ausdrücke bewusst prüfen "
            "und die Allowlist in scripts/audit-licenses.py aktualisieren.",
            file=sys.stderr,
        )
        return 1

    print(
        f"\n{len(workspace_packages)} Workspace-Pakete, "
        f"{len(external_packages)} externe Pakete: zulässige Lizenzen."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
