// SPDX-License-Identifier: GPL-3.0-or-later

#include "VelinBridge.h"

#include "Listen.h"
#include "Pack.h"
#include "Printer.h"
#include "ScorePage.h"
#include "Share.h"
#include "Sketch.h"
#include "Tongue.h"
#include "Top.h"
#include "Touch.h"
#include "Works.h"
#include "velin/ui_bridge.h"

#include <QClipboard>
#include <QDateTime>
#include <QDebug>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMimeData>
#include <QPainter>
#include <QPdfWriter>
#include <QQmlEngine>
#include <QQuickImageProvider>
#include <QRegularExpression>
#include <QSaveFile>
#include <QStandardPaths>
#include <QSysInfo>
#include <QTemporaryDir>
#include <algorithm>
#include <array>
#include <iterator>
#include <set>
#include <utility>

namespace {
/// Verkleinerte Seiten für die Übersicht: `image://page/<Seite>/<Stand>/<dunkel>`.
class PageImages final : public QQuickImageProvider {
  public:
    explicit PageImages(ScorePage* page) : QQuickImageProvider(Image), m_page(page) {}
    QImage requestImage(const QString& id, QSize* size, const QSize& wanted) override {
        const auto parts = id.split(QLatin1Char('/'));
        const auto image = m_page
                               ? m_page->preview(parts.at(0).toInt(), std::max(16, wanted.width()),
                                                 parts.last() == QLatin1String("1"))
                               : QImage();
        if (size)
            *size = image.size();
        return image;
    }

  private:
    QPointer<ScorePage> m_page;
};
}  // namespace
bool VelinBridge::hasOutput() const {
    if (m_silent)
        return true;
#ifdef Q_OS_MACOS
    return QGuiApplication::platformName() != QStringLiteral("offscreen");
#else
    return false;
#endif
}
QString VelinBridge::play(int slot, double speed, int previewStaff) {
    // Ein vorgehörter Ton klingt 420 ms.
    return begin(slot, speed, previewStaff, previewStaff >= 0 ? 20160 : 0);
}
bool VelinBridge::renew(int from, double speed, double shift) {
    // Fremde Klangerzeuger spielen nur für einen, sie beginnen neu.
    if (m_output.position() < 0 || m_previewing || !m_instruments->empty())
        return false;
    auto* order = velin_order_new(m_editor, static_cast<uint32_t>(std::max(from, 0)), speed, -1);
    if (!order)
        return false;
    if (m_silent)
        return m_output.replace(velin_order_play(order), shift);
    m_output.change(order, shift);
    return true;
}
bool VelinBridge::leap(int from, int to, double speed, double here, double at) {
    if (m_output.position() < 0 || m_previewing || !m_instruments->empty())
        return false;
    auto* order = velin_order_new(m_editor, static_cast<uint32_t>(std::max(from, 0)), speed, -1);
    if (!order)
        return false;
    if (m_silent)
        return m_output.vault(velin_order_play(order), to, from != to, here, at);
    if (m_output.leap(order, to, from != to, here, at))
        return true;
    velin_order_free(order);
    return false;
}
double VelinBridge::leaping() const {
    return m_output.leaping();
}
QString VelinBridge::playChord(const QString& mark) {
    const QJsonObject command{{QStringLiteral("op"), QStringLiteral("audition")},
                              {QStringLiteral("chord"), mark}};
    request(QString::fromUtf8(QJsonDocument(command).toJson(QJsonDocument::Compact)));
    return begin(0, 1, 0, 67200);
}
QString VelinBridge::playClick() {
    return begin(0, 1, 0, 86400);
}
QString VelinBridge::begin(int slot, double speed, int previewStaff, uint32_t limit) {
    if (!hasOutput())
        return QStringLiteral("Kein Wiedergabegerät verfügbar.");
    if (slot < 0)
        return QStringLiteral("Start außerhalb des Stücks.");
    if (m_exporting && !m_instruments->empty())
        return QStringLiteral("Die Audiodatei entsteht gerade, danach geht es weiter.");
    stop();
    log(QStringLiteral("Wiedergabe ab %1").arg(slot));
    const auto problem = loadInstruments();
    m_instruments->silence();
    const auto nothing = QStringLiteral("Ab hier stehen keine spielbaren Noten.");
    auto* order = velin_order_new(m_editor, static_cast<uint32_t>(slot), speed, previewStaff);
    if (!order)
        return nothing;
    if (m_silent) {
        auto* player = velin_order_play(order);
        m_output.load(player, slot);
        return player ? QString() : nothing;
    }
    m_output.start(order, slot, limit);
    m_previewing = previewStaff >= 0;
    // Fehlt ein Instrument, spielt Vélin seinen eigenen Klang.
    if (previewStaff < 0 && !problem.isEmpty())
        emit audioExported(problem);
    return {};
}
void VelinBridge::advance(int frames) {
    std::array<float, 1024> dropped{};
    for (; frames > 0 && m_silent && m_output.position() >= 0; frames -= 512)
        m_output.render(dropped.data(), static_cast<uint32_t>(std::min(frames, 512)));
}
bool VelinBridge::openWork(const QString& file) {
    return m_works && (m_works->show(file) || m_works->open(file));
}
bool VelinBridge::showWork(const QString& file) {
    return m_works && m_works->show(file, this);
}
int VelinBridge::works() const {
    return m_works ? m_works->count() : 0;
}
bool VelinBridge::pause(bool paused) {
    return m_output.pause(paused);
}
void VelinBridge::stop() {
    // Fremde Klangerzeuger dürfen sich erst ändern, wenn niemand mehr spielt.
    if (m_instruments->empty())
        m_output.stop();
    else
        m_output.halt();
}
double VelinBridge::place() const {
    return m_output.place();
}
double VelinBridge::struck() const {
    return m_output.placeAt(m_struckAt);
}
int VelinBridge::position() const {
    return m_output.position();
}

