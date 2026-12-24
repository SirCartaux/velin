# AGENTS.md — Dauerhafte Arbeitsanweisung für Vélin

- Stand: 2026-12-23
- Projektphase: **P0 · Vertrag in Arbeit**.
- Entwicklungsstand: **Etappe 2 · Musikalisches Datenmodell umgesetzt (D01 vollständig, D02-Modellkern; abgeschlossen)**; **Etappe 3 · Bearbeitung und Speicherung in Bearbeitung** (Befehlssitzung, Undo/Redo, erstes natives `.velin`-Format, Sicherung und Journal vorhanden; D03–D05 und X01 noch nicht vollständig).

> **Arbeitsweise seit 24. Dezember 2026:** Abweichungen von Reihenfolge und Dokumentationspflichten sind vom Nutzer erlaubt, wenn sie erheblich schneller zum Bauplan führen (DEC-0032). Aktueller Stand und nächster Schritt stehen im ersten Abschnitt von `SESSION_HANDOFF.md`.

## Kurzaufträge für DeepSeek und andere Coding-Agenten

Bei „Etappe N“, „Weiter mit Etappe N“ oder „Prüfe Etappe N“ lies zuerst [Prompts/README.md](Prompts/README.md). Wähle dort den passenden Prompt für die Zahl 1 bis 16 und führe ihn gemäß dem aktuellen Nutzerauftrag aus. Führende Nullen sind optional. „Weiter“ ohne Nummer verwendet [Fortsetzung](Prompts/Fortsetzung.md). Bei einer Prüfung gilt [Qualitätsprüfung](Prompts/Qualitaetspruefung.md). Eine Frage zu einer Etappe ist kein Umsetzungsauftrag.

Ein ausdrücklich erteilter Etappenauftrag ist der in Abschnitt 2 vorgesehene Folgeauftrag für diesen Umfang. Die ursprüngliche P0-Phasenbeschreibung in der Kopfzeile und den Abschnitten 2 und 11 dokumentiert den damaligen Stand. Prüfe bei jedem Einstieg die aktuelle Übergabe, das Register, den tatsächlichen Arbeitsbaum und die Testnachweise. Bewahre laufende Änderungen und setze das Projektgedächtnis niemals zurück. Die 16 Etappennummern sind von den Freigabestufen P0 bis P8 zu unterscheiden. Die fachlichen Bedingungen aus A02 und P04 bleiben gültig.

## 1. Zweck und Geltung

Diese Datei ist die dauerhafte Arbeitsanweisung für jede weitere Entwicklung, Prüfung, Dokumentation und Automatisierung im Repository Vélin. Sie bindet Menschen, KI-Agenten und Werkzeuge gleichermaßen. Sie ersetzt nicht die Produktspezifikation.

Verbindliche Quellen in dieser Rangfolge:

1. `Velin-Bauplan.md` ist der vollständige verbindliche Bauauftrag einschließlich Fachkapiteln, Matrix und Inventar. Die Einzelkapitel in `Kapitel/` sind nur Lesefassungen; bei gleichem Inhalt hat `Velin-Bauplan.md` Vorrang.
2. `Velin-Pruefmatrix.tsv` (360 Fälle, Spalten `ID`, `Bereich`, `Funktion`, `Soll-Test`, `Quelle`, `Typ`) und `Inventar.tsv` (1185 Einträge) sind verbindliche Prüf- und Referenzdaten. Ihre IDs sind dauerhaft.
3. Die visuellen Referenzen `V01.png`, `V02.png`, `V03.png` sowie `Velin-Bauplan.pdf` veranschaulichen den Sollzustand. Numerische Sollwerte und Testdaten gehen Illustrationen vor.
4. `00-Start.md` ist eine Übergabe- und Orientierungshilfe.

Bei Konflikten gilt die Rangfolge aus A02: Erhalt musikalischer Information und Wiederherstellbarkeit vor allem; D für Zeit und Transaktionen, N für Ton- und Objektsemantik, W für hörbare Ergebnisse, L für Satz, U und B für Oberfläche und Bedienung, X für Austausch. Konkrete Regeln gehen allgemeinen vor. Unbekannte Grenzfälle werden als offene Entscheidung mit kleinstem reproduzierbarem Beispiel dokumentiert; die betroffene Freigabe wird gesperrt, nicht stillschweigend gelöst. Jede Abweichung benötigt einen versionierten Beschluss samt neuem Test.

