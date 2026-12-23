// SPDX-License-Identifier: GPL-3.0-or-later

#pragma once

#include <QObject>
#include <QString>
#include <QUrl>

struct VelinEditor;
/// Owns one Rust session for this window. All requests run on the GUI thread.
class VelinBridge final : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString coreVersion READ coreVersion CONSTANT)
    Q_PROPERTY(int abiVersion READ abiVersion CONSTANT)
    Q_PROPERTY(QString applicationName READ applicationName CONSTANT)
    Q_PROPERTY(bool debugBuild READ debugBuild CONSTANT)

  public:
    explicit VelinBridge(QObject* parent = nullptr);

    ~VelinBridge() override;
    Q_INVOKABLE QString request(const QString& command);
    Q_INVOKABLE QString localPath(const QUrl& url) const;

    [[nodiscard]] QString coreVersion() const;
    [[nodiscard]] int abiVersion() const;
    [[nodiscard]] QString applicationName() const;
    [[nodiscard]] bool debugBuild() const;

  private:
    VelinEditor* m_editor = nullptr;
    int m_abiVersion;
    QString m_coreVersion;
    QString m_applicationName;
    bool m_debugBuild;
};
