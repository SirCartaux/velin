// SPDX-License-Identifier: GPL-3.0-or-later

#include "VelinBridge.h"

#include "ScorePage.h"
#include "velin/ui_bridge.h"

#include <QDebug>
#include <QFileInfo>
#include <QGuiApplication>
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
    auto* player = velin_player_new(m_editor, static_cast<uint32_t>(slot), speed, previewStaff);
    const auto result = m_output.start(player, slot);
    if (result.isEmpty() && previewStaff >= 0)
        m_previewStop.start(240);
    return result;
}
bool VelinBridge::pause(bool paused) {
    return m_output.pause(paused);
}
void VelinBridge::stop() {
    m_previewStop.stop();
    m_output.stop();
}
int VelinBridge::position() const {
    return m_output.position();
}

void VelinBridge::viewport(qreal top, qreal span) {
    if (m_page)
        m_page->setViewport(top, span);
}
void VelinBridge::attachPage(QObject* parent) {
    auto* item = qobject_cast<QQuickItem*>(parent);
    if (item && !m_page)
        m_page = new ScorePage(item);
}
void VelinBridge::appearance(const QString& title, const QString& author, bool dark) {
    if (m_page)
        m_page->setAppearance(title, author, dark);
}
QString VelinBridge::exportPage(const QUrl& file) {
    if (!m_page || !file.isLocalFile())
        return QStringLiteral("Lokalen Speicherort wählen.");
    const auto path = file.toLocalFile();
    if (QFileInfo(path).suffix().toLower() == QStringLiteral("wav")) {
        if (m_exporting)
            return QStringLiteral("Eine Audiodatei wird bereits erstellt.");
        auto player =
            std::shared_ptr<VelinPlayer>(velin_player_new(m_editor, 0, 1.0, -1), velin_player_free);
        if (!player)
            return QStringLiteral("Keine spielbaren Noten.");
        m_exporting = true;
        m_exports.start([this, path, player] {
            const auto result = PianoOutput::wave(path, player.get());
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
            emit audioExported(result.isEmpty() ? QStringLiteral("WAV gespeichert.") : result);
        },
        Qt::QueuedConnection);
    m_previewStop.setSingleShot(true);
    connect(&m_previewStop, &QTimer::timeout, this, &VelinBridge::stop);
    m_editor = velin_editor_new();
    if (!m_editor)
        qFatal("Unable to initialize the piano document");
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
    velin_editor_free(m_editor);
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
    if (m_page) {
        auto snapshot = QJsonDocument::fromJson(response.toUtf8()).object();
        if (snapshot.contains(QStringLiteral("plans"))) {
            m_page->setBars(snapshot.value(QStringLiteral("bars")).toArray());
            m_page->setMarks(snapshot.value(QStringLiteral("marks")).toArray());
            m_page->setPlans(snapshot.take(QStringLiteral("plans")).toArray());
            return QString::fromUtf8(QJsonDocument(snapshot).toJson(QJsonDocument::Compact));
        }
    }
    return response;
}