**Die Spezifikationsdateien werden nicht ohne ausdrückliche Anweisung geändert.** Prüfmatrix, Inventar und Bilder sind Zeitdokumente des Auftrags. Neue Erkenntnisse gehören in das Anforderungsregister, in `DECISIONS.md` und in `KNOWN_ISSUES.md`, nicht in eine stillschweigend umgeschriebene Spezifikation.

## 2. Aktueller Auftrag und Phasengrenze

- Der erste Auftrag bestand ausschließlich darin, den Bauplan vollständig zu verstehen und das dauerhafte Projektgedächtnis einzurichten. Dieser Stand bleibt in der Git-Historie nachvollziehbar; es gab damals keine Anwendung, keine Codebasis und keine vorgezogenen Tests.
- Am 2026-12-23 wurde **Entwicklungsetappe 1 · Architektur und technische Vorbereitung** ausdrücklich beauftragt und umgesetzt: Cargo-Workspace, Qt-6.8.3/C++20-Fassade, minimale Qt-Quick-Anwendung, C-ABI v1, P03-Generatoren, Tests und reproduzierbare Builds.
- Etappe 1 enthält **keine musikalische Kernimplementierung**. Datenmodell, Befehle, Satz, Wiedergabe, Audio, MIDI und Dateiformate folgen ab Etappe 2 und brauchen jeweils einen eigenen Auftrag.
- Am 2026-12-23 wurde **Entwicklungsetappe 2 · Musikalisches Datenmodell** ausdrücklich beauftragt und umgesetzt: das D01/D02-Kerndatenmodell in `velin-model` mit exakter Zeit, Stimmen, Ereignissen, Köpfen, Teilungen, Vorschlägen, Halteketten, Zeichen, Zeitankern, verknüpften Zeilen und Sichten sowie Validierung, Unit-/Integrations-/Eigenschaftstests und Modellbenchmark. Auf ausdrücklichen Folgebefehl wurden die D01-Pflichtfelder für Stil, Mixer, Ressourcen, globale Zeit-/Formspuren, Schlüssel-/Tonartspuren, Sicht-Layout, lokale Stilabweichungen und W06-Ausführungswerte nachgeführt (DEC-0019).
- Etappe 2 enthält **keine Befehle, kein Undo/Redo, kein Satz-/Notenrendering, keine Wiedergabe, kein Audio/MIDI, kein Dateiformat und keine Produktoberfläche**. Die fachliche Auswertung der D01-Felder (Form-/Zeitspuren, Mixer, Stilfelder, Wiedergabe) folgt in den zuständigen Fach-Etappen.
- Am 2026-12-23 wurde **Entwicklungsetappe 3 · Bearbeitung, Undo und Speicherung** ausdrücklich beauftragt und begonnen. Zwischenstand: `velin-document` mit monotoner Revision; `velin-command` mit einem Schreiber je Dokument, validierenden Befehlen, Atomarität, Undo/Redo, Auswahl-/Cursorwiederherstellung, Dirty-Vergleich, einfacher Taktteilung/-verbindung, konservativer Zeiterhalt-Umverteilung mit Ausgleichstakt, konservativem „Taktzahl halten“ und 100.000-Änderungen-Nachweis; `velin-format` mit kanonischem JSON, Manifest/Prüfsummen, Ordner- und ZIP64-Paketen in 32-Takt-Blöcken, atomarer Dateisicherung mit Fremdfassungsschutz und fünf rotierenden Sicherungen sowie Journal und Recovery; `velin-session::DocumentWorkspace` journalisiert erfolgreiche Änderungen, Undo und Redo automatisch, speichert über die geprüfte atomare Sicherung und kann neue Dokumente sowie wiederhergestellte Journalstände exklusiv unter neuem Namen sichern. Etappe 3 ist **nicht abgeschlossen**: Taktartdialog/Gültigkeitsmodi, automatische Noten-/Pausenteilung mit Haltebögen und Fragmentierung alter Teilungen, die Pausenauffüllung/UI für „Taktzahl halten“, Zwischenablage/Transposition, Ressourcen- und Fremdblöcke, Feldregister/Migrationen, read-only Öffnen, Wiederherstellungs-UI und C-ABI-/UI-Anbindung fehlen; eine einfache Taktteilung/-verbindung sowie eine konservative Zeiterhalt-Umverteilung mit Ausgleichstakt sind vorhanden.
- Die 16 Etappennummern sind Arbeitspakete; P0–P8 in P04 sind getrennte fachliche Freigabestufen. Ein ausdrücklich erteilter Etappenauftrag gilt für seinen Umfang und schließt keine P-Stufe ab. Die P-Stufen bleiben in der Reihenfolge des Bauplans.
- Der aktuelle Stand ist **P0 in Arbeit**, nicht P0 abgeschlossen und nicht P1 begonnen. P0.4 ist teilweise erledigt (Rust, Qt, CMake und Schriften fixiert; Windows-/Ubuntu-Toolchains offen); P0.5–P0.7 und P0.10 sind offen, P0.8 und P0.9 teilweise erledigt. Siehe `ROADMAP.md` und `DEVELOPMENT_STATUS.md`.
- Wenn ein späterer Auftrag mit der Spezifikation kollidiert, wird der Konflikt vor der Ausführung benannt. Eine Abkürzung der Spezifikation ist keine zulässige Konfliktlösung.

