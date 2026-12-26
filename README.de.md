<div align="center">

<img src="resources/icon/velin.svg" width="116" alt="Vélin icon">

# Vélin

**Notensatz, der dir nicht im Weg steht.**

Ein schneller, nativer Noteneditor mit eigenen Streichern, Bläsern, Gitarren, Klavier, Harfe und Stabspielen.<br>
Offline, ohne Konto, ohne Telemetrie. Frei und quelloffen.

[![Release](https://img.shields.io/github/v/release/SirCartaux/velin?style=flat-square&color=54b6ff&label=release)](https://github.com/SirCartaux/velin/releases/latest)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-3a3d42?style=flat-square)](LICENSE)
![Platform](https://img.shields.io/badge/macOS_14+-Apple_Silicon-3a3d42?style=flat-square&logo=apple)
![Rust](https://img.shields.io/badge/Rust-2024-3a3d42?style=flat-square&logo=rust)
![Qt](https://img.shields.io/badge/Qt_Quick-6.8-3a3d42?style=flat-square&logo=qt)

[**Download**](https://github.com/SirCartaux/velin/releases/latest) · [Funktionen](#funktionen) · [Tasten](#eine-minute-an-der-tastatur) · [Bauen](#selbst-bauen) · [English](README.md)

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/score-dark.png">
  <img src="docs/images/score.png" alt="Vélin mit den ersten Takten von „September 2026“">
</picture>

<sub>Der Anfang von „September 2026“, einem Stück in Arbeit von Henri Peters</sub>

</div>

## Warum Vélin

Arrangieren besteht aus vielen kleinen Entscheidungen, und der Editor soll dabei mithalten. <kbd>N</kbd> drücken, Töne tippen, mit <kbd>/</kbd> alles aufrufen, was einen Namen hat. Während der Wiedergabe weiterschreiben und die Änderung kurz darauf hören. Ziehen, was beweglich aussieht. Alles lässt sich zurücknehmen.

## Funktionen

<table>
<tr>
<td width="50%" valign="top">

### Ein Menü für alles

<kbd>/</kbd> öffnet sich direkt unter der Auswahl. `rit 90`, `mf`, `7/8 2+2+3` oder `Es-Dur` tippen und <kbd>⏎</kbd> drücken. Der erste Treffer ist immer gewählt, und das Menü merkt sich, was du oft brauchst.

</td>
<td width="50%"><img src="docs/images/command-menu.png" alt="Befehlsmenü unter einer gewählten Note"></td>
</tr>
<tr>
<td width="50%"><img src="docs/images/ensemble.png" alt="Fenster Besetzung mit Instrumentenkatalog"></td>
<td width="50%" valign="top">

### Jede Besetzung

Über 600 Instrumente mit Umfang, Schlüssel und Transposition, auf Deutsch und Englisch zu finden. Durch Ziehen ordnen, Tabulatur ergänzen, Auszüge öffnen, die mit der Partitur verbunden bleiben.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Klang ist dabei

Streicher solistisch und als Gruppe, Holz, Blech, Saxophone, Gitarren, Pianino, Harfe, Marimba, Xylofon und Glockenspiel, gebaut aus frei lizenzierten Aufnahmen. Bögen, Gabeln, Pizzicato, Tremolo und Dämpfer werden gespielt und nicht nur gedruckt. Der Mischer nimmt Effekte, einen Limiter für die Summe, SoundFonts und Audio Units auf.

</td>
<td width="50%"><img src="docs/images/mixer.png" alt="Mischer unter der Partitur"></td>
</tr>
</table>

**Außerdem**

- **Gitarre** – Tabulatur mit Rhythmus, Akkordsymbole, die mit ihrem echten Griff klingen, bis zu 48 Griffe je Akkord, Bundzahlen auf andere Saiten ziehen
- **Bearbeiten beim Hören** – auswählen, schreiben, Solo und Text während der Wiedergabe
- **Rhythmus** – Vierundsechzigstel, verschachtelte Teilungen, wechselnde und additive Taktarten, Swing, Fermaten und gezeichnete Tempokurven
- **Notenbild** – Bravura, bis zu vier Stimmen je Zeile, Balken über Zeilen hinweg, Abstände von Hand ziehen, dunkles Papier
- **Barrierefreiheit** – Musikbraille lesen und schreiben, hoher Kontrast, abschaltbare Bewegung, alles über die Tastatur erreichbar
- **Sicherheit** – laufendes Journal, rotierende Sicherungen, Wiederherstellung nach einem Absturz

### Versteht deine Dateien

| | Formate |
|---|---|
| **Öffnen** | MuseScore ab 3, MusicXML / MXL, MEI, MIDI, Guitar Pro 3–8, Power Tab, Capella, Overture, Band-in-a-Box, Bagpipe `.bww`, MuseData |
| **Export** | PDF, SVG, PNG, WAV, FLAC, M4A, MP4, MusicXML / MXL, MIDI, MEI, MuseScore, Musikbraille `.brf` |

Nach dem Öffnen einer fremden Datei nennt ein kurzer Bericht, was nicht übernommen wurde. Das Original bleibt unverändert.

## Installieren

1. **`Velin-0.2.0-macos-arm64.zip`** aus dem [neuesten Release](https://github.com/SirCartaux/velin/releases/latest) laden und entpacken.
2. **Vélin.app** nach *Programme* ziehen und öffnen.
3. Die App ist noch nicht von Apple beglaubigt, deshalb blockiert macOS den ersten Start. Unter *Systemeinstellungen → Datenschutz & Sicherheit → Dennoch öffnen* freigeben.

Nötig ist macOS 14 oder neuer auf Apple Silicon. Der Download ist mit rund 880 MB groß, weil die Aufnahmen dabei sind.

## Eine Minute an der Tastatur

| Taste | Wirkung |
|---|---|
| <kbd>N</kbd>, dann <kbd>C</kbd> <kbd>D</kbd> <kbd>E</kbd> … | Noten schreiben, <kbd>⇧</kbd> + Tonname ergänzt einen Akkord |
| <kbd>1</kbd> – <kbd>7</kbd>, <kbd>0</kbd>, <kbd>.</kbd> | Notenwert von Vierundsechzigstel bis Ganze, Pause, Punkt |
| <kbd>/</kbd> | Alles beim Namen rufen |
| <kbd>Leertaste</kbd> | Ab Cursor spielen, pausieren |
| <kbd>K</kbd> · <kbd>L</kbd> · <kbd>⌘T</kbd> | Akkordsymbol · Liedtext · Text |
| <kbd>⌘D</kbd> | Auswahl direkt dahinter wiederholen |
| <kbd>S</kbd> halten und ziehen | Nur diese Zeilen hören |
| <kbd>⌥⌘0</kbd> | Die ganze Partitur auf einen Blick |

Alle Bedienwege stehen im [Handbuch](HANDBUCH.md).

## Selbst bauen

Nötig sind die Xcode-Befehlszeilenwerkzeuge, Rustup, CMake ab 3.28 und Python 3. Rust und Qt landen im Projektordner, der Qt-Download umfasst rund 4,8 GB.

```bash
git clone https://github.com/SirCartaux/velin.git
cd velin
./scripts/bootstrap-macos.sh
./scripts/check.sh
./scripts/build-release.sh
```

Die Klangbibliotheken liegen nicht im Repository. Am schnellsten kommen sie aus der fertigen App:

```bash
mkdir -p .tools/klang
cp /Applications/Vélin.app/Contents/Resources/*.bank .tools/klang/
```

Aus den ursprünglichen Aufnahmen bauen sie die Skripte `fetch*.py` und `build*.py` in [`scripts/strings`](scripts/strings).

Der Kern ist ein Rust-Workspace aus 20 Crates und läuft auch ohne Fenster, die Oberfläche ist Qt Quick. Mehr dazu in [ARCHITECTURE.md](ARCHITECTURE.md) und [DECISIONS.md](DECISIONS.md).

## Stand

Version 0.2.0 ist noch früh. Von wichtigen Arbeiten lieber Kopien behalten.

- Nur macOS auf Apple Silicon. Windows, Linux und VST3 sind geplant, aber nicht begonnen.
- Chor, E-Bass und das meiste Schlagwerk nutzen noch die Klangbank von macOS. Klavier und Pianino teilen sich ein aufgenommenes Pianino.
- Die englische Oberfläche hat noch niemand mit Englisch als Muttersprache gelesen.
- Bekannte Lücken stehen in [KNOWN_ISSUES.md](KNOWN_ISSUES.md), jede Anforderung mit ihrem Test in [REQUIREMENTS.tsv](REQUIREMENTS.tsv).

Etwas gefunden? [Melde es hier](https://github.com/SirCartaux/velin/issues), am besten mit einer kleinen Partitur, die es zeigt.

## Lizenz und Dank

Vélin ist freie Software unter [GPL-3.0-or-later](LICENSE).

Es baut auf [Qt](https://www.qt.io), [Bravura](https://github.com/steinbergmedia/bravura), [Inter](https://rsms.me/inter/) und [Source Serif](https://github.com/adobe-fonts/source-serif). Die Klänge entstanden aus Aufnahmen von [Versilian Studios](https://github.com/sgossner/VSCO-2-CE), den [University of Iowa Electronic Music Studios](https://theremin.music.uiowa.edu/MIS.html), [Karoryfer Samples](https://github.com/sfzinstruments/karoryfer.shinyguitar), [FreePats](https://freepats.zenvoid.org) und der Music Technology Group der UPF Barcelona ([MTG Solo Saxophones](https://github.com/sfzinstruments/MTG.SoloSax), CC BY 4.0). Einzelheiten stehen in [THIRD_PARTY.md](THIRD_PARTY.md) und [resources/klang/LICENSE.txt](resources/klang/LICENSE.txt).

MuseScore, Guitar Pro und andere Produktnamen gehören ihren Inhabern. Vélin ist ein unabhängiges Projekt. Die Musik in den Bildern steht nicht unter der GPL, alle Rechte bleiben bei der Person, die sie geschrieben hat.