void VelinBridge::guides(bool on) {
    if (m_page)
        m_page->setGuides(on);
}
void VelinBridge::viewport(const QRectF& view, qreal unit, const QSizeF& endless, int across) {
    if (m_page)
        m_page->setViewport(view, unit, endless, std::max(1, across));
}
void VelinBridge::log(const QString& text) {
    if (!m_log)
        return;
    const auto time = QDateTime::currentDateTime().toString(Qt::ISODateWithMs);
    m_log->write((time + u' ' + text + u'\n').toUtf8());
    m_log->flush();
}
QString VelinBridge::diagnose(const QString& path) {
    auto file = std::make_unique<QFile>(path);
    if (!file->open(QIODevice::WriteOnly | QIODevice::Append | QIODevice::Text))
        return file->errorString();
    m_log = std::move(file);
    log(QStringLiteral("Vélin %1, Schnittstelle %2, Qt %3, %4")
            .arg(m_coreVersion)
            .arg(m_abiVersion)
            .arg(QString::fromLatin1(qVersion()), QSysInfo::prettyProductName()));
    log(QStringLiteral("Audio: ") + PianoOutput::describe());
    const auto devices = midiDevices();
    if (devices.isEmpty())
        log(QStringLiteral("MIDI: kein Gerät"));
    for (const auto& device : devices)
        log(QStringLiteral("MIDI: ") + device.toMap()[QStringLiteral("name")].toString());
    connect(this, &VelinBridge::midiKey, this, [this](int pitch, int velocity) {
        log(velocity > 0 ? QStringLiteral("MIDI an %1, Stärke %2").arg(pitch).arg(velocity)
                         : QStringLiteral("MIDI aus %1").arg(pitch));
    });
    return {};
}
void VelinBridge::enableMidi() {
    m_midi = std::make_unique<MidiInput>();
    connect(m_midi.get(), &MidiInput::key, this, [this](int pitch, int velocity, quint64 time) {
        m_struckAt = time;
        emit midiKey(pitch, velocity);
        m_struckAt = 0;
    });
    connect(m_midi.get(), &MidiInput::pedal, this, [this](bool down) {
        if (down != std::exchange(m_pedalDown, down))
            emit midiPedal(down);
    });
    connect(m_midi.get(), &MidiInput::machine, this, &VelinBridge::midiMachine);
    connect(m_midi.get(), &MidiInput::changed, this, &VelinBridge::midiDevicesChanged);
}
QVariantList VelinBridge::midiDevices() const {
    return m_midi ? m_midi->devices() : QVariantList();
}
void VelinBridge::chooseMidi(const QString& device) {
    if (m_midi)
        m_midi->choose(device);
}
void VelinBridge::enableSettings(const QString& file) {
    m_settings = std::make_unique<QSettings>(file, QSettings::IniFormat);
}
QString VelinBridge::language() const {
    return Tongue::shared().language();
}
void VelinBridge::speak(const QString& language) {
    Tongue::shared().speak(language);
}
void VelinBridge::follow(QObject* window) {
    auto* engine = qmlEngine(window);
    if (!engine)
        return;
    connect(&Tongue::shared(), &Tongue::changed, engine, &QQmlEngine::retranslate,
            Qt::UniqueConnection);
    connect(&Tongue::shared(), &Tongue::changed, this, &VelinBridge::languageChanged,
            Qt::UniqueConnection);
}
QVariantMap VelinBridge::settings() const {
    const auto text =
        m_settings ? m_settings->value(QStringLiteral("window")).toString() : QString();
    return QJsonDocument::fromJson(text.toUtf8()).object().toVariantMap();
}
void VelinBridge::remember(const QVariantMap& values) {
    const auto text = QJsonDocument(QJsonObject::fromVariantMap(values));
    if (m_settings)
        m_settings->setValue(QStringLiteral("window"),
                             QString::fromUtf8(text.toJson(QJsonDocument::Compact)));
}
QString VelinBridge::keyName(int key, int modifiers) const {
    const auto kept = Qt::KeyboardModifiers(modifiers) & (Qt::ShiftModifier | Qt::ControlModifier |
                                                          Qt::AltModifier | Qt::MetaModifier);
    auto own = kept;
    // Bei Satzzeichen gehört die Umschalttaste schon zum Zeichen.
    if (key > Qt::Key_Space && key < Qt::Key_AsciiTilde + 1 &&
        !(key >= Qt::Key_A && key <= Qt::Key_Z) && !(key >= Qt::Key_0 && key <= Qt::Key_9))
        own.setFlag(Qt::ShiftModifier, false);
    return QKeySequence(QKeyCombination(own, Qt::Key(key))).toString(QKeySequence::PortableText);
}
QString VelinBridge::keyLabel(const QString& name) const {
    return QKeySequence(name, QKeySequence::PortableText).toString(QKeySequence::NativeText);
}
QString VelinBridge::storeSetup(const QUrl& file, const QVariantMap& values) const {
    auto own = QJsonObject::fromVariantMap(values);
    own.insert(QStringLiteral("format"), QStringLiteral("velin-setup"));
    QSaveFile target(file.toLocalFile());
    const auto text = QJsonDocument(own).toJson();
    if (!target.open(QIODevice::WriteOnly) || target.write(text) != text.size() || !target.commit())
        return QStringLiteral("Die Datei ließ sich nicht speichern: ") + target.errorString();
    return {};
}
QVariantMap VelinBridge::readSetup(const QUrl& file) const {
    const auto failed = [](const QString& text) {
        return QVariantMap{{QStringLiteral("error"), text}};
    };
    QFile source(file.toLocalFile());
    if (!source.open(QIODevice::ReadOnly))
        return failed(QStringLiteral("Die Datei ließ sich nicht öffnen: ") + source.errorString());
    if (source.size() > 1024 * 1024)
        return failed(QStringLiteral("Diese Datei ist zu groß für eine Belegung."));
    const auto own = QJsonDocument::fromJson(source.readAll()).object();
    if (own[QStringLiteral("format")] != QStringLiteral("velin-setup"))
        return failed(QStringLiteral("Das ist keine Belegung von Vélin."));
    return own.toVariantMap();
}
void VelinBridge::attachPage(QObject* parent) {
    auto* item = qobject_cast<QQuickItem*>(parent);
    if (item && !m_page) {
        m_page = new ScorePage(item);
        if (auto* engine = qmlEngine(item))
            engine->addImageProvider(QStringLiteral("page"), new PageImages(m_page));
        request(QStringLiteral(R"({"op":"page"})"));
    }
}
void VelinBridge::lead(bool on) {
    if (m_page)
        m_page->setLead(on);
}
qreal VelinBridge::leadWidth(bool always) const {
    return m_page ? m_page->leadWidth(always) : 0;
}
QVariantMap VelinBridge::partAt(int page, qreal x, qreal y, qreal reach) const {
    return m_page ? m_page->partAt(page, {x, y}, reach) : QVariantMap();
}
bool VelinBridge::holds(int seq) const {
    return m_page && m_page->holds(seq);
}
QStringList VelinBridge::partsAt(int page, qreal x, qreal y, qreal reach) const {
    return m_page ? m_page->partsAt(page, {x, y}, reach) : QStringList();
}
QVariantMap VelinBridge::headAt(int page, qreal x, qreal y, qreal reach) const {
    return m_page ? m_page->headAt(page, {x, y}, reach) : QVariantMap();
}
void VelinBridge::animate(bool on) {
    if (m_page)
        m_page->animate(on);
}
void VelinBridge::hush(bool on) {
    if (m_page)
        m_page->hush(on);
}
qreal VelinBridge::fuse(QObject* window) const {
    return Top::fuse(qobject_cast<QWindow*>(window));
}
void VelinBridge::edited(QObject* window, bool on) const {
    Top::edited(qobject_cast<QWindow*>(window), on);
}
void VelinBridge::tapped(QObject* window) const {
    Top::tapped(qobject_cast<QWindow*>(window));
}
void VelinBridge::brink(QObject* window, int side) {
    const QPointer<VelinBridge> own(this);
    Top::brink(qobject_cast<QWindow*>(window), side, [own, side] {
        if (own)
            QMetaObject::invokeMethod(
                own, [own, side] { emit own->brinkTaken(side); }, Qt::QueuedConnection);
    });
}
bool VelinBridge::beyond(QObject* window, int side) const {
    return Top::beyond(qobject_cast<QWindow*>(window), side);
}
int VelinBridge::moving() const {
    return m_page ? m_page->moving() : 0;
}
int VelinBridge::motionFrames() const {
    return m_page ? m_page->motionFrames() : 0;
}
QVariantMap VelinBridge::within(int page, qreal x, qreal y, qreal width, qreal height) const {
    return m_page ? m_page->within(page, {x, y, width, height}) : QVariantMap();
}
QVariantList VelinBridge::restAt(int staff, int voice, int slot) const {
    return m_page ? m_page->restAt(staff, voice, slot) : QVariantList();
}
QVariantMap VelinBridge::part(const QString& name) const {
    return m_page ? m_page->part(name) : QVariantMap();
}
void VelinBridge::lift(const QString& name, qreal x, qreal y, bool visible) {
    if (m_page)
        m_page->lift(name, {x, y}, visible);
}
void VelinBridge::choose(const QVariantList& notes, const QStringList& parts, QPointF by,
                         bool pulse) {
    if (m_page)
        m_page->choose(notes, parts, by, pulse);
}
void VelinBridge::tick() const {
    Touch::tick();
}
QColor VelinBridge::tint(bool dark, bool contrast) const {
    return ScorePage::tint(dark, contrast);
}
bool VelinBridge::systemContrast() const {
    return Touch::contrast();
}
void VelinBridge::frameChoice(bool on) {
    if (m_page)
        m_page->frameChoice(on);
}
void VelinBridge::appearance(const QString& title, const QString& author, bool dark) {
    if (m_page)
        m_page->setAppearance(title, author, dark);
}
QString VelinBridge::saveSnippet(const QUrl& file, int page, const QRectF& area) const {
    if (!m_page || !file.isLocalFile())
        return QStringLiteral("Lokalen Speicherort wählen.");
    return m_page->saveSnippet(file.toLocalFile(), page, area);
}
bool VelinBridge::copySnippet(int page, const QRectF& area) const {
    // Viele Programme zeigen durchsichtige Bilder auf Schwarz.
    const auto image = m_page ? m_page->snippet(page, area, 300, true) : QImage();
    if (!image.isNull())
        QGuiApplication::clipboard()->setImage(image);
    return !image.isNull();
}
void VelinBridge::copyText(const QString& text) const {
    QGuiApplication::clipboard()->setText(text);
}
namespace {
const auto kNotes = QStringLiteral("application/x-velin-notes");
}
void VelinBridge::enableClipboard() {
    m_lending = true;
    // Das System meldet fremde Änderungen, sobald Vélin wieder vorn ist.
    connect(QGuiApplication::clipboard(), &QClipboard::dataChanged, this, &VelinBridge::clipChanged,
            Qt::UniqueConnection);
}
void VelinBridge::lendClip() {
    if (!m_lending)
        return;
    const auto text = ask({{QStringLiteral("op"), QStringLiteral("lend")}})[QStringLiteral("text")]
                          .toString()
                          .toUtf8();
    const auto line = text.indexOf('\n');
    if (line < 0)
        return;
    m_clip = text.first(line);
    auto* data = new QMimeData;
    data->setData(kNotes, text);
    QGuiApplication::clipboard()->setMimeData(data);
}
QVariant VelinBridge::takeClip() {
    const auto* data = m_lending ? QGuiApplication::clipboard()->mimeData() : nullptr;
    if (!data || !data->hasFormat(kNotes))
        return {};
    const auto text = data->data(kNotes);
    const auto head = text.first(std::max<qsizetype>(text.indexOf('\n'), 0));
    if (head.isEmpty() || head == m_clip)
        return {};
    m_clip = head;
    const auto reply = ask({{QStringLiteral("op"), QStringLiteral("adopt")},
                            {QStringLiteral("text"), QString::fromUtf8(text)}});
    if (reply.contains(QStringLiteral("error")))
        return QVariantMap{{QStringLiteral("error"), reply[QStringLiteral("error")].toString()}};
    return reply[QStringLiteral("clip")].toObject().toVariantMap();
}
QRectF VelinBridge::tighten(int page, const QRectF& area) const {
    return m_page ? m_page->tighten(page, area) : area;
}
int VelinBridge::pageCount() const {
    return m_page ? m_page->pages() : 0;
}
QString VelinBridge::printPages(int from, int to) {
    QTemporaryDir folder;
    const auto path = folder.filePath(QStringLiteral("Druck.pdf"));
    if (!m_page || !folder.isValid())
        return QStringLiteral("Noch keine Seite verfügbar.");
    if (const auto problem = m_page->exportFile(path, from, to); !problem.isEmpty())
        return problem;
    return Printer::show(path, m_page->title());
}
QString VelinBridge::prepareSound(std::shared_ptr<VelinPlayer>& player) {
    if (m_exporting)
        return m_filming ? QStringLiteral("Ein Video entsteht bereits.")
                         : QStringLiteral("Eine Audiodatei wird bereits erstellt.");
    // Fremde Instrumente spielen immer nur an einer Stelle.
    if (const auto problem = loadInstruments(); !problem.isEmpty())
        return problem;
    if (!m_instruments->empty())
        stop();
    m_instruments->silence();
    m_instruments->offline(true);
    player.reset(velin_player_new(m_editor, 0, 1.0, -2), velin_player_free);
    if (player && velin_player_remaining(player.get()) > 0)
        return {};
    player.reset();
    m_instruments->offline(false);
    return QStringLiteral("Keine spielbaren Noten.");
}
QString VelinBridge::filmProblem() const {
    return m_noFilm ? QStringLiteral("Der Videobaustein fehlt. Ton und Seiten lassen sich "
                                     "weiterhin einzeln exportieren.")
                    : Film::problem();
}
QString VelinBridge::record(const QString& path, const QVariantMap& wish) {
    if (m_exporting)
        return QStringLiteral("Eine Audiodatei wird bereits erstellt.");
    if (const auto problem = loadInstruments(); !problem.isEmpty())
        return problem;
    const auto own = [&](const char* key, const QVariant& usual = {}) {
        return QJsonValue::fromVariant(wish.value(QLatin1StringView(key), usual));
    };
    const auto part = own("part", -1).toInt(-1);
    const auto reply = ask({{QStringLiteral("op"), QStringLiteral("practice")},
                            {QStringLiteral("part"), part < 0 ? QJsonValue() : QJsonValue(part)},
                            {QStringLiteral("mode"), own("mode", QStringLiteral("front"))},
                            {QStringLiteral("depth"), own("depth", 100)},
                            {QStringLiteral("cues"), own("cues", false)}});
    if (reply.contains(QStringLiteral("error")))
        return reply[QStringLiteral("error")].toString();
    // Fremde Instrumente spielen immer nur an einer Stelle.
    if (!m_instruments->empty())
        stop();
    m_instruments->silence();
    m_instruments->offline(true);
    auto* order = velin_order_new(m_editor, 0, own("speed", 1.0).toDouble(1), -2);
    if (!order) {
        m_instruments->offline(false);
        return QStringLiteral("Keine spielbaren Noten.");
    }
    m_exporting = true;
    m_cancelled = false;
    const auto word = [&](const char* key) { return own(key).toString(); };
    const Share::Label label{word("title"), word("artist"), word("writer"), word("rights")};
    m_exports.start([this, path, order, label, bits = own("bits", 24).toInt(24)] {
        const std::unique_ptr<VelinPlayer, decltype(&velin_player_free)> player(
            velin_order_play(order), velin_player_free);
        int last = -1;
        auto result = player ? PianoOutput::save(path, player.get(), bits,
                                                 [&](double share) {
                                                     const int now = static_cast<int>(share * 200);
                                                     if (now != last)
                                                         emit soundProgress(share);
                                                     last = now;
                                                     return !m_cancelled;
                                                 })
                             : QStringLiteral("Keine spielbaren Noten.");
        if (result.isEmpty() && path.endsWith(QStringLiteral(".m4a"), Qt::CaseInsensitive))
            result = Share::label(path, label);
        QMetaObject::invokeMethod(this, [this, result] {
            m_exporting = false;
            m_instruments->offline(false);
            emit soundDone(result);
        });
    });
    return {};
}
void VelinBridge::cancelRecord() {
    m_cancelled = true;
}
QString VelinBridge::freshPath(const QUrl& folder, const QString& name,
                               const QString& suffix) const {
    static const QRegularExpression odd(QStringLiteral(R"([/\\:\x00-\x1f])"));
    auto own = name.trimmed().replace(odd, QStringLiteral("-"));
    while (own.startsWith(u'.'))
        own.remove(0, 1);
    if (own.isEmpty())
        own = QStringLiteral("Ohne Titel");
    const QDir home(folder.toLocalFile());
    auto path = home.filePath(own + suffix);
    for (int i = 2; QFileInfo::exists(path); ++i)
        path = home.filePath(QStringLiteral("%1 %2").arg(own).arg(i) + suffix);
    return path;
}
QString VelinBridge::usualFolder() const {
    return QStandardPaths::writableLocation(QStandardPaths::DocumentsLocation);
}
bool VelinBridge::makeFolder(const QString& path) const {
    return QDir().mkpath(path);
}
void VelinBridge::dropEmpty(const QStringList& folders) const {
    for (const auto& path : folders)
        QDir().rmdir(path);
}
bool VelinBridge::cancelExport() {
    m_cancelled = true;
    return m_filming;
}
namespace {
/// Weg des Strichs durch jedes System, wie ihn auch die Wiedergabe zeigt: ohne
/// Sprung am Taktstrich und mit weichen Übergängen.
QList<Film::Row> filmRows(const QJsonObject& state, double turn) {
    const auto bars = state[QStringLiteral("bars")].toArray();
    const auto places = state[QStringLiteral("systems")].toArray();
    const auto end = state[QStringLiteral("end")].toDouble();
    const auto start = [&](qsizetype bar) {
        return bar < bars.size() ? bars[bar][QStringLiteral("start")].toDouble() : end;
    };
    QList<qsizetype> systems;
    for (qsizetype i = 0; i < bars.size(); ++i)
        if (bars[i][QStringLiteral("first")].toBool())
            systems.append(i);
    std::set<double> onsets;
    for (const auto& event : state[QStringLiteral("events")].toArray())
        if (!event[QStringLiteral("pitches")].toArray().isEmpty())
            onsets.insert(event[QStringLiteral("slot")].toDouble());
    QList<Film::Row> rows;
    for (qsizetype row = 0; row < systems.size() && row < places.size(); ++row) {
        const auto last = row + 1 < systems.size() ? systems.at(row + 1) : bars.size();
        const auto place = places[row].toArray();
        const auto lines = place[1].toArray();
        const auto top = lines[0].toDouble();
        const int page = place[0].toInt();
        const auto aside = page % 2 != 0 ? turn : 0.;
        Film::Row own{start(systems.at(row)), start(last), page, top, 0, {}, {}};
        own.height = lines.last().toDouble() - top;
        for (auto k = systems.at(row); k < last; ++k) {
            const auto columns = bars[k][QStringLiteral("columns")].toArray();
            const auto from = start(k);
            const auto to = from + bars[k][QStringLiteral("ticks")].toDouble();
            const auto when = [&](qsizetype i) { return from + columns[i][0].toDouble(); };
            const auto where = [&](qsizetype i) { return aside + columns[i][1].toDouble(); };
            if (columns.size() < 2)
                continue;
            // Gleichmäßige Abstände fehlen in den Spalten, deshalb zählen auch
            // die Einsätze der Noten.
            std::set<double> times(onsets.lower_bound(from), onsets.lower_bound(to));
            for (qsizetype i = 0; i < columns.size(); ++i)
                if (when(i) < to)
                    times.insert(when(i));
            qsizetype i = 1;
            for (const auto time : times) {
                while (i < columns.size() - 1 && when(i) <= time)
                    ++i;
                own.points.append(
                    {time, where(i - 1) + (where(i) - where(i - 1)) * (time - when(i - 1)) /
                                              (when(i) - when(i - 1))});
            }
            if (k == last - 1)
                own.points.append({to, where(columns.size() - 1)});
        }
        QList<double> pace;
        for (qsizetype i = 1; i < own.points.size(); ++i) {
            const auto way = own.points.at(i) - own.points.at(i - 1);
            pace.append(way.y() / way.x());
        }
        for (qsizetype i = 0; i < own.points.size(); ++i) {
            const auto before = pace.value(std::max<qsizetype>(i - 1, 0));
            const auto after = pace.value(std::min(i, pace.size() - 1));
            own.slopes.append(i == 0 || i == pace.size() ? (i == 0 ? after : before)
                              : before > 0 && after > 0  ? 2 * before * after / (before + after)
                                                         : 0.);
        }
        rows.append(own);
    }
    return rows;
}
}  // namespace
QString VelinBridge::exportFilm(const QUrl& file) {
    if (!m_page || !file.isLocalFile())
        return QStringLiteral("Lokalen Speicherort wählen.");
    if (const auto problem = filmProblem(); !problem.isEmpty())
        return problem;
    const auto state = ask({{QStringLiteral("op"), QStringLiteral("state")}});
    auto reel = m_page->reel();
    const auto page = state[QStringLiteral("frame")][QStringLiteral("page")];
    reel.rows = filmRows(state, page[QStringLiteral("turn")].toDouble());
    if (reel.tiles.isEmpty() || reel.rows.isEmpty())
        return QStringLiteral("Noch keine Seite verfügbar.");
    std::shared_ptr<VelinPlayer> player;
    if (const auto problem = prepareSound(player); !problem.isEmpty())
        return problem;
    m_exporting = m_filming = true;
    m_cancelled = false;
    m_sound = QStringLiteral("Video");
    m_exports.start([this, path = file.toLocalFile(), player, reel = std::move(reel)]() mutable {
        const auto result = Film::save(path, std::move(reel), player.get(), [this](int percent) {
            emit exportProgress(percent);
            return !m_cancelled;
        });
        emit waveFinished(result);
    });
    return QStringLiteral("Video entsteht …");
}
QString VelinBridge::exportPage(const QUrl& file, int bits, int from, int to) {
    if (!m_page || !file.isLocalFile())
        return QStringLiteral("Lokalen Speicherort wählen.");
    const auto path = file.toLocalFile();
    const auto kind = QFileInfo(path).suffix().toLower();
    if (const QStringList audio{QStringLiteral("wav"), QStringLiteral("flac"),
                                QStringLiteral("m4a")};
        audio.contains(kind)) {
        std::shared_ptr<VelinPlayer> player;
        if (const auto problem = prepareSound(player); !problem.isEmpty())
            return problem;
        m_exporting = true;
        m_exports.start([this, path, player, bits] {
            const auto result = PianoOutput::save(path, player.get(), bits);
            emit waveFinished(result);
        });
        m_sound = kind.toUpper();
        return m_sound + QStringLiteral(" wird erstellt …");
    }
    return m_page->exportFile(path, from, to);
}