## 3. Pflichtlektüre zu Beginn jeder Sitzung

In dieser Reihenfolge lesen, bevor gearbeitet wird:

1. `AGENTS.md`, `DEVELOPMENT_STATUS.md`, `SESSION_HANDOFF.md`.
2. A02 und P04 im Original (`Velin-Bauplan.md`), danach die betroffenen Fachkapitel vollständig.
3. Die zum Arbeitspaket gehörenden Zeilen in `REQUIREMENTS.tsv`, einschließlich Status, Testfällen, Ergebnis und offenen Einschränkungen.
4. Bei UI-Arbeit zusätzlich U, V, B; bei Musik zusätzlich D, N, W; bei Satz zusätzlich L; bei Austausch zusätzlich X.
5. Bei Wiedergabe zusätzlich W01–W10 einschließlich der betroffenen W10-Fälle; bei Spezialnotation die entsprechenden N-Unterabschnitte.
6. Vor Speicher-, Import-, Verlaufs- oder Formänderungen die zuständigen Originalkapitel erneut laden.

Zusammengefasste Zwischenstände ersetzen keine Fachregel. Ein Test gilt nicht durch seine Niederschrift als bestanden. Behauptungen über Testerfolge, Messwerte oder Kompatibilität sind nur zulässig, wenn der konkrete Lauf und sein Nachweis vorliegen.

## 4. Nicht verhandelbare Technologie- und Produktentscheidungen

- Kern: **Rust 2024** für Modell, Befehle, Satz, Klangplanung, Renderer-Daten und Austausch.
- Oberfläche: **Qt 6.8 mit Qt Quick** für native Fenster, Eingabe, Accessibility, Fokus und sichtbare Bedienelemente.
- Brücke: kleine **C++20**-Schicht über eine versionierte **C-Schnittstelle**. Keine Weblaufzeit, kein Electron, keine browserbasierte Benutzeroberfläche.
- Ein gemeinsamer Befehlskern läuft auch ohne Oberfläche. Einzelne Notenköpfe sind keine eigenen UI-Komponenten.
- Lizenz: GPL-3.0-or-later als Projektentscheidung. Fremdressourcen nur mit geklärter Lizenz und dokumentierter Herkunft aufnehmen.
- Plattformen der Erstauslieferung: macOS 14+ auf Apple Silicon, Windows 11 x64, Ubuntu 24.04 x64 unter Wayland und X11. Touch auf Desktop ist vorgesehen.
- Lokal und offline ab Installation einschließlich Basisklang, Vorlagen, Suche und Kurzhilfe. Keine Anmeldung, kein Netzwerkzugriff beim Start, keine Telemetrie, keine unnötigen Hintergrundprozesse. Updates und externe Dienste nur bei ausdrücklicher Anforderung und Freigabe.
- Keine doppelte Speicherung musikalischer Informationen. Auszüge sind verknüpfte Sichten, keine zweiten Musikdokumente.
- Keine dekorativen Buttons oder Platzhalter in abgenommenen Bereichen. Jede angebotene Funktion braucht einen wirksamen Befehl, einen sichtbaren Pfad und einen Suchbegriff.
- Keine fest einprogrammierten Ergebnisse für Testpartituren. Testdaten und Referenzerwartungen werden generisch geprüft.
- Keine unhinterfragten Technologie-, Bedienphilosophie- oder Umfangsänderungen. Eine Abweichung wird zuvor als versionierter Beschluss dokumentiert und mit einem neuen Test versehen.
- Keine unnötigen Abhängigkeiten. Jede neue Abhängigkeit braucht Zweck, Lizenzprüfung, Wartungsbewertung und einen Beleg, dass sie die Anforderungen nicht unterläuft.
- Musikalische Information darf niemals unbemerkt verloren gehen. Speichern, Import, Migration und Rückgängig sind so zu bauen, dass ein Fehler die letzte gültige Fassung erhält.

