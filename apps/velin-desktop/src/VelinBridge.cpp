// SPDX-License-Identifier: GPL-3.0-or-later

#include "VelinBridge.h"

#include "velin/ui_bridge.h"

#include <QDebug>

VelinBridge::VelinBridge(QObject* parent)
    : QObject(parent), m_abiVersion(static_cast<int>(velin_abi_version())),
      m_coreVersion(QString::fromUtf8(velin_core_version())),
      m_applicationName(QString::fromUtf8(velin_application_name())),
      m_debugBuild(velin_is_debug_build() != 0U) {
    if (m_abiVersion != static_cast<int>(VELIN_ABI_VERSION)) {
        qFatal("Vélin-ABI-Version passt nicht: Header %u, Rust %d.",
               static_cast<unsigned>(VELIN_ABI_VERSION), m_abiVersion);
    }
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
    velin_editor_free(m_editor);
}

QString VelinBridge::localPath(const QUrl& url) const {
    return url.toLocalFile();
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
    return response;
}
