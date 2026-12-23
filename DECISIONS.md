# DECISIONS.md — Versionierte Beschlüsse und offene Entscheidungen

Stand: 2026-12-23

Dieses Protokoll hält getroffene und offene Entscheidungen fest. Jede Abweichung von der Spezifikation braucht einen Beschluss mit Datum, Kontext, Entscheidung, Folgen und einem neuen Test. Es gibt keine stillen Annahmen.

Format:

- ID, Datum, Status (`ACCEPTED`, `OPEN`, `REJECTED`, `SUPERSEDED`),
- Kontext und betroffene Anforderungs-IDs,
- Entscheidung,
- Folgen und Nachweise,
- bei Abweichung: Begründung, kleinster reproduzierbarer Fall und Test.

## 1. Getroffene Beschlüsse

### DEC-0001 — Verbindliche Spezifikationsquelle und Baseline

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: Übergabepaket, A02, P0.
- Entscheidung: Die Spezifikation liegt direkt im Projektwurzelverzeichnis, nicht in einem Unterordner `specification`. Maßgeblich sind `Velin-Bauplan.md` einschließlich Matrix und Inventar sowie `Velin-Pruefmatrix.tsv`, `Inventar.tsv`, die drei Referenzbilder und die Startdatei. Die Einzelkapitel sind Lesefassungen. Die Spezifikationsdateien werden als unveränderte Baseline versioniert.
- Festgestellte SHA-256-Werte:

| Datei | SHA-256 |
|---|---|
| `Velin-Bauplan.pdf` | `f735149d902f05e7e962eef59f2f31c52ad36b867e70a085d3530b50b869bb10` |
| `Velin-Bauplan.md` | `989e0be89a4e8a31a9e58052b94f1b0a615a686331952e22387d7c1ba4d32eb1` |
| `Velin-Pruefmatrix.tsv` | `8ef389cfdf90aa888c420ec4b26c72bd73c56ab0f7a3cca04e082d483eb6d832` |
| `Inventar.tsv` | `47dfb3454f86b1afc25a86827f567b19008e75fd5f943a41024b5ea71bc1223f` |
| `00-Start.md` | `41f6c7318227a236bdae34626ab118d98ae7c40fa957dac28c3719b629d68880` |
| `V01.png` | `549acbb1c46b9cbcc7836d0dc221e59603fcbce82dd0600dc1c353df3081b21a` |
| `V02.png` | `97175dacc2ffe5b4b6c6930ff884e9841a7ed7ec0c4d60bde85a41d4669c1cd5` |
| `V03.png` | `e90f2b9b8bd033a2794c3e50783a3591e49e6faadbc4e766a1690ff65ac16d73` |

- Folgen: Keine Umbenennung oder Bereinigung der Spezifikationsdateien. `AGENTS.md`, `ARCHITECTURE.md` und `REQUIREMENTS.tsv` verweisen auf die Dateien an ihrem tatsächlichen Ort.

### DEC-0002 — Erster Auftrag endet beim Projektgedächtnis

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: Direkter Auftrag; P04.
- Entscheidung: In dieser Sitzung entstehen ausschließlich Spezifikationsprüfung und dauerhafte Projektdateien. Es wird keine Anwendung, keine Crate, kein Qt-Projekt und kein Produkttest-Harnisch angelegt. Die P0-Stufe bleibt bis zur Erledigung ihrer eigentlichen Artefakte `IN_PROGRESS`.
- Folgen: Softwareimplementierung, Build und Produktmessungen beginnen erst nach ausdrücklicher späterer Beauftragung. Die Vorarbeiten sind in `DEVELOPMENT_STATUS.md` und `SESSION_HANDOFF.md` dokumentiert.

### DEC-0003 — Technologiestack bleibt unverändert

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A03, P01.
- Entscheidung: Rust 2024 für den Kern, Qt 6.8/Qt Quick für die native Oberfläche, kleine C++20-Brücke über versionierte C-Schnittstelle. Keine Weblaufzeit, kein Electron, keine browserbasierte Oberfläche. Die Abweichung wäre nur mit dokumentierter zwingender technischer Begründung und versioniertem Beschluss zulässig; ein solcher liegt nicht vor.
- Folgen: Jede spätere Bauentscheidung muss innerhalb dieser Grenzen liegen.