## 5. Anforderungs- und Evidenzregeln

### 5.1 Register

`REQUIREMENTS.tsv` ist das arbeitende Anforderungsregister. Es enthält:

- `MS-001` bis `MS-360`: alle Fälle der Prüfmatrix.
- `NT01` bis `NT15`: zusätzliche verbindliche Abnahmefälle aus N11.
- `W10.01` bis `W10.14`: Wiedergabe-Abnahmefälle aus W10.
- `REQ-*`: aus den Fachkapiteln abgeleitete Anforderungen.
- `STAGE-P0` bis `STAGE-P8`: Austrittsbedingungen der Baufolge.
- `INV-COV-*` und `INV-*`: Abdeckung und Einzeleinträge des Inventars.

Spalten: `id`, `title`, `description`, `module`, `status`, `tests`, `test_result`, `limitations`, `source`, `spec_ref`, `kind`.

Die Zuordnung der 360 Matrixfälle zu den finalen Crates und Anwendungszielen ist in Etappe 1 abgeschlossen und durch `scripts/validate-requirements.py` sowie den CTest `velin.requirements.register` gesichert. Die weitergehende P0.9-Zuordnung mit Oberflächenpfad, Kernoperation, Testdatei und Verantwortlichkeit bleibt offen.

### 5.2 Statuswerte

Ausschließlich diese fünf Werte sind zulässig:

| Status | Bedeutung |
|---|---|
| `OPEN` | Noch nicht begonnen oder bewusst zurückgestellt. |
| `IN_PROGRESS` | In Bearbeitung; Teilfortschritt vorhanden, aber nicht abgeschlossen. |
| `IMPLEMENTED` | Umsetzung vorhanden; der zugehörige Nachweis fehlt oder ist nicht bestanden. |
| `VERIFIED` | Der zugehörige Test wurde tatsächlich ausgeführt und ist bestanden; Nachweis ist dokumentiert. |
| `BLOCKED` | Konkrete, anhaltende Blockade ist benannt; andere unabhängige Arbeit läuft weiter. |

`VERIFIED` setzt einen nachweislich ausgeführten Test voraus. Ein Code-Review, ein Entwurf, eine Bildbetrachtung oder die bloße Existenz einer Datei genügt nicht. Ein fehlgeschlagener Test bleibt fehlgeschlagen; Tests oder Sollwerte werden nicht an eine schwächere Implementierung angepasst.

### 5.3 Test-IDs und Ergebnisse

- Offizielle Fälle behalten ihre IDs: `MS-###`, `NT##`, `W10.##`.
- Geplante zusätzliche Verifikationen heißen `VT-*`; sie sind bis zur tatsächlichen Implementierung ausdrücklich **geplant**, nicht ausgeführt.
- Inventarprüfungen heißen `VT-INST-###`, `VT-TMPL-###`, `VT-ACT-###`, `VT-DOC-###`, `VT-TUNE-###`.
- Stufengates heißen `GATE-P0` bis `GATE-P8`.
- `test_result` enthält nur den tatsächlichen Stand: `nicht ausgeführt`, ein dokumentiertes Bestehen mit Nachweis oder ein Fehlerbild. Kein Ergebnis wird aus einer Absicht abgeleitet.
- Ein Testlauf wird mit Prüf-ID, Unterfall, Zielsystem, Build, Eingabestand, Befehlspfad, Ergebnis, Nachweisdatei und Verantwortlichkeit protokolliert (R03).