QString VelinBridge::pack(const QString& order) {
    if (m_pack)
        return QStringLiteral("Ein Export läuft noch.");
    auto folder = std::make_unique<QTemporaryDir>();
    const auto fail = QStringLiteral("Der Export ließ sich nicht vorbereiten.");
    if (!folder->isValid())
        return fail;
    const auto twin = folder->filePath(QStringLiteral("Stand.velin"));
    const auto reply =
        ask({{QStringLiteral("op"), QStringLiteral("twin")}, {QStringLiteral("path"), twin}});
    if (reply.contains(QStringLiteral("error")))
        return reply[QStringLiteral("error")].toString();
    auto own = QJsonDocument::fromJson(order.toUtf8()).object();
    own[QStringLiteral("document")] = twin;
    own[QStringLiteral("recorded")] = m_recorded;
    QFile file(folder->filePath(QStringLiteral("Auftrag.json")));
    const auto text = QJsonDocument(own).toJson(QJsonDocument::Compact);
    if (!file.open(QIODevice::WriteOnly) || file.write(text) != text.size())
        return fail;
    file.close();
    m_packFolder = std::move(folder);
    m_packed = false;
    m_pack = std::make_unique<QProcess>();
    m_pack->setProcessChannelMode(QProcess::ForwardedErrorChannel);
    auto surroundings = QProcessEnvironment::systemEnvironment();
    // Ohne Fenster und ohne Eintrag im Dock.
    surroundings.insert(QStringLiteral("QT_QPA_PLATFORM"), QStringLiteral("offscreen"));
    m_pack->setProcessEnvironment(surroundings);
    connect(m_pack.get(), &QProcess::readyReadStandardOutput, this, &VelinBridge::readPack);
    const auto end = [this] {
        if (!m_pack)
            return;
        readPack();
        m_pack.release()->deleteLater();
        m_packFolder.reset();
        emit packDone(m_packed ? QString()
                               : QStringLiteral("Der Export wurde unerwartet beendet."));
    };
    connect(m_pack.get(), &QProcess::finished, this, end);
    connect(m_pack.get(), &QProcess::errorOccurred, this, [end](QProcess::ProcessError error) {
        if (error == QProcess::FailedToStart)
            end();
    });
#ifndef Q_OS_WIN
    // Sonst kopiert das System erst die Speichertabellen des ganzen Fensters.
    m_pack->setUnixProcessParameters(QProcess::UnixProcessFlag::UseVFork);
#endif
    m_pack->start(QCoreApplication::applicationFilePath(), {Pack::option, file.fileName()});
    return {};
}
void VelinBridge::readPack() {
    while (m_pack && m_pack->canReadLine()) {
        const auto line = QJsonDocument::fromJson(m_pack->readLine()).object();
        const auto at = line[QStringLiteral("at")].toInt(-1);
        if (line.contains(QStringLiteral("end"))) {
            m_packed = true;
        } else if (line.contains(QStringLiteral("share"))) {
            emit packShare(at, line[QStringLiteral("share")].toDouble());
        } else if (at >= 0) {
            emit packed(at, line[QStringLiteral("problem")].toString(),
                        line[QStringLiteral("lost")].toVariant().toStringList());
        }
    }
}
void VelinBridge::cancelPack() {
    // Das Ende der Eingabe ist das Zeichen, auch wenn Vélin abstürzt.
    if (m_pack)
        m_pack->closeWriteChannel();
}
QVariantMap VelinBridge::shareCopy(const QUrl& parent, const QVariantMap& wish) {
    const auto fail = [](const QString& why) {
        return QVariantMap{{QStringLiteral("error"), why}};
    };
    if (!m_page || !parent.isLocalFile())
        return fail(QStringLiteral("Lokalen Speicherort wählen."));
    const auto word = [&](const char* key) {
        return wish.value(QLatin1StringView(key)).toString().trimmed();
    };
    static const QRegularExpression odd(QStringLiteral(R"([/\\:\x00-\x1f])"));
    auto name = word("title").replace(odd, QStringLiteral("-"));
    while (name.startsWith(u'.'))
        name.remove(0, 1);
    if (name.isEmpty())
        name = QStringLiteral("Ohne Titel");
    // Nie in einen vorhandenen Ordner schreiben.
    const QDir home(parent.toLocalFile());
    auto own = name + QStringLiteral(" (Freigabe)");
    for (int i = 2; home.exists(own); ++i)
        own = name + QStringLiteral(" (Freigabe %1)").arg(i);
    if (!home.mkpath(own))
        return fail(QStringLiteral("Der Ordner lässt sich hier nicht anlegen."));
    const QDir folder(home.filePath(own));
    QStringList files;
    const auto next = [&](const char* suffix) {
        files.append(folder.filePath(name + QLatin1StringView(suffix)));
        return files.last();
    };
    if (wish.value(QStringLiteral("pdf")).toBool())
        if (const auto problem = m_page->exportFile(next(".pdf")); !problem.isEmpty())
            return fail(problem);
    if (wish.value(QStringLiteral("notes")).toBool()) {
        const auto answer = ask({{QStringLiteral("op"), QStringLiteral("musicxml")},
                                 {QStringLiteral("path"), next(".mxl")}});
        if (answer.contains(QStringLiteral("error")))
            return fail(answer[QStringLiteral("error")].toString());
    }
    const QRectF whole(0, 0, wish.value(QStringLiteral("width")).toDouble(),
                       wish.value(QStringLiteral("height")).toDouble());
    if (const auto image = m_page->snippet(0, whole, 100, true);
        image.isNull() || !image.save(next(".png")))
        return fail(QStringLiteral("Das Vorschaubild ließ sich nicht schreiben."));
    QFile about(folder.filePath(QStringLiteral("Angaben.txt")));
    if (!about.open(QIODevice::WriteOnly))
        return fail(about.errorString());
    for (const auto& [key, label] :
         {std::pair{"title", "Titel"}, std::pair{"subtitle", "Untertitel"},
          std::pair{"author", "Komponist"}, std::pair{"lyricist", "Textdichter"},
          std::pair{"rights", "Rechte"}})
        if (!word(key).isEmpty())
            about.write(
                (QString::fromUtf8(label) + QStringLiteral(": ") + word(key) + u'\n').toUtf8());
    files.append(about.fileName());
    about.close();
    bool waiting = false;
    if (wish.value(QStringLiteral("sound")).toBool()) {
        std::shared_ptr<VelinPlayer> player;
        // Ohne spielbare Noten bleibt der Rest trotzdem brauchbar.
        const auto problem = prepareSound(player);
        if (!problem.isEmpty())
            return {{QStringLiteral("folder"), folder.path()},
                    {QStringLiteral("files"), files},
                    {QStringLiteral("note"), problem}};
        waiting = m_exporting = true;
        m_sound = QStringLiteral("Freigabekopie");
        const Share::Label label{word("title"), word("author"), word("author"), word("rights")};
        m_exports.start([this, path = next(".m4a"), player, label] {
            auto result = PianoOutput::save(path, player.get(), 16);
            if (result.isEmpty())
                result = Share::label(path, label);
            emit waveFinished(result);
        });
    }
    return {{QStringLiteral("folder"), folder.path()},
            {QStringLiteral("files"), files},
            {QStringLiteral("waiting"), waiting}};
}
bool VelinBridge::offer(const QStringList& files, QWindow* window) const {
    return Share::offer(files, window);
}
void VelinBridge::reveal(const QString& path) const {
    Share::reveal(path);
}

