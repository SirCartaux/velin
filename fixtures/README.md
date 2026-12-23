# P03-Testdaten

Dieser Ordner enthält den geprüften Nachweis über die reproduzierbaren
S-, M- und L-Belastungsszenarien aus P03. Die erzeugten Dateien selbst liegen
unter `fixtures/generated/` und sind nicht versioniert; sie können jederzeit
mit dem Generator neu erzeugt werden.

Die verbindliche Zusammenfassung ist [P03_MANIFEST.tsv](P03_MANIFEST.tsv).

## Erzeugung

```bash
./scripts/generate-fixtures.sh
```

Das Werkzeug `velin-fixturegen` stammt aus `crates/velin-testkit` und ist ein
Testwerkzeug, keine Produktkomponente. Es schreibt je Profil:

- `p03-<profil>.events.tsv` — alle Tonereignisse in kanonischer Reihenfolge,
- `p03-<profil>.manifest.json` — Metadaten, Zählungen, Anmerkungen und
  SHA-256 der Ereignisdatei,
- optional eine zusammenfassende TSV mit beiden SHA-256-Werten.

## Kennzahlen

| Profil | Zeilen | Takte | Auszüge | Tonereignisse | Gabeln | Bindebögen | Probenzeichen |
|---|---:|---:|---:|---:|---:|---:|---:|
| S | 2 | 32 | 2 | 576 | 8 | 8 | 4 |
| M | 16 | 256 | 16 | 36.864 | 512 | 512 | 32 |
| L | 48 | 1024 | 48 | 442.368 | 6.144 | 6.144 | 128 |

Die Zahlen sind aus den P03-Parametern berechnet und werden zusätzlich im
automatisierten Test gegen die Spezifikation geprüft.

## Format `velin.p03-fixture/1`

Die Ereignis-TSV hat die Spalten:

```text
ordinal	staff	measure	voice	offset	duration	written_de	midi
```

- `staff` und `measure` sind 1-basiert,
- `offset` und `duration` sind gekürzte rationale Zahlen in ganzen Noten,
- `written_de` nutzt die deutsche Schreibweise (`H3` für MIDI 59),
- die Sortierung ist Zeile, Takt, Stimme 1 (acht Achtel), dann gegebenenfalls
  Stimme 2 (vier Viertel C3).

Die Testkit-Konventionen, die P03 offen lässt, sind im Manifest ausdrücklich
vermerkt:

- Viertel = 120 und C-Dur als Fixture-Vorgaben,
- Probenzeichen in den Takten 1, 9, 17, … mit den Namen A, B, …, Z, AA, …,
- Gabeln und Bindebögen in den Takten 8, 16, 24, …,
- der Bindebogen umspannt jeweils den ganzen Takt.

Das Manifest enthält außerdem die vollständigen Gabel-, Bogen- und
Probenzeichenlisten. Es ist deterministisch und enthält keine Zeitstempel.

## Abgrenzung zum Produktformat

**Dies ist noch kein `.velin`-Produktformat.** P03 verlangt später native
Dateien; der native Writer muss zuerst den Feldvertrag nach X01 einfrieren.
Die Crate `velin-testkit` trennt die P03-Erzeugungslogik deshalb bewusst von
`velin-format`. Der Inhalt ist reproduzierbar und kann in einer späteren
Etappe ohne Änderung der Szenariodefinition in native Dateien überführt werden.

Die Integrationstests in `crates/velin-testkit/tests` vergleichen die
Erzeugung aller drei Profile byteweise mit [P03_MANIFEST.tsv](P03_MANIFEST.tsv).
`scripts/reproducibility-check.sh` erzeugt zusätzlich zwei unabhängige
Generatorläufe und vergleicht sämtliche Dateien.