### 5.4 Änderungen am Register und an der Matrix

- IDs werden niemals umnummeriert oder wiederverwendet.
- Entfällt ein Matrixfall, bleibt seine ID erhalten und ein Prüfprotokoll verweist auf den Nachfolger.
- Neue Fälle erhalten gemäß R02 die nächste freie Nummer. Die ursprüngliche Spezifikationsdatei wird dafür nicht stillschweigend verändert; die Erweiterung wird als versionierter Beschluss und Registereintrag geführt.
- Jede Statusänderung wird durch Test oder konkreten Arbeitsnachweis begründet.
- `limitations` wird aktuell gehalten und nicht mit „keine“ überschrieben, solange noch P0-Abhängigkeiten, Testlücken oder Plattformabhängigkeiten bestehen.

## 6. Arbeitsweise und Qualität

### 6.1 Vorgehen

- In klar getrennten, überprüfbaren Arbeitspaketen arbeiten. Ein Paket hat Ziel, betroffene Anforderungs-IDs, geplante Tests, Ergebnis und Dokumentationsabschluss.
- Vor einer Änderung die verantwortlichen Originalkapitel erneut lesen; danach die kleinstmögliche konsistente Änderung bauen.
- Regelmäßig kompilieren, automatisierte Tests tatsächlich ausführen und Fehler vor dem Weiterbau beheben. Behauptungen nur über tatsächlich ausgeführte Schritte.
- Frühere Funktionen und Tests sind bei jeder späteren Änderung mitzuprüfen („Jede Stufe muss die früheren Tests weiterbestehen“).
- Wenn eine Aufgabe zu groß ist: selbstständig in kleinere, überprüfbare Pakete zerlegen und den Fortschritt dokumentieren. Keine stillen Kürzungen.
- Kein Test und kein Sollwert wird geändert, nur weil die Implementierung ihn nicht erfüllt.
- Nach jedem Arbeitspaket die Pflichtdokumentation aktualisieren.

### 6.2 Definition of Done für musikalische Funktionen

Eine musikalische Funktion ist erst abgeschlossen, wenn die betroffenen Schichten nachweislich zusammenarbeiten:

1. Datenmodell und Identitäten,
2. Bearbeitung und Validierung,
3. Anzeige und Trefferzuordnung,
4. Wiedergabe, sofern hörbar,
5. Speichern und Wiederöffnen,
6. Rückgängig und Wiederholen,
7. verknüpfte Ansichten und Auszüge, sofern betroffen,
8. Export oder Druck, sofern betroffen,
9. Barrierefreiheit und Tastaturbedienung, sofern betroffen,
10. Fehlerfälle, Grenzwerte und Vorschau.

Die Funktion muss dieselbe musikalische Entscheidung in allen Ausgaben zeigen. Eine schöne Oberfläche allein genügt nicht.

### 6.3 Gestaltung, Bedienung und Barrierefreiheit

- U, V und B sind verbindlich. Maße in logischen Pixeln, exakte Farbrollen, Typografie, Radius- und Schattenregeln werden nicht „künstlerisch“ durch andere Werte ersetzt.
- Reduzierte Bewegung, Fokusführung, Tastaturbedienung, Screenreader-Ansagen, Braille und Kontrast sind Teil der Funktion, nicht Nacharbeit.
- Ein Klick darf nie gleichzeitig auswählen und ein unbekanntes Objekt löschen. Ein Listenwechsel verschiebt keine Noten. Eine grafische Verschiebung ändert keinen Ton. Musikalische Änderungen bewegen den Ausschnitt nur minimal.
- Jede Vorschau ist mit Escape folgenlos abbrechbar. Ein Dialog schreibt erst nach Bestätigung.
- Keine Animation im Leerlauf, keine versteckte Hintergrunduhr, keine Töne auf Buttons.

### 6.4 Zeit, Musik und Satz

- Zeit ist exakter, gekürzter Bruch ganzer Noten. Keine Gleitkommazahlen und keine festen MIDI-Ticks in der Partitur.
- IDs sind unveränderliche UUIDv4. Zeitanker sind Takt-ID plus Offset und Grenzbindung.
- Die Engines für Satz, Klang und Austausch dürfen musikalische Daten nicht verändern.
- Satz muss deterministisch sein: identische Aktion und Daten erzeugen identischen Satz. Inkrementelle und vollständige Neuberechnung müssen getestet übereinstimmen.
- Klangplanung ist unabhängig von Seiten und Panels. Layoutänderungen dürfen keine Musik erzeugen oder entfernen.
- Formfehler, ungültige Ziele, Endlosschleifen und nicht auflösbare Beziehungen werden sichtbar gemeldet; ein Export falscher Form ist ausgeschlossen.