void VelinBridge::enableExtensions(const QString& folder) {
    m_extensions.use(folder);
}
QVariantList VelinBridge::extensions() const {
    QVariantList all;
    for (const auto& own : m_extensions.list())
        all.append(own.toVariantMap());
    return all;
}
QString VelinBridge::installExtension(const QString& file) {
    return m_extensions.install(file);
}
QString VelinBridge::enableExtension(const QString& id, bool on) {
    return m_extensions.enable(id, on);
}
QString VelinBridge::removeExtension(const QString& id) {
    return m_extensions.remove(id);
}
QVariantMap VelinBridge::runExtension(const QString& id, const QString& command,
                                      const QVariantMap& selection) {
    return m_extensions
        .run(id, command, ask({{QStringLiteral("op"), QStringLiteral("state")}}),
             QJsonObject::fromVariantMap(selection), Extensions::quick)
        .toVariantMap();
}
void VelinBridge::listen(const QString& path) {
    m_exports.start([this, path] { emit heard(QString::fromUtf8(Listen::melody(path))); });
}

VelinBridge::VelinBridge(QObject* parent)
    : QObject(parent), m_abiVersion(static_cast<int>(velin_abi_version())),
      m_coreVersion(QString::fromUtf8(velin_core_version())),
      m_applicationName(QString::fromUtf8(velin_application_name())),
      m_debugBuild(velin_is_debug_build() != 0U) {
    Sketch::declare();
    if (m_abiVersion != static_cast<int>(VELIN_ABI_VERSION)) {
        qFatal("Vélin-ABI-Version passt nicht: Header %u, Rust %d.",
               static_cast<unsigned>(VELIN_ABI_VERSION), m_abiVersion);
    }
    connect(
        this, &VelinBridge::waveFinished, this,
        [this](const QString& result) {
            m_exporting = m_filming = false;
            m_instruments->offline(false);
            emit audioExported(result.isEmpty() ? m_sound + QStringLiteral(" gespeichert.")
                                                : result);
        },
        Qt::QueuedConnection);
    // Ob etwas klingt, stellt sich erst auf dem Tonthread heraus.
    m_output.failed = [this](uint32_t turn, const QString& problem) {
        QMetaObject::invokeMethod(this, [this, turn, problem] {
            if (turn != m_output.turn())
                return;
            m_output.stop();
            emit unheard(problem, m_previewing);
        });
    };
    m_editor = velin_editor_new();
    if (!m_editor)
        qFatal("Unable to initialize the piano document");
    m_instruments = std::make_unique<Instruments>(m_editor);
}

