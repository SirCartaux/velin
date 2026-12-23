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