### 6.5 Dateien, Import, Sicherheit

- Das native `.velin`-Format folgt X01. Die Feld- und Formatregister werden vor dem ersten Schreiben eingefroren; unbekannte Hauptversionen oder Pflichtmerkmale öffnen schreibgeschützt.
- Schreiben ist atomar, mit Journal, Prüfsummen und Rotation. Fremdänderungen werden nie überschrieben.
- Importe laufen in isolierten Prozessen mit den X02-Grenzen. Keine externen XML-Entitäten, Skripte oder unbekannten Erweiterungen ausführen.
- Keine Zugangsdaten, API-Schlüssel, Gerätekennungen oder lokalen Geheimnisse im Repository oder in Projektdateien.
- Externe Dienste nur nach ausdrücklicher Anforderung und Freigabe; kein Netzwerk beim Start. VST3-Scans nur auf Anforderung.

## 7. Leistung

- P03 ist eine Freigabebedingung, nicht ein Wunsch. Die Grenzwerte für S, M und L, Start, Scrollen, Speichern, RAM, Audio und MIDI werden gemessen und belegt.
- Keine erfundenen Messwerte. `PERFORMANCE.md` enthält nur tatsächlich gemessene Werte mit Build, Gerät, Einstellungen und Verfahren; Zielwerte werden als Zielwerte gekennzeichnet.
- Vor Komfortausbau werden die in A03/P03 verlangten Messstrecken geprüft. Verletzungen blockieren die Freigabe und werden zuerst behoben.
- Keine stillen Auslassungen von Musik zur Einhaltung von Leistungszielen. Der Audiocallback bleibt frei von Reservierung, Dateizugriff, Sperren, Protokollierung und GUI-Nachrichten.
- Architektur- und Speicherbudgets aus P02 werden bei jeder Änderung an heißen Pfaden berücksichtigt.

## 8. Dokumentationspflichten

| Datei | Inhalt und Pflege |
|---|---|
| `AGENTS.md` | Dauerhafte Arbeitsregeln; bei neuen bindenden Vereinbarungen aktualisieren. |
| `ARCHITECTURE.md` | Verbindliche Schichten, Modulgrenzen, Threading- und Datenmodellentscheidungen. Bei Strukturänderungen zuerst/parallel aktualisieren. |
| `DEVELOPMENT_STATUS.md` | Tatsächlicher Stand, Phasen, erledigte Pakete, offene Arbeit, Statuszahlen. Nach jedem Paket aktualisieren. |
| `ROADMAP.md` | P0–P8, Arbeitspakete, Abhängigkeiten und Gate-Reihenfolge. Bei Planänderung aktualisieren. |
| `DECISIONS.md` | Versionierte Beschlüsse, offene Entscheidungen, Abweichungen mit Test. Nie still ändern. |
| `KNOWN_ISSUES.md` | Bekannte Fehler, Risiken, fehlende Abhängigkeiten und Blockaden. Nach jedem Paket aktualisieren. |
| `PERFORMANCE.md` | Zielwerte und ausschließlich nachweislich gemessene Ergebnisse. |
| `TESTING.md` | Prüfverfahren, Test-IDs, ausgeführte Läufe, Nachweise, Plattform- und Eingabematrix. |
| `REQUIREMENTS.tsv` | Einzige arbeitende Anforderungs- und Statusquelle; alle IDs und Evidenzfelder. |
| `SESSION_HANDOFF.md` | Zustand für die nächste Sitzung: umgesetzt, Dateien, Tests, Messungen, Fehler, offene Anforderungen, nächster Schritt. |

Das Projektgedächtnis muss den tatsächlichen Zustand widerspiegeln. Ein Eintrag „erledigt“ ohne Test ist falsch. Ein Eintrag „nicht begonnen“, wenn bereits Code existiert, ist ebenso falsch.

## 9. Versionsverwaltung