QStringList VelinBridge::partFiles(const QUrl& folder, const QVariantList& parts) {
    const auto list = ask({{QStringLiteral("op"), QStringLiteral("instruments")}});
    const auto all = list[QStringLiteral("instruments")].toArray();
    const auto title = m_page ? m_page->title() : QString();
    QStringList files;
    for (const auto& value : parts) {
        const int part = value.toInt();
        auto name = part < 0 ? title
                             : title + QStringLiteral(" - ") +
                                   all.at(part)[QStringLiteral("name")].toString();
        name.replace(QRegularExpression(QStringLiteral(R"([/:\\])")), QStringLiteral("-"));
        while (name.startsWith(QLatin1Char('.')))
            name.remove(0, 1);
        const QDir target(folder.toLocalFile());
        auto path = target.filePath(name + QStringLiteral(".pdf"));
        for (int i = 2; files.contains(path, Qt::CaseInsensitive); ++i)
            path = target.filePath(QStringLiteral("%1 %2.pdf").arg(name).arg(i));
        files.append(path);
    }
    return files;
}
QStringList VelinBridge::existing(const QStringList& files) const {
    QStringList found;
    std::ranges::copy_if(files, std::back_inserter(found),
                         [](const QString& f) { return QFileInfo::exists(f); });
    return found;
}
QString VelinBridge::exportParts(const QStringList& files, const QVariantList& parts) {
    if (!m_page || parts.isEmpty() || (files.size() != 1 && files.size() != parts.size()))
        return QStringLiteral("Wähle mindestens eine Stimme.");
    const bool together = files.size() == 1;
    const auto show = [&](int part) {
        const auto wanted = part < 0 ? QJsonValue(QJsonValue::Null) : QJsonValue(part);
        return !ask({{QStringLiteral("op"), QStringLiteral("lens")},
                     {QStringLiteral("part"), wanted},
                     {QStringLiteral("written"), part >= 0}})
                    .contains(QStringLiteral("error"));
    };
    const auto error = QStringLiteral("Die Stimmen konnten nicht ausgegeben werden.");
    if (!together) {
        for (int i = 0; i < files.size(); ++i) {
            if (!show(parts.at(i).toInt()))
                return error;
            if (const auto problem = m_page->exportFile(files.at(i)); !problem.isEmpty())
                return problem;
        }
        return {};
    }
    QSaveFile file(files.constFirst());
    if (!file.open(QIODevice::WriteOnly))
        return file.errorString();
    QPdfWriter pdf(&file);
    std::unique_ptr<QPainter> painter;
    for (const auto& part : parts) {
        if (!show(part.toInt()))
            return error;
        const bool more = painter != nullptr;
        if (!more) {
            m_page->prepare(pdf, m_page->title());
            painter = std::make_unique<QPainter>(&pdf);
        }
        if (!painter->isActive() || !m_page->print(pdf, *painter, more))
            return error;
    }
    if (!painter->end())
        return error;
    painter.reset();
    return file.commit() ? QString() : file.errorString();
}
void VelinBridge::enableTemplates(const QString& folder) {
    m_templates = folder;
}
QString VelinBridge::templateFolder() const {
    return m_templates;
}
bool VelinBridge::discardTemplate(const QString& name) {
    const auto path = m_templates + QLatin1Char('/') + name + QStringLiteral(".velin");
    return !m_templates.isEmpty() && !name.contains(QLatin1Char('/')) && QFile::moveToTrash(path);
}

