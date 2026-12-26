<div align="center">

<img src="resources/icon/velin.svg" width="116" alt="Vélin icon">

# Vélin

**Music notation that keeps out of your way.**

A fast, native score editor with its own sampled strings, winds, guitars, piano, harp and mallet instruments.<br>
Offline, no account, no telemetry. Free and open source.

[![Release](https://img.shields.io/github/v/release/SirCartaux/velin?style=flat-square&color=54b6ff&label=release)](https://github.com/SirCartaux/velin/releases/latest)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-3a3d42?style=flat-square)](LICENSE)
![Platform](https://img.shields.io/badge/macOS_14+-Apple_Silicon-3a3d42?style=flat-square&logo=apple)
![Rust](https://img.shields.io/badge/Rust-2024-3a3d42?style=flat-square&logo=rust)
![Qt](https://img.shields.io/badge/Qt_Quick-6.8-3a3d42?style=flat-square&logo=qt)

[**Download**](https://github.com/SirCartaux/velin/releases/latest) · [Features](#features) · [Shortcuts](#a-minute-at-the-keyboard) · [Build](#build-from-source) · [Deutsch](README.de.md)

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/score-dark.png">
  <img src="docs/images/score.png" alt="Vélin showing the opening bars of “September 2026”">
</picture>

<sub>The opening of “September 2026”, a work in progress by Henri Peters</sub>

</div>

## Why Vélin

Arranging is a stream of small decisions, and the editor should keep up with them. Press <kbd>N</kbd>, type notes, press <kbd>/</kbd> for anything you can name. Edit while the music plays and hear the change moments later. Drag what looks draggable. Undo everything.

## Features

<table>
<tr>
<td width="50%" valign="top">

### One menu for everything

<kbd>/</kbd> opens right below your selection. Type `rit 90`, `mf`, `7/8 2+2+3` or `Eb major` and press <kbd>⏎</kbd>. The first match is always selected, and the menu learns what you use most.

</td>
<td width="50%"><img src="docs/images/command-menu.png" alt="Command menu below a selected note"></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/ensemble.png" alt="Ensemble window with instrument catalogue"></td>
<td width="50%" valign="top">

### Any ensemble

More than 600 instruments with ranges, clefs and transpositions, searchable in German and English. Reorder by dragging, add tablature, extract parts that stay linked to the score.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Sounds that come with the app

Freely licensed recordings cover solo and section strings, woodwinds, brass, saxophones and guitars. This branch adds upright piano, harp, marimba, xylophone and glockenspiel. The player follows slurs, hairpins, pizzicato, tremolo and mutes. The mixer adds effects, SoundFonts and Audio Units.

</td>
<td width="50%"><img src="docs/images/mixer.png" alt="Mixer below the score"></td>
</tr>
</table>

**And also**

- **Guitar** – tablature with rhythm, chord symbols that sound with their real fingering, up to 48 voicings per chord, frets you can drag to another string
- **Live editing** – select, write, solo and change text during playback
- **Rhythm** – 1/64 notes, nested tuplets, changing and additive metres, swing, fermatas and drawn tempo curves
- **Engraving** – Bravura, up to four voices per staff, cross-staff beams, spacing you can pull by hand, dark paper
- **Accessibility** – music braille display and entry, high contrast, reduced motion, everything reachable by keyboard
- **Safety** – autosave journal, rotating backups, recovery after a crash

### Works with your files

| | Formats |
|---|---|
| **Open** | MuseScore 3 and later, MusicXML / MXL, MEI, MIDI, Guitar Pro 3–8, Power Tab, Capella, Overture, Band-in-a-Box, bagpipe `.bww`, MuseData |
| **Export** | PDF, SVG, PNG, WAV, FLAC, M4A, MP4, MusicXML / MXL, MIDI, MEI, MuseScore, music braille `.brf` |

After opening a foreign file, a short report names anything that could not be carried over. The original is never changed.

## Install

1. Download **`Velin-0.1.0-macos-arm64.zip`** from the [latest release](https://github.com/SirCartaux/velin/releases/latest) and unzip it.
2. Move **Vélin.app** to *Applications* and open it.
3. The app is not notarised by Apple yet, so macOS blocks the first start. Allow it under *System Settings → Privacy & Security → Open Anyway*.

Needs macOS 14 or later on Apple Silicon. The download is large, about 860 MB, because the recordings are included. The interface speaks German and English, switch under *Voreinstellungen → Sprache*.

## A minute at the keyboard

| Key | What it does |
|---|---|
| <kbd>N</kbd>, then <kbd>C</kbd> <kbd>D</kbd> <kbd>E</kbd> … | Write notes, <kbd>⇧</kbd> + letter builds a chord |
| <kbd>1</kbd> – <kbd>7</kbd>, <kbd>0</kbd>, <kbd>.</kbd> | Note value from 1/64 to whole, rest, dot |
| <kbd>/</kbd> | Do anything by name |
| <kbd>Space</kbd> | Play from the cursor, pause |
| <kbd>K</kbd> · <kbd>L</kbd> · <kbd>⌘T</kbd> | Chord symbol · lyrics · text |
| <kbd>⌘D</kbd> | Repeat the selection right after itself |
| Hold <kbd>S</kbd> and drag | Solo just those staves |
| <kbd>⌥⌘0</kbd> | See the whole score at once |

The complete reference is in [HANDBUCH.md](HANDBUCH.md) (German).

## Build from source

You need Xcode command line tools, Rustup, CMake 3.28 or later and Python 3. Rust and Qt are installed inside the project folder, the Qt download is about 4.8 GB.

```bash
git clone https://github.com/SirCartaux/velin.git
cd velin
./scripts/bootstrap-macos.sh
./scripts/check.sh
./scripts/build-release.sh
```

The sound libraries are not in the repository. The quickest way to get them is from the released app:

```bash
mkdir -p .tools/klang
cp /Applications/Vélin.app/Contents/Resources/*.bank .tools/klang/
```

You can also build them from the original recordings with the `fetch*.py` and `build*.py` scripts in [`scripts/strings`](scripts/strings). If your copy comes from 0.1.0, add the keys bank and rebuild the guitars for the corrected nylon samples. The build uses Python with NumPy, FFmpeg and `bsdtar`. Downloads happen only when you run a fetch script.

```bash
python3 scripts/strings/fetch_keys.py
python3 scripts/strings/build_keys.py
python3 scripts/strings/fetch_guitars.py
python3 scripts/strings/build_guitars.py
VELIN_STRINGS="$PWD/.tools/klang" cargo test -p velin-audio check_concert_guitar_and_keys -- --ignored
```

<details>
<summary><b>How it is put together</b></summary>

<br>

```mermaid
flowchart LR
    UI["Qt Quick interface"] --> F["C++20 facade"] --> ABI["Versioned C ABI"] --> E["Editor bridge"]
    E --> C["Commands and undo"] --> M["Score model"]
    E --> L["Layout and rendering"] --> M
    E --> P["Playback and audio"] --> M
    E --> X["Formats"] --> M
```

The core is a Rust workspace of 20 crates that also runs without a window. Musical time is an exact fraction, never a float. See [ARCHITECTURE.md](ARCHITECTURE.md) and [DECISIONS.md](DECISIONS.md), both in German.

</details>

## Status

Version 0.1.0 is the first public release and still early. Keep copies of important work.

- macOS on Apple Silicon only. Windows, Linux and VST3 are planned, not started.
- Choir, bass guitar and most percussion still use the sound bank built into macOS. Piano and upright piano share a sampled upright. The twelve-string guitar uses paired steel-string recordings.
- The English interface has not been proofread by a native speaker.
- Known gaps are listed in [KNOWN_ISSUES.md](KNOWN_ISSUES.md), every requirement and its test in [REQUIREMENTS.tsv](REQUIREMENTS.tsv).

Found something? [Open an issue](https://github.com/SirCartaux/velin/issues), ideally with a small score that shows it.

## Licence and credits

Vélin is free software under [GPL-3.0-or-later](LICENSE).

It stands on [Qt](https://www.qt.io), [Bravura](https://github.com/steinbergmedia/bravura), [Inter](https://rsms.me/inter/) and [Source Serif](https://github.com/adobe-fonts/source-serif). The sounds are built from recordings by [Versilian Studios](https://github.com/sgossner/VSCO-2-CE), the [University of Iowa Electronic Music Studios](https://theremin.music.uiowa.edu/MIS.html), [Karoryfer Samples](https://github.com/sfzinstruments/karoryfer.shinyguitar), [FreePats](https://freepats.zenvoid.org) and the Music Technology Group of UPF Barcelona ([MTG Solo Saxophones](https://github.com/sfzinstruments/MTG.SoloSax), CC BY 4.0). Details are in [THIRD_PARTY.md](THIRD_PARTY.md) and [resources/klang/LICENSE.txt](resources/klang/LICENSE.txt).

MuseScore, Guitar Pro and other product names belong to their owners. Vélin is an independent project. The music shown in the screenshots is not covered by the GPL, all rights remain with its composer.
