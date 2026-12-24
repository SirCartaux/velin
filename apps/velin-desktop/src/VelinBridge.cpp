// SPDX-License-Identifier: GPL-3.0-or-later

#include "VelinBridge.h"

#include "ScorePage.h"
#include "velin/ui_bridge.h"

#include <QDebug>
#include <QFileInfo>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>

bool VelinBridge::hasOutput() const {
#ifdef Q_OS_MACOS
    return QGuiApplication::platformName() != QStringLiteral("offscreen");
#else
    return false;
#endif
}
QString VelinBridge::play(int slot, double speed, int previewStaff) {
    if (!hasOutput())
        return QStringLiteral("Kein Wiedergabegerät verfügbar.");
    if (slot < 0)
        return QStringLiteral("Start außerhalb des Stücks.");
    m_previewStop.stop();
    if (m_exporting && !m_instruments->empty())
        return QStringLiteral("Die Audiodatei entsteht gerade, danach geht es weiter.");
    m_output.stop();
    const auto problem = loadInstruments();
    m_instruments->silence();
    auto* player = velin_player_new(m_editor, static_cast<uint32_t>(slot), speed, previewStaff);
    const auto result = m_output.start(player, slot);
    if (result.isEmpty() && previewStaff >= 0)
        m_previewStop.start(420);
    // Fehlt ein Instrument, spielt Vélin seinen eigenen Klang.
    if (result.isEmpty() && previewStaff < 0 && !problem.isEmpty())
        emit audioExported(problem);
    return result;
}
bool VelinBridge::pause(bool paused) {
    return m_output.pause(paused);
}
void VelinBridge::stop() {
    m_previewStop.stop();
    m_output.stop();
}
double VelinBridge::place() const {
    return m_output.place();
}
int VelinBridge::position() const {
    return m_output.position();
}

void VelinBridge::viewport(const QRectF& view, qreal unit, const QSizeF& endless) {
    if (m_page)
        m_page->setViewport(view, unit, endless);
}
void VelinBridge::enableMidi() {
    m_midi = std::make_unique<MidiInput>();
    connect(m_midi.get(), &MidiInput::key, this, &VelinBridge::midiKey);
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
void VelinBridge::attachPage(QObject* parent) {
    auto* item = qobject_cast<QQuickItem*>(parent);
    if (item && !m_page) {
        m_page = new ScorePage(item);
        request(QStringLiteral(R"({"op":"page"})"));
    }
}
QVariantMap VelinBridge::partAt(int page, qreal x, qreal y, qreal reach) const {
    return m_page ? m_page->partAt(page, {x, y}, reach) : QVariantMap();
}
QVariantMap VelinBridge::part(const QString& name) const {
    return m_page ? m_page->part(name) : QVariantMap();
}
void VelinBridge::lift(const QString& name, qreal x, qreal y, bool visible) {
    if (m_page)
        m_page->lift(name, {x, y}, visible);
}
void VelinBridge::appearance(const QString& title, const QString& author, bool dark) {
    if (m_page)
        m_page->setAppearance(title, author, dark);
}
QString VelinBridge::exportPage(const QUrl& file, int bits) {
    if (!m_page || !file.isLocalFile())
        return QStringLiteral("Lokalen Speicherort wählen.");
    const auto path = file.toLocalFile();
    if (QFileInfo(path).suffix().toLower() == QStringLiteral("wav")) {
        if (m_exporting)
            return QStringLiteral("Eine Audiodatei wird bereits erstellt.");
        // Fremde Instrumente spielen immer nur an einer Stelle.
        if (const auto problem = loadInstruments(); !problem.isEmpty())
            return problem;
        if (!m_instruments->empty())
            stop();
        m_instruments->silence();
        m_instruments->offline(true);
        auto player =
            std::shared_ptr<VelinPlayer>(velin_player_new(m_editor, 0, 1.0, -2), velin_player_free);
        if (!player) {
            m_instruments->offline(false);
            return QStringLiteral("Keine spielbaren Noten.");
        }
        m_exporting = true;
        m_exports.start([this, path, player, bits] {
            const auto result = PianoOutput::wave(path, player.get(), bits);
            emit waveFinished(result);
        });
        return QStringLiteral("WAV wird erstellt …");
    }
    return m_page->exportFile(path);
}

VelinBridge::VelinBridge(QObject* parent)
    : QObject(parent), m_abiVersion(static_cast<int>(velin_abi_version())),
      m_coreVersion(QString::fromUtf8(velin_core_version())),
      m_applicationName(QString::fromUtf8(velin_application_name())),
      m_debugBuild(velin_is_debug_build() != 0U) {
    if (m_abiVersion != static_cast<int>(VELIN_ABI_VERSION)) {
        qFatal("Vélin-ABI-Version passt nicht: Header %u, Rust %d.",
               static_cast<unsigned>(VELIN_ABI_VERSION), m_abiVersion);
    }
    connect(
        this, &VelinBridge::waveFinished, this,
        [this](const QString& result) {
            m_exporting = false;
            m_instruments->offline(false);
            emit audioExported(result.isEmpty() ? QStringLiteral("WAV gespeichert.") : result);
        },
        Qt::QueuedConnection);
    m_previewStop.setSingleShot(true);
    connect(&m_previewStop, &QTimer::timeout, this, &VelinBridge::stop);
    m_editor = velin_editor_new();
    if (!m_editor)
        qFatal("Unable to initialize the piano document");
    m_instruments = std::make_unique<Instruments>(m_editor);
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
    stop();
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
    const auto voices = ask({{op, kind}})[kind].toArray();
    if (m_exporting && !m_instruments->empty())
        return QStringLiteral("Die Audiodatei entsteht gerade, danach geht es weiter.");
    return m_instruments->sync(voices, [&](int strip, int place) {
        QJsonObject wanted{{op, kind}, {QStringLiteral("strip"), strip}};
        if (place >= 0)
            wanted[QStringLiteral("place")] = place;
        return ask(wanted)[QStringLiteral("state")].toString();
    });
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
    ask({{QStringLiteral("op"), QStringLiteral("recorded")}, {QStringLiteral("on"), true}});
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

QString VelinBridge::request(const QString& command) {
    QString response;
    const auto bytes = command.toUtf8();
    const auto status = velin_editor_request(
        m_editor, bytes.constData(), &response, [](void* context, const char* text) noexcept {
            *static_cast<QString*>(context) = QString::fromUtf8(text);
        });
    if (status != 0)
        return QStringLiteral(R"({"error":"Fehler im Dokumentkern"})");
    // Hinter dem Zeilenumbruch steht der Teil für die Seitenzeichnung.
    const auto line = response.indexOf(QLatin1Char('\n'));
    if (line >= 0) {
        if (m_page)
            m_page->apply(
                QJsonDocument::fromJson(QStringView(response).sliced(line + 1).toUtf8()).object());
        response.truncate(line);
    }
    return response;
}