QString VelinBridge::coreVersion() const {
    return m_coreVersion;
}

int VelinBridge::abiVersion() const {
    return m_abiVersion;
}

QString VelinBridge::applicationName() const {
    return m_applicationName;
}

bool VelinBridge::debugBuild() const {
    return m_debugBuild;
}

VelinBridge::~VelinBridge() {
    m_output.halt();
    // Auch ein Export endet mit dem Fenster, ohne halbe Dateien.
    if (m_pack) {
        m_pack->disconnect(this);
        cancelPack();
        m_pack->waitForFinished(4000);
        m_pack.reset();
    }
    // Ein halbes Video hält das Schließen nicht auf.
    m_cancelled = true;
    m_exports.waitForDone();
    m_instruments.reset();
    velin_editor_free(m_editor);
}

QJsonObject VelinBridge::ask(const QJsonObject& command) {
    const auto text = QJsonDocument(command).toJson(QJsonDocument::Compact);
    return QJsonDocument::fromJson(request(QString::fromUtf8(text)).toUtf8()).object();
}
QVariantList VelinBridge::instruments(bool effects) const {
    return Instruments::available(effects);
}
QString VelinBridge::loadInstruments() {
    const auto op = QStringLiteral("op");
    const auto kind = QStringLiteral("voices");
    const auto reply = ask({{op, kind}});
    if (m_exporting && !m_instruments->empty())
        return QStringLiteral("Die Audiodatei entsteht gerade, danach geht es weiter.");
    QStringList problems;
    for (const auto& problem : reply[QStringLiteral("problems")].toArray())
        problems.append(problem.toString());
    const auto own = m_instruments->sync(reply[kind].toArray(), [&](int strip, int place) {
        QJsonObject wanted{{op, kind}, {QStringLiteral("strip"), strip}};
        if (place >= 0)
            wanted[QStringLiteral("place")] = place;
        return ask(wanted)[QStringLiteral("state")].toString();
    });
    if (!own.isEmpty())
        problems.append(own);
    return problems.join(QLatin1Char('\n'));
}
QString VelinBridge::showInstrument(int strip, int place) {
    stop();
    const auto problem = loadInstruments();
    return problem.isEmpty() ? m_instruments->show(strip, place) : problem;
}
bool VelinBridge::storeInstruments() {
    bool any = false;
    const auto kind = QStringLiteral("voices");
    const auto voices = ask({{QStringLiteral("op"), kind}})[kind].toArray();
    for (const auto& value : voices) {
        const auto voice = value.toObject();
        const auto strip = voice[QStringLiteral("strip")];
        const auto place = voice[QStringLiteral("place")];
        const auto state = m_instruments->changed(strip.toInt(), place.toInt(-1));
        if (state.isEmpty())
            continue;
        any = true;
        if (place.isDouble()) {
            ask({{QStringLiteral("op"), QStringLiteral("rack")},
                 {QStringLiteral("action"), QStringLiteral("state")},
                 {QStringLiteral("strip"), strip},
                 {QStringLiteral("place"), place},
                 {QStringLiteral("state"), state}});
            continue;
        }
        ask({{QStringLiteral("op"), QStringLiteral("voice")},
             {QStringLiteral("strip"), strip},
             {QStringLiteral("id"), voice[QStringLiteral("id")]},
             {QStringLiteral("name"), voice[QStringLiteral("name")]},
             {QStringLiteral("state"), state}});
    }
    if (any) {
        stop();
        loadInstruments();
    }
    return any;
}
void VelinBridge::useRecordedSounds() {
    m_recorded = true;
    ask({{QStringLiteral("op"), QStringLiteral("recorded")}, {QStringLiteral("on"), true}});
}

