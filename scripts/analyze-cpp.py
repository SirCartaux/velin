#!/usr/bin/env python3
"""Führt den Clang-Static-Analyzer auf den eigenen C++-Übersetzungseinheiten aus."""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys


def parse_arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--build-dir",
        type=Path,
        default=Path("build/macos-debug"),
        help="CMake-Buildordner mit compile_commands.json",
    )
    return parser.parse_args()


def analyzer_command(entry: dict[str, str], compiler: str) -> list[str]:
    original = shlex.split(entry["command"])
    arguments: list[str] = []
    index = 1
    while index < len(original):
        argument = original[index]
        if argument == "-o":
            index += 2
            continue
        if argument.startswith("-o") and len(argument) > 2:
            index += 1
            continue
        if argument == "-c":
            index += 1
            continue
        arguments.append(argument)
        index += 1

    return [
        compiler,
        "--analyze",
        "-Xanalyzer",
        "-analyzer-output=text",
        "-o",
        "/dev/null",
        *arguments,
    ]


def main() -> int:
    arguments = parse_arguments()
    root = Path(__file__).resolve().parent.parent
    build_dir = (root / arguments.build_dir).resolve()
    database_path = build_dir / "compile_commands.json"
    if not database_path.is_file():
        print(
            f"{database_path} fehlt. Zuerst über CMake konfigurieren.",
            file=sys.stderr,
        )
        return 2

    compiler = shutil.which("clang++")
    if compiler is None:
        candidate = Path("/usr/bin/clang++")
        if not candidate.is_file():
            print("clang++ wurde nicht gefunden.", file=sys.stderr)
            return 2
        compiler = str(candidate)

    sources = [
        (root / "apps" / "velin-desktop" / "src").resolve(),
        (root / "tests").resolve(),
    ]
    database = json.loads(database_path.read_text(encoding="utf-8"))
    entries = [
        entry
        for entry in database
        if Path(entry["file"]).resolve().is_relative_to(sources[0])
        or Path(entry["file"]).resolve().is_relative_to(sources[1])
    ]

    if not entries:
        print("Keine eigenen C++-Quellen in der Compile-Datenbank gefunden.", file=sys.stderr)
        return 2

    def analyze(entry: dict[str, str]) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            analyzer_command(entry, compiler),
            cwd=entry["directory"],
            capture_output=True,
            text=True,
            check=False,
        )

    # Mehrere Dateien zugleich, die Ausgabe bleibt in fester Reihenfolge.
    failed = False
    entries.sort(key=lambda item: item["file"])
    with ThreadPoolExecutor(max_workers=min(4, os.cpu_count() or 1)) as pool:
        results = list(pool.map(analyze, entries))
    for entry, result in zip(entries, results):
        print(f"Analysiert {Path(entry['file']).relative_to(root)}")
        if result.stdout:
            print(result.stdout, end="")
        if result.stderr:
            print(result.stderr, end="", file=sys.stderr)
        if result.returncode != 0:
            failed = True

    if failed:
        print("C++-Static-Analyzer meldet Befunde.", file=sys.stderr)
        return 1
    print("C++-Static-Analyzer ohne Befunde.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
