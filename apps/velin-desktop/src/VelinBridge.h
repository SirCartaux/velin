// SPDX-License-Identifier: GPL-3.0-or-later

#pragma once
#include "Extensions.h"
#include "Instruments.h"
#include "MidiInput.h"
#include "PianoOutput.h"

#include <QColor>
#include <QFile>
#include <QObject>
#include <QPointer>
#include <QProcess>
#include <QRectF>
#include <QSettings>
#include <QTemporaryDir>
#include <QThreadPool>
#include <QWindow>
#include <atomic>
#include <memory>
class ScorePage;
class Works;
#include <QString>
#include <QUrl>

class QJsonObject;
struct VelinEditor;
/// Owns one Rust session for this window. All requests run on the GUI thread.
class VelinBridge final : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString coreVersion READ coreVersion CONSTANT)
    Q_PROPERTY(int abiVersion READ abiVersion CONSTANT)
    Q_PROPERTY(QString applicationName READ applicationName CONSTANT)
    Q_PROPERTY(bool debugBuild READ debugBuild CONSTANT)
    /// Sprache der Oberfläche, "de" oder "en", gemeinsam für alle Fenster.
    Q_PROPERTY(QString language READ language WRITE speak NOTIFY languageChanged)

  public:
    explicit VelinBridge(QObject* parent = nullptr);

    Q_INVOKABLE QString play(int slot, double speed, int previewStaff);
    /// Ein Akkordsymbol, wie die Begleitung es spielt, mit etwas Nachklang.
    Q_INVOKABLE QString playChord(const QString& mark);
    /// Ein Takt des Metronoms, dessen Klang zuvor mit `audition` gewählt wurde.
    Q_INVOKABLE QString playClick();
    /// Die laufende Wiedergabe übernimmt die geänderte Musik an derselben
    /// Stelle, ohne Lücke. `from` ist ihr Beginn, `shift` verschiebt die Stelle.
    Q_INVOKABLE bool renew(int from, double speed, double shift);
    /// Springt ohne Lücke nach `to`, sobald die Musik von der hörbaren Stelle
    /// `here` aus `at` erreicht, unter null sofort. `from` ist der Beginn.
    Q_INVOKABLE bool leap(int from, int to, double speed, double here, double at);
    /// Anteil des Wartens auf den Sprung, −1 ohne einen.
    Q_INVOKABLE double leaping() const;
    /// Spielt ohne Gerät und nur so weit, wie `advance` verlangt. Für Tests.
    void hearSilently() {
        m_silent = true;
    }
    void advance(int frames);
    /// Verbindet das Fenster mit den übrigen offenen Werken.
    void join(Works* works) {
        m_works = works;
    }
    /// Öffnet ein weiteres Fenster, auf Wunsch mit einer Datei.
    Q_INVOKABLE bool openWork(const QString& file = {});
    /// Holt ein anderes Fenster nach vorn, das diese Datei schon zeigt.
    Q_INVOKABLE bool showWork(const QString& file);
    /// Offene Fenster, 0 ohne Verbindung.
    Q_INVOKABLE int works() const;
    Q_INVOKABLE bool pause(bool paused);
    Q_INVOKABLE void stop();
    Q_INVOKABLE int position() const;
    /// Genaue Schreibposition des hörbaren Tons.
    Q_INVOKABLE double place() const;
    /// Schreibposition der Taste, die midiKey gerade meldet, sonst jetzt.
    Q_INVOKABLE double struck() const;
    Q_INVOKABLE bool hasOutput() const;
    Q_INVOKABLE void guides(bool on);
    Q_INVOKABLE void viewport(const QRectF& view, qreal unit, const QSizeF& endless,
                              int across = 1);
    /// Grundeinstellungen des Programms, leer ohne enableSettings.
    QString language() const;
    void speak(const QString& language);
    /// Hält die Texte dieses Fensters bei jedem Sprachwechsel aktuell.
    Q_INVOKABLE void follow(QObject* window);
    Q_INVOKABLE QVariantMap settings() const;
    Q_INVOKABLE void remember(const QVariantMap& values);
    /// Tastenfolge eines Tastendrucks, für das Speichern oder zum Lesen.
    Q_INVOKABLE QString keyName(int key, int modifiers) const;
    Q_INVOKABLE QString keyLabel(const QString& name) const;
    Q_INVOKABLE void copyText(const QString& text) const;
    /// Teilt die Zwischenablage mit anderen Fenstern und laufenden Vélins. Ohne
    /// diesen Aufruf bleibt sie im Fenster und das System unberührt.
    void enableClipboard();
    /// Legt eben kopierte Noten in die Zwischenablage des Systems.
    Q_INVOKABLE void lendClip();
    /// Übernimmt Noten eines anderen Fensters. Zurück kommt ihre Beschreibung
    /// wie in `clip`, `error` oder nichts, wenn es nichts Neues gibt.
    Q_INVOKABLE QVariant takeClip();
    /// Tastenbelegung oder Paletten als eigene Datei. Leer bedeutet Erfolg.
    Q_INVOKABLE QString storeSetup(const QUrl& file, const QVariantMap& values) const;
    /// Inhalt einer solchen Datei, bei Fehlern nur `error`.
    Q_INVOKABLE QVariantMap readSetup(const QUrl& file) const;
    void enableSettings(const QString& file);
    Q_INVOKABLE void attachPage(QObject* parent);
    /// Ob die Seite diese frühere Ansicht noch fertig gezeichnet hat.
    Q_INVOKABLE bool holds(int seq) const;
    /// Holt eine vorausgesetzte Ansicht ab: ob noch etwas kommt, dann Zustand,
    /// Takte und Ereignisse. Die Seite zeichnet sie nebenher auf Vorrat.
    Q_INVOKABLE QStringList foreseen();
    /// Greifbare Teile der Seite, siehe ScorePage.
    /// Zeilenanfang am linken Rand, siehe ScorePage::setLead.
    Q_INVOKABLE void lead(bool on);
    Q_INVOKABLE qreal leadWidth(bool always) const;
    Q_INVOKABLE QVariantMap partAt(int page, qreal x, qreal y, qreal reach) const;
    Q_INVOKABLE QStringList partsAt(int page, qreal x, qreal y, qreal reach) const;
    Q_INVOKABLE QVariantMap headAt(int page, qreal x, qreal y, qreal reach) const;
    /// Bewegung im Notenblatt und Messwerte dazu.
    Q_INVOKABLE void animate(bool on);
    /// Änderungen erscheinen ohne Bewegung, etwa nach dem Ziehen.
    Q_INVOKABLE void hush(bool on);
    /// Leiste und Fensterknöpfe auf einer Höhe, siehe Top.
    Q_INVOKABLE qreal fuse(QObject* window) const;
    Q_INVOKABLE void edited(QObject* window, bool on) const;
    Q_INVOKABLE void tapped(QObject* window) const;
    /// Klicks auf dem Fensterrand, siehe Top::brink und Top::beyond.
    Q_INVOKABLE void brink(QObject* window, int side);
    Q_INVOKABLE bool beyond(QObject* window, int side) const;
    Q_INVOKABLE int moving() const;
    Q_INVOKABLE int motionFrames() const;
    /// Siehe ScorePage::within und ScorePage::restAt.
    Q_INVOKABLE QVariantMap within(int page, qreal x, qreal y, qreal width, qreal height) const;
    Q_INVOKABLE QVariantList restAt(int staff, int voice, int slot) const;
    Q_INVOKABLE QVariantMap part(const QString& name) const;
    Q_INVOKABLE void lift(const QString& name, qreal x, qreal y, bool visible);
    /// Färbt Gewähltes auf dem Blatt, siehe ScorePage::choose.
    Q_INVOKABLE void choose(const QVariantList& notes, const QStringList& parts, QPointF by,
                            bool pulse);
    Q_INVOKABLE QColor tint(bool dark, bool contrast = false) const;
    /// Wunsch des Systems nach mehr Kontrast.
    Q_INVOKABLE bool systemContrast() const;
    /// Zeigt Gewähltes mit Rahmen statt Schein.
    Q_INVOKABLE void frameChoice(bool on);
    /// Ein fühlbarer Rastschritt des Trackpads.
    Q_INVOKABLE void tick() const;
    Q_INVOKABLE void appearance(const QString& title, const QString& author, bool dark);
    /// `from` und `to` wählen Seiten eines PDFs, gezählt ab 1.
    Q_INVOKABLE QString exportPage(const QUrl& file, int bits = 24, int from = 1, int to = 0);
    /// Video der gezeigten Ansicht. `rows` nennt je System Beginn, Ende, Seite,
    /// Lage und Weg des Abspielstrichs, siehe Film::Row.
    Q_INVOKABLE QString exportFilm(const QUrl& file);
    /// Leer, wenn Videos möglich sind, sonst der Grund.
    Q_INVOKABLE QString filmProblem() const;
    /// Tut so, als fehle der Videobaustein des Systems. Für Tests.
    void withoutFilm(bool missing) {
        m_noFilm = missing;
    }
    /// Schreibt eine Audiodatei im Hintergrund. `wish` nennt `part` und `mode`
    /// (`front`, `without`, `alone`), `depth`, `cues`, `speed`, `bits` und die
    /// Werkangaben `title`, `artist`, `writer`, `rights`. Leer heißt begonnen,
    /// dann folgen `soundProgress` und `soundDone`.
    Q_INVOKABLE QString record(const QString& path, const QVariantMap& wish);
    /// Bricht `record` ab. Die Datei entsteht dann nicht.
    Q_INVOKABLE void cancelRecord();
    /// Erster freier Name in einem Ordner, bei Bedarf mit einer Zahl.
    Q_INVOKABLE QString freshPath(const QUrl& folder, const QString& name,
                                  const QString& suffix = {}) const;
    /// Dokumentordner, wenn noch kein Ziel gewählt ist.
    Q_INVOKABLE QString usualFolder() const;
    Q_INVOKABLE bool makeFolder(const QString& path) const;
    /// Entfernt Ordner, in denen nichts liegt.
    Q_INVOKABLE void dropEmpty(const QStringList& folders) const;
    /// Beendet einen laufenden Videoexport. Falsch, wenn keiner läuft.
    Q_INVOKABLE bool cancelExport();
    /// Hält den Stand des Stücks fest und erstellt daraus alle Dateien in einem
    /// eigenen Prozess. Das Fenster bleibt dabei frei. `order` ist JSON mit
    /// `jobs`, `lens` und `linear`, siehe Pack.h. Leer, wenn es losgeht.
    Q_INVOKABLE QString pack(const QString& order);
    /// Beendet den Export, die gerade entstehende Datei entfällt.
    Q_INVOKABLE void cancelPack();
    /// Legt in `parent` einen neuen Ordner mit einer Kopie zum Weitergeben an.
    /// `wish` nennt `pdf`, `notes`, `sound`, die Seite als `width` und `height`
    /// und die Werkangaben. Übertragen wird nichts. Zurück kommen `folder`,
    /// `files` und `waiting`, solange der Ton entsteht, oder `error`.
    Q_INVOKABLE QVariantMap shareCopy(const QUrl& parent, const QVariantMap& wish);
    /// Zeigt die Ziele des Systems für diese Dateien.
    Q_INVOKABLE bool offer(const QStringList& files, QWindow* window) const;
    Q_INVOKABLE void reveal(const QString& path) const;
    /// Hört eine Audio- oder Videodatei im Hintergrund ab, dann kommt `heard`.
    Q_INVOKABLE void listen(const QString& path);
    Q_INVOKABLE int pageCount() const;
    /// Ausschnitt einer Seite in Seiteneinheiten sichern oder kopieren.
    Q_INVOKABLE QString saveSnippet(const QUrl& file, int page, const QRectF& area) const;
    Q_INVOKABLE bool copySnippet(int page, const QRectF& area) const;
    Q_INVOKABLE QRectF tighten(int page, const QRectF& area) const;
    /// Öffnet das Druckfenster des Systems mit genau diesen Seiten.
    Q_INVOKABLE QString printPages(int from, int to);
    /// Dateien für Partitur (−1) und Stimmen in einem Ordner.
    Q_INVOKABLE QStringList partFiles(const QUrl& folder, const QVariantList& parts);
    Q_INVOKABLE QStringList existing(const QStringList& files) const;
    /// Je Stimme ein PDF, oder alle in der einen genannten Datei. Danach zeigt
    /// das Blatt die letzte Stimme, der Aufrufer stellt seine Ansicht her.
    Q_INVOKABLE QString exportParts(const QStringList& files, const QVariantList& parts);
    /// Ordner eigener Befehle. Ohne ihn gibt es keine Erweiterungen.
    void enableExtensions(const QString& folder);
    Q_INVOKABLE QVariantList extensions() const;
    Q_INVOKABLE QString installExtension(const QString& file);
    Q_INVOKABLE QString enableExtension(const QString& id, bool on);
    Q_INVOKABLE QString removeExtension(const QString& id);
    /// Änderungen eines Befehls als `list` mit `message`, oder `error`.
    Q_INVOKABLE QVariantMap runExtension(const QString& id, const QString& command,
                                         const QVariantMap& selection);
    /// Ordner eigener Vorlagen, leer ohne enableTemplates.
    void enableTemplates(const QString& folder);
    Q_INVOKABLE QString templateFolder() const;
    /// Legt eine Vorlage in den Papierkorb.
    Q_INVOKABLE bool discardTemplate(const QString& name);
    /// Installierte Instrumente oder Effekte für den Mischer.
    Q_INVOKABLE QVariantList instruments(bool effects = false) const;
    /// Lädt die Instrumente der Partitur, zurück kommt eine Meldung.
    Q_INVOKABLE QString loadInstruments();
    Q_INVOKABLE QString showInstrument(int strip, int place = -1);
    /// Schreibt geänderte Einstellungen der Instrumente in die Partitur.
    Q_INVOKABLE bool storeInstruments();
    /// Schreibt Programmstand, Audioausgabe und eingehende MIDI-Töne mit. Ohne
    /// diesen Aufruf entsteht kein Protokoll.
    QString diagnose(const QString& path);
    /// Verbindet die MIDI-Tastaturen dieses Rechners.
    void enableMidi();
    Q_INVOKABLE QVariantList midiDevices() const;
    Q_INVOKABLE void chooseMidi(const QString& device);
    /// Spielt mit aufgenommenen Klängen statt des einfachen Klaviers.
    void useRecordedSounds();
    ~VelinBridge() override;
    Q_INVOKABLE QString request(const QString& command);
    QByteArray ask(const QString& command);
    /// Startet die automatische Sicherung. Tests übergeben einen eigenen Ordner.
    QString enableRecovery(const QString& directory);
    Q_INVOKABLE QString localPath(const QUrl& url) const;
    Q_INVOKABLE QUrl fileUrl(const QString& path) const;

    [[nodiscard]] QString coreVersion() const;
    [[nodiscard]] int abiVersion() const;
    [[nodiscard]] QString applicationName() const;
    [[nodiscard]] bool debugBuild() const;

  signals:
    /// Die Zwischenablage des Systems hat sich geändert.
    void clipChanged();
    void brinkTaken(int side);
    void languageChanged();
    void waveFinished(const QString& result);
    void audioExported(const QString& message);
    void heard(const QString& melody);
    /// Ein Auftrag bleibt stumm, etwa weil keine Noten mehr folgen.
    void unheard(const QString& problem, bool preview);
    /// Maschinensteuerung von außen: Befehl und bei 0x44 die Zeit in Sekunden.
    void midiMachine(int command, double seconds);
    void exportProgress(int percent);
    void soundProgress(double share);
    /// Leer bei Erfolg.
    void soundDone(const QString& problem);
    /// Anteil der Datei, die gerade entsteht.
    void packShare(int at, double share);
    /// Eine Datei ist fertig oder misslungen. `lost` kennt ihr Format nicht.
    void packed(int at, const QString& problem, const QStringList& lost);
    void packDone(const QString& problem);
    void midiKey(int pitch, int velocity);
    void midiPedal(bool down);
    void midiDevicesChanged();

  private:
    QString begin(int slot, double speed, int previewStaff, uint32_t limit);
    QJsonObject ask(const QJsonObject& command);
    PianoOutput m_output;
    bool m_previewing = false;
    void log(const QString& text);
    std::unique_ptr<QFile> m_log;
    std::unique_ptr<QSettings> m_settings;
    Extensions m_extensions;
    std::unique_ptr<Instruments> m_instruments;
    std::unique_ptr<MidiInput> m_midi;
    QThreadPool m_exports;
    /// Export im eigenen Prozess und der Ordner mit seinem Stand.
    void readPack();
    std::unique_ptr<QTemporaryDir> m_packFolder;
    std::unique_ptr<QProcess> m_pack;
    bool m_packed = false;
    bool m_recorded = false;
    bool m_exporting = false;
    bool m_filming = false;
    bool m_noFilm = false;
    std::atomic<bool> m_cancelled = false;
    /// Bereitet Instrumente und Abspieler für eine Datei vor.
    QString prepareSound(std::shared_ptr<VelinPlayer>& player);
    QString m_sound, m_templates;
    QPointer<ScorePage> m_page;
    Works* m_works = nullptr;
    bool m_lending = false;
    /// Erste Zeile der zuletzt gegebenen oder übernommenen Noten.
    QByteArray m_clip;
    bool m_silent = false;
    /// Hostzeit der Taste, die midiKey gerade meldet.
    quint64 m_struckAt = 0;
    bool m_pedalDown = false;
    VelinEditor* m_editor = nullptr;
    int m_abiVersion;
    QString m_coreVersion;
    QString m_applicationName;
    bool m_debugBuild;
};