- Ausschließlich lokal. Kein Remote anlegen, nichts veröffentlichen, nichts pushen und keine fremden Änderungen überschreiben, solange nicht ausdrücklich beauftragt.
- Vor jeder Änderung `git status` prüfen. Vorhandene uncommittete Änderungen anderer Herkunft nicht zurücksetzen oder überschreiben.
- Arbeitspakete werden nach bestandenen Prüfungen als getrennte lokale Commits gesichert; Commit-Nachrichten nennen Umfang und Zweck.
- Die Spezifikationsdateien werden als unveränderte Baseline versioniert. Ihre Unveränderlichkeit wird im Git-Verlauf nachvollziehbar.
- Keine Binärartefakte, Build-Ausgaben, Caches, Zugangsdaten oder großen Testmedien ohne Zweck und Lizenznachweis committen.

## 10. Sitzungsabschluss

Nach jedem Arbeitspaket dokumentieren:

1. implementierte Funktionen,
2. geänderte Dateien,
3. tatsächlich ausgeführte Tests und deren Ergebnisse,
4. gemessene Leistungswerte oder ausdrücklich „keine Messung“,
5. bekannte Fehler und Risiken,
6. offene Anforderungen einschließlich IDs und Status,
7. nächster konkreter Arbeitsschritt,
8. getroffene Entscheidungen und neue Blockaden.

Der Abschlussbericht gehört in `SESSION_HANDOFF.md` und wird in `DEVELOPMENT_STATUS.md`, `TESTING.md`, `PERFORMANCE.md`, `KNOWN_ISSUES.md` und `REQUIREMENTS.tsv` nachgeführt, soweit betroffen.

## 11. Sofortiger Wiedereinstieg

Der aktuelle technische Stand ist **Etappe 2** (D01 vollständig, D02-Modellkern; abgeschlossen) und **Etappe 3 in Bearbeitung**. Der aktive Etappenauftrag ist [Prompts/03-Bearbeitung-und-Speicherung.md](Prompts/03-Bearbeitung-und-Speicherung.md) für D03–D05 und X01. Nächste konkrete Etappe-3-Pakete:

- D03/D04: Taktartdialog-Daten, Gültigkeitsarten, lokale/unabhängige Achsen, Umverteilung „Zeiten erhalten“/„Taktzahl halten“/„Nur Aussehen“, Taktoperationen und Bindungsregeln,
- D04/D05: Überschreiben, Pausenauffüllung, Einfügemodus, Zwischenablage, Kopieren/Einfügen/Verschieben/Skalieren/Transponieren und ID-/Zeitabschnittsregeln,
- X01: `assets/`/`foreign/`, Feldregister und Minimal-/Vollbeispiele, Erhaltung optionaler Felder, Migrationen, read-only Öffnen, Wiederherstellungsauswahl, 60-s-/200-Änderungen-Kadenz und Schreibabbruchsimulationen,
- Einbindung von `velin-command`/`velin-format`/`velin-session` in die C-ABI/Fassade und die sichtbare Anwendung.

Unabhängig davon ist **P0 · Vertrag** weiterzuführen. Konkret offen sind:

- plattformübergreifende Toolchains/SDKs für Windows 11 und Ubuntu 24.04 auf geeigneten Systemen,
- Beschaffung und lizenzierte Archivierung der Referenzartefakte (MuseScore-Quellstand, FluidR3 GM, VST3-Testträger, FFmpeg, Prüfdateien),
- Triage von 646 Instrumenten, 41 Vorlagen, 274 Aktionen, 153 Handbuchseiten und 71 Stimmungen,
- Befehls- und Feldregister sowie ABI-/Formatvertrag,
- native Testdaten, S/M/L-Dateien, Designmaße und unabhängiger Review,
- Vervollständigung der Zuordnung Oberfläche/Kernoperation/Testdatei/Verantwortlichkeit.

Toolchain, Qt 6.8.3 und die drei Referenzschriften mit Prüfsumme sind fixiert; die Schriften liegen in `resources/fonts/` und werden von der Anwendung registriert. Die vollständige P0-Checkliste steht in `ROADMAP.md`. Keine P-Stufe wird durch einen Etappenabschluss als bestanden markiert; Etappe 4 beginnt nur auf ausdrücklichen neuen Auftrag.