QUrl VelinBridge::fileUrl(const QString& path) const {
    return QUrl::fromLocalFile(path);
}
QString VelinBridge::localPath(const QUrl& url) const {
    return url.toLocalFile();
}

QString VelinBridge::enableRecovery(const QString& directory) {
    const QJsonObject command{{QStringLiteral("op"), QStringLiteral("recovery")},
                              {QStringLiteral("path"), directory}};
    const auto reply =
        request(QString::fromUtf8(QJsonDocument(command).toJson(QJsonDocument::Compact)));
    return QJsonDocument::fromJson(reply.toUtf8())
        .object()
        .value(QStringLiteral("error"))
        .toString();
}

QByteArray VelinBridge::ask(const QString& command) {
    QByteArray response;
    const auto bytes = command.toUtf8();
    const auto status = velin_editor_request(m_editor, bytes.constData(), &response,
                                             [](void* context, const char* text) noexcept {
                                                 *static_cast<QByteArray*>(context) = text;
                                             });
    if (status != 0)
        return QByteArrayLiteral(R"({"error":"Fehler im Dokumentkern"})");
    return response;
}
QString VelinBridge::request(const QString& command) {
    auto response = ask(command);
    // Hinter dem Zeilenumbruch steht der Teil für die Seitenzeichnung.
    const auto line = response.indexOf('\n');
    if (line >= 0) {
        if (m_page)
            m_page->apply(
                QJsonDocument::fromJson(QByteArray::fromRawData(response.constData() + line + 1,
                                                                response.size() - line - 1))
                    .object());
        response.truncate(line);
    }
    return QString::fromUtf8(response);
}
QStringList VelinBridge::foreseen() {
    auto parts = ask(QStringLiteral(R"({"op":"foreseen"})")).split('\n');
    if (parts.size() == 5 && m_page)
        m_page->foresee(parts.takeLast());
    QStringList texts;
    for (const auto& part : parts)
        texts.append(QString::fromUtf8(part));
    return texts;
}
