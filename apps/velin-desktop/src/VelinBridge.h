// SPDX-License-Identifier: GPL-3.0-or-later

#pragma once

#include <QObject>
#include <QString>

/// Dünne Qt-Fassade über der versionierten C-ABI des Rust-Kerns.
///
/// Die Klasse besitzt keine fachliche Musiklogik. Sie prüft die ABI-Version,
/// übernimmt unveränderliche Rust-Metadaten als Qt-Werte und stellt sie der
/// QML-Oberfläche als konstante Eigenschaften bereit. Spätere veränderliche
/// Zustände erhalten eigene, explizit lebenszyklusgesteuerte Brückenobjekte.
class VelinBridge final : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString coreVersion READ coreVersion CONSTANT)
    Q_PROPERTY(int abiVersion READ abiVersion CONSTANT)
    Q_PROPERTY(QString applicationName READ applicationName CONSTANT)
    Q_PROPERTY(bool debugBuild READ debugBuild CONSTANT)

  public:
    explicit VelinBridge(QObject* parent = nullptr);

    [[nodiscard]] QString coreVersion() const;
    [[nodiscard]] int abiVersion() const;
    [[nodiscard]] QString applicationName() const;
    [[nodiscard]] bool debugBuild() const;

  private:
    int m_abiVersion;
    QString m_coreVersion;
    QString m_applicationName;
    bool m_debugBuild;
};