### DEC-0004 — Struktur des Anforderungsregisters

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A02, R02, R04; Projektauftrag.
- Entscheidung: `REQUIREMENTS.tsv` verwendet die Spalten `id`, `title`, `description`, `module`, `status`, `tests`, `test_result`, `limitations`, `source`, `spec_ref`, `kind`. Es enthält:
  - 360 Matrixfälle `MS-001`–`MS-360`,
  - 15 Fälle `NT01`–`NT15` und 14 Fälle `W10.01`–`W10.14`,
  - 111 abgeleitete Spezifikationsanforderungen `REQ-*`,
  - 9 Stufengates `STAGE-P0`–`STAGE-P8`,
  - 5 Abdeckungsanforderungen `INV-COV-*`,
  - 1.185 einzelne Inventareinträge `INV-*`.

  Damit umfasst das Register 1.699 Zeilen und jede der 1.185 Inventarkennungen ist einzeln nachverfolgbar. Die Beschreibungen der abgeleiteten Anforderungen sind Zuordnungs- und Prüfanker; der verbindliche Detailtext bleibt die angegebene Spezifikationsstelle.
- Folgen: Neue offizielle Fälle erhalten nach R02 die nächste freie Matrixnummer. Inventarkennungen werden nicht gelöscht, sondern bei Bedarf als entfallen/ersetzt markiert.

### DEC-0005 — Status, Tests und Evidenz

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A02, R03; Projektauftrag.
- Entscheidung: Entwicklungsstatus sind ausschließlich `OPEN`, `IN_PROGRESS`, `IMPLEMENTED`, `VERIFIED`, `BLOCKED`. `VERIFIED` verlangt einen tatsächlich ausgeführten, nachgewiesenen Test. Geplante Testfälle tragen `VT-*` bzw. `GATE-P*` und sind noch keine ausgeführten Tests. Das Register wird nicht zur Dokumentation von Erfolgen verwendet, die nicht belegt sind.
- Folgen: Zum Stand dieses Beschlusses sind 1.698 Zeilen `OPEN`, eine Zeile (`STAGE-P0`) ist `IN_PROGRESS`; es gibt keine Zeile mit `IMPLEMENTED` oder `VERIFIED`. Die Spezifikationskonsistenzprüfungen sind separate Vorprüfungen und begründen keine Produktverifikation.

### DEC-0006 — Vorläufige logische Modulgrenzen

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: P01; P0-Zuordnung.
- Entscheidung: Für das Register werden 22 logische Module verwendet: `accessibility`, `audio`, `bridge`, `cli`, `command-core`, `document-core`, `exchange`, `export`, `extensions`, `external`, `help`, `instruments`, `layout`, `notation`, `persistence`, `playback`, `qa`, `release`, `renderer`, `session`, `tuning`, `ui`. Die Zuordnung der einzelnen Anforderungen ist vorläufig, insbesondere bei bereichsweiten Matrixfällen. Endgültige Crate-/Projektstruktur, Oberflächenpfad, Kernoperation, Testdatei und Verantwortlichkeit werden in P0 festgelegt.
- Folgen: Keine Modulgrenze gilt als endgültige Codeorganisation, solange P0 nicht abgeschlossen ist.

### DEC-0007 — Lokale Git-Baseline, kein Remote

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: Projektauftrag „Versionsverwaltung ausschließlich lokal“.
- Entscheidung: Das Projekt wird lokal als Git-Repository mit einer unveränderten Spezifikationsbasis und den Projektgedächtnisdateien initialisiert. Es wird kein Remote angelegt, nichts veröffentlicht und nichts gepusht.
- Folgen: Die Baseline ist lokal nachvollziehbar. Künftige Arbeitspakete werden nach bestandenen Prüfungen in getrennten Commits gesichert.

### DEC-0008 — Inventar ist Prüfumfang, keine automatische Produktanforderung

- Datum: 2026-12-23
- Status: `ACCEPTED`
- Kontext: A03, R04.
- Entscheidung: Die 1.185 Inventareinträge werden einzeln nachverfolgt, aber nicht pauschal als fertige Produktfunktionen deklariert. Instrumente, Vorlagen, Aktionen, Handbuchseiten und Stimmungen werden in P0 klassifiziert. Aktionen können nach A03 mit Begründung aus der Benutzerabnahme entfernt werden; Handbuchseiten können reine Informationsseiten sein; Instrumente mit identischen Daten dürfen denselben Datensatz nutzen, müssen aber einzeln auflösbar bleiben.
- Folgen: Jeder Inventareintrag hat einen eigenen Eintrag und einen geplanten Nachweis; daraus folgt nicht automatisch, dass jede Kennung ein eigenes sichtbares Bedienelement erhält.

## 2. Offene Entscheidungen

Diese Entscheidungen sind ausdrücklich **nicht** getroffen. Eine Umsetzung darf sie nicht durch eine stille Annahme vorwegnehmen.

| ID | Thema | Betroffene Bereiche | Warum offen | Nächster Prüfschritt |
|---|---|---|---|---|
| OPEN-001 | Crate-/Target-Struktur und Build-Werkzeuge | P01, P0.4 | Spezifikation verlangt Rust 2024, Qt 6.8, C++20, nennt aber keine Projektstruktur. | P0.4: Toolchain- und Build-Vorschlag mit Mess-/Wartbarkeitsgründen vorlegen; danach versionieren. |
| OPEN-002 | C-ABI-Vertrag und Versionierung | P01, P02 | Signaturen, Fehlercodes, Lebensdauer, Threading und Datenübergabe sind zu entwerfen. | P0.7: ABI-Schema mit Minimal-/Vollbeispiel und Konformitätstest. |
| OPEN-003 | Qt-Quick-Rendererintegration und Textshaping | P01, P02, L01–L04 | Die Spezifikation nennt Szenengraph, Glyphenatlas und Pfade, nicht die konkrete Einbindung. | P0.4/P0.7: Vergleich mit C-ABI-Grenzen, Renderthread-Regeln und CPU-Referenzweg. |
| OPEN-004 | Konkrete Audio-Backends und Gerätemodell | W08, W09, P03 | Zielplattformen sind benannt, konkrete Backends/Lizenzen noch nicht. | P0.5: Plattform-Backends, Latenz- und Geräteausfallkonzept prüfen. |
| OPEN-005 | VST3-SDK, Hilfsprozessmodell und Zustandssicherung | W07, W09, P01 | SDK-Lizenz, Scans, Latenzausgleich und Ersatzverhalten sind detailliert zu entwerfen. | P0.5: rechtliche und technische Machbarkeit dokumentieren. |
| OPEN-006 | Fontdateien, Lizenzen und Packaging | U01, V04, A01 | Die Soll-Prüfsummen sind bekannt, die beschafften Dateien nicht. | P0.4: Dateien beschaffen, SHA-256 prüfen, Lizenzen beilegen; fehlende Dateien blockieren. |
| OPEN-007 | Referenz- und Altformat-Testkorpora | X02, MS-282–MS-301, MS-314–MS-316 | Die Spezifikation nennt Formate und Beispielinhalte, nicht die konkreten Dateien. | P0.5/P0.8: lizenzierte Dateien mit Erwartungswerten und Prüfsummen anlegen. |
| OPEN-008 | Feld- und Befehlsregister: Schema und Codegenerierung | X01, P01, P0.7 | Die Pflichtinhalte sind beschrieben; Darstellung und Werkzeuge sind offen. | P0.7: Schema, Beispiele und Roundtrip-/Validierungstests festlegen. |
| OPEN-009 | Testorchestrierung und Nachweisablage | R03, P0.9, P7 | Lokale Prüfung ist vorgegeben; konkrete Läufe, Berichte und Plattformkopplung sind offen. | P0.9: Testfall→Datei→Kommando→Nachweis→Verantwortlichkeit vollständig abbilden. |
| OPEN-010 | Triage auffälliger Inventarkennungen | A03, R04 | Das Inventar enthält z. B. die Kennung `a-bass-clarinet-bass-clef)` mit schließender Klammer sowie interne Aktionen und Informationsseiten. Ob es sich um Quellartefakte, gültige Varianten oder zu entfernende Einträge handelt, muss gegen den festgelegten Referenzstand geprüft werden. | P0.6: Referenzquelle mit SHA-256 prüfen, Abweichungen dokumentieren, nicht raten. |
| OPEN-011 | Sitzungs-/Einstellungsablage pro Plattform und Gerät | X01, B05, U03 | Lokale Speicherung ist gefordert; Ort und Format sind zu bestimmen. | P0.7: Konzept ohne Musikduplizierung und ohne Dokumentengeheimnisse. |
| OPEN-012 | Paketierung und Update-Rückhaltung | A01, P8 | Offline-Installation ist gefordert; Update-Mechanismus und Distributionsform sind nicht spezifiziert. | P8-Vorbereitung: nichts implementieren, was Anmeldung, Netzwerkstart oder automatische Updates vorwegnimmt. |

## 3. Umgang mit Widersprüchen

1. Widerspruch an der engsten zuständigen Spezifikationsstelle feststellen.
2. Betroffene IDs und kleinste reproduzierbare Handlung notieren.
3. Keine stillschweigende Auslegung; betroffene Freigabe sperren.
4. Wenn eine Fortsetzung ohne Entscheidung zulässig ist, unabhängige Bereiche weiterführen.
5. Beschluss hier mit Datum, Status, Folgen und neuem Test erfassen.
6. Erst danach Implementierung und Testfall anpassen.

Ein Beschluss darf keine Spezifikationsregel verstecken. Er muss die Abweichung ausdrücklich benennen und begründen.
